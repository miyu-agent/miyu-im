//! 一次 `qq_send` 怎么办（施工 I-334，设计 15 第二节）：驱动判过参数、钉好文件，交回 `Effect::Deliver`，这里照规则办、答。
//!
//! - 发到当前会话（没写目标、写的就是这个会话）：文件照传；字、请办的事不发，答她直接回（延续施工 I-293）。终端里没有当前会话，
//!   答 `chat-which`（带认得的群，施工 I-339）。
//! - 发到别处：文件照传到那里；写了 `request` 的（只会是群，私聊驱动当场拒了）请那个群里的她办：在那个群的会话里开一轮，带一块
//!   `delegated` 事实（同定时任务那样开，`direct` 是假，关起来的会话里照不可信跑）；没写 `request`、写了 `text` 的照原来的发法发。
//! - 两个群的她来回请：同一对会话 [`WINDOW`] 里至多 [`MOST`] 次 `request`，多了的答 `too-often`。
//! - 答的话一行一件，照做了的先后。

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use miyu_chat::VenueKind;
use serde_json::{Value, json};

use super::driven::logged;
use super::judges::Tag;
use super::lanes::Responded;
use super::named::label;
use super::outreach::Answer;
use super::session::Peer;
use super::{Route, applied};
use crate::TARGET;
use crate::chat::To;
use crate::core::{Answerer, Gone};
use crate::toolset::{Answers, Said, Upload};

/// 同一对会话里请办的事最多几次（[`WINDOW`] 以内）。
const MOST: usize = 6;

/// 数 [`MOST`] 的时间窗。
const WINDOW: Duration = Duration::from_secs(10 * 60);

/// 请办的事开一轮的命令编号的开头（后面接这次调用的编号）。
const OPENED: &str = "delegated/";

/// 记着的请办的事：（发起的会话、目标场所）→ 这几次的时刻。
#[derive(Debug, Default)]
pub(super) struct Delegations(HashMap<(String, String), VecDeque<Instant>>);

impl Delegations {
    /// 从 `from` 到 `to` 再请一次：窗口里没满的记下、交回真。
    fn allow(&mut self, from: &str, to: &str) -> bool {
        let now = Instant::now();
        self.0.retain(|_, times| {
            while times
                .front()
                .is_some_and(|at| now.duration_since(*at) > WINDOW)
            {
                times.pop_front();
            }
            !times.is_empty()
        });
        let times = self
            .0
            .entry((from.to_string(), to.to_string()))
            .or_default();
        if times.len() >= MOST {
            return false;
        }
        times.push_back(now);
        true
    }
}

/// 一次 `qq_send` 要办的（`Effect::Deliver` 拆开的）。
pub(super) struct Delivery {
    pub(super) to: Option<To>,
    pub(super) text: Option<String>,
    pub(super) request: Option<String>,
    pub(super) files: Vec<Upload>,
}

/// 答她的口子：调用编号、这一套的答话、答的那一头。
pub(super) type Reply = (Value, Arc<Answers>, Answerer);

/// 几行答话接成一段（每行去掉行尾）。
fn lined(lines: &[String]) -> String {
    let trimmed: Vec<&str> = lines.iter().map(|line| line.trim_end()).collect();
    trimmed.join("\n")
}

/// 几行答话合成一句；`error` 的是出错，给人看的那一句照 `said`（施工 I-344）。
fn joined(answers: &Answers, lines: &[String], error: bool, said: Option<&Said>) -> Value {
    answers.result(lined(lines), error, said)
}

/// 传文件那几行给人看的那一句（施工 I-344）：一个的照它那一句（正在传、还在传），几个的说正在上传几个文件。
fn uploads(saids: Vec<Option<Said>>) -> Option<Said> {
    match saids.len() {
        0 => None,
        1 => saids.into_iter().next().flatten(),
        count => Some(Said::new("uploading-several").counted("count", count)),
    }
}

impl Route {
    /// 办一次 `qq_send`（模块的说明）。`peer` 是调它的会话（终端里的是借来的场所，`owner` 写着），`call` 是这次调用的编号。
    ///
    /// # Errors
    ///
    /// 找对方的会话、开轮时写不出去、核心断开。
    pub(super) async fn dispatch(
        &mut self,
        (reply, (session, line)): (Reply, (&str, &str)),
        (peer, owner, (call, tool)): (&Peer, Option<&str>, (&str, &str)),
        delivery: Delivery,
    ) -> Result<(), Gone> {
        let (id, answers, answerer) = reply;
        let venue = peer.venue.as_str();
        let answered = |answer: Value| {
            logged(venue, tool, &answer);
            answerer.answer(&id, answer);
        };
        let here = match &delivery.to {
            None => true,
            Some(to) => owner.is_none() && *to == peer.to,
        };
        if here && owner.is_some() {
            // 施工 I-339：带上认得的群、频道（同 `elsewhere.rs`）。
            let list = self.known_chats(peer.platform, Some(&peer.bot)).await;
            answered(answers.say("chat-which", &[("list", &list)], true));
            return Ok(());
        }
        let target = match (&delivery.to, here) {
            (_, true) | (None, _) => peer.clone(),
            (Some(to), false) => {
                let (kind, number) = match to {
                    To::Group(group) => (VenueKind::Group, group),
                    To::Private(user) => (VenueKind::Private, user),
                };
                let Ok(venue) = peer.platform.venue(&peer.bot, kind, number) else {
                    let detail = [("detail", "user or group is not a valid number")];
                    answered(answers.say("bad-args", &detail, true));
                    return Ok(());
                };
                Peer {
                    platform: peer.platform,
                    bot: peer.bot.clone(),
                    to: to.clone(),
                    venue: venue.id().clone(),
                }
            }
        };
        let mut lines = Vec::new();
        let mut saids = Vec::new();
        for file in &delivery.files {
            let said = match self
                .uploading
                .start(target.venue.as_str(), &file.name, &file.size)
            {
                Some(guard) => {
                    let pinned = (file.path.clone(), file.name.clone());
                    self.upload((session, line), &target, pinned, guard);
                    let fields = [("name", file.name.as_str()), ("size", &file.size)];
                    saids.push(answers.said("uploading", &fields));
                    answers.text("uploading", &fields)
                }
                None => {
                    // 同一份还在传：这次钉的那一份不用了（同 `Effect::Upload`）。
                    if let Err(error) = std::fs::remove_file(&file.path) {
                        tracing::debug!(target: TARGET, error = %error, "pinned file not removed");
                    }
                    saids.push(answers.said("still-uploading", &[("name", &file.name)]));
                    answers.text("still-uploading", &[("name", &file.name)])
                }
            };
            lines.push(said);
        }
        let uploaded = uploads(saids);
        let worded = delivery.text.is_some() || delivery.request.is_some();
        if here {
            let answer = match (lines.is_empty(), worded) {
                (true, _) => answers.say("send-here", &[], true),
                (false, true) => {
                    lines.push(answers.text("files-here", &[]));
                    joined(&answers, &lines, false, uploaded.as_ref())
                }
                (false, false) => joined(&answers, &lines, false, uploaded.as_ref()),
            };
            answered(answer);
            return Ok(());
        }
        if let Some(request) = &delivery.request {
            let from = from_of(peer, owner);
            let opened = self
                .delegate((&target, from.as_str(), session, call), request, &delivery)
                .await?;
            lines.push(answers.text(opened, &[]));
            let failed = opened != "handed-over";
            let said = match failed {
                true => answers.said(opened, &[]),
                false => Some(Said::new(opened).with("to", self.chat_label(&target).await)),
            };
            answered(joined(&answers, &lines, failed, said.as_ref()));
            return Ok(());
        }
        if let Some(text) = delivery.text {
            let before = lined(&lines);
            let answer = Answer::Then(id, answers, answerer, before);
            return self
                .reach(
                    (peer.platform, Some(peer.bot.clone())),
                    (target.to, text),
                    answer,
                )
                .await;
        }
        answered(joined(&answers, &lines, false, uploaded.as_ref()));
        Ok(())
    }

    /// 场所 `target` 给人看的名字（[`label`]），经它的机器人号的连接问；没连着的写号。
    async fn chat_label(&self, target: &Peer) -> String {
        match self.link_for(target.platform, Some(&target.bot)) {
            Some(link) => label(link.as_ref(), &target.to).await,
            None => match &target.to {
                To::Group(id) | To::Private(id) => id.to_string(),
            },
        }
    }

    /// 请群 `target` 里的她办 `request`（模块的说明）：交回答她的那一句的名字（`handed-over`、`chat-off`、`too-often`、
    /// `unreachable`）。
    async fn delegate(
        &mut self,
        (target, from, session, call): (&Peer, &str, &str, &str),
        request: &str,
        delivery: &Delivery,
    ) -> Result<&'static str, Gone> {
        let Some(venue) = miyu_chat::Venue::parse(&target.venue) else {
            return Ok("unreachable");
        };
        if applied::allow(&self.applied(&venue)) == Some(false) {
            return Ok("chat-off");
        }
        if !self.delegations.allow(session, target.venue.as_str()) {
            tracing::info!(target: TARGET, venue = %target.venue, "delegation refused, too often");
            return Ok("too-often");
        }
        let found = self
            .target_session(
                (target.platform, &venue),
                target.to.clone(),
                target.bot.clone(),
            )
            .await?;
        let Some(there) = found else {
            return Ok("unreachable");
        };
        self.peers
            .entry(there.clone())
            .or_insert_with(|| target.clone());
        let names: Vec<&str> = delivery
            .files
            .iter()
            .map(|file| file.name.as_str())
            .collect();
        let names = names.join(", ");
        let fields = [
            ("from", from),
            ("request", request),
            ("text", delivery.text.as_deref().unwrap_or("none")),
            (
                "files",
                if names.is_empty() {
                    "none"
                } else {
                    names.as_str()
                },
            ),
        ];
        let fact = match self.rules.delegated().render(&fields.into_iter().collect()) {
            Ok(text) => json!({"kind": "delegated", "text": text}),
            Err(error) => {
                tracing::warn!(target: TARGET, error = %error, "delegation fact not written");
                return Ok("unreachable");
            }
        };
        let tag = Tag {
            id: format!("{OPENED}{call}"),
            number: 0,
            venue: target.venue.to_string(),
            who: from.to_string(),
            text: request.chars().take(60).collect(),
            facts: Vec::new(),
            direct: false,
        };
        let asked = self.respond(&there, &[], &[fact], &tag).await?;
        if asked != Responded::Asked {
            return Ok("unreachable");
        }
        tracing::info!(target: TARGET, venue = %target.venue, from, "delegation opened");
        Ok("handed-over")
    }
}

/// 发起的会话怎么称呼（给模型看的，`delegated` 事实的 `from`）：终端里的是 `the terminal`，场所的是平台名加群号、私聊的号。
fn from_of(peer: &Peer, owner: Option<&str>) -> String {
    if owner.is_some() {
        return "the terminal".to_string();
    }
    let platform = peer.platform.label();
    match &peer.to {
        To::Group(group) => format!("{platform} group {group}"),
        To::Private(user) => format!("{platform} private chat {user}"),
    }
}

#[cfg(test)]
mod tests;

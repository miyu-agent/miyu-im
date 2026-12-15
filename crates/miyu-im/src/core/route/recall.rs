//! 撤回（`onebot.md` 第一条「撤回」，施工 O-22）：群里的（`group_recall`）、私聊的（`friend_recall`）都记
//! `events.append {session, kind: "venue.recalled", body: {msg, by}}`：被撤的平台编号、谁撤的平台身份。会话照群消息、私聊
//! 一样找（私聊的陌生人照旧不接，白名单成员的照接，施工 O-27）；会话不在了再找一次。命令编号自己编：平台不重发通知
//! （「施工时定的」第 70 条）。
//!
//! 叫她的那一条被撤回了（施工 I-16，照旧版 `message_recall.rs`；I-353 补上支线、并进别人那一轮的、私聊）：
//!
//! - 群里：在判的放下、排着的去掉；哪条线这一轮只在回它就打断那条线（`session.interrupt`，排着队的留着）；听过它的线记一块
//!   `recalled` 事实（模板 `facts/recalled.txt`，给模型看的字，登记在 `docs/ledger.md`），她知道撤回了、不回它。哪几条线照
//!   投影算（`projection/recalled.rs`）。
//! - 私聊：先退回（`session.withdraw`，还没听到的退得回，这一轮照常跑）；退不回的，这一轮只在回它就打断，再记一块事实。私聊
//!   没有投影，最近几条和在跑的一轮在回哪几条另记（`private.rs`）。
//! - 撤回赶在那一条、那一轮推到桥以前到的，当场撤不成：留一会儿，这个会话再推来人话、开了一轮、并进一轮时再撤（`pending.rs`）。

use std::collections::BTreeMap;

use miyu_chat::VenueKind;
use serde_json::{Value, json};

use super::Route;
use super::session::Place;
use crate::TARGET;
use crate::chat::{Platform, Recall};
use crate::core::{Gone, reason};
use crate::toolset::{NAME, clean};

pub(super) use pending::Pending;
pub(super) use private::Privates;

/// 撤回提醒那一块事实的 `kind`。
const RECALLED: &str = "recalled";

/// 撤回的那一条没有字时写的（图、表情、文件）。
const NO_TEXT: &str = "[media]";

/// 正文的开头最多写几个字符（投影、`private.rs` 留的就这么长）。
const TEXT: usize = 60;

impl Route {
    /// 平台 `platform` 上的一次撤回 `recall`。
    pub(super) async fn recalled(
        &mut self,
        platform: Platform,
        recall: Recall,
    ) -> Result<(), Gone> {
        let (kind, number) = match &recall.group {
            Some(group) => (VenueKind::Group, group.clone()),
            None => (VenueKind::Private, recall.user.clone()),
        };
        let made = platform
            .venue(&recall.bot, kind, &number)
            .and_then(|venue| {
                Ok((
                    venue,
                    platform.person(&recall.user)?,
                    platform.person(&recall.by)?,
                ))
            });
        let (venue, user, by) = match made {
            Ok(made) => made,
            Err(error) => {
                tracing::warn!(target: TARGET, user = %recall.user, message = recall.message_id, error = %error, "venue not made, recall dropped");
                return Ok(());
            }
        };
        // 聊天记录（设计 04，施工 C-1 上）：撤回不删，那一条标上撤回了、谁撤的，另记一件事。
        self.record_happening(
            (platform, venue.id().as_str(), crate::records::RECALLED),
            (Some(recall.user.clone()), Some(recall.by.clone())),
            (None, Some(recall.message_id)),
        );
        let applied = self.applied(&venue);
        let place = match recall.group.clone() {
            Some(group) => Place::group((platform, &venue), &applied, recall.bot.clone(), group),
            None => {
                let listed = self.whitelisted(&user).then_some(&applied);
                Place::private((platform, &venue), &user, (recall.bot, recall.user), listed)
            }
        };
        let body = json!({"msg": recall.message_id.to_string(), "by": by});
        let params = json!({"kind": "venue.recalled", "body": body});
        let Some((session, reply)) = self
            .on_session(&place, None, "events.append", params)
            .await?
        else {
            return Ok(());
        };
        let message = recall.message_id;
        match reason(&reply) {
            None => tracing::info!(target: TARGET, venue = %venue.id(), message, "recall noted"),
            Some(reason) => {
                tracing::warn!(target: TARGET, venue = %venue.id(), message, reason, "recall refused");
            }
        }
        let message = message.to_string();
        let done = match recall.group {
            Some(_) => self.withdraw(&session, &message).await?,
            None => self.withdraw_private(&session, &message).await?,
        };
        if !done {
            self.pending_recalls.keep(&session, &message);
        }
        Ok(())
    }

    /// 群主线或者私聊会话 `session` 推来的 `event` 收下以后：留着的撤回到了该再撤的，再撤一次，撤成了忘掉（`pending.rs`）。
    pub(super) async fn recall_again(&mut self, session: &str, event: &Value) -> Result<(), Gone> {
        for msg in self.pending_recalls.due(session, event) {
            let done = match self.groups.contains_key(session) {
                true => self.withdraw(session, &msg).await?,
                false => self.withdraw_private(session, &msg).await?,
            };
            if done {
                self.pending_recalls.done(session, &msg);
            }
        }
        Ok(())
    }

    /// 群会话 `session` 里平台编号是 `msg` 的那一条被撤回了：不再回它（模块的说明）。交回做了什么没有：桥还不知道这一条、或者
    /// 它开的那一轮的，什么都做不了。
    async fn withdraw(&mut self, session: &str, msg: &str) -> Result<bool, Gone> {
        let Some(recalled) = self
            .groups
            .get(session)
            .and_then(|group| group.recalled(msg))
        else {
            return Ok(false);
        };
        let seq = recalled.seq;
        let judging = self.judges.cancel(session, seq).is_some();
        let queued = self.queued.drop_msg(session, seq);
        if judging || queued > 0 {
            tracing::info!(target: TARGET, session, message = msg, judging, queued, "reply withdrawn");
        }
        for line in &recalled.stop {
            self.stop_for_recall(line, msg).await?;
        }
        for line in &recalled.note {
            self.note_recall(line, msg, (&recalled.who, &recalled.text))
                .await?;
        }
        Ok(judging || queued > 0 || !recalled.stop.is_empty() || !recalled.note.is_empty())
    }

    /// 私聊会话 `session` 里平台编号是 `msg` 的那一条被撤回了：退得回的退回，退不回的照这一轮是不是只在回它打断，再记事实。
    /// 交回做了没有：桥还没听到这一条的做不了。
    async fn withdraw_private(&mut self, session: &str, msg: &str) -> Result<bool, Gone> {
        let Some(recalled) = self.privates.recalled(session, msg) else {
            return Ok(false);
        };
        let params = json!({"session": session, "message": recalled.seq});
        let reply = self.core.call("session.withdraw", params).await?;
        match reason(&reply) {
            None => {
                tracing::info!(target: TARGET, session, message = msg, "recalled before heard, withdrawn");
                return Ok(true);
            }
            Some(reason) => {
                tracing::debug!(target: TARGET, session, message = msg, reason, "not withdrawn");
            }
        }
        if recalled.only {
            self.stop_for_recall(session, msg).await?;
        }
        self.note_recall(session, msg, (&recalled.who, &recalled.text))
            .await?;
        Ok(true)
    }

    /// 线 `line`（主线、支线、私聊会话）这一轮只在回撤回了的 `msg`：打断，排着队的留着。
    async fn stop_for_recall(&mut self, line: &str, msg: &str) -> Result<(), Gone> {
        let params = json!({"session": line, "queued": "keep"});
        let reply = self.core.call("session.interrupt", params).await?;
        match reason(&reply) {
            None => {
                tracing::info!(target: TARGET, session = line, message = msg, "turn interrupted after recall");
            }
            Some(reason) => {
                tracing::debug!(target: TARGET, session = line, message = msg, reason, "turn not interrupted");
            }
        }
        Ok(())
    }

    /// 给听过撤回了的 `msg` 的线 `line` 记一块 `recalled` 事实：谁发的、正文的开头（洗过；没有字的写 [`NO_TEXT`]）。换不出来的（照说
    /// 不会：起来时查过模板只要这两个字段）、核心拒了的记一行。
    async fn note_recall(
        &mut self,
        line: &str,
        msg: &str,
        (who, text): (&str, &str),
    ) -> Result<(), Gone> {
        let who = clean(who, NAME).unwrap_or_default();
        let text = clean(&text.split_whitespace().collect::<Vec<_>>().join(" "), TEXT)
            .unwrap_or_else(|| NO_TEXT.to_string());
        let fields = BTreeMap::from([("who", who.as_str()), ("text", text.as_str())]);
        let text = match self.rules.recalled_fact().render(&fields) {
            Ok(text) => text,
            Err(error) => {
                tracing::warn!(target: TARGET, session = line, error = %error, "recall not noted");
                return Ok(());
            }
        };
        let facts = json!([{"kind": RECALLED, "text": text}]);
        let reply = self
            .core
            .call("session.note", json!({"session": line, "facts": facts}))
            .await?;
        match reason(&reply) {
            None => {
                tracing::info!(target: TARGET, session = line, message = msg, "recall noted to her")
            }
            Some(reason) => tracing::warn!(target: TARGET, session = line, reason, "note refused"),
        }
        Ok(())
    }
}

mod pending;
mod private;

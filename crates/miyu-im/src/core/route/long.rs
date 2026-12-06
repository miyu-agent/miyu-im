//! 长文转成图（施工 O-59 上，`onebot.md`「场所卡片」的「长文」、「出站队列」）：她的一句话过了出站链以后，照这个场所的参数
//! `long_text` 是 `image`、`long_chars` 不是 0、全文超过 `long_chars` 个字的，经核心的总线调提供 `render` 的包
//! （`bus.call`，名字 `render`、方法 `markdown`，施工 I-213；官方的是 `render`）画成几页，每一页经 `blob.get` 读成 `base64://…`（不写会话：渲染包传的 blob 在管理员名下）。
//!
//! 桥这一头等着画完（同发表情包读图）：长图要和她前后的话守先后。等至多 [`WAIT`]；哪一步不成（没装、没开、拒了、超时、读不出）
//! 交回空的、记一行 `long text not drawn`，调的一方照拆段发。

use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use miyu_chat::{LongText, Params, split};
use miyu_client::ids::VenueId;
use serde_json::json;

use miyu_chat::Venue;

use super::outbound::Passed;
use super::sending::{Body, Image, Page, Piece, What};
use super::shown::read;
use super::{Peer, Route};
use crate::TARGET;
use crate::chat::{Cap, Id, Lead, Platform, To};
use crate::core::{Caller, Gone, reason};

/// 总线上的名字、名字底下的方法（核心设计 67，施工 I-213）：谁提供 `render` 就叫谁画，不写渲染包的编号。
const RENDER: (&str, &str) = ("render", "markdown");

/// 画加读最多等多久（渲染包自己限 30 秒，平常一页零点几秒）：超了照拆段发，不卡住别的群太久。
pub(super) const WAIT: Duration = Duration::from_secs(15);

/// 画好的一页：blob 的编号、NapCat 认的 `base64://…`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Drawn {
    pub(super) blob: String,
    pub(super) file: String,
}

/// 照参数 `params`，全文 `text` 算不算长文：算的交回怎么发（转成图、合并转发），拆成几条的、不长的交回空的。
pub(super) fn wants(params: &Params, text: &str) -> Option<LongText> {
    (params.long_text != LongText::Split
        && params.long_chars > 0
        && text.chars().count() > params.long_chars)
        .then_some(params.long_text)
}

/// 长文 `text` 怎么发：照规则（[`wants`]），平台发不了合并转发（`forward` 是假）的照拆（施工 I-82：照驱动报的能力先查）；平台自己画
/// Markdown 的（`markdown`，施工 I-307：Discord）不转成图、不合并转发，交回空的（照原样交驱动拆条）。
pub(super) fn long_text(
    (forward, markdown): (bool, bool),
    params: &Params,
    text: &str,
) -> Option<LongText> {
    match wants(params, text) {
        _ if markdown => None,
        Some(LongText::Forward) if !forward => Some(LongText::Split),
        other => other,
    }
}

impl Route {
    /// 平台 `platform` 上这段长文 `text` 怎么发（[`long_text`]）。
    pub(super) fn long_text(
        &self,
        platform: Platform,
        params: &Params,
        text: &str,
    ) -> Option<LongText> {
        let can = |cap| self.platforms.can(platform, cap);
        long_text((can(Cap::Forward), can(Cap::Markdown)), params, text)
    }
}

/// 合并转发的几段：照 `split_chars` 拆（同拆成几条）。
pub(super) fn nodes(params: &Params, text: &str) -> Vec<String> {
    split(text, params.split_chars)
}

/// 照原样画的字（施工 I-191：命令回执里的 `<编号>` 被渲染包当成网页标签吞掉了，`1.` 开头的几行被当成编号列表重排）：每个
/// ASCII 标点前面加反斜杠，CommonMark 照字面显示它；换行照旧。
pub(super) fn literal(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    for c in text.chars() {
        if c.is_ascii_punctuation() {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// 在场所 `venue` 把 `text` 画成几页、读好：不成的记一行、交回空的。`wait` 是最多等多久（正式跑是 [`WAIT`]）。
pub(super) async fn draw(
    caller: &Caller,
    venue: &VenueId,
    text: &str,
    wait: Duration,
) -> Option<Vec<Drawn>> {
    let chars = text.chars().count();
    match tokio::time::timeout(wait, pages(caller, text)).await {
        Ok(Ok(drawn)) => {
            tracing::info!(target: TARGET, venue = %venue, chars, pages = drawn.len(), "long text drawn");
            Some(drawn)
        }
        Ok(Err(why)) => {
            tracing::warn!(target: TARGET, venue = %venue, chars, why, "long text not drawn");
            None
        }
        Err(_) => {
            tracing::warn!(target: TARGET, venue = %venue, chars, why = "timeout", "long text not drawn");
            None
        }
    }
}

/// 调渲染包、读每一页。不成的交回原因：核心的原因码（`no_provider`：没有包提供 `render`、`program_not_running`、`method_failed`……）、
/// `gone`（核心断开）、`no_pages`、`bad_reply`，读图的照 `shown::read`。
async fn pages(caller: &Caller, text: &str) -> Result<Vec<Drawn>, String> {
    let (name, method) = RENDER;
    let params = json!({"name": name, "method": method, "params": {"markdown": text}});
    let reply = caller
        .call("bus.call", params)
        .await
        .map_err(|_| "gone".to_string())?;
    if let Some(why) = reason(&reply) {
        return Err(why.to_string());
    }
    let blobs: Vec<String> = reply["result"]["pages"]
        .as_array()
        .ok_or("bad_reply")?
        .iter()
        .map(|page| page["blob"].as_str().map(str::to_string))
        .collect::<Option<_>>()
        .ok_or("bad_reply")?;
    if blobs.is_empty() {
        return Err("no_pages".into());
    }
    let mut drawn = Vec::with_capacity(blobs.len());
    for blob in blobs {
        let bytes = read(caller, None, &blob).await?;
        let file = format!("base64://{}", STANDARD.encode(bytes));
        drawn.push(Drawn { blob, file });
    }
    Ok(drawn)
}

/// 这一页给 `unshown` 写的名字：第几页。
fn page_name(index: usize) -> String {
    format!("long-text-{}.png", index + 1)
}

impl Route {
    /// 她的话（`what` 是 [`What::Reply`]）过了链的 `passed` 是长文：转成图的画成了一页一段照先后入队，第一页带全文和 `lead`
    /// （拿走）；合并转发的入队一段（正文是全文，不带引用、@，`lead` 照样拿走）。办了的交回真；不是长文、画不成的交回假，调的
    /// 一方照拆段发。
    ///
    /// # Errors
    ///
    /// 入队时写不出去、核心断开。
    pub(super) async fn say_long(
        &mut self,
        session: &str,
        (passed, what): (&Passed, &What),
        lead: &mut Lead,
    ) -> Result<bool, Gone> {
        let What::Reply { line, turn, to } = what else {
            return Ok(false);
        };
        let Some(peer) = self.peers.get(session).cloned() else {
            return Ok(false);
        };
        let Some(venue) = Venue::parse(&peer.venue) else {
            return Ok(false);
        };
        let params = self.applied(&venue).params;
        match self.long_text(peer.platform, &params, &passed.text) {
            Some(LongText::Image) => {}
            Some(LongText::Forward) => {
                // 合并转发里带不了引用、@（施工 O-59 下）：拿走不用。
                drop(std::mem::take(lead));
                let piece = Piece {
                    what: what.clone(),
                    text: passed.text.clone(),
                    lead: Lead::default(),
                    pause: Duration::ZERO,
                    aimed: None,
                    body: Body::Forward {
                        nodes: nodes(&params, &passed.text),
                        nickname: self.nickname(&peer),
                    },
                };
                tracing::info!(target: TARGET, venue = %peer.venue, chars = passed.text.chars().count(), "long text forwarded");
                self.enqueue(session, None, piece).await?;
                return Ok(true);
            }
            Some(LongText::Split) | None => return Ok(false),
        }
        let Some(drawn) = draw(&self.core.caller(), &peer.venue, &passed.text, WAIT).await else {
            return Ok(false);
        };
        for (index, page) in drawn.into_iter().enumerate() {
            let first = index == 0;
            let image = Image {
                line: line.clone(),
                turn: *turn,
                blob: page.blob,
                name: page_name(index),
                sticker: false,
                file: page.file,
                voice: None,
            };
            let piece = Piece {
                what: What::Page(Box::new(Page {
                    image,
                    to: to.clone(),
                    first,
                })),
                text: if first {
                    passed.text.clone()
                } else {
                    String::new()
                },
                lead: std::mem::take(lead),
                body: Body::Text,
                pause: Duration::ZERO,
                aimed: None,
            };
            self.enqueue(session, None, piece).await?;
        }
        Ok(true)
    }

    /// 合并转发的节点上写的名字：群里照她在这个群的群名片（见过的），别的写机器人号。
    pub(super) fn nickname(&self, peer: &Peer) -> String {
        self.nickname_at(peer.platform, peer.to.clone(), peer.bot.clone())
    }

    /// 同 [`Route::nickname`]，照平台 `platform`、发到哪 `to`、经哪个机器人号 `bot`（主动发消息没有会话可查）。
    pub(super) fn nickname_at(&self, platform: Platform, to: To, bot: Id) -> String {
        let known = match to {
            To::Group(group) => self
                .members
                .name((platform, group, bot.clone()), Instant::now()),
            To::Private(_) => None,
        };
        known.map_or_else(|| bot.to_string(), str::to_string)
    }
}

#[cfg(test)]
mod tests;

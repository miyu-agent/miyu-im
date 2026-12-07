//! 在一条消息上办事（施工 I-312，设计 14 第 3.6 节）：撤回、贴表情。
//!
//! - **在哪个频道**：场所是频道，那一条在子区里的要去那个子区办（[`Known::place`]）；没记着在哪的照场所那个频道。私聊照对方的号
//!   找私聊频道（她来过的记着）。
//! - **撤回**：`DELETE /channels/{频道}/messages/{编号}`。自己的随便删；别人的要「管理消息」，没有的 Discord 回 403，照它的原话答。
//! - **一次撤几条**：同一个服务器频道（子区）里有两条以上、都不到两周的，照批量删一次办（`POST …/messages/bulk-delete`，2 到 100
//!   条；文档：早过两周的整个请求 400）。批量没成的（没权限、有一条不在了）照旧一条一条删，每一条有自己的结局。私聊里没有批量删。
//! - **贴表情**：`PUT …/messages/{编号}/reactions/{表情}/@me`，摘是 `DELETE`；表情是那个字，照 URL 的写法转义。

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{Value, json};

use miyu_im::chat::{CallError, To};

use crate::content::snowflake_time;
use crate::known::Known;
use crate::media::failed;
use crate::rest::Rest;

/// 一次调用最多等多久（连限流的等在内）。
const CALL: Duration = Duration::from_secs(30);

/// 批量删只收不到两周的（文档）；留一个小时的余量，免得卡在边上的那一条让整批 400。
const BULK_AGE: i64 = 14 * 24 * 3600 - 3600;

/// 批量删一次最多几条（文档：2 到 100）。
const BULK_MOST: usize = 100;

/// `to` 那里编号是 `message` 的那一条实际在哪个频道；私聊还没有频道的是空的。
pub fn channel(known: &Known, to: &To, message: &str) -> Option<String> {
    match to {
        To::Private(user) => known.dm(user.as_str()),
        To::Group(venue) => Some(
            known
                .place(message)
                .map(|place| place.channel)
                .filter(|channel| known.venue(channel).as_deref() == Some(venue.as_str()))
                .unwrap_or_else(|| venue.as_str().to_string()),
        ),
    }
}

/// 撤回一条。
///
/// # Errors
///
/// Discord 回了没成、等不到、连不上；私聊还没有频道的答没成。
pub async fn recall(rest: &Rest, known: &Known, to: &To, message: &str) -> Result<(), CallError> {
    let channel = channel(known, to, message).ok_or_else(no_channel)?;
    rest.call(
        "DELETE",
        &format!("/channels/{channel}/messages/{message}"),
        None,
        CALL,
    )
    .await
    .map(|_| ())
    .map_err(failed)
}

/// 撤回几条（模块的说明）：交回每一条的结局，照给的先后。此刻是 `now`（Unix 秒）。
pub async fn recall_many(
    rest: &Rest,
    known: &Known,
    to: &To,
    messages: &[String],
    now: i64,
) -> Vec<Result<(), CallError>> {
    let mut done: Vec<Option<Result<(), CallError>>> = vec![None; messages.len()];
    for (channel, batch) in batches(known, to, messages, now) {
        let ids: Vec<&String> = batch.iter().map(|at| &messages[*at]).collect();
        let body = json!({"messages": ids});
        let path = format!("/channels/{channel}/messages/bulk-delete");
        if rest.call("POST", &path, Some(&body), CALL).await.is_ok() {
            for at in batch {
                done[at] = Some(Ok(()));
            }
        }
    }
    // 没进批量的、批量没成的：一条一条删。
    let mut all = Vec::with_capacity(messages.len());
    for (at, message) in messages.iter().enumerate() {
        all.push(match done[at].take() {
            Some(result) => result,
            None => recall(rest, known, to, message).await,
        });
    }
    all
}

/// 哪几条能照批量删办（纯逻辑）：服务器频道里的，照实际的频道分，每个频道里不到两周的两条以上才成一批（一批至多 [`BULK_MOST`]
/// 条）；交回频道和这一批在 `messages` 里的位置。
pub fn batches(known: &Known, to: &To, messages: &[String], now: i64) -> Vec<(String, Vec<usize>)> {
    if matches!(to, To::Private(_)) {
        return Vec::new();
    }
    let mut by_channel: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (at, message) in messages.iter().enumerate() {
        let fresh = now - snowflake_time(message) < BULK_AGE && snowflake_time(message) > 0;
        if let (true, Some(channel)) = (fresh, channel(known, to, message)) {
            by_channel.entry(channel).or_default().push(at);
        }
    }
    by_channel
        .into_iter()
        .flat_map(|(channel, all)| {
            all.chunks(BULK_MOST)
                .filter(|chunk| chunk.len() >= 2)
                .map(|chunk| (channel.clone(), chunk.to_vec()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// 在 `message` 上贴（`on`）、摘表情 `emoji`。
///
/// # Errors
///
/// 同 [`recall`]。
pub async fn react(
    rest: &Rest,
    known: &Known,
    (to, message): (&To, &str),
    (emoji, on): (&str, bool),
) -> Result<(), CallError> {
    let channel = channel(known, to, message).ok_or_else(no_channel)?;
    let path = format!(
        "/channels/{channel}/messages/{message}/reactions/{}/@me",
        escaped(emoji)
    );
    rest.call(if on { "PUT" } else { "DELETE" }, &path, None, CALL)
        .await
        .map(|_| ())
        .map_err(failed)
}

/// 取 `to` 那里编号是 `message` 的那一条（施工 I-325：引用的那一条，宿主照它写谁说的、取它带的图）。
///
/// # Errors
///
/// 同 [`recall`]。
pub async fn fetched(
    rest: &Rest,
    known: &Known,
    to: &To,
    message: &str,
) -> Result<Value, CallError> {
    let numeric = !message.is_empty() && message.bytes().all(|byte| byte.is_ascii_digit());
    let channel = channel(known, to, message)
        .filter(|_| numeric)
        .ok_or_else(no_channel)?;
    rest.get(&format!("/channels/{channel}/messages/{message}"), CALL)
        .await
        .map_err(failed)
}

/// 在 `to` 那里显示一会儿「正在输入」（施工 I-313，设计 14 第 3.8 节）：她在回编号是 `message` 的那一条，那一条在子区里的显示在
/// 那个子区。`POST /channels/{频道}/typing`，平台那边 10 秒后自己消失。
///
/// # Errors
///
/// 同 [`recall`]。
pub async fn typing(rest: &Rest, known: &Known, to: &To, message: &str) -> Result<(), CallError> {
    let channel = channel(known, to, message).ok_or_else(no_channel)?;
    rest.call("POST", &format!("/channels/{channel}/typing"), None, CALL)
        .await
        .map(|_| ())
        .map_err(failed)
}

/// 照 URL 路径的写法转义：字母、数字、`-_.~` 留着，别的每个字节写成 `%XX`。
pub fn escaped(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// 私聊还没有频道（她没来过）：没成。
fn no_channel() -> CallError {
    CallError::Failed {
        said: "no private channel with this user yet".to_string(),
        message: String::new(),
    }
}

#[cfg(test)]
mod tests;

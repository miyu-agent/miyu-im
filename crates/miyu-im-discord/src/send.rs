//! 发一段字（施工 I-307，设计 14 第 3.4 节）：
//!
//! - 照调的先后排队发（宿主的出站队列要先后），一个机器人一条队、一个任务；限流在 REST 那一层（照路线的桶、429 等完再试）。
//! - **Markdown 原样发**：她写的 Markdown Discord 自己画，这里不转、不画成图。
//! - 一条最多 [`LIMIT`] 字（文档：`content` 至多 2000 characters；这里照 UTF-16 单位数，只会少算不会超），超了拆成几条：照换行、
//!   空白、标点找断开的地方。拆在代码块（```` ``` ````）中间的，这一条末尾补上收尾的围栏、下一条开头照原来的语言重开，两条各自都画得对
//!   （[`split`]）。
//! - 第一条带引用（`message_reference`，那一条不在了的照发、不带引用）、@；后面几条不带。发出去的编号交最后一条的。
//! - **真的叫到谁照 `allowed_mentions`**：只放她要 @ 的人的号，不放 `everyone`、身份组——她的字里写了 `@everyone` 也叫不到人。引用的
//!   那一条的发送人正好是要 @ 的那个人时，不在字里写 @，照回复自带的提醒叫他（`replied_user`）。
//! - 发到哪个频道：场所是频道，她回的、引用的那一条在子区里的发到那个子区（[`Known::place`]），不然发在频道里。私聊照对方的号开
//!   私聊频道（`POST /users/@me/channels`），开过的记着。
//! - 发出去的每一条记下在哪（别人回它时找得到子区）。
//! - 图、文件（施工 I-311，[`crate::media`]）排在同一条队里，照 `multipart/form-data` 传；要 @ 的人写在同一条的字里。

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

use miyu_im::chat::{CallError, DETAIL, Lead};

use crate::known::{Known, Place};
use crate::media::{Upload, form};
use crate::rest::{Failure, Rest};

/// 一条最多多少个 UTF-16 单位。
pub const LIMIT: usize = 2000;

/// 拆条时给补的围栏留的余量：收尾的 `\n```、重开的 ```` ```语言\n ````。
const FENCE_ROOM: usize = 32;

/// 重开围栏时语言那一段最多留几个字。
const INFO: usize = 20;

/// 一次调用最多等多久（连限流的等在内）。
const CALL: Duration = Duration::from_secs(30);

/// 传一份图、文件最多等多久（最大 20 MiB）。
const UPLOAD: Duration = Duration::from_secs(120);

/// 发到哪。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// 这个频道（子区）。
    Channel(String),
    /// 和号是它的人的私聊。
    Private(String),
}

/// 排着的一件。
pub struct Job {
    /// 发到哪。
    pub target: Target,
    /// 几段字，每段 ≤ [`LIMIT`]。带着图、文件的只有第一段，是它的说明（要 @ 的人，没有的是空字）。
    pub parts: Vec<String>,
    /// 一起发的图、文件（施工 I-311）：跟第一段同一条消息。
    pub file: Option<Upload>,
    /// 引用的那一条的编号（只第一段带）。
    pub reply: Option<String>,
    /// 真的叫到的人的号。
    pub users: Vec<String>,
    /// 叫引用的那一条的发送人。
    pub replied: bool,
    /// 交答：发出去的最后一条的编号。
    pub answer: oneshot::Sender<Result<Option<String>, CallError>>,
}

/// 排一件的口子：放进去就算交出去了，等的另一头拿答。
pub type Queue = mpsc::UnboundedSender<Job>;

/// 起一条队：交回口子和发的那个任务（放下口子任务就停）。机器人的号是 `me`。
pub fn queue(
    rest: Rest,
    known: Arc<Known>,
    me: String,
) -> (Queue, impl std::future::Future<Output = ()> + Send) {
    let (queue, mut jobs) = mpsc::unbounded_channel::<Job>();
    let writer = async move {
        while let Some(job) = jobs.recv().await {
            let result = deliver(&rest, &known, &me, &job).await;
            if job.answer.send(result).is_err() {
                // 等的一头不等了：不要紧。
            }
        }
    };
    (queue, writer)
}

/// 发一件：交回最后一条的编号。
async fn deliver(
    rest: &Rest,
    known: &Known,
    me: &str,
    job: &Job,
) -> Result<Option<String>, CallError> {
    let channel = match &job.target {
        Target::Channel(channel) => channel.clone(),
        Target::Private(user) => match known.dm(user) {
            Some(channel) => channel,
            None => {
                let opened = rest
                    .call(
                        "POST",
                        "/users/@me/channels",
                        Some(&json!({"recipient_id": user})),
                        CALL,
                    )
                    .await
                    .map_err(failed)?;
                let channel = opened["id"].as_str().ok_or(CallError::Closed)?.to_string();
                known.set_dm(user, &channel);
                channel
            }
        },
    };
    let path = format!("/channels/{channel}/messages");
    let mut sent = None;
    for (index, part) in job.parts.iter().enumerate() {
        let first = index == 0;
        let body = body(part, first.then_some(job));
        let reply = match job.file.as_ref().filter(|_| first) {
            Some(upload) => rest.post_form(&path, form(&body, upload), UPLOAD).await,
            None => rest.call("POST", &path, Some(&body), CALL).await,
        }
        .map_err(failed)?;
        if let Some(id) = reply["id"].as_str() {
            known.placed(
                id,
                Place {
                    channel: channel.clone(),
                    author: me.to_string(),
                },
            );
            sent = Some(id.to_string());
        }
    }
    Ok(sent)
}

/// 一条消息的参数：字 `content`；第一条（`job` 有）带引用和真的叫到的人，后面的谁都不叫。
pub fn body(content: &str, job: Option<&Job>) -> Value {
    let mut allowed = json!({"parse": []});
    let mut body = json!({"content": content});
    if let Some(job) = job {
        if !job.users.is_empty() {
            allowed["users"] = json!(job.users);
        }
        if let Some(reply) = &job.reply {
            body["message_reference"] = json!({"message_id": reply, "fail_if_not_exists": false});
            allowed["replied_user"] = json!(job.replied);
        }
    }
    body["allowed_mentions"] = allowed;
    body
}

/// REST 没成说成宿主认的。
fn failed(failure: Failure) -> CallError {
    match failure {
        Failure::Failed {
            status, message, ..
        } => CallError::Failed {
            said: format!("{status} {message}").chars().take(DETAIL).collect(),
            message,
        },
        Failure::Network(reason) if reason.starts_with("timeout") => CallError::Timeout,
        Failure::Retry(_) => CallError::Timeout,
        Failure::Unauthorized | Failure::Network(_) => CallError::Closed,
    }
}

/// 一段话 `text` 照 `lead` 备好：拆成的几段、真的叫到的人、叫不叫引用的那一条的发送人。
pub fn prepared(text: &str, lead: &Lead, known: &Known) -> (Vec<String>, Vec<String>, bool) {
    let mut targets: Vec<&str> = lead.at.iter().map(String::as_str).collect();
    for more in &lead.more {
        if !targets.contains(&more.as_str()) {
            targets.push(more);
        }
    }
    // 引用的那一条的发送人正好要 @：照回复自带的提醒叫他，不在字里再写一遍。
    let quoted = lead
        .reply
        .as_deref()
        .and_then(|reply| known.place(reply))
        .map(|place| place.author);
    let replied = quoted
        .as_deref()
        .is_some_and(|author| targets.contains(&author));
    if replied {
        targets.retain(|user| Some(*user) != quoted.as_deref());
    }
    let prefix: String = targets.iter().map(|user| format!("<@{user}> ")).collect();
    let users = targets.iter().map(|user| (*user).to_string()).collect();
    (split(&format!("{prefix}{text}"), LIMIT), users, replied)
}

/// 拆成每段 ≤ `limit` 个 UTF-16 单位，代码块不拆坏（模块的说明）。
pub fn split(text: &str, limit: usize) -> Vec<String> {
    let room = limit.saturating_sub(FENCE_ROOM).max(1);
    let mut parts = Vec::new();
    let mut rest = text.to_string();
    while rest.encode_utf16().count() > limit {
        let cut = cut(&rest, room);
        let (head, tail) = rest.split_at(cut);
        let head = head.trim_end();
        let tail = tail.trim_start_matches('\n');
        // 这一段末尾还在代码块里：补上收尾，下一段照原来的语言重开。
        let next = match open_fence(head) {
            Some(info) => {
                parts.push(format!("{head}\n```"));
                format!("```{info}\n{tail}")
            }
            None => {
                if !head.is_empty() {
                    parts.push(head.to_string());
                }
                tail.to_string()
            }
        };
        rest = next;
    }
    if !rest.trim().is_empty() || parts.is_empty() {
        parts.push(rest);
    }
    parts
}

/// `text` 在 `limit` 个 UTF-16 单位以内从哪断（字节位置）：最后一个换行处，没有的找空白、句读，都没有的硬断（不切开一个字）。
fn cut(text: &str, limit: usize) -> usize {
    let (mut end, mut units) = (0, 0);
    let mut breaks = (None, None);
    for (at, ch) in text.char_indices() {
        units += ch.len_utf16();
        if units > limit {
            break;
        }
        end = at + ch.len_utf8();
        if ch == '\n' {
            breaks.0 = Some(end);
        } else if ch.is_whitespace() || "。！？；，、.!?;,".contains(ch) {
            breaks.1 = Some(end);
        }
    }
    breaks
        .0
        .or(breaks.1)
        .filter(|cut| *cut > 0)
        .unwrap_or(end.max(text.chars().next().map_or(1, char::len_utf8)))
}

/// `text` 末尾还在代码块里的：开着的那个围栏的语言（没写的是空字）；不在代码块里的是空的。围栏是行首（去掉缩进）的 ```` ``` ````。
fn open_fence(text: &str) -> Option<String> {
    let mut open = None;
    for line in text.lines() {
        let Some(info) = line.trim_start().strip_prefix("```") else {
            continue;
        };
        open = match open {
            Some(_) => None,
            None => Some(info.trim().chars().take(INFO).collect::<String>()),
        };
    }
    // 语言那一段里有反引号的不是围栏的开头写法，重开时不带。
    open.map(|info| {
        if info.contains('`') {
            String::new()
        } else {
            info
        }
    })
}

#[cfg(test)]
mod tests;

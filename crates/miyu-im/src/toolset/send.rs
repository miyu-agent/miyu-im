//! 主动发消息的参数（`chat_send`、`chat.send`，施工 I-40；跨场所发也带引用和 @）：从 `toolset.rs` 挪出来（行数上限）。

use serde_json::Value;

use super::msg_id;
use crate::chat::{Id, Lead, To};

/// 主动发消息一次最多多少个字符：拆段以前。
const SEND_MOST: usize = 4000;

/// 读 `chat_send`、`chat.send` 的参数（纯逻辑）：发到哪（`user`、`group` 写正好一个，号：不是 0 的整数，或者写成字的号，施工 I-79），
/// 发什么（去掉首尾空白不空、不超过 4000 个字符），可选引用（`quote`）和 @ 的人（`mentions`）。写错的是空的。
pub fn send_request(args: &Value) -> Option<(To, String, Lead)> {
    let number = |value: &Value| match value {
        Value::Null => Some(None),
        Value::Number(number) => number
            .as_i64()
            .filter(|n| *n != 0)
            .map(|n| Some(Id::from(n))),
        Value::String(text) => Id::new(text.trim())
            .filter(|id| id.number() != Some(0))
            .map(Some),
        _ => None,
    };
    let to = match (number(&args["user"])?, number(&args["group"])?) {
        (Some(user), None) => To::Private(user),
        (None, Some(group)) => To::Group(group),
        _ => return None,
    };
    let text = args["text"].as_str()?.trim();
    let fits = !text.is_empty() && text.chars().count() <= SEND_MOST;
    if !fits {
        return None;
    }
    let reply = match &args["quote"] {
        Value::Null => None,
        Value::String(text) if text.trim().is_empty() => None,
        Value::String(text) => Some(msg_id(&Value::String(text.trim().to_string()))?),
        other => Some(msg_id(other)?),
    };
    let mut more = Vec::new();
    match &args["mentions"] {
        Value::Null => {}
        Value::Array(items) => {
            for item in items {
                let id = number(item)??.to_string();
                if !more.contains(&id) {
                    more.push(id);
                }
            }
        }
        _ => return None,
    }
    let lead = Lead {
        reply,
        more,
        ..Lead::default()
    };
    Some((to, text.to_string(), lead))
}

//! 主动发消息的参数（`chat_send`、`chat.send`，施工 I-40；施工 I-334 起 `qq_send` 多 `request`、`files`，设计 15）：从
//! `toolset.rs` 挪出来（行数上限）。

use serde_json::Value;

use crate::chat::{Id, To};

/// 主动发消息一次最多多少个字符：拆段以前。
const SEND_MOST: usize = 4000;

/// 请别的群里的她办的一件事最多多少个字符（施工 I-334）。
const REQUEST_MOST: usize = 2000;

/// 一次最多发几个文件（施工 I-334，同核心 `send_message` 的附件）。
pub const FILES_MOST: usize = 8;

/// 读好的一次 `qq_send`（施工 I-334，设计 15 第二节）：发到哪（不写是当前会话）、原话、请那边的她办的事、要发的文件。三样至少有一样。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// 发到哪；没写的是当前会话。
    pub to: Option<To>,
    /// 原话（去掉首尾空白、不空）。
    pub text: Option<String>,
    /// 请那边的她办的事（去掉首尾空白、不空）。
    pub request: Option<String>,
    /// 要发的文件：照她写的路径，还没判。
    pub files: Vec<String>,
}

/// 钉好的一个要发的文件（施工 I-334，`common::send_file::pinned_file`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upload {
    /// 交给平台的那一份的路径（`outbox/` 里钉的）。
    pub path: String,
    /// 原来的文件名：传上去叫这个。
    pub name: String,
    /// 多大，照人的单位写好。
    pub size: String,
}

/// 号：不是 0 的整数，或者写成字的号（施工 I-79）。没写的交回 `Some(None)`，写错的是空的。
fn number(value: &Value) -> Option<Option<Id>> {
    match value {
        Value::Null => Some(None),
        Value::Number(number) => number
            .as_i64()
            .filter(|n| *n != 0)
            .map(|n| Some(Id::from(n))),
        Value::String(text) => Id::new(text.trim())
            .filter(|id| id.number() != Some(0))
            .map(Some),
        _ => None,
    }
}

/// `user`、`group` 至多写一个：交回写的那个；都没写的交回 `Some(None)`，两个都写、写错的是空的。
fn target(args: &Value) -> Option<Option<To>> {
    match (number(&args["user"])?, number(&args["group"])?) {
        (Some(user), None) => Some(Some(To::Private(user))),
        (None, Some(group)) => Some(Some(To::Group(group))),
        (None, None) => Some(None),
        (Some(_), Some(_)) => None,
    }
}

/// 一格字：没写、空字的交回 `Some(None)`，超过 `most` 个字符、不是字的是空的。
fn words(value: &Value, most: usize) -> Option<Option<String>> {
    match value {
        Value::Null => Some(None),
        Value::String(text) => {
            let text = text.trim();
            match text.chars().count() {
                0 => Some(None),
                count if count <= most => Some(Some(text.to_string())),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 读 `chat_send`、`chat.send` 的参数（纯逻辑）：发到哪（`user`、`group` 写正好一个），发什么（去掉首尾空白不空、不超过 4000 个
/// 字符）。写错的是空的。别的包调的 `chat.send` 和 Telegram、Discord 的发消息照它（施工 I-335、I-336 以前）。
pub fn send_request(args: &Value) -> Option<(To, String)> {
    let to = target(args)??;
    let text = words(&args["text"], SEND_MOST)??;
    Some((to, text))
}

/// 读 `qq_send` 的参数（纯逻辑，施工 I-334）：`user`、`group` 至多一个；`text`、`request`、`files` 至少写一样，`files` 是字的列表
/// （写成一个字的当一个），至多 [`FILES_MOST`] 个。写错的是空的。
pub fn asked(args: &Value) -> Option<Asked> {
    let to = target(args)?;
    let text = words(&args["text"], SEND_MOST)?;
    let request = words(&args["request"], REQUEST_MOST)?;
    let named = |item: &Value| {
        item.as_str()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_string)
    };
    let files: Vec<String> = match &args["files"] {
        Value::Null => Vec::new(),
        Value::String(_) => named(&args["files"]).into_iter().collect(),
        Value::Array(items) => items.iter().map(named).collect::<Option<_>>()?,
        _ => return None,
    };
    let something = text.is_some() || request.is_some() || !files.is_empty();
    (something && files.len() <= FILES_MOST).then_some(Asked {
        to,
        text,
        request,
        files,
    })
}

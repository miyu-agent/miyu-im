//! 撤回、贴表情（施工 I-312，设计 14 第 3.6 节；照 QQ 的 `qq_recall`（施工 I-299 起一次几条）、Telegram 的 `tg_react`）：
//!
//! - `dc_recall {msgs?}`：撤她给的那几条（一次至多 [`MOST`] 条，重的只算一次）；没给的撤叫她做的那条引用的那一条，都没有的答
//!   `no-quote`。几条的先说成了几条（`batch`），再一条一行说各自的结局。自己的随便撤，别人的要她有「管理消息」，撤不了的照 Discord
//!   的原话答。同一个频道里两条以上、不到两周的驱动照批量删一次办（`crate::acts`）。
//! - `dc_react {msg, emoji}`：在那一条上贴一个表情。
//! - 她给的编号先照 im 的聊天记录核对在这个场所里（人打得出别的频道的编号），没有的答 `not-found`。

use serde_json::Value;

use miyu_im::chat::CallError;
use miyu_im::toolset::common::args::bad_args;
use miyu_im::toolset::{Call, Planned, Said, msg_id};

/// 一次至多撤几条（同 QQ）。
const MOST: usize = 32;

/// 要撤的那几条（纯逻辑）：`msgs` 是编号的数组（1 到 [`MOST`] 个，重的只算一次，照先后），也认单个的 `msg`；都没写的是空的。
///
/// # Errors
///
/// 写错的说哪里不对。
pub fn messages(args: &Value) -> Result<Option<Vec<String>>, &'static str> {
    match (&args["msg"], &args["msgs"]) {
        (Value::Null, Value::Null) => Ok(None),
        (one, Value::Null) => msg_id(one)
            .map(|msg| Some(vec![msg]))
            .ok_or("msg must be a message id"),
        (Value::Null, Value::Array(all)) if (1..=MOST).contains(&all.len()) => {
            let mut found: Vec<String> = Vec::new();
            for one in all {
                let msg = msg_id(one).ok_or("msgs must be 1 to 32 message ids")?;
                if !found.contains(&msg) {
                    found.push(msg);
                }
            }
            Ok(Some(found))
        }
        (Value::Null, _) => Err("msgs must be 1 to 32 message ids"),
        _ => Err("give msg or msgs, not both"),
    }
}

/// `dc_recall` 的一次调用（模块的说明）。
pub(super) fn recall(call: Call) -> Planned {
    let given = match messages(&call.args) {
        Ok(given) => given,
        Err(detail) => return bad_args(&call, detail),
    };
    let quoted = call
        .origin
        .as_ref()
        .and_then(|origin| origin.quote.as_ref())
        .map(|quote| quote.msg.clone());
    let (msgs, check) = match (given, quoted) {
        (Some(msgs), _) => (msgs, true),
        (None, Some(msg)) => (vec![msg], false),
        (None, None) => return Planned::Now(call.answers.say("no-quote", &[], true)),
    };
    Planned::later(async move { recalled(&call, &msgs, check).await })
}

/// 撤那几条，答（模块的说明）。
async fn recalled(call: &Call, msgs: &[String], check: bool) -> Value {
    let Some(link) = &call.link else {
        return call.answers.say("unreachable", &[], true);
    };
    // 先核对在不在这个场所里：不在的不交给平台。
    let mut said: Vec<Option<Refused>> = Vec::with_capacity(msgs.len());
    for msg in msgs {
        said.push(match check {
            true => unseen(call, msg).await,
            false => None,
        });
    }
    let wanted: Vec<String> = msgs
        .iter()
        .zip(&said)
        .filter(|(_, refused)| refused.is_none())
        .map(|(msg, _)| msg.clone())
        .collect();
    let mut results = match wanted.is_empty() {
        true => Vec::new(),
        false => match link.recall_many(&call.to, &wanted).await {
            Ok(results) => results,
            Err(error) => vec![Err(error); wanted.len()],
        },
    }
    .into_iter();
    let mut done = 0;
    let mut human = None;
    let lines: Vec<String> = msgs
        .iter()
        .zip(said)
        .map(|(msg, refused)| {
            let outcome = match refused {
                Some(refused) => refused,
                None => match results.next() {
                    Some(Ok(())) => {
                        done += 1;
                        Refused("recalled", None)
                    }
                    Some(Err(error)) => undone(error),
                    None => Refused("unreachable", None),
                },
            };
            if msgs.len() == 1 {
                human = outcome.said(call);
            }
            (msg, outcome.text(call).trim_end().to_string())
        })
        .map(|(msg, sentence)| match msgs.len() {
            1 => sentence,
            _ => format!("msg={msg}: {sentence}"),
        })
        .collect();
    let text = match msgs.len() {
        1 => format!("{}\n", lines.concat()),
        total => {
            let head = call.answers.text(
                "batch",
                &[("done", &done.to_string()), ("total", &total.to_string())],
            );
            human = call.answers.said(
                "batch",
                &[("done", &done.to_string()), ("total", &total.to_string())],
            );
            format!("{head}{}\n", lines.join("\n"))
        }
    };
    call.answers.result(text, done == 0, human.as_ref())
}

/// `dc_react` 的一次调用（模块的说明）。
pub(super) fn react(call: Call) -> Planned {
    let Some(msg) = msg_id(&call.args["msg"]) else {
        return bad_args(&call, "msg must be a message id");
    };
    let Some(emoji) = call.args["emoji"]
        .as_str()
        .map(str::trim)
        .filter(|emoji| !emoji.is_empty())
        .map(str::to_string)
    else {
        return bad_args(&call, "emoji must be one emoji");
    };
    Planned::later(async move {
        if let Some(refused) = unseen(&call, &msg).await {
            return refused.answer(&call);
        }
        let Some(link) = &call.link else {
            return call.answers.say("unreachable", &[], true);
        };
        match link.react(&call.to, &msg, &emoji, true).await {
            Ok(()) => call.answers.say("reacted", &[], false),
            Err(error) => undone(error).answer(&call),
        }
    })
}

/// 一条的结局：答的那一句的名字、Discord 的原话（`failed` 带）。
struct Refused(&'static str, Option<String>);

impl Refused {
    /// 答模型的字。
    fn text(&self, call: &Call) -> String {
        call.answers.text(self.0, &self.fields())
    }

    /// 给人看的那一句（施工 I-344）。
    fn said(&self, call: &Call) -> Option<Said> {
        call.answers.said(self.0, &self.fields())
    }

    /// 整次没办成的结果。
    fn answer(&self, call: &Call) -> Value {
        call.answers
            .result(self.text(call), true, self.said(call).as_ref())
    }

    /// 模板的字段：只有平台的原话。
    fn fields(&self) -> Vec<(&str, &str)> {
        self.1
            .as_deref()
            .map(|detail| ("detail", detail))
            .into_iter()
            .collect()
    }
}

/// 编号是 `msg` 的那一条不在 im 记下的这个场所里：答的那一句；在的是空的。
async fn unseen(call: &Call, msg: &str) -> Option<Refused> {
    match call.history.sender_of(&call.venue, msg).await {
        Ok(Some(_)) => None,
        Ok(None) => Some(Refused("not-found", None)),
        Err(detail) => Some(Refused("failed", Some(detail))),
    }
}

/// 没办成的那一句：Discord 回了没成的照原话，等不到的说可能办了，别的说够不着。
fn undone(error: CallError) -> Refused {
    match error {
        CallError::Failed { said, .. } => Refused("failed", Some(said)),
        CallError::Timeout => Refused("unanswered", None),
        _ => Refused("unreachable", None),
    }
}

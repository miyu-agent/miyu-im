//! 私聊里撤回的那一条（施工 I-353；纯逻辑，`recall.rs` 照它调核心）：私聊没有投影，这里照私聊会话推来的事件记最近几条人话
//! （平台编号 → 序号、谁、正文的开头、是不是只记下的）和在跑的那一轮在回哪几条。撤回时先退回（还没听到的），退不回的这一轮只在回
//! 它就打断，再告诉她撤回了。

use std::collections::{HashMap, VecDeque};

use serde_json::Value;

/// 每个私聊记最近几条人话：撤回多半就在刚发完。
const KEPT: usize = 32;

/// 正文的开头留几个字符：认得出是哪一句就够（同群里 `echo.rs`）。
const HEAD: usize = 60;

/// 私聊里撤回的那一条。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::core::route) struct PrivateRecall {
    /// 那一条的序号。
    pub(in crate::core::route) seq: u64,
    /// 发的人这一条时叫什么，没写的是平台身份。
    pub(in crate::core::route) who: String,
    /// 正文的开头，没有字的是空的。
    pub(in crate::core::route) text: String,
    /// 在跑的这一轮只在回它。
    pub(in crate::core::route) only: bool,
}

/// 一条人话。
#[derive(Debug, Clone)]
struct Said {
    seq: u64,
    msg: String,
    who: String,
    text: String,
    /// 只记下、没交给她的（陌生人睡觉时间、限流满了，`venue.ambient`）：下一轮的近况里核心自己标撤回。
    ambient: bool,
}

/// 一个私聊。
#[derive(Debug, Default)]
struct Private {
    said: VecDeque<Said>,
    /// 在跑的那一轮在回的几条（触发、并进来的）。
    running: Option<Vec<u64>>,
}

/// 各个私聊会话。
#[derive(Debug, Default)]
pub(in crate::core::route) struct Privates {
    sessions: HashMap<String, Private>,
}

impl Privates {
    /// 私聊会话 `session` 推来的一条事件。
    pub(in crate::core::route) fn heard(&mut self, session: &str, event: &Value) {
        let Some(seq) = event["seq"].as_u64() else {
            return;
        };
        let body = &event["body"];
        let private = self.sessions.entry(session.to_string()).or_default();
        match event["kind"].as_str() {
            Some("message.user") => {
                let Some(msg) = body["venue"]["msg"].as_str() else {
                    return;
                };
                let who = body["venue"]["name"]
                    .as_str()
                    .or_else(|| event["by"]["id"].as_str())
                    .or_else(|| event["by"]["via"].as_str())
                    .unwrap_or_default();
                private.said.push_back(Said {
                    seq,
                    msg: msg.to_string(),
                    who: who.to_string(),
                    text: words(body).trim().chars().take(HEAD).collect(),
                    ambient: body["venue"]["ambient"] == true,
                });
                while private.said.len() > KEPT {
                    private.said.pop_front();
                }
            }
            Some("turn.started") => private.running = Some(triggers(body)),
            Some("turn.joined") => {
                if let Some(running) = private.running.as_mut() {
                    running.extend(triggers(body));
                }
            }
            Some("turn.ended") => private.running = None,
            _ => {}
        }
    }

    /// 私聊会话 `session` 里平台编号是 `msg` 的那一条撤回了；不认得的、只记下的是空的。
    pub(in crate::core::route) fn recalled(
        &self,
        session: &str,
        msg: &str,
    ) -> Option<PrivateRecall> {
        let private = self.sessions.get(session)?;
        let said = private.said.iter().find(|said| said.msg == msg)?;
        if said.ambient {
            return None;
        }
        Some(PrivateRecall {
            seq: said.seq,
            who: said.who.clone(),
            text: said.text.clone(),
            only: private.running.as_deref() == Some(&[said.seq]),
        })
    }
}

/// 一轮的触发：`triggers` 里的序号；私聊照一条消息开的一轮只写 `trigger`。
fn triggers(body: &Value) -> Vec<u64> {
    let listed: Vec<u64> = body["triggers"]
        .as_array()
        .map(|all| all.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default();
    match listed.is_empty() {
        true => body["trigger"].as_u64().into_iter().collect(),
        false => listed,
    }
}

/// 一条人话的正文：字块接起来。
fn words(body: &Value) -> String {
    body["blocks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect()
}

#[cfg(test)]
mod tests;

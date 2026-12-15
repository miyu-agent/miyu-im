//! 撤回比那一条、或者它开的那一轮先到（施工 I-353 补；纯逻辑）：核心先落盘、再推给桥，撤回赶在推送前头到时，桥还不知道这一条
//! 或者这一轮，当场什么都做不了。这样的撤回留一会儿，这个会话（群的照主线）再推来人话、开了一轮、并进一轮时照样再撤一次，撤成了
//! 就忘掉。

use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde_json::Value;

/// 留多久：推送落后只在毫秒上，留长了反倒会把很久以后的一轮当成它开的。
const KEPT_FOR: Duration = Duration::from_secs(30);

/// 每个会话最多留几条。
const KEPT: usize = 8;

/// 还没撤成的撤回，按会话。
#[derive(Debug, Default)]
pub(in crate::core::route) struct Pending {
    sessions: HashMap<String, Vec<(String, Instant)>>,
}

impl Pending {
    /// 会话 `session` 里平台编号是 `msg` 的那一条撤回了、还没撤成：留着。
    pub(in crate::core::route) fn keep(&mut self, session: &str, msg: &str) {
        self.keep_at(session, msg, Instant::now());
    }

    /// 会话 `session` 推来了 `event`：是人话、开了一轮、并进一轮的，交回该再撤一次的那几条（过了时的顺手丢掉）。
    pub(in crate::core::route) fn due(&mut self, session: &str, event: &Value) -> Vec<String> {
        self.due_at(session, event, Instant::now())
    }

    /// 会话 `session` 里的 `msg` 撤成了：忘掉。
    pub(in crate::core::route) fn done(&mut self, session: &str, msg: &str) {
        if let Some(list) = self.sessions.get_mut(session) {
            list.retain(|(one, _)| one != msg);
            if list.is_empty() {
                self.sessions.remove(session);
            }
        }
    }

    fn keep_at(&mut self, session: &str, msg: &str, now: Instant) {
        let list = self.sessions.entry(session.to_string()).or_default();
        list.retain(|(one, _)| one != msg);
        list.push((msg.to_string(), now));
        if list.len() > KEPT {
            list.remove(0);
        }
    }

    fn due_at(&mut self, session: &str, event: &Value, now: Instant) -> Vec<String> {
        let wakes = matches!(
            event["kind"].as_str(),
            Some("message.user" | "turn.started" | "turn.joined")
        );
        if !wakes {
            return Vec::new();
        }
        let Some(list) = self.sessions.get_mut(session) else {
            return Vec::new();
        };
        list.retain(|(_, at)| now.duration_since(*at) < KEPT_FOR);
        let due = list.iter().map(|(msg, _)| msg.clone()).collect();
        if list.is_empty() {
            self.sessions.remove(session);
        }
        due
    }
}

#[cfg(test)]
mod tests;

//! 补拉消息（施工 I-313，设计 14 第 3.7 节）：掉线、重启时漏掉的频道消息，重新报到以后从平台补回来，交给 im 记进聊天记录
//! （`Event::Backfilled`，只进聊天记录，不判、不开回合）。Discord 给机器人翻历史（`GET /channels/{频道}/messages`），Telegram 做不到的
//! 这里做得到。
//!
//! 1. 每个号记着每个频道（子区也是）收到的最后一条的编号（[`Seen`]，`<状态>/backfill/<号>.json`）：实时收到的服务器消息都记，隔
//!    [`FLUSH`] 写一次盘，连接放下时再写一次。没记过的频道不补（她头一回见它以前的不算漏掉的，新拉进去的服务器不往回翻）。
//! 2. 续接成了的不用补：平台自己把漏的事件重放一遍。重新报到以后平台把每个服务器推一遍（`GUILD_CREATE`），那时照这个服务器里记着的
//!    频道一个一个问：`after` 写记着的编号，一页 [`PAGE`] 条，照先后交给 im；一页满了接着问下一页，一个频道最多 [`PAGES`] 页。
//! 3. 她自己发的不交；别的机器人发的照样只记（本来就只记）。补的时候实时又收到的会重：命令编号同实时的那一条，核心只记一次。
//! 4. 问不到的（没权限、频道没了）记一行日志，这个频道这次不补。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use miyu_im::TARGET;
use miyu_im::chat::{Event, Id};
use miyu_im::driver::Gate;

use crate::known::Known;
use crate::receive;
use crate::rest::Rest;

/// 一页问几条（文档：1 到 100）。
pub const PAGE: usize = 100;

/// 一个频道最多问几页。
pub const PAGES: usize = 10;

/// 记着的最多隔多久写一次盘：崩了少记的那一段下次多补几条，核心照命令编号去重。
const FLUSH: Duration = Duration::from_secs(10);

/// 问一页最多等多久。
const CALL: Duration = Duration::from_secs(30);

/// 一个号记着的：频道号 → 收到的最后一条的编号。
#[derive(Debug)]
pub struct Seen {
    /// 写在哪。
    path: PathBuf,
    /// 频道号 → 编号。
    channels: BTreeMap<String, String>,
    /// 有没写盘的。
    dirty: bool,
    /// 上次写盘的时刻。
    flushed: Instant,
}

impl Seen {
    /// 号 `bot` 记着的（状态目录 `store` 下）；没有的、读不出的是空的。
    pub fn load(store: &Path, bot: &Id) -> Seen {
        let path = store.join("backfill").join(format!("{bot}.json"));
        let channels = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Seen {
            path,
            channels,
            dirty: false,
            flushed: Instant::now(),
        }
    }

    /// 频道 `channel` 收到了编号是 `message` 的一条：比记着的新才记（雪花号越晚越大）；到了该写盘的时候写。
    pub fn note(&mut self, channel: &str, message: &str) {
        let newer = match self.channels.get(channel) {
            Some(held) => later(message, held),
            None => message.parse::<u64>().is_ok(),
        };
        if !newer {
            return;
        }
        // 头一回见的频道当场写盘（少见，写一次不贵：这以后崩了也补得回来）；别的隔 [`FLUSH`] 写。
        let first = self
            .channels
            .insert(channel.to_string(), message.to_string())
            .is_none();
        self.dirty = true;
        if first || self.flushed.elapsed() >= FLUSH {
            self.flush();
        }
    }

    /// 频道 `channel` 记着的最后一条的编号；没记过的是空的。
    pub fn last(&self, channel: &str) -> Option<String> {
        self.channels.get(channel).cloned()
    }

    /// 有没写的写盘：先写旁边的临时文件再改名。写不进的记一行日志（下次少补不了，多补几条）。
    pub fn flush(&mut self) {
        if !self.dirty {
            return;
        }
        let written = (|| {
            if let Some(dir) = self.path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let temporary = self.path.with_extension("json.tmp");
            std::fs::write(&temporary, json!(self.channels).to_string())?;
            std::fs::rename(&temporary, &self.path)
        })();
        match written {
            Ok(()) => {
                self.dirty = false;
                self.flushed = Instant::now();
            }
            Err(error) => {
                tracing::warn!(target: TARGET, error = %error, "discord backfill marks not saved");
            }
        }
    }
}

impl Drop for Seen {
    fn drop(&mut self) {
        self.flush();
    }
}

/// 编号 `one` 比 `other` 晚（雪花号照数比；读不出的不算晚）。
fn later(one: &str, other: &str) -> bool {
    match (one.parse::<u64>(), other.parse::<u64>()) {
        (Ok(one), Ok(other)) => one > other,
        (Ok(_), Err(_)) => true,
        _ => false,
    }
}

/// 几个连接的任务共用的一份。
pub type Shared = Arc<Mutex<Seen>>;

/// 记一条（[`Seen::note`]）。
pub fn note(seen: &Shared, channel: &str, message: &str) {
    seen.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .note(channel, message);
}

/// 服务器（`GUILD_CREATE` 的内容 `guild`）里记着的频道：（频道号，记着的最后一条的编号）。
pub fn wanted(seen: &Shared, guild: &Value) -> Vec<(String, String)> {
    let seen = seen.lock().unwrap_or_else(PoisonError::into_inner);
    ["channels", "threads"]
        .into_iter()
        .flat_map(|key| guild[key].as_array().into_iter().flatten())
        .filter_map(|channel| {
            let id = channel["id"].as_str()?;
            Some((id.to_string(), seen.last(id)?))
        })
        .collect()
}

/// 把 `channels`（[`wanted`]）一个一个补回来，交给宿主；机器人是 `me`。宿主不收了（桥在停）就停。
pub async fn run(
    (rest, known, seen): (Rest, Arc<Known>, Shared),
    gate: Arc<Gate>,
    me: Id,
    channels: Vec<(String, String)>,
) {
    for (channel, mut after) in channels {
        let Some(guild) = known.within(&channel) else {
            continue;
        };
        let mut got = 0;
        for _ in 0..PAGES {
            let path = format!("/channels/{channel}/messages?after={after}&limit={PAGE}");
            let page = match rest.get(&path, CALL).await {
                Ok(page) => page,
                Err(failure) => {
                    tracing::warn!(target: TARGET, channel = %channel, failure = ?failure, "discord backfill failed");
                    break;
                }
            };
            let messages = ordered(&page);
            let full = messages.len() >= PAGE;
            for mut message in messages {
                let Some(id) = message["id"].as_str().map(str::to_string) else {
                    continue;
                };
                // 翻历史回的消息不带 `guild_id`：照频道表补上，认法同实时收到的。
                message["guild_id"] = json!(guild);
                if let Some(event) = backfilled(&me, &message, &known) {
                    got += 1;
                    if !gate.inbound(event).await {
                        return;
                    }
                }
                note(&seen, &channel, &id);
                after = id;
            }
            if !full {
                break;
            }
        }
        if got > 0 {
            tracing::info!(target: TARGET, channel = %channel, count = got, "discord backfilled");
        }
    }
}

/// 一页（平台回的是新的在前）照先后排好。
pub fn ordered(page: &Value) -> Vec<Value> {
    let mut messages: Vec<Value> = page.as_array().cloned().unwrap_or_default();
    messages.sort_by_key(|message| {
        message["id"]
            .as_str()
            .and_then(|id| id.parse::<u64>().ok())
            .unwrap_or_default()
    });
    messages
}

/// 补回来的一条 `message`（已经带上 `guild_id`）交给宿主的那件事：照实时收到的认（[`receive::event`]），群里的改成只记进聊天记录；
/// 她自己发的、不收的是空的。
pub fn backfilled(me: &Id, message: &Value, known: &Known) -> Option<Event> {
    match receive::event(me, message, known)? {
        Event::Group { group, posted } | Event::Backfilled { group, posted } => {
            Some(Event::Backfilled { group, posted })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;

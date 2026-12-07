//! 后台「消息记录」页要的两个方法（施工 I-34 上，项目主人 2026-10-23 定：场所会话只读，看的地方放进 im 自己的后台页，按连接分组
//! 列会话，管理员能删；C-1 中下起记录改读 im 自己的库，这里只剩认连接、删她的上下文，项目主人 10-24 定删掉读一页的
//! `sessions.page`）。核心 Y-2 上起人碰不到场所会话，这两个都在桥自己的连接上问核心（核心只让平台桥碰关着的场所会话）：
//!
//! - `sessions.list` → `{connections: [{platform, bot, sessions: [{session, venue, kind, id, name, main}]}]}`：照核心的
//!   `venue.sessions`（从新到旧），桥认得是哪个机器人号收进来的照它分组，认不得的（还没来过消息）放进 `bot` 是空的那一组；
//!   名字照 NapCat 问到的群名、好友名（同会话页的 `cards.get`），问不到的是空的。`main` 是这个场所此刻的主线会话（并行时还有
//!   支线；施工 I-232，会话设置卡片的「查看会话」打开主线）。
//! - `sessions.delete {session}` → 核心 `session.delete` 的回答：只删桥自己的会话。桥这会儿认得的照删；不认得的再问一次核心的
//!   `venue.sessions`，列着的也照删（施工 I-236：从旧版导进来、没有机器人号接着的群会话列表里写 `unknown`，原来列得出、删不掉）。
//!
//! 不认得的会话拒 `session_not_found`，参数写错的拒 `bad_params`；核心拒了的照它的原因拒。

use std::collections::HashMap;

use serde_json::{Value, json};

use super::Route;
use crate::chat::{Bots, Id, To};
use crate::core::Answerer;
use crate::core::caller::Caller;
use crate::core::methods::{SESSIONS_DELETE as DELETE, SESSIONS_LIST as LIST};
use crate::core::reason;

/// 桥认得的一个场所会话：在哪个平台、收进它的机器人号、对方。
#[derive(Clone)]
struct Known {
    /// 平台的名字（施工 I-321：原来一律写第一个平台的，Telegram、Discord 的卡上「查看会话」照平台找不到）。
    platform: &'static str,
    bot: Id,
    to: To,
    /// 是这个场所此刻的主线会话（施工 I-232）。
    main: bool,
}

impl Route {
    /// 核心转来的一次 `method.call`（`pushed`）是不是这两个：是的照答，交回真。
    pub(super) fn browse_called(&mut self, pushed: &Value) -> bool {
        let method = pushed["params"]["method"].as_str().unwrap_or_default();
        if ![LIST, DELETE].contains(&method) {
            return false;
        }
        let (id, args) = (pushed["id"].clone(), &pushed["params"]["params"]);
        let (caller, answerer) = (self.core.caller(), self.core.answerer());
        let known: HashMap<String, Known> = self
            .peers
            .iter()
            .map(|(session, peer)| {
                let known = Known {
                    platform: peer.platform.name(),
                    bot: peer.bot.clone(),
                    to: peer.to.clone(),
                    main: self.venues.get(peer.venue.as_str()) == Some(session),
                };
                (session.clone(), known)
            })
            .collect();
        if method == LIST {
            // 每个平台连着的号（问群名、好友名用）；桥不认得的会话写第一个平台的。
            let bots: Linked = self
                .platforms
                .iter()
                .map(|platform| (platform.name(), self.platforms.bots(platform)))
                .collect();
            let platform = self
                .platforms
                .first()
                .map(|platform| platform.name().to_string())
                .unwrap_or_default();
            self.chores
                .spawn(listed(id, (known, bots, platform), caller, answerer));
            return true;
        }
        let Some(session) = args["session"].as_str().map(str::to_string) else {
            answerer.refuse(&id, "bad_params");
            return true;
        };
        let known = known.contains_key(&session);
        self.chores
            .spawn(deleted(id, (session, known), caller, answerer));
        true
    }
}

/// `sessions.list`（模块的说明）。
async fn listed(
    id: Value,
    (known, bots, platform): (HashMap<String, Known>, Linked, String),
    caller: Caller,
    answerer: Answerer,
) {
    let Ok(reply) = caller.call("venue.sessions", json!({})).await else {
        return;
    };
    if let Some(why) = reason(&reply) {
        answerer.refuse(&id, why);
        return;
    }
    // 群名、好友名照平台分开记（几个平台的号一样也不串）：问每个平台连着的号。
    let (mut groups, mut friends) = (Names::new(), Names::new());
    for (platform, bots) in &bots {
        for (_, link) in bots.all() {
            for group in link.groups().await.unwrap_or_default() {
                if let Some(name) = group.name {
                    groups.entry((platform, group.id)).or_insert(name);
                }
            }
            for friend in link.friends().await.unwrap_or_default() {
                if let Some(name) = friend.name {
                    friends.entry((platform, friend.id)).or_insert(name);
                }
            }
        }
    }
    let sessions = reply["result"]["sessions"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    answerer.answer(
        &id,
        grouped(&sessions, &known, (&groups, &friends), &platform),
    );
}

/// 每个平台连着的号：（平台的名字，那个平台的连接）。
type Linked = Vec<(&'static str, std::sync::Arc<Bots>)>;

/// 名字的表：（平台，号）→ 名字。
type Names = HashMap<(&'static str, Id), String>;

/// 照桥认得的平台、机器人号把 `venue.sessions` 的 `sessions` 分组（纯逻辑）：组照第一次出现的先后，组里照原来的先后（从新到旧）。
/// 桥不认得的归一组，平台写 `platform`。
fn grouped(
    sessions: &[Value],
    known: &HashMap<String, Known>,
    (groups, friends): (&Names, &Names),
    platform: &str,
) -> Value {
    let mut order: Vec<Option<(&'static str, Id)>> = Vec::new();
    let mut rows: HashMap<Option<(&'static str, Id)>, Vec<Value>> = HashMap::new();
    for one in sessions {
        let Some(session) = one["session"].as_str() else {
            continue;
        };
        let peer = known.get(session);
        let bot = peer.map(|peer| (peer.platform, peer.bot.clone()));
        let (kind, number, name) = match peer.map(|peer| (peer.platform, &peer.to)) {
            Some((on, To::Group(group))) => {
                ("group", Some(group), groups.get(&(on, group.clone())))
            }
            Some((on, To::Private(user))) => {
                ("private", Some(user), friends.get(&(on, user.clone())))
            }
            None => ("unknown", None, None),
        };
        if !rows.contains_key(&bot) {
            order.push(bot.clone());
        }
        rows.entry(bot).or_default().push(json!({
            "session": session,
            "venue": one["venue"],
            "kind": kind,
            "id": number,
            "name": name,
            "main": peer.is_some_and(|peer| peer.main),
        }));
    }
    let connections: Vec<Value> = order
        .into_iter()
        .map(|bot| {
            let sessions = rows.remove(&bot).unwrap_or_default();
            let (on, bot) = match bot {
                Some((on, bot)) => (on, Some(bot)),
                None => (platform, None),
            };
            json!({"platform": on, "bot": bot, "sessions": sessions})
        })
        .collect();
    json!({"connections": connections})
}

/// `sessions.delete`（模块的说明）。
async fn deleted(id: Value, (session, known): (String, bool), caller: Caller, answerer: Answerer) {
    // 桥不认得的：核心的 `venue.sessions` 列着的才删（同 `sessions.list` 列的那一份）。
    if !known {
        let Ok(listed) = caller.call("venue.sessions", json!({})).await else {
            return;
        };
        if !listed_by_core(&listed, &session) {
            answerer.refuse(&id, "session_not_found");
            return;
        }
    }
    let Ok(reply) = caller
        .call("session.delete", json!({"session": session}))
        .await
    else {
        return;
    };
    match reason(&reply) {
        Some(why) => answerer.refuse(&id, why),
        None => answerer.answer(&id, json!({"deleted": true})),
    }
}

/// 核心 `venue.sessions` 的回答 `reply` 里有没有会话 `session`（纯逻辑）：拒了的、没有的都是没有。
fn listed_by_core(reply: &Value, session: &str) -> bool {
    reason(reply).is_none()
        && reply["result"]["sessions"]
            .as_array()
            .is_some_and(|sessions| sessions.iter().any(|one| one["session"] == session))
}

#[cfg(test)]
mod tests;

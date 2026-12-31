//! 群名、群号（施工 O-49，`onebot.md` 第一条「群名」）：她在群里知道自己在哪个群。群会话找到、消息记下以后问平台
//! （`Link::group_name`），照出厂的模板（`system/group.txt`，给模型看的字，登记在 `docs/ledger.md`）写一段，经核心的
//! `system.append {content, session}` 放进这个会话的 system 尾部（核心的 `extensions.md`「放在 system 尾部的」）。
//!
//! - 放在 system：一直在、压缩不掉；群名很少改，改了才换一次（system 一换，这个会话前面的缓存就作废）。群名是群里的人改得了的字，
//!   照模板的规矩转义（`Template::render`），截到 64 个字符，裹在标签里只当名字看。
//! - 问到了隔 `bridge.json` 的 `group_info_seconds` 再问，按平台、按群记（施工 I-70 上：两个平台群号一样不串）；问不到的（没连着、失败、名字是空的）照上一次问到的，从没问到的
//!   这一次不放，下一条消息照样隔这么久再问：NapCat 一卡，不能每条消息都等一个时限。写的和上一次放的一样的不再交（核心照快照比，
//!   交了也不换）。
//! - 问的是平台上现在的（施工 I-361：实现自己记着的那一份，群改了名不一定跟着变）；现取不到、又从没知道过名字的，才照它记着的，
//!   知道的不拿可能更老的盖掉。群改名的通知来了当场换记着的（[`Route::group_renamed`]），会话的 system、标题一起换，不等下一条消息。
//! - 问到的群名同时交给场所的格的 `place`（施工 I-54，核心 E-4：她记下的记忆知道是在哪个群），所以在交消息以前问（[`Route::place`]），
//!   交了以后再照它放 system（[`Route::titled`]）。
//! - 支线（施工 O-36）是另一个会话：分叉以后照主线放的那一段给它也放一份，支线第一次请求的 system 和主线的一样。
//! - 附加提示词（施工 O-58 上，「场所卡片」）：场所规则的 `extra_prompt` 照模板 `system/note.txt` 写一段，和群名那一段拼成一段
//!   交（核心照扩展、照会话只留一层，后交的整段替换前面的）。每一条消息进来都照这一刻的规则放：群里判以前放好，私聊交以前
//!   先找到会话放好，这一条开的轮就带上；卡片改了，下一条消息照新的。规则删了提示词、群名也没有的交 `null` 去掉那一层。

use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, Instant};

use serde_json::json;

use miyu_chat::VenueKind;

use super::fields::{NAME, clean};
use super::{Route, applied};
use crate::TARGET;
use crate::chat::{Id, Platform};
use crate::core::{Gone, reason};

/// 附加提示词的模板先填这一段占位，再换成原文（施工 O-58 上）：只有字母和下划线，模板的填法不会改它。
const SLOT: &str = "VENUE_NOTE_TEXT";

/// 问过的群名（按群记）、放过的那一段（按会话记）。
#[derive(Debug)]
pub(super) struct Titles {
    /// 问到了隔多久再问。
    every: Duration,
    /// （平台，群号）→ 上一次问的时刻。
    asked: HashMap<(Platform, Id), Instant>,
    /// （平台，群号）→ 问到的群名（洗过的）。
    names: HashMap<(Platform, Id), String>,
    /// 会话 → 问到的群名那一段（照模板写好的）。
    titles: HashMap<String, String>,
    /// 会话 → 附加提示词那一段（照模板写好的，施工 O-58 上）。
    notes: HashMap<String, String>,
    /// 会话 → 上一次放进 system 的那一段。
    set: HashMap<String, String>,
    /// 会话 → 上一次设的会话标题（施工 I-246）。
    named: HashMap<String, String>,
}

impl Titles {
    /// 一个空的：问到了隔 `every` 再问。
    pub(super) fn new(every: Duration) -> Titles {
        Titles {
            every,
            asked: HashMap::new(),
            names: HashMap::new(),
            titles: HashMap::new(),
            notes: HashMap::new(),
            set: HashMap::new(),
            named: HashMap::new(),
        }
    }

    /// 平台上的群 `group` 此刻 `now` 该不该问：没问过的、上一次问到此刻不止 `every` 的该问，记下这一次。
    fn due(&mut self, group: (Platform, Id), now: Instant) -> bool {
        let due = self
            .asked
            .get(&group)
            .is_none_or(|at| now.saturating_duration_since(*at) >= self.every);
        if due {
            self.asked.insert(group, now);
        }
        due
    }

    /// 会话 `session` 该放的一整段：群名那一段、附加提示词那一段，去掉末尾的空白、一行接一行；都没有的是空的。
    fn tail(&self, session: &str) -> Option<String> {
        let parts: Vec<&str> = [self.titles.get(session), self.notes.get(session)]
            .into_iter()
            .flatten()
            .map(|part| part.trim_end())
            .collect();
        (!parts.is_empty()).then(|| parts.join("\n"))
    }
}

/// 平台给的群名洗过（同发的人的名字），洗完空的是空的。
pub(super) fn group_name(name: &str) -> Option<String> {
    clean(name, NAME)
}

impl Route {
    /// 平台 `platform` 上的群 `group`（收进它的机器人号 `bot`）此刻叫什么：该问的问平台现在的，问到的记下；问不到的照上一次知道的，
    /// 从没知道过的照平台记着的，还没有的是空的。
    pub(super) async fn place(&mut self, platform: Platform, group: Id, bot: Id) -> Option<String> {
        if self.titles.due((platform, group.clone()), Instant::now()) {
            let known = self.titles.names.contains_key(&(platform, group.clone()));
            let asked = match self.platforms.link(platform, &bot) {
                Some(link) => match link.group_name(&group, true).await {
                    Err(_) if !known => link.group_name(&group, false).await,
                    asked => asked,
                }
                .map_err(|error| format!("{error:?}")),
                None => Err("bot not connected".to_string()),
            };
            match asked
                .as_ref()
                .ok()
                .and_then(|name| name.as_deref().and_then(group_name))
            {
                Some(name) => {
                    self.titles.names.insert((platform, group.clone()), name);
                }
                None => {
                    let error = asked.err().unwrap_or_default();
                    tracing::debug!(target: TARGET, group = %group, error, "group name unknown");
                }
            }
        }
        self.titles.names.get(&(platform, group)).cloned()
    }

    /// 平台 `platform` 上的群 `group`（收到通知的机器人号 `bot`）改名叫 `name`（施工 I-361）：记着的换成它，洗完空的不动；从此刻起
    /// 隔够了才再问，平台那头的列表慢一拍也盖不回老的。会话找到过的，system、标题当场换：没人说话的群也跟着变。
    ///
    /// # Errors
    ///
    /// 写不出去、等的时候核心断开。
    pub(super) async fn group_renamed(
        &mut self,
        platform: Platform,
        (bot, group): (Id, Id),
        name: &str,
    ) -> Result<(), Gone> {
        let Some(name) = group_name(name) else {
            return Ok(());
        };
        let key = (platform, group.clone());
        self.titles.asked.insert(key.clone(), Instant::now());
        self.titles.names.insert(key, name.clone());
        // 拼不出场所的（号是整数，照说不会）、会话还没找过的，等下一条消息放。
        let Ok(venue) = platform.venue(&bot, VenueKind::Group, &group) else {
            return Ok(());
        };
        let Some(session) = self.venues.get(venue.id().as_str()).cloned() else {
            return Ok(());
        };
        // 附加提示词先放好：桥重启以后还没来过消息的，这里只交群名会把它去掉。
        let applied = self.applied(&venue);
        self.noted(&session, applied::extra_prompt(&applied))
            .await?;
        self.titled(&session, (platform, group), Some(&name)).await
    }

    /// 平台 `platform` 上群号是 `group` 的群会话 `session`，群叫 `name`（[`Route::place`] 问到的，没有的不放）：照模板写一段放进它的 system 尾部，
    /// 和上一次放的一样的不交；会话标题设成群名（施工 I-246）。
    ///
    /// # Errors
    ///
    /// 写不出去、等的时候核心断开。
    pub(super) async fn titled(
        &mut self,
        session: &str,
        (platform, group): (Platform, Id),
        name: Option<&str>,
    ) -> Result<(), Gone> {
        let Some(name) = name else {
            return Ok(());
        };
        self.put_title(session, true, (platform, &group), name)
            .await
    }

    /// 平台 `platform` 上和号是 `user` 的人的私聊会话 `session`，对方叫 `name`（发的人的名字，没有的写号）：照模板写一段放进它的
    /// system 尾部（施工 I-246：私聊的她原来不知道自己在哪个平台、在跟谁说），会话标题照这个名字设。
    ///
    /// # Errors
    ///
    /// 写不出去、等的时候核心断开。
    pub(super) async fn private_titled(
        &mut self,
        session: &str,
        (platform, user): (Platform, &Id),
        name: Option<&str>,
    ) -> Result<(), Gone> {
        let id = user.to_string();
        // 这一条没带名字（戳一戳，施工 I-248）、已经放过的：照放过的，不拿号盖掉名字。
        let name = match name.and_then(group_name) {
            Some(name) => name,
            None if self.titles.titles.contains_key(session) => return Ok(()),
            None => id.clone(),
        };
        self.put_title(session, false, (platform, user), &name)
            .await
    }

    /// 照群（`group` 是真的）或私聊的模板写好那一段，放进会话 `session` 的 system 尾部；会话标题设成 `name`（施工 I-246）。
    async fn put_title(
        &mut self,
        session: &str,
        group: bool,
        (platform, id): (Platform, &Id),
        name: &str,
    ) -> Result<(), Gone> {
        let number = id.to_string();
        // 哪个平台照驱动给的叫法写（施工 I-188：原来写死 `QQ group`，Telegram 的群也这么写）。
        let fields = BTreeMap::from([
            ("platform", platform.label()),
            ("name", name),
            ("id", number.as_str()),
        ]);
        let template = match group {
            true => self.rules.group_title(),
            false => self.rules.private_title(),
        };
        let content = match template.render(&fields) {
            Ok(content) => content,
            Err(error) => {
                // 照说不会：起来时查过模板只要这三个字段（`rules/facts.rs`）。
                tracing::warn!(target: TARGET, id = %id, error = %error, "venue title not written");
                return Ok(());
            }
        };
        self.titles.titles.insert(session.to_string(), content);
        self.append_tail(session).await?;
        self.retitle(session, name).await
    }

    /// 会话 `session` 的标题设成 `name`（施工 I-246，2026-11-17 项目主人验收：im 网页「查看会话」写的是「未命名会话」）：场所会话
    /// 不自动起标题（`titles: false`），群名、对方的名字就是它的标题。和上一次设的一样的不交；核心拒了的记一行，下一次照样再交。
    async fn retitle(&mut self, session: &str, name: &str) -> Result<(), Gone> {
        if self.titles.named.get(session).map(String::as_str) == Some(name) {
            return Ok(());
        }
        let reply = self
            .core
            .call(
                "session.set_meta",
                json!({"session": session, "title": name}),
            )
            .await?;
        match reason(&reply) {
            None => {
                self.titles
                    .named
                    .insert(session.to_string(), name.to_string());
            }
            Some(reason) => {
                tracing::warn!(target: TARGET, session, reason, "session title not set")
            }
        }
        Ok(())
    }

    /// 会话 `session` 的附加提示词换成 `note`（场所规则的 `extra_prompt`，没设的是空的，施工 O-58 上）：照模板写好，整段变了的
    /// 再交。
    ///
    /// # Errors
    ///
    /// 写不出去、等的时候核心断开。
    pub(super) async fn noted(&mut self, session: &str, note: Option<&str>) -> Result<(), Gone> {
        // 外壳照模板，原文原样换进去：模板的填法会把换行这些转义掉，那是给群名这种别人改得了的字的；附加提示词是管理员在卡片
        // 里自己写的几行字。
        let rendered = note.and_then(|text| {
            let fields = BTreeMap::from([("text", SLOT)]);
            self.rules
                .note()
                .render(&fields)
                .inspect_err(|error| {
                    // 照说不会：起来时查过模板只要这一个字段（`rules/facts.rs`）。
                    tracing::warn!(target: TARGET, session, error = %error, "venue note not written");
                })
                .ok()
                .map(|shell| shell.replacen(SLOT, text, 1))
        });
        match rendered {
            Some(rendered) => self.titles.notes.insert(session.to_string(), rendered),
            None => self.titles.notes.remove(session),
        };
        self.append_tail(session).await
    }

    /// 支线 `lane` 分叉以后：主线 `main` 放过的那一段给它也放一份（同主线的 system）。主线还没放过的什么都不做。
    ///
    /// # Errors
    ///
    /// 写不出去、等的时候核心断开。
    pub(super) async fn title_lane(&mut self, main: &str, lane: &str) -> Result<(), Gone> {
        match self.titles.set.get(main).cloned() {
            Some(content) => self.append_system(lane, Some(content)).await,
            None => Ok(()),
        }
    }

    /// 会话 `session` 拼好的一整段交上去：都没有了的交 `null` 去掉那一层（放过才交）。
    async fn append_tail(&mut self, session: &str) -> Result<(), Gone> {
        let tail = self.titles.tail(session);
        if tail.is_none() && !self.titles.set.contains_key(session) {
            return Ok(());
        }
        self.append_system(session, tail).await
    }

    /// 把 `content` 经 `system.append` 放进会话 `session` 的 system 尾部（`null` 去掉那一层）：和上一次放的一样的不交。核心拒了的
    /// 记一行，不再试（下一次该放时照样再交）。
    async fn append_system(&mut self, session: &str, content: Option<String>) -> Result<(), Gone> {
        if self.titles.set.get(session) == content.as_ref() {
            return Ok(());
        }
        let params = json!({"content": content, "session": session});
        let reply = self.core.call("system.append", params).await?;
        match reason(&reply) {
            None => {
                tracing::info!(target: TARGET, session, cleared = content.is_none(), "venue tail set");
                match content {
                    Some(content) => self.titles.set.insert(session.to_string(), content),
                    None => self.titles.set.remove(session),
                };
            }
            Some(reason) => {
                tracing::warn!(target: TARGET, session, reason, "venue tail not set");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

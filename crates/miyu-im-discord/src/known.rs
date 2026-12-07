//! 驱动记着的（施工 I-307，设计 14 第 3.2、3.3 节）：服务器和频道的表、身份组、哪一条消息在哪个频道、私聊频道。都是
//! Gateway 推来的、收消息时见到的，放在内存里，重新报到以后平台重推一遍（`GUILD_CREATE`）。
//!
//! - **场所是频道**：文字频道（0）、公告频道（5）自己是场所；它们的子区（10、11、12）算在所属频道里（[`Known::venue`]）。语音频道里的
//!   文字、论坛和媒体频道的帖子不是场所。
//! - **哪一条在哪**（[`Known::placed`]）：子区里的消息场所是所属频道，回它、引用它、在它上面办事要去那个子区；最多记 [`PLACED`] 条，
//!   早的忘掉（忘了的照场所那个频道办）。
//! - 名字照原样记，没洗；给模型看以前宿主自己洗。

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::Value;

/// 最多记多少条消息在哪。
const PLACED: usize = 5000;

/// 最多记多少个见过的人。
const PEOPLE: usize = 2000;

/// 文字频道、公告频道：自己是场所。
const VENUES: [u64; 2] = [0, 5];

/// 分类（频道归在它下面）。
const CATEGORY: u64 = 4;

/// 子区：公告的、公开的、私密的。
const THREADS: [u64; 3] = [10, 11, 12];

/// 一个频道（子区也是）。
#[derive(Debug, Clone, PartialEq, Eq)]
struct Channel {
    /// 在哪个服务器。
    guild: String,
    /// 名字。
    name: String,
    /// 种类（文档的 Channel Types）。
    kind: u64,
    /// 子区所属的频道；频道所属的分类。
    parent: Option<String>,
    /// 在服务器里排第几（`position`，分类和频道各排各的）。
    position: i64,
}

/// 页面上列的一行（[`Known::listed`]）：一个服务器，或者它的一个场所频道。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// 号。
    pub id: String,
    /// 给人看的名字：服务器名，频道的同 [`Known::title`]。
    pub name: String,
    /// 频道在哪个服务器；服务器是空的。
    pub within: Option<String>,
    /// 频道在哪个分类下面；不在分类里的、服务器是空的。
    pub section: Option<String>,
}

/// 一条消息在哪：实际的频道（子区）、谁发的。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// 实际在哪个频道（子区里的是子区）。
    pub channel: String,
    /// 发的人的号。
    pub author: String,
}

#[derive(Debug, Default)]
struct Inner {
    /// 服务器的名字。
    guilds: HashMap<String, String>,
    /// 服务器的图标（`icon`，图片的哈希；没设图标的没有）。
    icons: HashMap<String, String>,
    channels: HashMap<String, Channel>,
    /// 身份组：名字、是不是机器人自己那一个（`tags.bot_id` 是她）。
    roles: HashMap<String, (String, bool)>,
    placed: HashMap<String, Place>,
    /// [`Inner::placed`] 照记的先后：满了从头忘。
    order: VecDeque<String>,
    /// 和谁的私聊在哪个频道。
    dms: HashMap<String, String>,
    /// 见过的人（说过话的）：号 → 那时叫什么。最多记 [`PEOPLE`] 个，早的忘掉。
    people: HashMap<String, String>,
    /// [`Inner::people`] 照记的先后。
    seen: VecDeque<String>,
}

/// 驱动记着的。
#[derive(Debug, Default)]
pub struct Known(Mutex<Inner>);

impl Known {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// 一个服务器（`GUILD_CREATE`、`GUILD_UPDATE` 的内容）：名字、频道、活着的子区、身份组照它记；`me` 是机器人的号。
    pub fn guild(&self, guild: &Value, me: &str) {
        let Some(id) = guild["id"].as_str() else {
            return;
        };
        if let Some(name) = guild["name"].as_str() {
            self.lock().guilds.insert(id.to_string(), name.to_string());
        }
        // 图标（施工 I-323：页面的会话卡画它）：换了、去掉了的照新的。
        match guild["icon"].as_str() {
            Some(icon) => self.lock().icons.insert(id.to_string(), icon.to_string()),
            None => self.lock().icons.remove(id),
        };
        for channel in ["channels", "threads"]
            .into_iter()
            .flat_map(|key| guild[key].as_array().into_iter().flatten())
        {
            self.channel(channel, Some(id));
        }
        for role in guild["roles"].as_array().into_iter().flatten() {
            self.role(role, me);
        }
    }

    /// 服务器 `id` 没了（被移出、服务器删了）：它的频道一起忘。
    pub fn forget_guild(&self, id: &str) {
        let mut inner = self.lock();
        inner.guilds.remove(id);
        inner.icons.remove(id);
        inner.channels.retain(|_, channel| channel.guild != id);
    }

    /// 一个频道、子区（`CHANNEL_CREATE`、`CHANNEL_UPDATE`、`THREAD_CREATE`、`THREAD_UPDATE` 的内容，或者服务器里列的；列的那些不带
    /// `guild_id`，照 `guild` 补）。
    pub fn channel(&self, channel: &Value, guild: Option<&str>) {
        let (Some(id), Some(kind)) = (channel["id"].as_str(), channel["type"].as_u64()) else {
            return;
        };
        let Some(guild) = channel["guild_id"].as_str().or(guild) else {
            return;
        };
        let known = Channel {
            guild: guild.to_string(),
            name: channel["name"].as_str().unwrap_or_default().to_string(),
            kind,
            parent: channel["parent_id"].as_str().map(str::to_string),
            position: channel["position"].as_i64().unwrap_or(0),
        };
        self.lock().channels.insert(id.to_string(), known);
    }

    /// 频道、子区 `id` 没了。
    pub fn forget_channel(&self, id: &str) {
        self.lock().channels.remove(id);
    }

    /// 一个身份组（服务器里列的，或者 `GUILD_ROLE_CREATE`、`GUILD_ROLE_UPDATE` 的 `role`）；`me` 是机器人的号。
    pub fn role(&self, role: &Value, me: &str) {
        let Some(id) = role["id"].as_str() else {
            return;
        };
        let name = role["name"].as_str().unwrap_or_default().to_string();
        let mine = role["tags"]["bot_id"].as_str() == Some(me);
        self.lock().roles.insert(id.to_string(), (name, mine));
    }

    /// 身份组 `id` 叫什么；不认得的是空的。
    pub fn role_name(&self, id: &str) -> Option<String> {
        self.lock().roles.get(id).map(|(name, _)| name.clone())
    }

    /// 身份组 `id` 是机器人自己那一个（人常常点到同名的身份组，算叫她）。
    pub fn my_role(&self, id: &str) -> bool {
        self.lock().roles.get(id).is_some_and(|(_, mine)| *mine)
    }

    /// 频道 `channel` 里的消息算哪个场所的（场所那个频道的号）：文字、公告频道是自己，它们的子区是所属的频道；不认得的、别的种类
    /// 是空的。
    pub fn venue(&self, channel: &str) -> Option<String> {
        let inner = self.lock();
        let found = inner.channels.get(channel)?;
        if VENUES.contains(&found.kind) {
            return Some(channel.to_string());
        }
        let parent = found
            .parent
            .as_ref()
            .filter(|_| THREADS.contains(&found.kind))?;
        inner
            .channels
            .get(parent)
            .is_some_and(|parent| VENUES.contains(&parent.kind))
            .then(|| parent.clone())
    }

    /// 号是 `id` 的服务器、频道的图标在哪（施工 I-323）：（服务器号，图标的哈希）。频道没有自己的图标，照它在的服务器的；
    /// 不认得的、服务器没设图标的是空的。
    pub fn icon(&self, id: &str) -> Option<(String, String)> {
        let inner = self.lock();
        let guild = match inner.channels.get(id) {
            Some(channel) => channel.guild.as_str(),
            None => id,
        };
        let icon = inner.icons.get(guild)?;
        Some((guild.to_string(), icon.clone()))
    }

    /// 频道 `channel` 在哪个服务器（施工 I-309：宿主照它让服务器的卡片管这个频道）；不认得的是空的。
    pub fn within(&self, channel: &str) -> Option<String> {
        self.lock()
            .channels
            .get(channel)
            .map(|found| found.guild.clone())
    }

    /// 频道 `channel` 叫什么（不带 `#`）；不认得的、没名字的是空的。
    pub fn channel_name(&self, channel: &str) -> Option<String> {
        let inner = self.lock();
        let name = &inner.channels.get(channel)?.name;
        (!name.is_empty()).then(|| name.clone())
    }

    /// 场所 `channel` 给人看的名字：`服务器名 #频道名`；服务器没名字的只写 `#频道名`，不认得的是空的。
    pub fn title(&self, channel: &str) -> Option<String> {
        let inner = self.lock();
        let found = inner.channels.get(channel)?;
        let guild = inner
            .guilds
            .get(&found.guild)
            .map(String::as_str)
            .unwrap_or_default();
        Some(format!("{guild} #{}", found.name).trim().to_string())
    }

    /// 她在的服务器和它们的场所频道（施工 I-308，页面的新建会话、会话卡的名字照它），照 Discord 里看到的样子排（施工 I-321）：
    /// 一个服务器一行，后面跟它的频道：先是不在分类里的，再一个分类一个分类来，分类之间、分类里面都照位置（`position`，一样的照号）。
    /// 服务器照号排。语音频道、论坛、子区不是场所，不列；里面没有场所频道的分类不出现。
    pub fn listed(&self) -> Vec<Listed> {
        let inner = self.lock();
        let mut guilds: Vec<(&String, &String)> = inner.guilds.iter().collect();
        guilds.sort();
        let mut all = Vec::new();
        for (guild, guild_name) in guilds {
            all.push(Listed {
                id: guild.clone(),
                name: guild_name.clone(),
                within: None,
                section: None,
            });
            // 这个服务器的场所频道：（分类的位置和号，没有分类的排最前；自己的位置和号）。
            let mut channels: Vec<_> = inner
                .channels
                .iter()
                .filter(|(_, channel)| channel.guild == *guild && VENUES.contains(&channel.kind))
                .map(|(id, channel)| {
                    let category = channel.parent.as_ref().and_then(|parent| {
                        let found = inner.channels.get(parent)?;
                        (found.kind == CATEGORY).then_some((found.position, parent, &found.name))
                    });
                    (category, channel.position, id, channel)
                })
                .collect();
            channels.sort_by(|a, b| {
                (a.0.map(|c| (c.0, c.1)), a.1, a.2).cmp(&(b.0.map(|c| (c.0, c.1)), b.1, b.2))
            });
            for (category, _, id, channel) in channels {
                all.push(Listed {
                    id: id.clone(),
                    name: format!("{guild_name} #{}", channel.name).trim().to_string(),
                    within: Some(guild.clone()),
                    section: category
                        .map(|(_, _, name)| name.clone())
                        .filter(|name| !name.is_empty()),
                });
            }
        }
        all
    }

    /// 编号是 `message` 的那一条在 `place`。
    pub fn placed(&self, message: &str, place: Place) {
        let mut inner = self.lock();
        if inner.placed.insert(message.to_string(), place).is_none() {
            inner.order.push_back(message.to_string());
        }
        while inner.order.len() > PLACED {
            if let Some(old) = inner.order.pop_front() {
                inner.placed.remove(&old);
            }
        }
    }

    /// 编号是 `message` 的那一条在哪；没记着的是空的。
    pub fn place(&self, message: &str) -> Option<Place> {
        self.lock().placed.get(message).cloned()
    }

    /// 号是 `user` 的人说话了，那时叫 `name`（施工 I-326：页面新建私聊时列见过的人、私聊卡上写名字）。
    pub fn saw(&self, user: &str, name: &str) {
        let mut inner = self.lock();
        if inner
            .people
            .insert(user.to_string(), name.to_string())
            .is_none()
        {
            inner.seen.push_back(user.to_string());
        }
        while inner.seen.len() > PEOPLE {
            if let Some(old) = inner.seen.pop_front() {
                inner.people.remove(&old);
            }
        }
    }

    /// 见过的人：（号，名字），照名字排。
    pub fn people(&self) -> Vec<(String, String)> {
        let inner = self.lock();
        let mut all: Vec<(String, String)> = inner
            .people
            .iter()
            .map(|(id, name)| (id.clone(), name.clone()))
            .collect();
        all.sort_by(|a, b| (&a.1, &a.0).cmp(&(&b.1, &b.0)));
        all
    }

    /// 和号是 `user` 的人的私聊在频道 `channel`。
    pub fn set_dm(&self, user: &str, channel: &str) {
        self.lock()
            .dms
            .insert(user.to_string(), channel.to_string());
    }

    /// 和号是 `user` 的人的私聊在哪个频道；还没开过的是空的。
    pub fn dm(&self, user: &str) -> Option<String> {
        self.lock().dms.get(user).cloned()
    }
}

#[cfg(test)]
mod tests;

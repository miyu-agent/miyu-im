//! 一个机器人收消息时记下的（施工 I-183 中下）：发消息要用、Bot API 又不好问的几样，收的时候顺手记着。
//!
//! - 收到的每条群消息在哪个话题（`message_thread_id`，不在话题里的记空）：话题群整个群一个场所，回话回在她回的那一条所在的话题
//!   里（设计 07 第 3.5 节；施工 AUD-2，审计 #106：以前只记每个群最近一条的，她想着的那几秒别的话题有人说话就回错了话题）。
//!   不是回哪一条的（自己开口的、贴表情包）、那一条没记着的，照这个群最近一条的话题。
//! - 人的名字和用户名：@ 一个人时，有用户名的写 `@用户名`（Telegram 自己认），没有的写名字、挂一个 `text_mention`。
//! - 群名：宿主问群名（`Link::group_name`）时照它答。
//! - 最近的消息（施工 I-185 上）：收到的、它引用的那一条（`reply_to_message` 带着整条），宿主问引用的那一条（`Link::message`，取它带
//!   的图）时照它答；Telegram 不给机器人照编号取消息。
//!
//! 只在内存里，重启从头记；最多记 [`LIMIT`] 个，满了清掉重记（只是少几个名字，不会错）。

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use miyu_im::chat::Fetched;

/// 每一样最多记多少个。
const LIMIT: usize = 4096;

/// 一个人：名字、用户名（没有的空）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    /// 名加姓。
    pub name: String,
    /// 用户名，不带 `@`；没有的是空的。
    pub username: Option<String>,
}

/// 记着的几样。
#[derive(Debug, Default)]
pub struct Known {
    threads: Mutex<HashMap<String, i64>>,
    /// 每条群消息的话题：`<聊天>:<编号>` → 话题（不在话题里的是空的）。
    topics: Mutex<HashMap<String, Option<i64>>>,
    people: Mutex<HashMap<String, Person>>,
    titles: Mutex<HashMap<String, String>>,
    /// 命令菜单里登记的名字到 Miyu 的命令名（施工 I-183 下上：Telegram 不许 `-`，登记时换成 `_`，收到时换回来）。
    commands: Mutex<HashMap<String, String>>,
    /// 群：是不是话题群、机器人是不是管理员（没问到的不在里面；施工 I-183 下中，会话浮窗的「隐私模式」「话题群」标签）。
    groups: Mutex<HashMap<String, Group>>,
    /// 最近的消息：`<聊天>:<编号>` → 认好的那一条（施工 I-185 上）。
    messages: Mutex<HashMap<String, Fetched>>,
}

/// 一个群记下的（[`Known::group`]）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Group {
    /// 话题群（消息里 `chat.is_forum`）。
    pub forum: bool,
    /// 机器人是管理员；还没问到的是空的。
    pub admin: Option<bool>,
    /// 问过了（问着的、问到的、问不成的）：不再问。
    asked: bool,
}

/// 往 `map` 里记一样：满了先清掉。
fn remember<V>(map: &Mutex<HashMap<String, V>>, key: &str, value: V) {
    let mut held = map.lock().unwrap_or_else(PoisonError::into_inner);
    if held.len() >= LIMIT && !held.contains_key(key) {
        held.clear();
    }
    held.insert(key.to_string(), value);
}

impl Known {
    /// 聊天 `chat` 最近一条在话题 `thread` 里；不在话题里的（普通群、话题群的「General」）是空的，拿掉记着的。
    pub fn set_thread(&self, chat: &str, thread: Option<i64>) {
        match thread {
            Some(thread) => remember(&self.threads, chat, thread),
            None => {
                self.threads
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .remove(chat);
            }
        }
    }

    /// 聊天 `chat` 最近一条的话题；没有的是空的。
    pub fn thread(&self, chat: &str) -> Option<i64> {
        self.threads
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(chat)
            .copied()
    }

    /// 记下聊天 `chat` 编号 `message` 的那一条在话题 `thread` 里（不在话题里的是空的）。
    pub fn set_topic(&self, chat: &str, message: i64, thread: Option<i64>) {
        remember(&self.topics, &format!("{chat}:{message}"), thread);
    }

    /// 回聊天 `chat` 编号 `answers` 的那一条，回在哪个话题：记着那一条的照它；不是回哪一条的、没记着的照最近一条的。
    pub fn thread_for(&self, chat: &str, answers: Option<&str>) -> Option<i64> {
        let recorded = answers.and_then(|message| {
            self.topics
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get(&format!("{chat}:{message}"))
                .copied()
        });
        recorded.unwrap_or_else(|| self.thread(chat))
    }

    /// 记下号是 `user` 的人。
    pub fn set_person(&self, user: &str, person: Person) {
        remember(&self.people, user, person);
    }

    /// 号是 `user` 的人；没见过的是空的。
    pub fn person(&self, user: &str) -> Option<Person> {
        self.people
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(user)
            .cloned()
    }

    /// 记下群 `chat` 叫什么。
    pub fn set_title(&self, chat: &str, title: &str) {
        remember(&self.titles, chat, title.to_string());
    }

    /// 换上命令菜单的对照：登记的名字 → Miyu 的命令名。
    pub fn set_commands(&self, commands: HashMap<String, String>) {
        *self.commands.lock().unwrap_or_else(PoisonError::into_inner) = commands;
    }

    /// 命令菜单里登记的名字 `name` 对应的 Miyu 命令名；不是菜单里的是空的。
    pub fn command(&self, name: &str) -> Option<String> {
        self.commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(name)
            .cloned()
    }

    /// 收到群 `chat` 的一条：记下是不是话题群；交回这个群的机器人是不是管理员还没问过（要问一次）。
    pub fn seen_group(&self, chat: &str, forum: bool) -> bool {
        let mut held = self.groups.lock().unwrap_or_else(PoisonError::into_inner);
        if held.len() >= LIMIT && !held.contains_key(chat) {
            held.clear();
        }
        let group = held.entry(chat.to_string()).or_default();
        group.forum = forum;
        let ask = !group.asked;
        group.asked = true;
        ask
    }

    /// 记下群 `chat` 里机器人是不是管理员。
    pub fn set_admin(&self, chat: &str, admin: bool) {
        if let Some(group) = self
            .groups
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_mut(chat)
        {
            group.admin = Some(admin);
        }
    }

    /// 群 `chat` 记下的；没收到过消息的是空的。
    pub fn group(&self, chat: &str) -> Option<Group> {
        self.groups
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(chat)
            .copied()
    }

    /// 见过的群：（号，群名），照号排（施工 I-339：终端里照名字找群）。
    pub fn titles(&self) -> Vec<(String, String)> {
        let held = self.titles.lock().unwrap_or_else(PoisonError::into_inner);
        let mut titles: Vec<(String, String)> = held
            .iter()
            .map(|(chat, title)| (chat.clone(), title.clone()))
            .collect();
        titles.sort();
        titles
    }

    /// 见过的人：（号，名加姓），照号排（施工 I-339：终端里照名字找人）。
    pub fn people(&self) -> Vec<(String, String)> {
        let held = self.people.lock().unwrap_or_else(PoisonError::into_inner);
        let mut people: Vec<(String, String)> = held
            .iter()
            .map(|(user, person)| (user.clone(), person.name.clone()))
            .collect();
        people.sort();
        people
    }

    /// 群 `chat` 叫什么；没见过的是空的。
    pub fn title(&self, chat: &str) -> Option<String> {
        self.titles
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(chat)
            .cloned()
    }

    /// 聊天 `chat` 里编号是 `id` 的那一条认成了 `fetched`（施工 I-185 上）。
    pub fn set_message(&self, chat: &str, id: i64, fetched: Fetched) {
        remember(&self.messages, &format!("{chat}:{id}"), fetched);
    }

    /// 聊天 `chat` 里编号是 `id` 的那一条；没见过的是空的。
    pub fn message(&self, chat: &str, id: &str) -> Option<Fetched> {
        let held = self.messages.lock().unwrap_or_else(PoisonError::into_inner);
        held.get(&format!("{chat}:{id}")).cloned()
    }
}

#[cfg(test)]
mod tests;

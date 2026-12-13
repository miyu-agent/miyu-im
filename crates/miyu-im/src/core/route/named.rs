//! 平台工具的参数 `group`、`user`、`private` 写成名字的照名字找号（施工 I-339，12-09 项目主人报：终端里叫她往 Discord 主频道发
//! 消息，她只知道频道叫「主频道」，五次都写名字，Discord 的工具一律要号，全报错）。
//!
//! 写的是号（整数、写成字的整数）的照旧。写的是别的字的：群照这个号的连接报的群（[`crate::chat::Link::groups`]：QQ 的群、
//! Telegram 见过的群、Discord 的频道），人照报的好友、见过的人（[`crate::chat::Link::friends`]）找名字。比的时候去掉首尾空白、
//! 开头的 `#`、`@`，不分大小写；先认一模一样的，没有再认包含的。Discord 写成「服务器 #频道」的照两段一起认。正好一个的换成号交给
//! 工具；几个的、一个都没有的当场答，列出认得的几个和号（最多 [`SHOWN`] 个），叫她照号再调。

use serde_json::Value;

use super::Route;
use crate::chat::{Friend, Group, Id, Platform, To};

/// 答的话里最多列几个认得的。
const SHOWN: usize = 20;

/// 认名字的几格参数和它说的是群还是人。`user` 只在发消息的工具里是「发给谁」（[`crate::toolset::ToolSet::addresses`]）；别的工具的
/// `user` 是这个群里的哪个人，工具自己照群名片认（`qq_chat_history`、`qq_mute`），不在这里找。
const KEYS: [(&str, bool); 3] = [("group", true), ("private", false), ("user", false)];

/// 一个能挑的：号、给她看的名字、拿来比的几种写法。
#[derive(Debug, Clone, PartialEq, Eq)]
struct Choice {
    id: Id,
    shown: String,
    names: Vec<String>,
}

/// 照名字找的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Found {
    /// 正好一个：号。
    One(Id),
    /// 几个：给她看的那一串。
    Several(String),
    /// 一个都没有：认得的那一串（空的是一个都不认得）。
    None(String),
}

/// 拿来比的样子：去掉首尾空白、开头的 `#`、`@`，小写。
fn folded(text: &str) -> String {
    text.trim()
        .trim_start_matches(['#', '@'])
        .trim()
        .to_lowercase()
}

/// 写成号的（整数、写成字的整数，Telegram 的群号带负号）。
fn numeric(value: &Value) -> bool {
    match value {
        Value::Number(_) | Value::Null => true,
        Value::String(text) => {
            let text = text.trim();
            let digits = text.strip_prefix('-').unwrap_or(text);
            !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
        }
        _ => true,
    }
}

/// 群能挑的：有上一层的（Discord 的频道）只挑频道，名字多认一种「服务器 #频道」；没有上一层的（QQ、Telegram）都能挑。
fn group_choices(groups: &[Group]) -> Vec<Choice> {
    let layered = groups.iter().any(|group| group.within.is_some());
    groups
        .iter()
        .filter(|group| !layered || group.within.is_some())
        .filter_map(|group| {
            let name = group.name.clone().filter(|name| !name.is_empty())?;
            let upper = group.within.as_ref().and_then(|within| {
                groups
                    .iter()
                    .find(|one| one.id == *within)
                    .and_then(|one| one.name.clone())
            });
            let shown = match &upper {
                Some(upper) => format!("{upper} #{name}"),
                None => name.clone(),
            };
            let mut names = vec![folded(&name)];
            if let Some(upper) = &upper {
                names.push(folded(&format!("{upper} #{name}")));
                names.push(folded(&format!("{upper} {name}")));
            }
            Some(Choice {
                id: group.id.clone(),
                shown,
                names,
            })
        })
        .collect()
}

/// 人能挑的：有名字的好友、见过的人。
fn friend_choices(friends: &[Friend]) -> Vec<Choice> {
    friends
        .iter()
        .filter_map(|friend| {
            let name = friend.name.clone().filter(|name| !name.is_empty())?;
            Some(Choice {
                id: friend.id.clone(),
                names: vec![folded(&name)],
                shown: name,
            })
        })
        .collect()
}

/// 几个能挑的写成「名字 (号)」一串，最多 [`SHOWN`] 个。
fn listed(choices: &[&Choice]) -> String {
    let mut shown: Vec<String> = choices
        .iter()
        .take(SHOWN)
        .map(|choice| format!("{} ({})", choice.shown, choice.id))
        .collect();
    if choices.len() > SHOWN {
        shown.push(format!("{} more", choices.len() - SHOWN));
    }
    shown.join("; ")
}

/// 在 `choices` 里照名字 `asked` 找（纯逻辑，模块的说明）。
fn find(choices: &[Choice], asked: &str) -> Found {
    let wanted = folded(asked);
    let exact: Vec<&Choice> = choices
        .iter()
        .filter(|choice| choice.names.contains(&wanted))
        .collect();
    let hits = if exact.is_empty() {
        choices
            .iter()
            .filter(|choice| choice.names.iter().any(|name| name.contains(&wanted)))
            .collect()
    } else {
        exact
    };
    match hits.as_slice() {
        [one] => Found::One(one.id.clone()),
        [] => Found::None(listed(&choices.iter().collect::<Vec<_>>())),
        several => Found::Several(listed(several)),
    }
}

/// 场所 `to` 给人看的名字（施工 I-344：「已发送到 X」「已转交给 X」）：群照连接 `link` 报的群（Discord 的频道写成「服务器 #频道」），
/// 人照好友、见过的人；问不到、没有名字的写号。
pub(super) async fn label(link: &dyn crate::chat::Link, to: &To) -> String {
    let (id, choices) = match to {
        To::Group(group) => (
            group,
            group_choices(&link.groups().await.unwrap_or_default()),
        ),
        To::Private(user) => (
            user,
            friend_choices(&link.friends().await.unwrap_or_default()),
        ),
    };
    choices
        .into_iter()
        .find(|choice| choice.id == *id)
        .map_or_else(|| id.to_string(), |choice| choice.shown)
}

impl Route {
    /// 参数 `args` 里写成名字的群、人换成号（模块的说明）：平台 `platform`，照号 `bot` 的连接问（空的照这个平台连着的头一个）。
    /// 都认出来了（或者本来就是号）交回空的；有一格认不出的交回 `(参数名, 写的名字, 找的结果)`，`args` 不动。
    pub(super) async fn by_name(
        &self,
        args: &mut Value,
        (platform, addresses): (Platform, bool),
        bot: Option<&Id>,
    ) -> Option<(&'static str, String, Found)> {
        let asked: Vec<(&'static str, bool, String)> = KEYS
            .iter()
            .filter(|(key, _)| *key != "user" || addresses)
            .filter(|(key, _)| !numeric(&args[*key]))
            .filter_map(|(key, group)| Some((*key, *group, args[*key].as_str()?.to_string())))
            .collect();
        if asked.is_empty() {
            return None;
        }
        let link = self.link_for(platform, bot)?;
        for (key, group, name) in asked {
            let choices = if group {
                group_choices(&link.groups().await.unwrap_or_default())
            } else {
                friend_choices(&link.friends().await.unwrap_or_default())
            };
            match find(&choices, &name) {
                Found::One(id) => args[key] = Value::from(id.as_str()),
                other => return Some((key, name, other)),
            }
        }
        None
    }

    /// 认得的群、频道写成「名字 (号)」一串（施工 I-339：终端里没写场所时答 `chat-which` 带上它，她照号再调）；一个都不认得的是 `none`。
    pub(super) async fn known_chats(&self, platform: Platform, bot: Option<&Id>) -> String {
        let Some(link) = self.link_for(platform, bot) else {
            return "none".to_string();
        };
        let choices = group_choices(&link.groups().await.unwrap_or_default());
        match choices.is_empty() {
            true => "none".to_string(),
            false => listed(&choices.iter().collect::<Vec<_>>()),
        }
    }

    /// 平台 `platform` 上号 `bot` 的连接；没给号的照这个平台连着的头一个。
    pub(super) fn link_for(
        &self,
        platform: Platform,
        bot: Option<&Id>,
    ) -> Option<std::sync::Arc<dyn crate::chat::Link>> {
        let bot = bot.cloned().or_else(|| {
            self.platforms
                .bots(platform)
                .held()
                .into_iter()
                .map(|(bot, ..)| bot)
                .next()
        })?;
        self.platforms.link(platform, &bot)
    }
}

#[cfg(test)]
mod tests;

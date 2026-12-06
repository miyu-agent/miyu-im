//! 套到一个场所上（`docs/blueprint/chat.md` 第一条「怎么走」第 4、6、7 条）：匹配条件 [`Match`] 怎么读、怎么配；照文件、
//! 规则的先后，匹配的规则写的每一项盖掉之前的，来处跟着换（[`Rules::resolve`]）。

use std::collections::BTreeMap;

use miyu_config::problem::Code;
use miyu_config::{Kind, Value};
use toml_edit::Value as TomlValue;

use super::ids::{Venue, VenueKind};
use super::{Rule, Rules, Source, forms};

/// 匹配条件的键，照 `chat.md` 那张表的先后：拼错的找离得最近的那一个。
pub(super) const CONDITIONS: &[&str] = &[
    "platform",
    "bot",
    "kind",
    "group",
    "user",
    "not_bot",
    "not_group",
    "not_user",
];

/// 套到一个场所上的结果：每一项属性的值和来处。没有规则设到的项不在里面（「怎么走」第 7 条）：默认值是出厂的规则文件，
/// 代码里不写死。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolved {
    /// 属性的名字（`persona`、`rate`……）到它的值和来处，照名字排。
    pub entries: BTreeMap<&'static str, Entry>,
}

/// 一项属性最后的样子。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// 值，过了校验。名字、选项、文字、限流、睡眠是字（限流、睡眠照原文，写法的规矩在 `rules/forms.rs`），开关、整数照原样，触发词、
    /// 管理员是字的列表。
    pub value: Value,
    /// 最后设它的那一条规则。
    pub origin: Origin,
}

/// 来处：一项是哪一条规则设的（`miyu im venue show` 照它写「出厂」或「系统」和文件名）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    /// 哪一份：出厂还是系统。
    pub source: Source,
    /// 文件名。
    pub file: String,
    /// 这个文件里第几条规则，从 1 数；写错没用上的规则也占一个号，和文件里看到的对得上。
    pub rule: usize,
    /// 这一项的键在第几行，从 1 数。
    pub line: usize,
}

/// 一条规则的匹配条件：写了的都要满足，没写的不管（「对外的样子」那张表）。
#[derive(Debug, Clone, Default)]
pub(super) struct Match {
    /// 平台。
    platform: Option<String>,
    /// 机器人号的列表（im 施工 I-81 中：卡片照连接分）：场所带机器人号，并且在里面；不带机器人号的老写法场所不配。
    bot: Option<Vec<String>>,
    /// 群还是私聊。
    kind: Option<VenueKind>,
    /// 群号的列表：场所是群，并且群号在里面。
    group: Option<Vec<String>>,
    /// 对方的号的列表：场所是私聊，并且对方的号在里面。
    user: Option<Vec<String>>,
    /// 不配的机器人号（im 施工 I-81 中：整个平台的「其他群」「其他私聊」排开有自己那一张的号）：场所的机器人号在里面的不配，不带
    /// 机器人号的、别的号照旧。
    not_bot: Option<Vec<String>>,
    /// 不配的群号（施工 O-58 上，接入通讯平台 的「其他群」卡）：场所是群、群号在里面的不配，别的照旧。
    not_group: Option<Vec<String>>,
    /// 不配的对方的号：场所是私聊、对方的号在里面的不配，别的照旧。
    not_user: Option<Vec<String>>,
}

impl Match {
    /// 记下一个条件 `name = value`。`value` 是空的：写成了表头（`[rule.match.group]`），不是值。
    ///
    /// # Errors
    ///
    /// 不认识的键 `unknown_key`；写成别的类型 `wrong_type`；平台不合名字的写法、写成字的编号不合 [`forms::id`]
    /// `bad_format`；种类不是 `group`、`private` `not_an_option`。
    pub(super) fn set(&mut self, name: &str, value: Option<&TomlValue>) -> Result<(), Code> {
        if !CONDITIONS.contains(&name) {
            return Err(Code::UnknownKey);
        }
        let value = value.ok_or(Code::WrongType)?;
        match name {
            "platform" => {
                let platform =
                    miyu_config::parse::read(Kind::Name, value).ok_or(Code::WrongType)?;
                Kind::Name.check(&platform)?;
                self.platform = Some(String::from(&platform));
            }
            "kind" => {
                let kind = value.as_str().ok_or(Code::WrongType)?;
                self.kind = Some(VenueKind::parse(kind).ok_or(Code::NotAnOption)?);
            }
            "bot" => self.bot = Some(ids(value)?),
            "group" => self.group = Some(ids(value)?),
            "user" => self.user = Some(ids(value)?),
            "not_bot" => self.not_bot = Some(ids(value)?),
            "not_group" => self.not_group = Some(ids(value)?),
            _ => self.not_user = Some(ids(value)?),
        }
        Ok(())
    }

    /// 这个场所配不配、怎么配上的（im 施工 I-309）：照场所自己的号满足写了的每一个条件的是 [`Reach::Own`]；不是的，场所带着上一层
    /// （[`Venue::within`]）、这条写了 `group`、照上一层的号满足每一个条件的是 [`Reach::Upper`]；都不是的是空的。
    fn reach(&self, venue: &Venue) -> Option<Reach> {
        if self.fits(venue, venue.number()) {
            return Some(Reach::Own);
        }
        let upper = venue.upper()?;
        (self.group.is_some() && self.fits(venue, upper)).then_some(Reach::Upper)
    }

    /// 看这个场所满不满足写了的每一个条件，`group`、`user` 照号 `number` 比（场所自己的号或者上一层的号）。`group`、`user` 都写了的
    /// 没有场所满足；空的列表谁也不配。`not_group`、`not_user` 只排除列出的那几个，空的列表什么都不排除；照场所自己的号比，`not_group`
    /// 写着场所的上一层的也排除（施工 I-309：服务器在名单里，它的频道就不是「其他群」）。
    fn fits(&self, venue: &Venue, number: &str) -> bool {
        let named = |ids: &Vec<String>, kind, number: &str| {
            venue.kind() == kind && ids.iter().any(|id| id == number)
        };
        let listed = |ids: &Option<Vec<String>>, kind| {
            ids.as_ref().is_none_or(|ids| named(ids, kind, number))
        };
        let spared = |ids: &Option<Vec<String>>, kind| {
            ids.as_ref().is_none_or(|ids| {
                !named(ids, kind, venue.number())
                    && venue.upper().is_none_or(|upper| !named(ids, kind, upper))
            })
        };
        self.platform
            .as_ref()
            .is_none_or(|platform| platform == venue.platform())
            && self.bot.as_ref().is_none_or(|bots| {
                venue
                    .bot()
                    .is_some_and(|bot| bots.iter().any(|one| one == bot))
            })
            && self.not_bot.as_ref().is_none_or(|bots| {
                venue
                    .bot()
                    .is_none_or(|bot| !bots.iter().any(|one| one == bot))
            })
            && self.kind.is_none_or(|kind| kind == venue.kind())
            && listed(&self.group, VenueKind::Group)
            && listed(&self.user, VenueKind::Private)
            && spared(&self.not_group, VenueKind::Group)
            && spared(&self.not_user, VenueKind::Private)
    }
}

/// 一条规则怎么配上一个场所的（im 施工 I-309）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reach {
    /// 照场所自己的号配上。
    Own,
    /// 照场所的上一层配上（`group` 写的是上一层）。
    Upper,
}

/// 编号的列表：整数照十进制写成字（`0x7B` 是 `123`），字原样收（`"0123"` 不是 `123`），都照 [`forms::id`] 查。
fn ids(value: &TomlValue) -> Result<Vec<String>, Code> {
    let array = value.as_array().ok_or(Code::WrongType)?;
    array
        .iter()
        .map(|id| match id {
            TomlValue::Integer(number) => Ok(number.value().to_string()),
            TomlValue::String(text) if forms::id(text.value()) => Ok(text.value().clone()),
            TomlValue::String(_) => Err(Code::BadFormat),
            _ => Err(Code::WrongType),
        })
        .collect()
}

impl Rules {
    /// 套到场所 `venue` 上（「怎么走」第 6 条）：照文件的先后、文件里规则的先后，一条一条看；匹配的规则，它写的每一项都盖掉
    /// 之前的，来处跟着换。没有规则设到的项不在结果里。
    ///
    /// 场所带着上一层的（im 施工 I-309，[`Venue::within`]）：照上一层配上的规则排在头一条 `group` 写着这个群自己的规则前面，
    /// 写着这个群的盖过写着上一层的，没写的项照上一层的；和别的规则的先后照旧。没带上一层的，先后和原来一模一样。
    pub fn resolve(&self, venue: &Venue) -> Resolved {
        let reached: Vec<(&Rule, Reach)> = self
            .rules
            .iter()
            .filter_map(|rule| rule.matcher.reach(venue).map(|reach| (rule, reach)))
            .collect();
        let anchor = reached
            .iter()
            .position(|(rule, reach)| *reach == Reach::Own && rule.matcher.group.is_some())
            .unwrap_or(reached.len());
        // 头一条写着这个群自己的规则以前的照原样；以后照上一层配上的挪到它前面，别的照原样。
        let (before, after) = reached.split_at(anchor);
        let moved = after.iter().filter(|(_, reach)| *reach == Reach::Upper);
        let kept = after.iter().filter(|(_, reach)| *reach == Reach::Own);
        let mut resolved = Resolved::default();
        for (rule, _) in before.iter().chain(moved).chain(kept) {
            for (name, (value, line)) in &rule.attrs {
                let origin = Origin {
                    source: rule.source,
                    file: rule.file.clone(),
                    rule: rule.number,
                    line: *line,
                };
                let entry = Entry {
                    value: value.clone(),
                    origin,
                };
                resolved.entries.insert(name, entry);
            }
        }
        resolved
    }
}

#[cfg(test)]
mod tests;

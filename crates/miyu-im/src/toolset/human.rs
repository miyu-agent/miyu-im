//! 工具结果里给人看的那一句（核心 PK-H1，施工 I-344）：`tool.call` 回应的 `result` 带 `human: {"key", "fields"?}`，核心照包文件夹
//! `human/<语言>.json` 的 `said` 换成连接的语言，写在时间线上工具标题后面；不给模型。
//!
//! - 那一句的名字多半就是答模型的那一句的名字（`data/<目录>/tool-results/<名字>.txt`），照 [`LINES`] 从答模型的字段里挑模板要的
//!   那几格；英文拼出来的字段（花费、平台的原话、`1h 30m` 这种时长、联系人的类别）不带，免得中文句子里夹英文。
//! - 只拼在别的结果前后的那几句（哪个场所、更早还有）不出这一句。
//! - 要另外补值的（发到哪个会话、禁言多久、几个文件）由办的那一处自己造 [`Said`]。
//! - `{platform}` 照驱动的目录换成平台的名字（QQ、Telegram、Discord），各语言一样。
//! - 管着数的那一格是 1 的，编号接 `/one`（核心补单数的约定），英文那一份照它写单数。

use serde_json::{Map, Value, json};

/// 说法编号的前缀：包编号是 `im`。
const PREFIX: &str = "software/im";

/// 答模型的那一句 → 给人看的那一句的名字、带哪几格、哪一格管着数。`platform` 那一格照驱动的目录换，不从答的字段里拿。
pub(crate) const LINES: [(&str, &str, &[&str], Option<&str>); 83] = [
    ("sent", "sent", &[], None),
    ("uploading", "uploading", &["name", "size"], None),
    ("still-uploading", "still-uploading", &["name"], None),
    ("skipped", "skipped", &[], None),
    ("request-group-only", "request-group-only", &[], None),
    ("too-often", "too-often", &[], None),
    ("send-here", "send-here", &[], None),
    ("files-here", "send-here", &[], None),
    ("only-here", "only-here", &[], None),
    ("no-file", "no-file", &["path"], None),
    ("outside", "outside", &["path"], None),
    ("link", "link", &["path"], None),
    ("not-local", "not-local", &["platform"], None),
    ("unsendable", "unsendable", &["platform"], None),
    ("quoted", "quoted", &[], None),
    ("mentioned", "mentioned", &["who"], None),
    ("reacted", "reacted", &[], None),
    ("recalled", "recalled", &[], None),
    ("poked", "poked", &["who"], None),
    ("glance-set", "glance-set", &["minutes"], Some("minutes")),
    ("not-found", "not-found", &[], None),
    ("not-quoted", "not-found", &[], None),
    ("no-item", "no-item", &[], None),
    ("no-quote", "no-quote", &[], None),
    ("quote-elsewhere", "quote-elsewhere", &[], None),
    ("unmuted", "unmuted", &["who"], None),
    ("kicked", "kicked", &["who"], None),
    ("kicked-blocked", "kicked-blocked", &["who"], None),
    ("blocked", "blocked", &["total"], Some("total")),
    ("blocked-match", "blocked-match", &["total"], Some("total")),
    ("no-blocked", "no-blocked", &[], None),
    ("no-blocked-match", "no-blocked-match", &[], None),
    ("unblocked", "unblocked", &["who"], None),
    ("not-blocked", "not-blocked", &["who"], None),
    ("renamed", "renamed", &["who", "card"], None),
    ("renamed-me", "renamed-me", &["card"], None),
    ("protected", "protected", &["who"], None),
    ("not-members", "not-members", &["who"], None),
    ("no-target", "no-target", &[], None),
    ("many-targets", "many-targets", &[], None),
    ("bad-seconds", "bad-seconds", &[], None),
    ("admin-off", "admin-off", &[], None),
    ("managers-only", "managers-only", &[], None),
    ("group-file-deleted", "group-file-deleted", &[], None),
    (
        "group-files-deleted",
        "group-files-deleted",
        &["done", "asked"],
        None,
    ),
    ("too-many-files", "too-many-files", &["most"], None),
    ("history", "history", &["count"], Some("count")),
    ("no-history", "no-history", &[], None),
    ("members", "members", &["shown", "total"], None),
    ("no-members", "no-members", &[], None),
    ("contacts", "contacts", &["shown", "total"], None),
    ("no-contacts", "no-contacts", &[], None),
    ("group-files", "group-files", &["shown", "total"], None),
    ("no-group-files", "no-group-files", &[], None),
    ("notices", "notices", &["count"], Some("count")),
    ("no-notices", "no-notices", &[], None),
    ("log-events", "log-events", &["shown", "total"], None),
    ("log-empty", "log-empty", &[], None),
    ("log-ranking", "log-ranking", &[], None),
    ("ranking-off", "ranking-off", &[], None),
    (
        "activity",
        "activity",
        &["from", "to", "total", "people"],
        None,
    ),
    ("no-activity", "no-activity", &["days"], Some("days")),
    ("usage", "usage", &["hours", "tokens", "requests"], None),
    (
        "usage-user",
        "usage-user",
        &["hours", "who", "tokens"],
        None,
    ),
    ("no-usage", "no-usage", &["hours"], None),
    ("no-usage-user", "no-usage-user", &["hours", "who"], None),
    ("saved", "saved", &["path"], None),
    ("not-saved", "not-saved", &[], None),
    ("not-fetchable", "not-fetchable", &[], None),
    ("unfetched", "unfetched", &[], None),
    ("history-admin-only", "history-admin-only", &[], None),
    ("bad-args", "bad-args", &[], None),
    ("chat-bad", "chat-bad", &[], None),
    ("chat-which", "chat-which", &[], None),
    ("name-several", "name-several", &["name"], None),
    ("name-unknown", "name-unknown", &["name"], None),
    ("which-bot", "which-bot", &[], None),
    ("chat-off", "chat-off", &[], None),
    ("group-only", "group-only", &[], None),
    ("failed", "failed", &["platform"], None),
    ("unreachable", "unreachable", &["platform"], None),
    ("unanswered", "unanswered", &["platform"], None),
    ("batch", "batch", &["done", "total"], None),
];

/// 驱动的目录 `dir`（[`super::ToolSet::dir`]）是哪个平台：`{platform}` 换成的名字。
pub(crate) fn platform(dir: &str) -> Option<&'static str> {
    match dir {
        "onebot" => Some("QQ"),
        "telegram" => Some("Telegram"),
        "discord" => Some("Discord"),
        _ => None,
    }
}

/// 给人看的一句：`said` 里的名字（不带前缀）、模板要的那几格。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    key: String,
    fields: Vec<(&'static str, String)>,
}

impl Said {
    /// `said` 里叫 `key` 的那一句，还没带字段。
    pub fn new(key: &str) -> Said {
        Said {
            key: key.to_string(),
            fields: Vec::new(),
        }
    }

    /// 带上一格。
    #[must_use]
    pub fn with(mut self, name: &'static str, value: impl Into<String>) -> Said {
        self.fields.push((name, value.into()));
        self
    }

    /// 带上管着数的那一格：是 1 的编号接 `/one`。
    #[must_use]
    pub fn counted(self, name: &'static str, count: usize) -> Said {
        let mut said = self.with(name, count.to_string());
        if count == 1 {
            said.key.push_str("/one");
        }
        said
    }

    /// 禁言 `who` 多久：照能整除的最大的单位写（天、小时、分钟、秒），一天半写成 36 小时。
    pub fn muted(who: &str, seconds: u64) -> Said {
        let (key, count) = [
            ("muted-days", 86_400),
            ("muted-hours", 3_600),
            ("muted-minutes", 60),
        ]
        .into_iter()
        .find(|(_, unit)| seconds.is_multiple_of(*unit))
        .map_or(("muted-seconds", seconds), |(key, unit)| {
            (key, seconds / unit)
        });
        Said::new(key)
            .with("who", who)
            .counted("count", usize::try_from(count).unwrap_or(usize::MAX))
    }

    /// 照答模型的那一句 `name`、它的字段 `fields` 造（[`LINES`]）；`platform` 是 `{platform}` 换成的名字。不出这一句的、
    /// 少了要的那一格的是空的。
    pub(crate) fn of(name: &str, fields: &[(&str, &str)], platform: Option<&str>) -> Option<Said> {
        let (_, key, wanted, counts) = LINES.iter().find(|(answer, ..)| *answer == name)?;
        let mut said = Said::new(key);
        for wanted in *wanted {
            let value = match *wanted {
                "platform" => platform?,
                other => fields.iter().find(|(field, _)| *field == other)?.1,
            };
            said = match *counts == Some(*wanted) {
                true => said.counted(wanted, value.parse().unwrap_or(0)),
                false => said.with(wanted, value),
            };
        }
        Some(said)
    }

    /// 回应里 `human` 那一格：`{"key": "software/im/<名字>", "fields"?}`，没有字段的不写 `fields`。
    pub fn value(&self) -> Value {
        let mut human = json!({"key": format!("{PREFIX}/{}", self.key)});
        if !self.fields.is_empty() {
            let fields: Map<String, Value> = self
                .fields
                .iter()
                .map(|(name, value)| ((*name).to_string(), Value::from(value.as_str())))
                .collect();
            human["fields"] = Value::Object(fields);
        }
        human
    }

    /// 给工具结果 `result` 放上这一句（换掉原来的）；空的不动。
    pub fn put(said: Option<&Said>, result: &mut Value) {
        if let Some(said) = said {
            result["human"] = said.value();
        }
    }
}

#[cfg(test)]
mod tests;

//! 发言排行（施工 I-20，照旧版 `get_real_chat_activity_ranking`；2026-10-21 项目主人定要做；施工 I-183 下下从 OneBot 驱动挪来，
//! `qq_activity_ranking`、`tg_activity_ranking` 同用）：`<平台>_activity_ranking {days?, limit?}`，只给群。几天、列几个认好，交给 im 照它自己按人数的条数排（`Effect::Ranking`）；名字照群成员的缓存，没有的写号。
//!
//! 答的（施工 I-301，12-06 群里问「最近 15 天每天多少条」她答不上、被追问又把两天前查的对的数认成记错了）：先说是哪几天（按日历天、
//! 算上今天到现在，记录晚于开头的从有记录那天起）、全群合计几条几个人，再一天一天的条数，最后才是前几名。

use serde_json::Value;

use crate::chat::To;
use crate::toolset::{Answers, Call, Effect, Planned};

use super::args::{bad_args, group_only, number};

/// 没写 `days` 的照几天。
const DAYS: u32 = 7;

/// 最多看几天：im 的按天统计留得到的（统计页一样看 30 天）。
const MOST_DAYS: u32 = 30;

/// 没写 `limit` 的列几个。
const LIMIT: usize = 10;

/// 最多列几个。
const MOST: usize = 50;

/// 读参数（纯逻辑）：`days` 是 1 到 30（`MOST_DAYS`，没写的 7），`limit` 是 1 到 50（`MOST`，没写的 10）。
///
/// # Errors
///
/// 写错的交回哪一个不对。
pub fn wanted(args: &Value) -> Result<(u32, usize), &'static str> {
    let days = match &args["days"] {
        Value::Null => DAYS,
        value => match number(value).and_then(|days| u32::try_from(days).ok()) {
            Some(days) if days <= MOST_DAYS => days,
            _ => return Err("days must be 1 to 30"),
        },
    };
    let limit = match &args["limit"] {
        Value::Null => LIMIT,
        value => match number(value).and_then(|limit| usize::try_from(limit).ok()) {
            Some(limit) if limit <= MOST => limit,
            _ => return Err("limit must be 1 to 50"),
        },
    };
    Ok((days, limit))
}

/// 一次调用（模块的说明）。
pub fn ranking(call: &Call) -> Planned {
    if !matches!(call.to, To::Group(_)) {
        return group_only(call);
    }
    match wanted(&call.args) {
        Ok((days, limit)) => Planned::Host(Effect::Ranking { days, limit }),
        Err(detail) => bad_args(call, detail),
    }
}

/// 数到的（纯逻辑，宿主照 im 的按天统计填）：`daily` 是看的那几天每天几条（`YYYY-MM-DD`，早的在前，最后一天是今天），`ranked` 是
/// 每个人（号、缓存着的名字）几条，多的在前。
pub struct Counted<'a> {
    /// 每天几条。
    pub daily: &'a [(String, u64)],
    /// 每个人几条。
    pub ranked: &'a [(String, Option<String>, u64)],
}

/// 照数到的答（模块的说明）：一条都没有的答 `no-activity`（`days` 是要看的几天）；有的答 `activity`，前几名列 `limit` 个。
pub fn answered(answers: &Answers, days: u32, counted: &Counted<'_>, limit: usize) -> Value {
    let (Some((from, _)), Some((to, _))) = (counted.daily.first(), counted.daily.last()) else {
        return answers.say("no-activity", &[("days", &days.to_string())], false);
    };
    if counted.ranked.is_empty() {
        return answers.say("no-activity", &[("days", &days.to_string())], false);
    }
    let total: u64 = counted.ranked.iter().map(|(_, _, count)| count).sum();
    let daily: Vec<String> = counted
        .daily
        .iter()
        .map(|(date, count)| format!("{} {count}", date.get(5..).unwrap_or(date)))
        .collect();
    let list: Vec<String> = counted
        .ranked
        .iter()
        .take(limit)
        .enumerate()
        .map(|(place, (number, name, count))| match name {
            Some(name) => format!("{}. {name} ({number}): {count}", place + 1),
            None => format!("{}. {number}: {count}", place + 1),
        })
        .collect();
    answers.say(
        "activity",
        &[
            ("from", from),
            ("to", to),
            ("total", &total.to_string()),
            ("people", &counted.ranked.len().to_string()),
            ("daily", &daily.join(", ")),
            ("count", &list.len().to_string()),
            ("list", &list.join("; ")),
        ],
        false,
    )
}

#[cfg(test)]
mod tests;

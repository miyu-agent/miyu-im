//! 群黑名单（施工 I-357，2026-12-23 项目主人定：踢人时拉黑的要能解开）：`qq_unblock {users?, query?, page?}`，只给群，归群管理：插件在这个群开着、她是
//! 管理员才做。黑名单是 QQ 自己存的那一份（`qq_kick` 带 `block` 踢走的、别的管理员踢黑的都在里面）。
//!
//! - 没写 `users` 的列出来，一页 [`SHOWN`] 个，还有的说下一页是第几页（`page`）；`query` 写了的只列名字或者号里含着它的（施工 I-360）。
//! - `users`、`query` 都写了的不做：分不清是要找人还是要放人，放错了收不回来。
//! - 写了的移出去，之后他们能重新申请加群，不会自动回到群里。动手前先取一遍名单：不在里面的不做（`not-blocked`），昵称也从里面来
//!   （人不在群里，群成员的缓存里没有）。QQ 说没移成的答 `failed`。
//!
//! 用的是 SnowLuma 加的两个动作 [`LIST`]、[`DELETE`]，OneBot 标准里没有；没有这两个动作的实现回失败，照它的原话答。

use std::collections::HashMap;

use miyu_im::chat::{CallError, Id, Link, To};
use miyu_im::toolset::common::mention::MOST;
use miyu_im::toolset::{Call, NAME, Planned, clean};
use serde_json::{Value, json};

use super::acting::{Undone, undone};
use super::args::{bad_args, group_only, optional_text, qq_numbers};
use super::finding::{Sought, page, turned};
use super::moderate;
use crate::admin;

/// 取群黑名单的动作：`{group_id, start}`，回 `{members: [{user_id, nickname}], next_start}`。
const LIST: &str = "get_group_blacklist";

/// 移出群黑名单的动作：`{group_id, user_id: [号]}`，回 `{failed: [没移成的号]}`；一个都没移成的回失败。
const DELETE: &str = "delete_group_blacklist";

/// 最多翻几页（一页最多 500 个）：平台的「下一页」不往前走也停得下来。
const PAGES: usize = 20;

/// 列出来一页写几个人。
const SHOWN: usize = 50;

/// `qq_unblock` 的一次调用（模块的说明）。
pub(super) fn unblock(call: Call) -> Planned {
    let To::Group(group) = call.to.clone() else {
        return group_only(&call);
    };
    if !call.plugins.contains(&admin::ID) {
        return Planned::Now(call.answers.say(moderate::ADMIN_OFF, &[], true));
    }
    let users = match &call.args["users"] {
        Value::Null => Vec::new(),
        users => match qq_numbers(users, MOST) {
            Some(users) => users,
            None => return bad_args(&call, "users must be 1 to 32 QQ numbers"),
        },
    };
    let sought = match optional_text(&call.args, "query", "query must be text") {
        Ok(query) => Sought::read(query),
        Err(bad) => return bad_args(&call, bad),
    };
    if sought.given() && !users.is_empty() {
        return bad_args(&call, "give query to look up or users to unblock, not both");
    }
    let page = match page(&call.args) {
        Ok(page) => page,
        Err(bad) => return bad_args(&call, bad),
    };
    Planned::later(async move {
        match done(&call, &group, &users, (&sought, page)).await {
            Ok(answer) => answer,
            Err(undone) => moderate::said(&call, &undone),
        }
    })
}

/// 列（找 `sought`、第 `page` 页）、移（模块的说明）。整次没做成的交回为什么。
async fn done(
    call: &Call,
    group: &Id,
    users: &[Id],
    (sought, page): (&Sought, usize),
) -> Result<Value, Undone> {
    let link = call.link.as_deref().ok_or(Undone("unreachable", None))?;
    match crate::onebot::fresh_member(link, group, &call.bot).await {
        Ok(Some(me)) if admin::ranked(me.rank) => {}
        Ok(_) => return Err(Undone(moderate::ADMIN_OFF, None)),
        Err(error) => return Err(undone(error)),
    }
    let blocked = blocked(link, group).await.map_err(undone)?;
    if users.is_empty() {
        return Ok(listed(call, blocked, sought, page));
    }
    let names: HashMap<&Id, &str> = blocked
        .iter()
        .map(|(user, name)| (user, name.as_str()))
        .collect();
    let wanted: Vec<&Id> = users
        .iter()
        .filter(|user| names.contains_key(user))
        .collect();
    let refused = if wanted.is_empty() {
        Vec::new()
    } else {
        let params = json!({"group_id": group, "user_id": wanted});
        numbers(&asked(link, DELETE, params).await.map_err(undone)?["failed"])
    };
    let mut outcomes = Vec::new();
    for user in users {
        let outcome = match names.get(user) {
            None => Err(Undone("not-blocked", None)),
            Some(_) if refused.contains(user) => {
                Err(Undone("failed", Some("not removed".to_string())))
            }
            Some(name) => {
                moderate::unblocked(call, group.clone(), user.clone(), name).await;
                Ok(())
            }
        };
        outcomes.push((user.clone(), outcome));
    }
    let named = |user: &Id| match names.get(user) {
        Some(name) => person(user, name),
        None => user.to_string(),
    };
    Ok(moderate::each(call, &outcomes, named, |user| {
        let who = named(user);
        let fields = [("who", who.as_str())];
        (
            call.answers.text("unblocked", &fields),
            call.answers.said("unblocked", &fields),
        )
    }))
}

/// 调 `action`，交回回应的 `data`。
async fn asked(link: &dyn Link, action: &str, params: Value) -> Result<Value, CallError> {
    let mut reply = link.raw(action, params).await?;
    match reply["status"] == "ok" {
        true => Ok(reply["data"].take()),
        false => Err(crate::onebot::failed(&reply)),
    }
}

/// 群 `group` 的黑名单：号、昵称（洗过，没有的是空的），一页一页取全。
async fn blocked(link: &dyn Link, group: &Id) -> Result<Vec<(Id, String)>, CallError> {
    let mut all: Vec<(Id, String)> = Vec::new();
    let mut start = 0;
    for _ in 0..PAGES {
        let page = asked(link, LIST, json!({"group_id": group, "start": start})).await?;
        let (members, next) = read(&page);
        if members.is_empty() {
            break;
        }
        all.extend(members);
        if next <= start {
            break;
        }
        start = next;
    }
    Ok(all)
}

/// 读一页（纯逻辑）：这一页的人、下一页从哪开始。号读不出的不要。
fn read(page: &Value) -> (Vec<(Id, String)>, i64) {
    let members = page["members"].as_array().map_or(&[][..], Vec::as_slice);
    let members = members
        .iter()
        .filter_map(|one| {
            let user = one["user_id"].as_i64().filter(|user| *user > 0)?;
            let name = one["nickname"].as_str().and_then(|name| clean(name, NAME));
            Some((Id::from(user), name.unwrap_or_default()))
        })
        .collect();
    (members, page["next_start"].as_i64().unwrap_or_default())
}

/// 一串号；不是号的不要。
fn numbers(list: &Value) -> Vec<Id> {
    let list = list.as_array().map_or(&[][..], Vec::as_slice);
    list.iter()
        .filter_map(Value::as_i64)
        .map(Id::from)
        .collect()
}

/// 一个人怎么写：`小明 (40001)`，没有昵称的写号。
fn person(user: &Id, name: &str) -> String {
    match name {
        "" => user.to_string(),
        name => format!("{name} ({user})"),
    }
}

/// 列出来答的那一句：名单 `blocked` 里要找的 `sought`，第 `page` 页。
fn listed(call: &Call, mut blocked: Vec<(Id, String)>, sought: &Sought, page: usize) -> Value {
    let (some, none) = match sought.given() {
        true => ("blocked-match", "no-blocked-match"),
        false => ("blocked", "no-blocked"),
    };
    blocked.retain(|(user, name)| sought.hits(user, name));
    if blocked.is_empty() {
        return call.answers.say(none, &[], false);
    }
    let page = match turned(&blocked, page, SHOWN) {
        Ok(page) => page,
        Err(detail) => return call.answers.say("bad-args", &[("detail", &detail)], true),
    };
    let list: Vec<String> = page
        .items
        .iter()
        .map(|(user, name)| person(user, name))
        .collect();
    let (shown, total) = (page.shown(), blocked.len().to_string());
    let fields = [
        ("shown", shown.as_str()),
        ("total", &total),
        ("list", &list.join("; ")),
    ];
    let head = call.answers.text(some, &fields);
    let text = format!("{}\n{}", head.trim_end(), page.more(call));
    let said = call.answers.said(some, &fields);
    call.answers.result(text, false, said.as_ref())
}

#[cfg(test)]
mod tests;

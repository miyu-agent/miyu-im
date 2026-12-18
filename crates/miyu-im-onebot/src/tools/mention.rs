//! @ 指定的人（施工 O-55，`onebot.md` 第一条「@ 指定的人」，2026-10-17 项目主人定，照旧版的 `qq_mention_users`；施工 T-4 从宿主挪进
//! 驱动）：群里她调 `qq_mention {users?, all?}`，支持 @ 群成员与 @ 全体成员（施工 I-350，`all: true` 或 `users` 里写 `"all"`）。
//! 成员号先看 im 交来的这个群缓存着的名字，有没缓存的就取一次群成员表（`get_group_member_list`，施工 I-17 照旧版：以前一个个问，
//! 一个问不到后面的全当不是成员）。都是的交回「@ 这几个号」（im 记在这条线这一轮，她的下一句话第一段前面 @ 他们；@ 全体排在最前，
//! OneBot 发成 `{"type":"at","data":{"qq":"all"}}`）；有不是的整次不记，答哪几个不是（同旧版）。号写错或两者都没给的答写错了
//! （施工 I-17），私聊里调到的答只给群。

use std::collections::HashMap;

use serde_json::Value;

use miyu_im::chat::{Id, To};
use miyu_im::toolset::common::args::id;
use miyu_im::toolset::common::mention::{MOST, named};
use miyu_im::toolset::{Call, Done, Effect, Planned};

use super::args::{bad_args, group_only};
use super::lookup::{said, undone};

/// OneBot v11 的 @ 全体成员标识（`{"type":"at","data":{"qq":"all"}}`）：宿主照它认这一句 @ 了全体（施工 I-355）。
const ALL: &str = miyu_im::chat::MENTION_ALL;

/// 参数写错时的提示。
const BAD_USERS: &str = "users must be 1 to 32 QQ numbers, or set all to true";

/// 读出来的 @ 目标：是否 @ 全体成员，以及要 @ 的群成员号（去重、照先后）。
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Targets {
    /// 是否 @ 全体成员。
    pub(crate) all: bool,
    /// 要 @ 的群成员 QQ 号。
    pub(crate) users: Vec<Id>,
}

/// 读参数 `args`（纯逻辑）：`all` 为可选布尔；`users` 为可选列表（写成数组的 JSON 字也认），每一项是正整数 QQ 号或 `"all"`，
/// 去重、照先后，QQ 号最多 [`MOST`] 个。至少要指定 `all: true` 或 1 个成员号。
pub(crate) fn targets(args: &Value) -> Result<Targets, &'static str> {
    let mut all = match &args["all"] {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        _ => return Err("all must be a boolean"),
    };
    let mut users = Vec::new();
    if !args["users"].is_null() {
        let parsed;
        let list = match &args["users"] {
            Value::Array(list) => list,
            Value::String(text) => {
                parsed = serde_json::from_str::<Value>(text.trim()).map_err(|_| BAD_USERS)?;
                parsed.as_array().ok_or(BAD_USERS)?
            }
            _ => return Err(BAD_USERS),
        };
        for one in list {
            if one
                .as_str()
                .is_some_and(|text| text.trim().eq_ignore_ascii_case(ALL))
            {
                all = true;
                continue;
            }
            let one = id(one).ok_or(BAD_USERS)?;
            if !users.contains(&one) {
                users.push(one);
            }
        }
        if users.len() > MOST {
            return Err(BAD_USERS);
        }
    }
    if !all && users.is_empty() {
        return Err(BAD_USERS);
    }
    Ok(Targets { all, users })
}

/// `mention` 的一次调用（模块的说明）。
pub(super) fn mention(call: Call) -> Planned {
    let To::Group(group) = call.to.clone() else {
        return group_only(&call);
    };
    let targets = match targets(&call.args) {
        Ok(targets) => targets,
        Err(detail) => return bad_args(&call, detail),
    };
    Planned::Later(Box::pin(async move {
        let mut names = Vec::new();
        let mut mentions = Vec::new();
        if targets.all {
            names.push(ALL.to_string());
            mentions.push(Id::new(ALL).expect("all 是合法的号"));
        }
        if !targets.users.is_empty() {
            let listed = match listed(&call, group, &targets.users).await {
                Ok(listed) => listed,
                Err(error) => return Done::from(said(&call, undone(error))),
            };
            let (member_names, strangers) = named(&targets.users, &call.names, &listed);
            if !strangers.is_empty() {
                let who = strangers.join(", ");
                return Done::from(call.answers.say("not-members", &[("who", &who)], true));
            }
            names.extend(member_names);
            mentions.extend(targets.users);
        }
        let who = names.join(", ");
        Done {
            answer: call.answers.say("mentioned", &[("who", &who)], false),
            effect: Some(Effect::Mention(mentions)),
        }
    }))
}

/// 这个群的成员表（号 → 名字，没洗）：`users` 都在缓存里的不用取，是空的。
async fn listed(
    call: &Call,
    group: Id,
    users: &[Id],
) -> Result<HashMap<Id, Option<String>>, miyu_im::chat::CallError> {
    if users.iter().all(|user| call.names.contains_key(user)) {
        return Ok(HashMap::new());
    }
    let Some(link) = &call.link else {
        return Err(miyu_im::chat::CallError::Closed);
    };
    let members = link.members(&group).await?;
    Ok(members
        .into_iter()
        .map(|member| (member.user, member.name))
        .collect())
}

#[cfg(test)]
mod tests;

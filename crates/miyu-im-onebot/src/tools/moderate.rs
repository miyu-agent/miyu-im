//! 禁言、踢人归群管理（施工 Q-1、Q-2，设计 02 第四节）：对谁做照 `target`（`acting` 认好交过来），这里是群管理加的那几样：插件在这个
//! 群开着、秒数照设置的最短最长（[`checked`]），要做之前问她在这个群的身份（`admin::admin_here`，现问），做成了记进管理记录
//! （[`recorded`]，记录开关关了的不记；AI 自己做的不另给会话记事实：工具结果已经在她的上下文里）。
//!
//! 施工 I-17（照旧版）：
//!
//! - 一次能管几个人（`users`，最多 32 个）：一个个做、一个个报，成了几个、哪些没成、为什么（[`answered`]）。
//! - 踢人不踢群主、管理员，NapCat 回失败时核实人走没走（`kick`）。
//!
//! 施工 I-97（项目主人 11-02）：禁言、解禁、踢人动手之前都先现问对方（`target`）：不在群里的不做，群主谁都动不了，管理员只有她是群主
//! 时动得了。QQ 照 OneBot 收得下禁言管理员的请求、实际没成，不先查她会以为禁上了。
//!
//! 施工 I-20（2026-10-21 项目主人定）：踢人不要二次确认；管理记录不记谁让她做的，只有一个备注（`reason`）。
//!
use miyu_im::chat::{Id, Rank};
use serde_json::Value;

use miyu_im::toolset::{Call, NAME, Planned, Said, clean, duration};

use super::acting::{Act, Undone, undone};
use crate::admin::{self, records};

mod kick;
mod target;

/// 群管理在这个群没生效（插件关着、她不是管理员）答的那一句（施工 Q-1）。
pub(super) const ADMIN_OFF: &str = "admin-off";

/// 理由最多记几个字符（她给的一句话）。
pub(super) const REASON: usize = 200;

/// 禁言、踢人当场挡下的：插件在这个群没开着的答 `admin-off`，禁言秒数不在设置的最短、最长中间的答 `bad-seconds`（解禁不管）。别的
/// 动作、过了的是空的。
pub(super) fn checked(call: &Call, act: &Act) -> Option<Value> {
    if !matches!(act, Act::Mute { .. } | Act::Kick { .. }) {
        return None;
    }
    if !call.plugins.contains(&admin::ID) {
        return Some(call.answers.say(ADMIN_OFF, &[], true));
    }
    let (min, max) = admin::mute_range(&call.config);
    match act {
        Act::Mute { seconds, .. } if *seconds != 0 && !(min..=max).contains(seconds) => {
            Some(bad_seconds(call))
        }
        _ => None,
    }
}

/// 秒数写错、出了范围答的那一句：带设置的最短、最长（施工 Q-1）。
pub(super) fn bad_seconds(call: &Call) -> Value {
    let (min, max) = admin::mute_range(&call.config);
    let (min, max) = (duration(min), duration(max));
    call.answers
        .say("bad-seconds", &[("min", &min), ("max", &max)], true)
}

/// 禁言、踢人（`act` 已经认好目标）：当场挡下的当场答，别的交给 im 等着办（模块的说明）。
pub(super) fn moderated(call: Call, act: Act) -> Planned {
    if let Some(answer) = checked(&call, &act) {
        return Planned::Now(answer);
    }
    Planned::later(async move { done(&call, &act).await })
}

/// 办：她是管理员才做；群友叫的踢人先要确认；一个个做，成了的记进管理记录。
async fn done(call: &Call, act: &Act) -> Value {
    let Some(link) = &call.link else {
        return call.answers.say("unreachable", &[], true);
    };
    let (group, users) = match act {
        Act::Mute { group, users, .. } | Act::Kick { group, users, .. } => (group.clone(), users),
        _ => return call.answers.say("unreachable", &[], true),
    };
    // 她在这个群里不是管理员、群主的，群管理不生效（施工 Q-1）：问不到身份的照问不到答。是不是群主另记下（施工 I-97：群主动得了
    // 管理员）。
    let owner = match crate::onebot::fresh_member(link.as_ref(), &group, &call.bot).await {
        Ok(Some(me)) if admin::ranked(me.rank) => me.rank == Some(Rank::Owner),
        Ok(_) => return call.answers.say(ADMIN_OFF, &[], true),
        Err(error) => return said(call, &undone(error)),
    };
    let mut outcomes = Vec::new();
    for user in users {
        let reachable = target::reachable(link.as_ref(), (&group, user), owner).await;
        let outcome = match (act, reachable) {
            (_, Err(undone)) => Err(undone),
            (Act::Mute { seconds, .. }, Ok(())) => {
                link.mute(&group, user, *seconds).await.map_err(undone)
            }
            (Act::Kick { block, .. }, Ok(())) => {
                kick::kick(link.as_ref(), group.clone(), user.clone(), *block).await
            }
            _ => Err(Undone("unreachable", None)),
        };
        if outcome.is_ok() {
            recorded(call, act, user.clone()).await;
        }
        outcomes.push((user.clone(), outcome));
    }
    answered(call, act, &outcomes)
}

/// 一个人：这个群缓存着的名字，没有的写号。
fn who(call: &Call, user: Id) -> String {
    call.names
        .get(&user)
        .cloned()
        .unwrap_or_else(|| user.to_string())
}

/// 对 `user` 做 `act` 成了说的那一句。
fn success(call: &Call, act: &Act, user: Id) -> String {
    let who = who(call, user);
    match act {
        Act::Mute { seconds: 0, .. } => call.answers.text("unmuted", &[("who", &who)]),
        Act::Mute { seconds, .. } => call
            .answers
            .text("muted", &[("who", &who), ("duration", &duration(*seconds))]),
        Act::Kick { block: true, .. } => call.answers.text("kicked-blocked", &[("who", &who)]),
        _ => call.answers.text("kicked", &[("who", &who)]),
    }
}

/// 对 `user` 做 `act` 成了给人看的那一句（施工 I-344）：禁言的时长照能整除的单位写，不用答模型的 `1h 30m`。
fn success_said(call: &Call, act: &Act, user: Id) -> Said {
    let who = who(call, user);
    match act {
        Act::Mute { seconds: 0, .. } => Said::new("unmuted").with("who", who),
        Act::Mute { seconds, .. } => Said::muted(&who, *seconds),
        Act::Kick { block: true, .. } => Said::new("kicked-blocked").with("who", who),
        _ => Said::new("kicked").with("who", who),
    }
}

/// 没做成给人看的那一句（施工 I-344）：同 [`undone_text`] 的字段。
fn undone_said(call: &Call, who: &str, Undone(why, detail): &Undone) -> Option<Said> {
    let detail = detail.as_deref().unwrap_or_default();
    call.answers.said(why, &[("who", who), ("detail", detail)])
}

/// 没做成说的那一句的字：带对谁（`who` 是空的：整次没做）、平台说的原因。
fn undone_text(call: &Call, who: &str, Undone(why, detail): &Undone) -> String {
    let detail = detail.as_deref().unwrap_or_default();
    call.answers.text(why, &[("who", who), ("detail", detail)])
}

/// 整次没做成答的那一句。
pub(super) fn said(call: &Call, undone: &Undone) -> Value {
    let human = undone_said(call, "", undone);
    call.answers
        .result(undone_text(call, "", undone), true, human.as_ref())
}

/// 禁言、踢人答的那一句（[`each`]）：人照这个群缓存着的名字写。
fn answered(call: &Call, act: &Act, outcomes: &[(Id, Result<(), Undone>)]) -> Value {
    each(
        call,
        outcomes,
        |user| who(call, user.clone()),
        |user| {
            let said = success_said(call, act, user.clone());
            (success(call, act, user.clone()), Some(said))
        },
    )
}

/// 对几个人做完答的那一句（施工 I-17；I-357 起移出黑名单同用）：一个人的照原来的一句；几个人的头一行是成了几个，一人一行接在后面
/// （成了的照 `success` 给的模型看的、人看的两句，没成的那一句里没写是谁的前面写上 `who`）。都没成的算出错。
pub(super) fn each(
    call: &Call,
    outcomes: &[(Id, Result<(), Undone>)],
    who: impl Fn(&Id) -> String,
    success: impl Fn(&Id) -> (String, Option<Said>),
) -> Value {
    if let [(user, outcome)] = outcomes {
        return match outcome {
            Ok(()) => {
                let (text, said) = success(user);
                call.answers.result(text, false, said.as_ref())
            }
            Err(undone) => call.answers.result(
                undone_text(call, &who(user), undone),
                true,
                undone_said(call, &who(user), undone).as_ref(),
            ),
        };
    }
    let lines: Vec<String> = outcomes
        .iter()
        .map(|(user, outcome)| {
            let line = match outcome {
                Ok(()) => success(user).0,
                Err(undone) => {
                    let who = who(user);
                    let sentence = undone_text(call, &who, undone);
                    match sentence.contains(&who) {
                        true => sentence,
                        false => format!("{who}: {sentence}"),
                    }
                }
            };
            line.trim_end().to_string()
        })
        .collect();
    let done = outcomes
        .iter()
        .filter(|(_, outcome)| outcome.is_ok())
        .count();
    let (done_count, total) = (done.to_string(), outcomes.len().to_string());
    let head = call
        .answers
        .text("batch", &[("done", &done_count), ("total", &total)]);
    let said = call
        .answers
        .said("batch", &[("done", &done_count), ("total", &total)]);
    // 模板换字会把字段里的换行转义掉：一行一个接在头一行后面（同查管理记录）。
    call.answers.result(
        format!("{}\n{}\n", head.trim_end(), lines.join("\n")),
        done == 0,
        said.as_ref(),
    )
}

/// 对 `user` 做成了的禁言、解禁、踢人记进这个群的管理记录（施工 Q-2）：对谁、那时叫什么、她给的理由、谁让她做的（施工 I-17）；记录
/// 开关关了的不记。
async fn recorded(call: &Call, act: &Act, user: Id) {
    let (group, action, seconds, block) = match act.clone() {
        Act::Mute {
            group, seconds: 0, ..
        } => (group, records::Action::Unmute, None, false),
        Act::Mute { group, seconds, .. } => (group, records::Action::Mute, Some(seconds), false),
        Act::Kick { group, block, .. } => (group, records::Action::Kick, None, block),
        _ => return,
    };
    let name = call.names.get(&user).and_then(|name| clean(name, NAME));
    kept(call, group, (user, name), (action, seconds, block)).await;
}

/// 移出群黑名单的 `user`（昵称 `name`，没有的是空的）记进这个群 `group` 的管理记录（施工 I-357）。
pub(super) async fn unblocked(call: &Call, group: Id, user: Id, name: &str) {
    let name = Some(name.to_string()).filter(|name| !name.is_empty());
    let what = (records::Action::Unblock, None, false);
    kept(call, group, (user, name), what).await;
}

/// 记一条 AI 做的：对谁（号、名字）、做了什么（动作、几秒、拉没拉黑）、她给的理由。记录开关关了的不记。
async fn kept(
    call: &Call,
    group: Id,
    (user, name): (Id, Option<String>),
    (action, seconds, block): (records::Action, Option<u64>, bool),
) {
    if !admin::recording(&call.config) {
        return;
    }
    let record = records::Record {
        at: records::now(),
        action,
        user,
        name,
        by: records::By::Ai,
        seconds,
        reason: call.args["reason"]
            .as_str()
            .and_then(|reason| clean(reason.trim(), REASON)),
        block,
        verdict: None,
        comment: None,
    };
    records::append(call.store.clone(), group, record, admin::keep(&call.config)).await;
}

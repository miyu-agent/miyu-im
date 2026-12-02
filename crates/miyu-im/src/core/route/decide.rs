//! 判一条群消息（施工 O-23，`onebot.md` 第一条「群里怎么叫她」第 5、6、10、11、14 条）：过进站链（`Chain::builtin`），放行的
//! 算加值项（`conditions`），照线路规程留下算数的条件（`discipline`，O-23 下）、看顶替（`supersede`，O-23 下）、定走哪条路，
//! 得出结论。纯逻辑：要的都由调的一方从场所规则、投影、桥内存里在判的、这一条填好交进来（`called.rs`）。判断写成
//! `ext.im.chat.decided` 的 `body` 在 `body.rs`。
//!
//! 要问判官的结论是 [`Conclusion::Judge`]：判官回来、算完分才知道回不回（`judged.rs`）。额度满了的这段时间不问判官
//! （第 14 条），要问判官的只记下。只有主线，不分派（「施工时定的」第 74 条）。

use miyu_chat::{
    Chain, Chatty, Clock, Conditions, Ctx, Facts, Inbound, Kind, Mode, Outcome, Pending, Reply,
    Route, Standing, Supersede, VenueKind, Verdict, conditions, quota_full, rate_full, supersede,
};

use miyu_client::ids::ExternalId;

use super::discipline::Discipline;
use crate::core::hooks::Steered;

/// 判一条要的。
pub(super) struct Case<'a> {
    /// 这条消息的平台事实：发的人、他是谁、是不是冲她来的都在 `said` 里，进站链也照它。
    pub(super) facts: Facts,
    /// 正文：交给核心的那一份，违规关键词查它。
    pub(super) text: String,
    /// 这个群此刻的情形：规则的限流、睡眠、能不能叫她，投影的回合和提示。
    pub(super) ctx: Ctx,
    /// 她在这个群最近的回复（投影）。
    pub(super) replies: &'a [Reply],
    /// 她这时正在为谁跑一轮（投影，跟进，施工 I-21）。
    pub(super) serving: &'a [ExternalId],
    /// 此刻。
    pub(super) clock: Clock,
    /// 这个群的参数。
    pub(super) chatty: &'a Chatty,
    /// 这个群的线路规程（O-23 下）。
    pub(super) discipline: Discipline,
    /// 这个群还没回完的（O-23 下）：投影里判过要回、她还没回完的，桥内存里在判的。
    pub(super) pendings: &'a [Pending],
    /// 顶替窗口，毫秒（这个群的 `Params::supersede_window`）。
    pub(super) window: i64,
}

/// 结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Conclusion {
    /// 回：开一轮。
    Reply,
    /// 只记下：限流满了冲她来的也是（施工 O-47：不回提示）。
    Record,
    /// 问判官：打分，或者只查违规。回不回等判官回来、算完分。
    Judge(Mode),
}

/// 一次判断。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Decision {
    /// 判的是哪几条：序号，照先后。顶替重判的是那几条，别的只有这一条。
    pub(super) msgs: Vec<u64>,
    /// 进站链的判定。
    pub(super) verdict: Verdict,
    /// 放行了的：线路规程、条件、顶替、走的路。
    pub(super) passed: Option<Passed>,
    /// 结论。
    pub(super) conclusion: Conclusion,
    /// 进站挂接点改了结论的（施工 O-43 中，`steering`）：意见和给出它的包；没改的是空的。
    pub(super) steered: Option<Steered>,
}

impl Decision {
    /// 开这一轮时担保「直接叫她」（核心 SEC-9 的 `session.respond` `direct`，施工 I-286）：没问判官就定了回、发的人
    /// `standing` 是终端管理员或白名单成员、条件里有冲她来的（@ 她、以触发词开头）。戳一戳、续聊、判官判出来的都不算；
    /// 群主、群管理员不算（`standing` 不看平台上的角色）。
    pub(super) fn direct(&self, standing: Standing) -> bool {
        self.conclusion == Conclusion::Reply
            && matches!(standing, Standing::Admin | Standing::Whitelisted)
            && self.passed.as_ref().is_some_and(|passed| {
                passed
                    .conditions
                    .hits
                    .iter()
                    .any(|hit| hit.kind == Kind::Direct)
            })
    }
}

/// 放行了的一条怎么走的。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Passed {
    /// 线路规程。
    pub(super) discipline: Discipline,
    /// 算数的条件：顶替了的是合起来的。
    pub(super) conditions: Conditions,
    /// 顶替。
    pub(super) supersede: Supersede,
    /// 走的路：接过去的是 `Commit`。
    pub(super) route: Route,
    /// 要问判官、额度满了没问（第 14 条）。
    pub(super) rate_full: bool,
    /// 要问判官、会话的使用限制满了没问（设计 08，施工 I-135）：限流也满了的照限流记。
    pub(super) quota_full: bool,
}

/// 判一条（「群里怎么叫她」第 5、6、10、11、14 条）：进站链只记下的只记下（限流满了的也是，施工 O-47）；放行的照线路规程留下条件、看顶替：
/// 接过去的回，别的照线路规程走路：`Record` 只记下，`Commit` 回，`Judge`、`ModerationOnly` 问判官（额度满了的只记下）。
pub(super) fn decide(case: &Case<'_>) -> Decision {
    let own = case.facts.msg.get();
    let inbound = Inbound {
        kind: VenueKind::Group,
        said: case.facts.said.clone(),
        text: case.text.clone(),
    };
    let verdict = Chain::builtin().judge(&inbound, &case.ctx, case.clock);
    let (passed, conclusion, msgs) = match verdict.outcome {
        Outcome::RecordOnly(_) => (None, Conclusion::Record, vec![own]),
        Outcome::Pass => {
            let (passed, msgs) = pass(case, &verdict);
            let conclusion = match passed.route {
                Route::Commit => Conclusion::Reply,
                Route::Record => Conclusion::Record,
                _ if passed.rate_full || passed.quota_full => Conclusion::Record,
                Route::Judge => Conclusion::Judge(Mode::Reply),
                Route::ModerationOnly => Conclusion::Judge(Mode::ModerationOnly),
            };
            (Some(passed), conclusion, msgs)
        }
    };
    Decision {
        msgs,
        verdict,
        passed,
        conclusion,
        steered: None,
    }
}

/// 放行了的一条：算条件、照线路规程留下、看顶替、走路；交回怎么走的和判的是哪几条。
fn pass(case: &Case<'_>, verdict: &Verdict) -> (Passed, Vec<u64>) {
    let discipline = case.discipline;
    let found = conditions(
        &case.facts,
        &verdict.flags,
        (case.replies, case.serving),
        case.clock,
        case.chatty,
    );
    // 额度满了的这段时间不问判官（18 第六节），哪种规程都照它。
    let full = rate_full(&case.ctx, case.clock);
    let quota = quota_full(&case.ctx);
    let own = discipline.keep(found);
    let superseded = match discipline.supersedes() {
        true => supersede(&case.facts, &own, case.pendings, case.clock, case.window),
        false => Supersede::None,
    };
    let said = (&case.facts.said, case.chatty);
    let media_only = case.facts.media_only;
    let (conditions, route, msgs) = match &superseded {
        Supersede::None => {
            let route = discipline.route(&own, said, media_only);
            (own, route, vec![case.facts.msg.get()])
        }
        Supersede::Inherit { conditions, .. } => (
            conditions.clone(),
            Route::Commit,
            vec![case.facts.msg.get()],
        ),
        Supersede::Rejudge {
            msgs, conditions, ..
        } => {
            let route = discipline.route(conditions, said, media_only);
            let msgs = msgs.iter().map(|msg| msg.get()).collect();
            (conditions.clone(), route, msgs)
        }
    };
    let asks = matches!(route, Route::Judge | Route::ModerationOnly);
    let rate_full = full && asks;
    let quota_full = quota && asks && !rate_full;
    let passed = Passed {
        discipline,
        conditions,
        supersede: superseded,
        route,
        rate_full,
        quota_full,
    };
    (passed, msgs)
}

#[cfg(test)]
mod direct_tests;
#[cfg(test)]
mod follow_tests;
#[cfg(test)]
pub(super) mod tests;

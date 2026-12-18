//! 出站（施工 O-25 上，`onebot.md` 第一条「群里怎么叫她」第 9 条、「怎么走」第 10 条）：她的一条话过群聊内核的出站链
//! （`chat.md` 第五条：清理、去末尾句号、去重、引用和 @），过了的照 `split` 拆段（施工 O-47 起不转纯文本），交出几段和第一段带的引用、@；
//! 开着「模拟真人一条分多条发送」的照 `bubbles` 照真人的样子拆，每段带离前一段停多久（施工 I-26）。纯逻辑：
//! 此刻、参数、这一轮发出去的都由调的一方交进来。
//!
//! - 群里的情形照投影（`projection` 的 [`Speaking`]）：本来想要引用她回的那一条、@ 发它的人；那之后别人说了几条、过了多久、
//!   群里最后一条是不是她的；这一轮入队了的（O-25 中）。
//! - 私聊的两样都是假；这一轮发出去的照桥自己入队了的那几段（[`Spoken`]，入队记成了就记上，内存里一个会话一份，换回合就清，
//!   桥重启就丢）：私聊的订阅不补从前的，照日志算不了（「施工时定的」第 113 条，O-25 中改成入队时记）。

use std::time::Duration;

use miyu_chat::{
    Out, OutChain, OutCtx, OutWhy, Outbound, Outgoing, Sent, Since, Target, bubbles, split,
};
use miyu_client::time::Timestamp;

use super::projection::{Aim, Speaking};
use crate::chat::Lead;

/// 过了链、要发的一句。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Passed {
    /// 照先后的几段：拆好了的，没有空的。
    pub(super) pieces: Vec<String>,
    /// 照真人的样子拆了的（施工 I-26）：每段离前一段停多久，和 `pieces` 一样长，第一段是零；没这么拆的是空的。
    pub(super) pauses: Vec<Duration>,
    /// 照真人的样子发的（施工 I-49）：第一段想加打要多久，这个会话前面还有没发完的时候第一段照它等；没开的是零。
    pub(super) typed: Duration,
    /// 只照长度上限拆的几段（不照真人的样子拆）：这一句 @ 全体成员的照它发（施工 I-355，12-18 项目主人：@ 全体问一句，被拆成
    /// 「@全体 问一下」和光秃秃的后半句）。没照真人拆的和 `pieces` 一样。
    pub(super) whole: Vec<String>,
    /// 过了链的全文（拆以前）：判长文、画成图照它（施工 O-59 上）。
    pub(super) text: String,
    /// 第一段前面带的引用和 @。
    pub(super) lead: Lead,
    /// 群里的：本来想要的引用、@ 和她回的那一条（施工 I-64）。交给 NapCat 的那一刻照那时群里的样子再定第一段带不带
    /// （[`relead`]）；私聊、本来就不想带的是空的。
    pub(super) aimed: Option<Aimed>,
}

/// 本来想要的引用、@ 和她回的那一条（施工 I-64）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Aimed {
    /// 她回的那一条。
    pub(super) aim: Aim,
    /// 本来想要的。
    pub(super) want: Target,
}

/// 照这一刻群里的动静（她回的那一条以后别人说了几条 `others`、群里最后一条是不是她的 `last_is_own`、此刻 `now`）和这个群
/// 此刻的参数 `outbound`，重定 `aimed` 带不带引用、@，填进 `lead`（施工 I-64：打字停顿、排队那几秒里群里又来了话、她前一句
/// 先发了出去，写好那一刻定的不准了）。`lead` 里她用 `mention` 指定的 `more` 不动。交回实际带的。
pub(super) fn relead(
    aimed: &Aimed,
    (others, last_is_own, now): (u64, bool, Timestamp),
    outbound: &Outbound,
    lead: &mut Lead,
) -> Target {
    let since = Since {
        others,
        elapsed: now.unix_millis() - aimed.aim.at.unix_millis(),
        last_is_own,
    };
    let target = miyu_chat::aimed(aimed.want, &since, outbound);
    // 拍一拍的编号平台上没有，引用它的话 NapCat 可能整条不发（施工 I-248）。
    lead.reply = aimed
        .aim
        .msg
        .clone()
        .filter(|msg| target.quote && !crate::chat::is_poke(msg));
    lead.at = number(&aimed.aim).filter(|_| target.mention);
    target
}

/// 她这一句自己 @ 了人（`mention` 工具，施工 O-55）、没自己挑引用：@ 的只有她回的那一个人的，照常自动引用，不再自动 @（她已经
/// @ 了，施工 I-174，项目主人 11-07：她自己 @ 以后智能引用全没了）。交回改过的；@ 了别人的、几个人的交回空的，这一句照 I-45
/// 不自动引用、不自动 @（自动引用的那一条和她 @ 的人会对不上）。
pub(super) fn kept_for_own_mention(aimed: &Aimed, users: &[String]) -> Option<Aimed> {
    let only = match users {
        [only] => only,
        _ => return None,
    };
    (number(&aimed.aim).as_deref() == Some(only.as_str())).then(|| Aimed {
        want: Target {
            mention: false,
            ..aimed.want
        },
        aim: aimed.aim.clone(),
    })
}

/// 她的一句 `text` 过出站链，情形是 `ctx`：丢了的交回为什么；过了的照 `split`（一段最多 `split_chars` 个字符，`0`
/// 不拆）拆段，实际要带的引用、@ 照她回的那一条 `aim` 填（第 9 条第 1 到 3 项）。参数开着模拟真人一条分多条发送的先照
/// `bubbles` 拆，拆出两段以上的照它（施工 I-26）。
pub(super) fn pass(
    text: &str,
    ctx: &OutCtx,
    aim: Option<&Aim>,
    split_chars: usize,
) -> Result<Passed, OutWhy> {
    // 模型多吐出来的下一轮（施工 I-214）：出站链的清理会去掉，这里记一行，好知道哪个模型又犯了。
    if let Some(kept) = miyu_chat::next_turn(text, ctx.outbound.turn_marks()) {
        tracing::warn!(target: crate::TARGET, kept, cut = text.len() - kept, "next turn cut");
    }
    let outgoing = Outgoing {
        text: text.to_string(),
        images: Vec::new(),
    };
    let (outgoing, target) = match OutChain::builtin().judge(outgoing, ctx) {
        Out::Send { outgoing, target } => (outgoing, target),
        Out::Drop(why) => return Err(why),
    };
    let lead = Lead {
        // 戳一戳的编号平台上没有，引用不了（施工 AUD-3，审计 #107：这里漏了，`relead` 那边有）。
        reply: aim
            .filter(|_| target.quote)
            .and_then(|aim| aim.msg.clone())
            .filter(|msg| !crate::chat::is_poke(msg)),
        at: aim.filter(|_| target.mention).and_then(number),
        more: Vec::new(),
        answers: aim.and_then(|aim| aim.msg.clone()),
    };
    let said = match ctx.outbound.humanlike() {
        true => bubbles(&outgoing.text, ctx.outbound.typing_speed()),
        false => Vec::new(),
    };
    // 消息间停顿关着的（施工 I-195，设计 12 第 4 条）：照样分条，一条接一条马上发，第一条也不照打字的工夫等。
    let pausing = ctx.outbound.pause();
    let typed = said
        .first()
        .filter(|_| pausing)
        .map_or(Duration::ZERO, |one| one.typed);
    let whole = split(&outgoing.text, split_chars);
    let (pieces, pauses) = match said.len() > 1 {
        true => said
            .into_iter()
            .map(|one| (one.text, if pausing { one.pause } else { Duration::ZERO }))
            .unzip(),
        false => (whole.clone(), Vec::new()),
    };
    let want = ctx.target;
    let aimed = aim.filter(|_| want.quote || want.mention).map(|aim| Aimed {
        aim: aim.clone(),
        want,
    });
    Ok(Passed {
        pieces,
        pauses,
        typed,
        whole,
        text: outgoing.text.trim().to_string(),
        lead,
        aimed,
    })
}

/// 群里的情形（第 9 条第 1 项）：照投影交出的 `speaking`，此刻是 `now`，参数是这个群此刻的 `outbound`。本来想要的引用、@ 要
/// 她回的那一条有平台编号、发的人解得出号，后来没有别人跟着复读（I-28）。
pub(super) fn group_ctx(speaking: &Speaking, now: Timestamp, outbound: Outbound) -> OutCtx {
    let aim = speaking.aim.as_ref();
    // 回的是一串复读（I-28）：不是回哪一个人，不引用、不 @。
    let single = !speaking.echoed;
    OutCtx {
        sent: sent(speaking.sent.clone()),
        target: Target {
            quote: single && aim.is_some_and(|aim| aim.msg.is_some()),
            mention: single && aim.and_then(number).is_some(),
        },
        since: Since {
            others: speaking.others,
            elapsed: aim.map_or(0, |aim| now.unix_millis() - aim.at.unix_millis()),
            last_is_own: speaking.last_is_own,
        },
        outbound,
    }
}

/// 私聊的情形（「怎么走」第 10 条）：引用、@ 两样都是假，这一轮发出去的是 `texts`，参数是这个私聊此刻的 `outbound`。
pub(super) fn private_ctx(texts: Vec<String>, outbound: Outbound) -> OutCtx {
    OutCtx {
        sent: sent(texts),
        target: Target::default(),
        since: Since {
            others: 0,
            elapsed: 0,
            last_is_own: false,
        },
        outbound,
    }
}

/// 丢了的原因写成什么：运行日志的 `why`（第 9 条第 2 项）。
pub(super) fn why_name(why: OutWhy) -> &'static str {
    match why {
        OutWhy::Leaked => "leaked",
        OutWhy::Blank => "blank",
        OutWhy::Aside => "aside",
        OutWhy::Repeated => "repeated",
    }
}

/// 私聊里桥这一轮自己入队了的那几段（见模块开头）。
#[derive(Debug, Default)]
pub(super) struct Spoken {
    /// 回合编号：换了回合就清。
    turn: u64,
    /// 这一轮入队了的正文（拆好的每一段），照先后。
    texts: Vec<String>,
}

impl Spoken {
    /// 回合编号是 `turn` 的那一轮已经发出去的；别的回合的不算。
    pub(super) fn of(&self, turn: u64) -> Vec<String> {
        if self.turn == turn {
            self.texts.clone()
        } else {
            Vec::new()
        }
    }

    /// 回合编号是 `turn` 的那一轮入队了一段 `text`：换了回合的从这一轮重新记。
    pub(super) fn add(&mut self, turn: u64, text: String) {
        if self.turn != turn {
            self.turn = turn;
            self.texts.clear();
        }
        self.texts.push(text);
    }
}

/// 这一回合已经发出去的正文 `texts`：她的图随后面的步子，没有图。
fn sent(texts: Vec<String>) -> Sent {
    Sent {
        texts,
        images: Vec::new(),
    }
}

/// 她回的那一条的发的人的号：`<平台>:<号>` 的后一段（@ 段的 `qq`）；解不出的是空的。
fn number(aim: &Aim) -> Option<String> {
    miyu_chat::parse_person(&aim.sender).map(|(_, number)| number.to_string())
}

#[cfg(test)]
mod tests;

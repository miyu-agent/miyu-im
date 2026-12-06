//! 她指定下一句指向谁：@ 指定的人（施工 O-55，`onebot.md` 第一条「@ 指定的人」，2026-10-17 项目主人定，照旧版的 `qq_mention_users`）、
//! 引用指定的一条（施工 I-31，2026-10-23 项目主人定：以后的 loop 里她要自己决定指向谁）。群里她调 `mention {users}`、`quote {msg}`
//! （施工 T-4 起在驱动里认号、认是不是这个会话的），驱动交回「@ 这几个号」「引用这一条」，这里记下：她在这条线这一轮的下一句话
//! 第一段前面 @ 他们、引用那一条（`say` 用掉）；引用群里别人的话时一起 @ 发那一条的人（施工 I-258，同 QQ 客户端）。
//!
//! 记在桥的内存里，按线：换了一轮的、她这一轮没再说话的作废（下一次照新的一轮比）。

use std::collections::HashMap;

use super::Route;
use crate::TARGET;
use crate::chat::Lead;

/// 她指定的：按线（主线、支线的会话编号）记（回合编号，要 @ 的号，要引用的那一条）。
#[derive(Debug, Default)]
pub(super) struct Aims(HashMap<String, Aim>);

/// 一条线上她指定的。
#[derive(Debug, Default)]
pub(super) struct Aim {
    /// 第几轮指定的。
    turn: u64,
    /// 要 @ 的号。
    pub(super) users: Vec<String>,
    /// 要引用的那一条的平台编号。
    pub(super) quote: Option<String>,
    /// 跟着引用一起 @ 的号（施工 I-258）：驱动认好了交回的，没有的是不 @。
    pub(super) quote_author: Option<String>,
    /// 这一轮指定的已经跟着她发的表情包、语音出去了（施工 I-315，[`Route::media_lead`]）：她后面说的字不再自动引用、自动 @。
    pub(super) spent: bool,
}

impl Route {
    /// 线 `line` 第 `turn` 轮她指定的：用掉；记的是别的一轮的作废，交回空的。
    pub(super) fn take_aim(&mut self, line: &str, turn: u64) -> Aim {
        match self.aims.0.remove(line) {
            Some(aim) if aim.turn == turn => aim,
            _ => Aim::default(),
        }
    }

    /// 记下线 `line` 第 `turn` 轮她要 @ 的号 `users`（施工 T-4：驱动认好了交回的）：同一轮指定过要引用的留着。
    pub(super) fn mention(&mut self, line: String, turn: u64, users: &[crate::chat::Id]) {
        let numbers = users.iter().map(ToString::to_string).collect();
        self.aim(line, turn).users = numbers;
    }

    /// 记下线 `line` 第 `turn` 轮她要引用的那一条 `msg`（施工 I-31）和跟着 @ 的人 `author`（施工 I-258）：同一轮指定过要 @ 的留着。
    pub(super) fn quote(
        &mut self,
        line: String,
        turn: u64,
        msg: String,
        author: Option<crate::chat::Id>,
    ) {
        let aim = self.aim(line, turn);
        aim.quote = Some(msg);
        aim.quote_author = author.map(|author| author.to_string());
    }

    /// 线 `line` 要引用的平台编号是 `msg` 的那一条是不是别的线的（施工 I-295）：照它所在的群的投影；不是群的线不管。
    pub(super) fn quoted_elsewhere(&self, line: &str, msg: &str) -> bool {
        self.groups
            .get(&self.main_of(line))
            .is_some_and(|group| group.quoted_elsewhere(line, msg))
    }

    /// 她在会话 `session` 的线 `line` 第 `turn` 轮发的图、表情包、语音要带的引用和 @（施工 I-315，12-07 项目主人报：她引用以后只发
    /// 语音，引用和 @ 都没了）：她这一轮指定了的用掉、交回来，同她说字时第一段的规矩（`say`：只引用的顺带 @ 发那一条的人，自己 @ 了人
    /// 的不顺带）；没指定的交回空的那一份。引用的那一条别的线不久前已经引用着回过的（施工 I-295）交回 `None`：这一样不发。
    pub(super) fn media_lead(&mut self, session: &str, line: &str, turn: u64) -> Option<Lead> {
        let aim = self.take_aim(line, turn);
        if aim.quote.is_some() || !aim.users.is_empty() {
            // 用掉了：留一个记号，她这一轮后面说的字照它不再自动引用、自动 @（同一条不引用两遍）。
            self.aim(line.to_string(), turn).spent = true;
        }
        let lead = Lead {
            at: aim.quote_author.filter(|_| aim.users.is_empty()),
            reply: aim.quote,
            more: aim.users,
            answers: None,
        };
        if let (Some(msg), Some(group)) = (lead.reply.clone(), self.groups.get_mut(session)) {
            if group.answered_elsewhere(line, &msg) {
                tracing::warn!(target: TARGET, session, line, msg, "media dropped why=answered_elsewhere");
                return None;
            }
            group.claim(line, &msg);
        }
        Some(lead)
    }

    /// 线 `line` 第 `turn` 轮的那一份：记的是别的一轮的换成空的。
    fn aim(&mut self, line: String, turn: u64) -> &mut Aim {
        let aim = self.aims.0.entry(line).or_default();
        if aim.turn != turn {
            *aim = Aim {
                turn,
                ..Aim::default()
            };
        }
        aim
    }
}

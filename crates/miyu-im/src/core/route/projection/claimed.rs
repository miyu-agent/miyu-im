//! 一条消息归哪条线（施工 I-295，2026-12-04 项目主人定）：主线忙时分出支线，两条线都看得到对方分到的消息，模型有时不守
//! `<another-line>`，回了分给别的线的那一条（12-04 17:51 主线回了分给支线的「你有Windows版吗」，两边各回一次）。这里替调的
//! 一方答两件事，纯逻辑：
//!
//! - 她要引用的这一条是不是别的线的（[`Projection::quoted_elsewhere`]）：分给了别的线（别的线在跑的一轮在回它、分派给了还没开轮的
//!   支线），或者别的线 [`CLAIM_WINDOW`] 以内已经引用着回过。是的话 `qq_quote` 不记、答一句叫她回自己那几条。
//! - 她要发的这一句引用的那一条，别的线 [`CLAIM_WINDOW`] 以内是不是已经引用着回过（[`Projection::answered_elsewhere`]）：是的话
//!   这一句不发（最后一道保险，引用时没拦住的）。发了的记下（[`Projection::claim`]）。

use std::time::{Duration, Instant};

use super::Projection;

/// 别的线引用着回过一条以后，多久以内别的线不再回它。
pub(in crate::core::route) const CLAIM_WINDOW: Duration = Duration::from_secs(600);

impl Projection {
    /// 平台编号是 `msg` 的那一条的主线序号；没收过的是空的。
    fn seq_of(&self, msg: &str) -> Option<u64> {
        self.said
            .iter()
            .rev()
            .find(|(_, speaker)| speaker.msg.as_deref() == Some(msg))
            .map(|(seq, _)| *seq)
    }

    /// 线 `line` 要引用的平台编号是 `msg` 的那一条是不是别的线的（模块的说明）。
    pub(in crate::core::route) fn quoted_elsewhere(&self, line: &str, msg: &str) -> bool {
        self.seq_of(msg)
            .is_some_and(|seq| self.assigned_elsewhere(line, seq))
            || self.answered_elsewhere(line, msg)
    }

    /// 平台编号是 `msg` 的那一条，`line` 以外的线 [`CLAIM_WINDOW`] 以内是不是已经引用着回过。
    pub(in crate::core::route) fn answered_elsewhere(&self, line: &str, msg: &str) -> bool {
        self.claimed
            .get(msg)
            .is_some_and(|(by, at)| by != line && at.elapsed() < CLAIM_WINDOW)
    }

    /// 线 `line` 引用着平台编号是 `msg` 的那一条回了：记下，顺手去掉过了 [`CLAIM_WINDOW`] 的。
    pub(in crate::core::route) fn claim(&mut self, line: &str, msg: &str) {
        self.claimed
            .retain(|_, (_, at)| at.elapsed() < CLAIM_WINDOW);
        self.claimed
            .insert(msg.to_string(), (line.to_string(), Instant::now()));
    }
}

#[cfg(test)]
mod tests;

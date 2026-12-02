//! 戳了她（施工 I-278 下，项目主人 2026-12-02 定）：群里有人戳她（桥照驱动报上来的填 [`Facts::poked`](crate::Facts::poked)）
//! 算一个次要触发，同概率触发：不加分、不算冲她来。主动回复判断开着的照常交判官打分，判不了的不回（只有冲她来的判不了照回）；
//! 关着的由线路规程直接开一轮。原来（施工 I-248）戳她当作 @ 她，判官一超时就照回，戳一戳的通过率因此很高。

use super::{Bonus, BonusCtx, Hit, Kind};

/// 戳了她这一项。
pub(super) struct Item;

impl Bonus for Item {
    fn judge(&self, ctx: &BonusCtx<'_>, _before: &[Hit]) -> Option<Hit> {
        ctx.facts.poked.then_some(Hit {
            kind: Kind::Poked,
            bonus: 0.0,
        })
    }
}

#[cfg(test)]
mod tests;

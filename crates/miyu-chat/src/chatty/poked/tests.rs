//! 戳了她（施工 I-278 下）：成立一个不加分的 `Poked`，不算冲她来；谁戳的都交判官（终端管理员、白名单成员、跳过判断的人也是），
//! 判断关着时（`judge_called` 管的是冲她来的）也照样交判官；戳了的不再抽概率触发。

use super::super::test_support::{chatty, facts, hits, said};
use super::super::{Kind, Route, route};
use crate::Standing;

#[test]
fn a_poke_is_its_own_condition_without_a_bonus_and_not_direct() {
    let mut poked = facts();
    poked.poked = true;
    let got = hits(&poked, &[], &[], &chatty());
    assert_eq!(got.primary(), Some(Kind::Poked));
    assert_eq!(got.hits.len(), 1, "只有这一项：{got:?}");
    assert_eq!(got.hits[0].bonus, 0.0, "不加分");
    assert!(
        hits(&facts(), &[], &[], &chatty()).hits.is_empty(),
        "没戳的没有"
    );
}

#[test]
fn whoever_pokes_her_goes_to_the_judge() {
    let mut poked = facts();
    poked.poked = true;
    let got = hits(&poked, &[], &[], &chatty());
    for standing in [Standing::Member, Standing::Admin, Standing::Whitelisted] {
        assert_eq!(
            route(&got, &said(standing), &chatty()),
            Route::Judge,
            "{standing:?}"
        );
    }
    let mut skipping = chatty();
    skipping.skip_users = vec![said(Standing::Member).sender.as_str().to_string()];
    assert_eq!(
        route(&got, &said(Standing::Member), &skipping),
        Route::Judge,
        "跳过判断的人只管冲她来的"
    );
    let mut open = chatty();
    open.judge_called = false;
    assert_eq!(
        route(&got, &said(Standing::Member), &open),
        Route::Judge,
        "叫了就回只管冲她来的"
    );
}

#[test]
fn a_poke_is_not_also_sampled() {
    let mut chatty = chatty();
    chatty.sample.on = true;
    chatty.sample.rate = 1000;
    let mut poked = facts();
    poked.poked = true;
    let got = hits(&poked, &[], &[], &chatty);
    assert_eq!(got.primary(), Some(Kind::Poked));
    assert!(!got.sampled(), "戳了的不再抽");
}

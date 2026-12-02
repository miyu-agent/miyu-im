//! 开轮时担保「直接叫她」（施工 I-286，核心 SEC-9 的 `session.respond` `direct`）：终端管理员、白名单成员冲她来、没问判官
//! 就回的才算；别人冲她来的、判官判的、`when-called` 下戳她的都不算。夹具在 `tests.rs`。

use miyu_chat::{Facts, Standing};

use super::super::discipline::Discipline;
use super::Conclusion;
use super::tests::{Around, ctx, facts, judged_in, params};

/// 照线路规程 `discipline` 判 `facts` 的一条（正文 `text`），交回结论和担不担保直接叫她。
fn direct(facts: Facts, text: &str, discipline: Discipline) -> (Conclusion, bool) {
    let params = params();
    let standing = facts.said.standing;
    let around = Around {
        discipline,
        pendings: &[],
    };
    let decision = judged_in(facts, text, ctx(&params), &params.chatty, &around);
    (decision.conclusion, decision.direct(standing))
}

#[test]
fn only_the_admin_and_the_whitelist_calling_her_are_direct() {
    let chatty = Discipline::Chatty;
    for standing in [Standing::Admin, Standing::Whitelisted] {
        assert_eq!(
            direct(facts(standing, true), "@米尤 在吗", chatty),
            (Conclusion::Reply, true),
            "{standing:?}"
        );
    }
    // 别人冲她来的问判官：判下来要回也不担保。
    let (conclusion, direct_) = direct(facts(Standing::Member, true), "@米尤 在吗", chatty);
    assert!(matches!(conclusion, Conclusion::Judge(_)), "{conclusion:?}");
    assert!(!direct_);
    // `when-called` 下别人冲她来的不问判官，照样不担保。
    let called = Discipline::WhenCalled;
    assert_eq!(
        direct(facts(Standing::Member, true), "@米尤 在吗", called),
        (Conclusion::Reply, false)
    );
}

#[test]
fn poking_her_is_not_calling_her() {
    // `when-called` 下戳她直接开一轮（施工 I-279），终端管理员戳的也不算直接叫她。
    let mut poked = facts(Standing::Admin, false);
    poked.poked = true;
    assert_eq!(
        direct(poked, "", Discipline::WhenCalled),
        (Conclusion::Reply, false)
    );
}

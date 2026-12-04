//! 一条消息归哪条线（施工 I-295）：分给别的线的、别的线在回的不让引用；别的线引用着回过的不再回。夹具在 `tests.rs`。

use miyu_client::events::Event;
use serde_json::json;

use super::super::Projection;
use super::super::tests::{LINE, started, take_all};

/// 支线的子会话编号。
const LANE: &str = "01a0d78c-eeee-7d19-8b64-0e3f5a7c2d91";

/// 号是 `user` 的人在群里说的第 `seq` 条，平台编号 `m<seq>`。
fn heard(seq: u64, user: i64) -> Event {
    let by = json!({"kind": "external", "venue": "qq:30003:group:5", "id": format!("qq:{user}"), "role": "member"});
    let body = json!({"blocks": [{"type": "text", "text": "嗨"}], "venue": {"msg": format!("m{seq}"), "ambient": true}});
    let line = json!({"seq": seq, "at": "2026-12-04T08:51:36.000Z", "kind": "message.user", "by": by, "cause": format!("c{seq}"), "body": body});
    serde_json::from_value(line).expect("读得成事件")
}

/// 主线第 2 条开一轮回第 1 条；第 3 条分给支线（分叉点 1，还没开轮）。
fn forked() -> Projection {
    let mut projection = Projection::new(LINE, 0);
    take_all(
        &mut projection,
        vec![heard(1, 20002), started(2, 0, &[1]), heard(3, 20003)],
    );
    projection.forked(LANE, 1, &[3]);
    projection
}

#[test]
fn a_line_may_not_quote_what_another_line_was_given() {
    let mut projection = forked();
    // 12-04 17:51：主线在回第 1 条，去引用分给支线的第 3 条。
    assert!(projection.quoted_elsewhere(LINE, "m3"));
    assert!(!projection.quoted_elsewhere(LANE, "m3"), "支线引用自己的");
    assert!(
        projection.quoted_elsewhere(LANE, "m1"),
        "主线在跑的一轮在回的"
    );
    assert!(!projection.quoted_elsewhere(LINE, "m1"));
    assert!(!projection.quoted_elsewhere(LINE, "m404"), "没收过的不管");
    // 支线开了轮（第 3 条抄进去，支线的序号也是 3）：照它在跑的一轮算。
    projection.copied(LANE, 3, 3);
    projection.lane_take(LANE, &started(4, 0, &[3]));
    assert!(projection.quoted_elsewhere(LINE, "m3"));
    assert!(!projection.quoted_elsewhere(LANE, "m3"));
}

#[test]
fn what_another_line_answered_is_not_answered_again() {
    let mut projection = forked();
    assert!(!projection.answered_elsewhere(LINE, "m9"));
    projection.claim(LANE, "m9");
    assert!(projection.answered_elsewhere(LINE, "m9"), "支线引用着回过");
    assert!(projection.quoted_elsewhere(LINE, "m9"), "引用时也拦");
    assert!(!projection.answered_elsewhere(LANE, "m9"), "自己回过的不算");
}

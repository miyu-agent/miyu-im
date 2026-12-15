//! 留着的撤回什么时候再撤、什么时候丢（`pending.rs`）。

use std::time::Instant;

use serde_json::json;

use super::{KEPT, KEPT_FOR, Pending};

#[test]
fn a_kept_recall_comes_due_when_a_message_or_turn_arrives() {
    let mut pending = Pending::default();
    let now = Instant::now();
    pending.keep_at("s", "501", now);
    let quiet = json!({"kind": "context.injected"});
    assert!(
        pending.due_at("s", &quiet, now).is_empty(),
        "别的事件不叫醒"
    );
    for kind in ["message.user", "turn.started", "turn.joined"] {
        let event = json!({ "kind": kind });
        assert_eq!(pending.due_at("s", &event, now), ["501"], "{kind}");
    }
    assert!(
        pending
            .due_at("other", &json!({"kind": "turn.started"}), now)
            .is_empty(),
        "别的会话的不算"
    );
    pending.done("s", "501");
    assert!(
        pending
            .due_at("s", &json!({"kind": "turn.started"}), now)
            .is_empty()
    );
}

#[test]
fn an_old_recall_is_dropped_and_only_the_last_few_are_kept() {
    let mut pending = Pending::default();
    let then = Instant::now();
    pending.keep_at("s", "1", then);
    let later = then + KEPT_FOR;
    let event = json!({"kind": "turn.started"});
    assert!(
        pending.due_at("s", &event, later).is_empty(),
        "过了时的丢掉"
    );
    for msg in 0..=KEPT {
        pending.keep_at("s", &msg.to_string(), later);
    }
    let due = pending.due_at("s", &event, later);
    assert_eq!(due.len(), KEPT);
    assert_eq!(due[0], "1", "最早的那条挤掉了");
}

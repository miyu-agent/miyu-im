//! 私聊里撤回的那一条（施工 I-353）：认得出是哪一条、谁发的、开头写什么，这一轮是不是只在回它；只记下的、不认得的不管。

use serde_json::{Value, json};

use super::{PrivateRecall, Privates};

const SESSION: &str = "01a0d78c-aaaa-7d19-8b64-0e3f5a7c2d91";

/// 第 `seq` 条：小林发的私聊，平台编号 `m<seq>`。
fn said(seq: u64, text: &str, ambient: bool) -> Value {
    let mut venue = json!({"msg": format!("m{seq}"), "name": "小林"});
    if ambient {
        venue["ambient"] = json!(true);
    }
    json!({"seq": seq, "kind": "message.user", "by": {"kind": "external", "id": "qq:20002"},
        "body": {"blocks": [{"type": "text", "text": text}], "venue": venue}})
}

fn event(seq: u64, kind: &str, body: Value) -> Value {
    json!({"seq": seq, "kind": kind, "body": body})
}

fn heard(events: &[Value]) -> Privates {
    let mut privates = Privates::default();
    for one in events {
        privates.heard(SESSION, one);
    }
    privates
}

fn recall(seq: u64, text: &str, only: bool) -> Option<PrivateRecall> {
    Some(PrivateRecall {
        seq,
        who: "小林".to_string(),
        text: text.to_string(),
        only,
    })
}

#[test]
fn the_message_a_turn_is_answering_alone_is_known_as_the_only_one() {
    let privates = heard(&[
        said(1, " 在吗 ", false),
        event(2, "turn.started", json!({"trigger": 1})),
    ]);
    assert_eq!(privates.recalled(SESSION, "m1"), recall(1, "在吗", true));
}

#[test]
fn a_message_heard_after_the_turn_began_does_not_stop_it() {
    let privates = heard(&[
        said(1, "在吗", false),
        event(2, "turn.started", json!({"trigger": 1})),
        said(3, "帮我看看", false),
    ]);
    assert_eq!(
        privates.recalled(SESSION, "m3"),
        recall(3, "帮我看看", false)
    );
    let ended = heard(&[
        said(1, "在吗", false),
        event(2, "turn.started", json!({"trigger": 1})),
        event(3, "turn.ended", json!({"reason": "completed"})),
    ]);
    assert_eq!(
        ended.recalled(SESSION, "m1"),
        recall(1, "在吗", false),
        "这一轮完了"
    );
}

#[test]
fn recorded_only_and_unknown_messages_are_left_alone() {
    let privates = heard(&[said(1, "在吗", true)]);
    assert_eq!(privates.recalled(SESSION, "m1"), None, "只记下的");
    assert_eq!(privates.recalled(SESSION, "m9"), None);
    assert_eq!(privates.recalled("别的会话", "m1"), None);
}

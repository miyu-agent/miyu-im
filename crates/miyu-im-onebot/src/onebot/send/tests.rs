//! 发消息拼成的动作（施工 O-59，从 `core/route/long/tests.rs` 挪来）：长文画成的一页，引用和 @ 拼在图前面；合并转发的节点照
//! 机器人号、名字拼。

use miyu_im::chat::Id;
use serde_json::json;

use super::{forward_to, image_to, lead_only_to, picture_to};
use miyu_im::chat::{Lead, To};

#[test]
fn a_page_carries_the_quote_and_mentions_before_the_image() {
    let lead = Lead {
        reply: Some("77".into()),
        at: Some("1001".into()),
        more: vec!["1001".into(), "1002".into()],

        answers: None,
    };
    let (action, params) = picture_to(To::Group(Id::from(5)), "base64://AA==", &lead);
    assert_eq!(action, "send_group_msg");
    assert_eq!(
        params["message"],
        json!([
            {"type": "reply", "data": {"id": "77"}},
            {"type": "at", "data": {"qq": "1001"}},
            {"type": "text", "data": {"text": " "}},
            {"type": "at", "data": {"qq": "1002"}},
            {"type": "text", "data": {"text": " "}},
            {"type": "image", "data": {"file": "base64://AA=="}},
        ])
    );
    let (action, params) = picture_to(To::Private(Id::from(9)), "base64://AA==", &Lead::default());
    assert_eq!(action, "send_private_msg");
    assert_eq!(params["user_id"], 9);
    assert_eq!(
        params["message"],
        json!([{"type": "image", "data": {"file": "base64://AA=="}}])
    );
}

#[test]
fn a_forward_is_one_node_per_piece() {
    let (action, params) = forward_to(
        To::Private(Id::from(9)),
        &Id::from(42),
        "米尤",
        &["甲".to_string()],
    );
    assert_eq!(action, "send_private_forward_msg");
    assert_eq!(
        params,
        json!({"user_id": 9, "messages": [{"type": "node", "data": {"user_id": "42", "nickname": "米尤", "content": [{"type": "text", "data": {"text": "甲"}}]}}]})
    );
}

#[test]
fn a_sticker_carries_the_quote_and_a_voice_gets_a_follow_up_with_only_the_lead() {
    // 施工 I-315：她引用以后只发表情包的，引用和 @ 在图前面、同一条消息。
    let lead = Lead {
        reply: Some("77".into()),
        at: Some("1001".into()),
        more: Vec::new(),
        answers: None,
    };
    let (_, params) = image_to(To::Group(Id::from(5)), "base64://AA==", true, &lead);
    assert_eq!(
        params["message"],
        json!([
            {"type": "reply", "data": {"id": "77"}},
            {"type": "at", "data": {"qq": "1001"}},
            {"type": "text", "data": {"text": " "}},
            {"type": "image", "data": {"file": "base64://AA==", "sub_type": 1, "subType": 1}},
        ])
    );
    let (_, params) = image_to(
        To::Group(Id::from(5)),
        "base64://AA==",
        false,
        &Lead::default(),
    );
    assert_eq!(
        params["message"],
        json!([{"type": "image", "data": {"file": "base64://AA=="}}]),
        "没指定的照旧只有图"
    );
    // 语音后面补的那一条：只有引用段、@ 段。
    let (action, params) = lead_only_to(To::Group(Id::from(5)), &lead).expect("有 @，补");
    assert_eq!(action, "send_group_msg");
    assert_eq!(
        params["message"],
        json!([
            {"type": "reply", "data": {"id": "77"}},
            {"type": "at", "data": {"qq": "1001"}},
            {"type": "text", "data": {"text": " "}},
        ])
    );
    // 一个 @ 都没有的不补：只有引用段的消息没有内容。
    let only_quote = Lead {
        reply: Some("77".into()),
        ..Lead::default()
    };
    assert!(lead_only_to(To::Group(Id::from(5)), &only_quote).is_none());
    assert!(lead_only_to(To::Group(Id::from(5)), &Lead::default()).is_none());
}

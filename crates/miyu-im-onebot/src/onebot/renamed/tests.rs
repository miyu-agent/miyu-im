//! 群名片改了怎么认（施工 I-38）、群改了名怎么认（施工 I-361）。

use miyu_im::chat::Id;
use serde_json::json;

use super::*;

#[test]
fn a_new_card_is_read_and_a_cleared_one_is_empty() {
    let frame = json!({"post_type": "notice", "notice_type": "group_card", "self_id": 9, "group_id": 31, "user_id": 9,
        "card_new": "米鱼", "card_old": "Miyu"});
    assert_eq!(
        renamed(&frame),
        Some(Event::Renamed {
            bot: Id::from(9),
            group: Id::from(31),
            user: Id::from(9),
            card: Some("米鱼".to_string())
        })
    );
    for cleared in [json!(""), json!("  "), json!(null)] {
        let mut frame = frame.clone();
        frame["card_new"] = cleared;
        assert!(
            matches!(renamed(&frame), Some(Event::Renamed { card: None, .. })),
            "{frame}"
        );
    }
}

#[test]
fn other_notices_and_unreadable_numbers_are_not_renames() {
    assert_eq!(
        renamed(&json!({"notice_type": "group_ban", "self_id": 9, "group_id": 31, "user_id": 7})),
        None
    );
    assert_eq!(
        renamed(&json!({"notice_type": "group_card", "self_id": 9, "user_id": 7, "card_new": "x"})),
        None,
        "没有群号"
    );
}

#[test]
fn a_renamed_group_is_read_whoever_did_it() {
    let frame = json!({"post_type": "notice", "notice_type": "notify", "sub_type": "group_name", "self_id": 9,
        "group_id": 31, "user_id": 0, "name_new": "直播通知群"});
    assert_eq!(
        group_renamed(&frame),
        Some(Event::GroupRenamed {
            bot: Id::from(9),
            group: Id::from(31),
            name: "直播通知群".to_string()
        })
    );
    for (key, odd) in [
        ("name_new", json!(null)),
        ("name_new", json!(5)),
        ("group_id", json!(null)),
        ("sub_type", json!("title")),
        ("notice_type", json!("group_card")),
    ] {
        let mut frame = frame.clone();
        frame[key] = odd;
        assert_eq!(group_renamed(&frame), None, "{frame}");
    }
}

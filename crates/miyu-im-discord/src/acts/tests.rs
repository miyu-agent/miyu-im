use serde_json::json;

use miyu_im::chat::{Id, To};

use super::{batches, channel, escaped};
use crate::known::{Known, Place};

/// 2026-12-07 前后的一个雪花号：`seconds` 是 Unix 秒。
fn snowflake(seconds: i64) -> String {
    let millis = u64::try_from(seconds).expect("正的") * 1000 - 1_420_070_400_000;
    (millis << 22).to_string()
}

const NOW: i64 = 1_796_600_000;

fn known() -> Known {
    let known = Known::default();
    known.guild(
        &json!({
            "id": "1", "name": "服",
            "channels": [{"id": "10", "type": 0, "name": "闲聊"}, {"id": "30", "type": 0, "name": "别的"}],
            "threads": [{"id": "11", "type": 11, "name": "子区", "parent_id": "10"}],
        }),
        "900",
    );
    known
}

fn placed(known: &Known, message: &str, at: &str) {
    known.placed(
        message,
        Place {
            channel: at.to_string(),
            author: "300".to_string(),
        },
    );
}

fn group(id: &str) -> To {
    To::Group(Id::new(id).expect("是号"))
}

#[test]
fn a_message_is_acted_on_where_it_really_is() {
    let known = known();
    placed(&known, "m-thread", "11");
    placed(&known, "m-other", "30");
    // 子区里的去子区；没记着在哪的、记着在别的频道的照场所那个频道。
    assert_eq!(
        channel(&known, &group("10"), "m-thread").as_deref(),
        Some("11")
    );
    assert_eq!(
        channel(&known, &group("10"), "m-unknown").as_deref(),
        Some("10")
    );
    assert_eq!(
        channel(&known, &group("10"), "m-other").as_deref(),
        Some("10")
    );
    // 私聊照对方的号找频道；还没有的是空的。
    let friend = To::Private(Id::new("300").expect("是号"));
    assert_eq!(channel(&known, &friend, "m"), None);
    known.set_dm("300", "70");
    assert_eq!(channel(&known, &friend, "m").as_deref(), Some("70"));
}

#[test]
fn fresh_messages_in_one_channel_are_batched_and_the_rest_go_one_by_one() {
    let known = known();
    let fresh: Vec<String> = (0..3).map(|n| snowflake(NOW - 100 - n)).collect();
    let old = snowflake(NOW - 15 * 24 * 3600);
    let in_thread = snowflake(NOW - 50);
    placed(&known, &in_thread, "11");
    let messages = vec![
        fresh[0].clone(),
        old,
        fresh[1].clone(),
        in_thread,
        fresh[2].clone(),
        "not-a-number".to_string(),
    ];
    // 频道里不到两周的三条成一批；早过两周的、子区里只有一条的、读不出时刻的不进批量。
    assert_eq!(
        batches(&known, &group("10"), &messages, NOW),
        [("10".to_string(), vec![0, 2, 4])]
    );
    // 只有一条新的不成批；私聊里没有批量删。
    assert!(batches(&known, &group("10"), &messages[..2], NOW).is_empty());
    known.set_dm("300", "70");
    let friend = To::Private(Id::new("300").expect("是号"));
    assert!(batches(&known, &friend, &messages, NOW).is_empty());
}

#[test]
fn more_than_a_hundred_are_split_into_batches() {
    let known = known();
    let messages: Vec<String> = (0..101).map(|n| snowflake(NOW - 10 - n)).collect();
    let all = batches(&known, &group("10"), &messages, NOW);
    // 一批至多一百条；剩下的一条不成批（一条一条删）。
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].1.len(), 100);
}

#[test]
fn an_emoji_is_escaped_for_the_path() {
    assert_eq!(escaped("👀"), "%F0%9F%91%80");
    assert_eq!(escaped("ok_1-2.~"), "ok_1-2.~");
    assert_eq!(escaped("a/b ?"), "a%2Fb%20%3F");
}

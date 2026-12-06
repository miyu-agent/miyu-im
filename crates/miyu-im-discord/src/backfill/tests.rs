use std::sync::{Arc, Mutex};

use serde_json::json;

use miyu_im::chat::{Event, Id};

use super::{Seen, backfilled, ordered, wanted};
use crate::known::Known;

fn bot() -> Id {
    Id::new("900").expect("是号")
}

/// 一个用完就删的临时目录。
fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "miyu-im-discord-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos())
    ));
    std::fs::create_dir_all(&dir).expect("建得了");
    dir
}

#[test]
fn the_last_message_of_each_channel_is_kept_and_read_back() {
    let dir = temp("seen");
    {
        let mut seen = Seen::load(&dir, &bot());
        assert_eq!(seen.last("10"), None);
        seen.note("10", "1300000000000000050");
        // 晚的换掉早的；早的、读不出的不换。
        seen.note("10", "1300000000000000070");
        seen.note("10", "1300000000000000060");
        seen.note("10", "not-a-number");
        seen.note("11", "5");
        seen.note("12", "nope");
        assert_eq!(seen.last("10").as_deref(), Some("1300000000000000070"));
        assert_eq!(seen.last("12"), None);
        // 放下时写盘。
    }
    let seen = Seen::load(&dir, &bot());
    assert_eq!(seen.last("10").as_deref(), Some("1300000000000000070"));
    assert_eq!(seen.last("11").as_deref(), Some("5"));
    // 别的号各记各的。
    let other = Seen::load(&dir, &Id::new("901").expect("是号"));
    assert_eq!(other.last("10"), None);
    std::fs::remove_dir_all(&dir).expect("删得掉");
}

#[test]
fn only_channels_with_a_mark_are_wanted() {
    let dir = temp("wanted");
    let mut seen = Seen::load(&dir, &bot());
    seen.note("10", "70");
    seen.note("11", "80");
    seen.note("99", "90");
    let seen = Arc::new(Mutex::new(seen));
    let guild = json!({
        "id": "1",
        "channels": [{"id": "10", "type": 0}, {"id": "20", "type": 0}],
        "threads": [{"id": "11", "type": 11, "parent_id": "10"}],
    });
    // 这个服务器里记过的频道、子区；没记过的（新见到的）、别的服务器的不在里面。
    assert_eq!(
        wanted(&seen, &guild),
        [
            ("10".to_string(), "70".to_string()),
            ("11".to_string(), "80".to_string())
        ]
    );
    drop(seen);
    std::fs::remove_dir_all(&dir).expect("删得掉");
}

#[test]
fn a_page_is_put_in_order_and_messages_become_records_only() {
    let page = json!([{"id": "9"}, {"id": "7"}, {"id": "8"}]);
    let ids: Vec<String> = ordered(&page)
        .iter()
        .map(|message| message["id"].as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(ids, ["7", "8", "9"]);
    assert!(ordered(&json!({"message": "Missing Access"})).is_empty());

    let known = Known::default();
    known.guild(
        &json!({"id": "1", "name": "服", "channels": [{"id": "10", "type": 0, "name": "闲聊"}]}),
        "900",
    );
    let said = |user: &str| {
        json!({
            "id": "7", "type": 0, "channel_id": "10", "guild_id": "1", "content": "漏掉的",
            "author": {"id": user, "username": "alice"},
        })
    };
    // 别人说的：只记进聊天记录（不判、不开回合）。
    match backfilled(&bot(), &said("300"), &known) {
        Some(Event::Backfilled { group, posted }) => {
            assert_eq!(group.as_str(), "10");
            assert_eq!(posted.text, "漏掉的");
        }
        other => panic!("不是补拉的：{other:?}"),
    }
    // 她自己说的不交。
    assert!(backfilled(&bot(), &said("900"), &known).is_none());
}

use serde_json::json;

use super::{Known, PLACED, Place};

fn guild() -> serde_json::Value {
    json!({
        "id": "g1", "name": "Arch 交流",
        "channels": [
            {"id": "c1", "type": 0, "name": "闲聊"},
            {"id": "c2", "type": 5, "name": "公告"},
            {"id": "v1", "type": 2, "name": "语音"},
            {"id": "f1", "type": 15, "name": "提问"},
        ],
        "threads": [
            {"id": "t1", "type": 11, "name": "装机", "parent_id": "c1"},
            {"id": "t2", "type": 11, "name": "帖子", "parent_id": "f1"},
        ],
        "roles": [
            {"id": "r1", "name": "管理"},
            {"id": "r2", "name": "Miyu", "tags": {"bot_id": "me"}},
            {"id": "r3", "name": "别的机器人", "tags": {"bot_id": "other"}},
        ],
    })
}

#[test]
fn text_channels_are_venues_and_threads_belong_to_their_channel() {
    let known = Known::default();
    known.guild(&guild(), "me");
    assert_eq!(known.venue("c1").as_deref(), Some("c1"));
    assert_eq!(known.venue("c2").as_deref(), Some("c2"));
    assert_eq!(known.venue("t1").as_deref(), Some("c1"));
    // 语音频道里的文字、论坛、论坛里的帖子、不认得的不是场所。
    for other in ["v1", "f1", "t2", "nowhere"] {
        assert_eq!(known.venue(other), None, "{other}");
    }
    assert_eq!(known.title("c1").as_deref(), Some("Arch 交流 #闲聊"));
    // 施工 I-309：频道、子区都答得出在哪个服务器。
    assert_eq!(known.within("c1").as_deref(), Some("g1"));
    assert_eq!(known.within("t1").as_deref(), Some("g1"));
    assert_eq!(known.within("nowhere"), None);
    assert_eq!(known.channel_name("t1").as_deref(), Some("装机"));
}

#[test]
fn channels_come_and_go_with_events() {
    let known = Known::default();
    known.guild(&guild(), "me");
    // 新开的子区带着自己的 `guild_id`。
    known.channel(
        &json!({"id": "t9", "type": 12, "name": "私密", "parent_id": "c2", "guild_id": "g1"}),
        None,
    );
    assert_eq!(known.venue("t9").as_deref(), Some("c2"));
    known.forget_channel("t9");
    assert_eq!(known.venue("t9"), None);
    // 不知道在哪个服务器的不记。
    known.channel(&json!({"id": "x", "type": 0, "name": "x"}), None);
    assert_eq!(known.venue("x"), None);
    known.forget_guild("g1");
    assert_eq!(known.venue("c1"), None);
    assert_eq!(known.title("c1"), None);
}

#[test]
fn only_her_own_bot_role_counts_as_hers() {
    let known = Known::default();
    known.guild(&guild(), "me");
    assert!(known.my_role("r2"));
    assert!(!known.my_role("r1"));
    assert!(!known.my_role("r3"));
    assert_eq!(known.role_name("r1").as_deref(), Some("管理"));
    assert_eq!(known.role_name("nope"), None);
}

#[test]
fn places_and_private_channels_are_remembered() {
    let known = Known::default();
    known.set_dm("u1", "d1");
    assert_eq!(known.dm("u1").as_deref(), Some("d1"));
    let place = |channel: &str| Place {
        channel: channel.to_string(),
        author: "u1".to_string(),
    };
    known.placed("m0", place("t1"));
    assert_eq!(known.place("m0"), Some(place("t1")));
    // 满了从头忘。
    for number in 1..=PLACED {
        known.placed(&format!("m{number}"), place("c1"));
    }
    assert_eq!(known.place("m0"), None);
    assert_eq!(known.place("m1"), Some(place("c1")));
}

#[test]
fn servers_and_their_venue_channels_are_listed_the_way_discord_shows_them() {
    let known = Known::default();
    known.guild(
        &json!({
            "id": "1", "name": "服",
            "channels": [
                {"id": "20", "type": 4, "name": "技术", "position": 1},
                {"id": "21", "type": 4, "name": "闲聊区", "position": 0},
                {"id": "22", "type": 4, "name": "空的", "position": 2},
                {"id": "10", "type": 0, "name": "linux", "position": 3, "parent_id": "20"},
                {"id": "11", "type": 0, "name": "ai", "position": 2, "parent_id": "20"},
                {"id": "12", "type": 2, "name": "语音", "position": 0, "parent_id": "21"},
                {"id": "13", "type": 5, "name": "公告", "position": 5},
                {"id": "14", "type": 0, "name": "灌水", "position": 9, "parent_id": "21"},
                {"id": "15", "type": 0, "name": "欢迎", "position": 4},
            ],
            "threads": [{"id": "16", "type": 11, "name": "子区", "parent_id": "10"}],
        }),
        "900",
    );
    let rows: Vec<(String, String, Option<String>, Option<String>)> = known
        .listed()
        .into_iter()
        .map(|one| (one.id, one.name, one.within, one.section))
        .collect();
    let channel = |id: &str, name: &str, section: Option<&str>| {
        (
            id.to_string(),
            format!("服 #{name}"),
            Some("1".to_string()),
            section.map(str::to_string),
        )
    };
    // 服务器一行；不在分类里的先（照位置），再一个分类一个分类来（照分类的位置），分类里面照位置。语音频道、子区、空的分类不列。
    assert_eq!(
        rows,
        [
            ("1".to_string(), "服".to_string(), None, None),
            channel("15", "欢迎", None),
            channel("13", "公告", None),
            channel("14", "灌水", Some("闲聊区")),
            channel("11", "ai", Some("技术")),
            channel("10", "linux", Some("技术")),
        ]
    );
}

#[test]
fn a_channel_shows_the_icon_of_its_server() {
    let known = Known::default();
    known.guild(
        &json!({"id": "1", "name": "服", "icon": "abc123", "channels": [{"id": "10", "type": 0, "name": "闲聊"}]}),
        "900",
    );
    let found = Some(("1".to_string(), "abc123".to_string()));
    assert_eq!(known.icon("1"), found);
    assert_eq!(known.icon("10"), found, "频道照它在的服务器的");
    assert_eq!(known.icon("99"), None);
    // 图标去掉了的没有。
    known.guild(&json!({"id": "1", "name": "服", "icon": null}), "900");
    assert_eq!(known.icon("10"), None);
}

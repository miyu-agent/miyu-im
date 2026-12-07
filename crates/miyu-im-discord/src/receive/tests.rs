use serde_json::{Value, json};

use miyu_im::chat::{Event, Id, MediaKind, Piece, Posted};

use super::{deleted, event, fetched};
use crate::known::{Known, Place};

const ME: &str = "900";

fn me() -> Id {
    Id::new(ME).expect("是号")
}

fn known() -> Known {
    let known = Known::default();
    known.guild(
        &json!({
            "id": "1", "name": "测试服",
            "channels": [{"id": "10", "type": 0, "name": "闲聊"}, {"id": "20", "type": 15, "name": "论坛"}],
            "threads": [{"id": "11", "type": 11, "name": "子区", "parent_id": "10"}],
            "roles": [{"id": "50", "name": "管理"}, {"id": "51", "name": "Miyu", "tags": {"bot_id": ME}}],
        }),
        ME,
    );
    known
}

/// 服务器频道 `channel` 里号是 `user` 的人说 `content`，编号 `id`。
fn said(id: &str, channel: &str, user: &str, content: &str) -> Value {
    json!({
        "id": id, "type": 0, "channel_id": channel, "guild_id": "1", "content": content,
        "author": {"id": user, "username": "alice_x", "global_name": "Alice"},
        "member": {"nick": "小明"},
        "mentions": [], "mention_roles": [], "attachments": [],
    })
}

fn grouped(event: Option<Event>) -> (String, Posted) {
    match event {
        Some(Event::Group { group, posted }) => (group.as_str().to_string(), posted),
        other => panic!("不是群里的一条：{other:?}"),
    }
}

fn at(id: &str) -> Piece {
    Piece::At(Id::new(id).expect("是号"))
}

fn text(text: &str) -> Piece {
    Piece::Text(text.to_string())
}

#[test]
fn a_channel_message_goes_to_its_channel_with_the_server_nickname() {
    let known = known();
    let (group, posted) = grouped(event(
        &me(),
        &said("175928847299117063", "10", "300", "早"),
        &known,
    ));
    assert_eq!(group, "10");
    assert_eq!(posted.user.as_str(), "300");
    assert_eq!(posted.name.as_deref(), Some("小明"));
    assert_eq!(posted.message_id, 175_928_847_299_117_063);
    assert_eq!(posted.time, 1_462_015_105);
    assert_eq!(posted.text, "早");
    assert_eq!(
        known.place("175928847299117063"),
        Some(Place {
            channel: "10".to_string(),
            author: "300".to_string(),
        })
    );
}

#[test]
fn a_thread_message_belongs_to_the_parent_channel_and_remembers_the_thread() {
    let known = known();
    let (group, _) = grouped(event(&me(), &said("7", "11", "300", "子区里说"), &known));
    assert_eq!(group, "10");
    assert_eq!(
        known.place("7").map(|place| place.channel).as_deref(),
        Some("11")
    );
}

#[test]
fn marks_become_mentions_and_readable_names() {
    let known = known();
    let mut message = said(
        "7",
        "10",
        "300",
        "<@900> 看 <#11> <@&50> <:wave:5> <@301> <t:0>",
    );
    message["mentions"] = json!([{"id": "301", "username": "bob", "member": {"nick": "阿宝"}}]);
    let (_, posted) = grouped(event(&me(), &message, &known));
    assert_eq!(
        posted.segments.pieces,
        [
            at(ME),
            text(" 看 #子区 (10) @管理 :wave: "),
            at("301"),
            text(" 1970-01-01 00:00 UTC"),
        ]
    );
    assert_eq!(
        posted.text,
        " 看 #子区 (10) @管理 :wave:  1970-01-01 00:00 UTC"
    );
}

#[test]
fn her_bot_role_and_a_reply_to_her_count_as_calling_her() {
    let known = known();
    let (_, posted) = grouped(event(&me(), &said("7", "10", "300", "<@&51> 在吗"), &known));
    assert_eq!(posted.segments.pieces, [at(ME), text(" 在吗")]);
    // 回复她的消息：补一个 @ 她；记下被回的那一条在哪。
    let mut reply = said("8", "11", "300", "你说得对");
    reply["type"] = json!(19);
    reply["message_reference"] = json!({"message_id": "6", "channel_id": "11"});
    reply["referenced_message"] = json!({"id": "6", "author": {"id": ME}});
    let (_, posted) = grouped(event(&me(), &reply, &known));
    assert_eq!(posted.segments.reply_to.as_deref(), Some("6"));
    assert_eq!(posted.segments.pieces, [text("你说得对"), at(ME)]);
    assert_eq!(
        known.place("6").map(|place| place.channel).as_deref(),
        Some("11")
    );
    // 回复别人的不算叫她；`@everyone` 也不算。
    reply["referenced_message"] = json!({"id": "6", "author": {"id": "301"}});
    reply["content"] = json!("@everyone 你说得对");
    let (_, posted) = grouped(event(&me(), &reply, &known));
    assert_eq!(posted.segments.pieces, [text("@everyone 你说得对")]);
}

#[test]
fn a_private_message_is_private_and_its_channel_is_remembered() {
    let known = known();
    let mut message = said("7", "70", "300", "在吗");
    message.as_object_mut().expect("是对象").remove("guild_id");
    message.as_object_mut().expect("是对象").remove("member");
    match event(&me(), &message, &known) {
        Some(Event::Private(posted)) => {
            assert_eq!(posted.user.as_str(), "300");
            assert_eq!(posted.name.as_deref(), Some("Alice"));
        }
        other => panic!("不是私聊：{other:?}"),
    }
    assert_eq!(known.dm("300").as_deref(), Some("70"));
}

#[test]
fn other_bots_are_recorded_only_and_her_own_messages_are_not_events() {
    let known = known();
    let mut bot = said("7", "10", "400", "我是别的机器人");
    bot["author"]["bot"] = json!(true);
    assert!(matches!(
        event(&me(), &bot, &known),
        Some(Event::Backfilled { .. })
    ));
    let mut hook = said("8", "10", "401", "webhook");
    hook["webhook_id"] = json!("401");
    assert!(matches!(
        event(&me(), &hook, &known),
        Some(Event::Backfilled { .. })
    ));
    // 私聊里的机器人不收。
    bot.as_object_mut().expect("是对象").remove("guild_id");
    assert!(event(&me(), &bot, &known).is_none());
    // 她自己发的不是事，但记下在哪（别人回它时找得到子区）。
    assert!(event(&me(), &said("9", "11", ME, "我说的"), &known).is_none());
    assert_eq!(
        known.place("9").map(|place| place.channel).as_deref(),
        Some("11")
    );
}

#[test]
fn system_messages_and_channels_that_are_not_venues_are_dropped() {
    let known = known();
    let mut joined = said("7", "10", "300", "");
    joined["type"] = json!(7);
    assert!(event(&me(), &joined, &known).is_none());
    // 论坛里的、频道表里没有的。
    assert!(event(&me(), &said("8", "20", "300", "帖子"), &known).is_none());
    assert!(event(&me(), &said("9", "99", "300", "哪来的"), &known).is_none());
}

#[test]
fn images_can_be_fetched_and_other_attachments_are_placeholders() {
    let known = known();
    let mut message = said("7", "10", "300", "");
    message["attachments"] = json!([
        {"id": "a1", "filename": "cat.png", "size": 1234, "content_type": "image/png"},
        {"id": "a2", "filename": "clip.mp4", "size": 99, "content_type": "video/mp4"},
        {"id": "a3", "filename": "报告.pdf", "size": 5},
    ]);
    message["sticker_items"] = json!([{"id": "s1", "name": "Wave", "format_type": 1}]);
    let (_, posted) = grouped(event(&me(), &message, &known));
    let seen: Vec<(MediaKind, Option<&str>, bool)> = posted
        .segments
        .media
        .iter()
        .map(|media| (media.kind, media.name.as_deref(), media.fetch.is_some()))
        .collect();
    assert_eq!(
        seen,
        [
            (MediaKind::Image, Some("cat.png"), true),
            (MediaKind::Video, Some("clip.mp4"), false),
            (MediaKind::File, Some("报告.pdf"), false),
            (MediaKind::Sticker, Some("Wave"), false),
        ]
    );
}

#[test]
fn deleted_messages_are_recalls_by_their_authors() {
    let known = known();
    // 先收到过：记着是谁发的、在哪。
    for (id, channel, user) in [("7", "10", "300"), ("8", "11", "301"), ("9", "10", ME)] {
        assert!(event(&me(), &said(id, channel, user, "x"), &known).is_some() || user == ME);
    }
    let recalled = |events: Vec<Event>| -> Vec<(Option<String>, String, i64)> {
        events
            .into_iter()
            .map(|event| match event {
                Event::Recalled(recall) => {
                    assert_eq!(recall.by, recall.user, "平台不说谁删的：记成发的人");
                    (
                        recall.group.map(|group| group.as_str().to_string()),
                        recall.user.as_str().to_string(),
                        recall.message_id,
                    )
                }
                other => panic!("不是撤回：{other:?}"),
            })
            .collect()
    };
    // 一条；子区里的算所属频道；她自己发的被删了也记。
    let one = deleted(
        &me(),
        &json!({"id": "7", "channel_id": "10", "guild_id": "1"}),
        &known,
    );
    assert_eq!(
        recalled(one),
        [(Some("10".to_string()), "300".to_string(), 7)]
    );
    let bulk = deleted(
        &me(),
        &json!({"ids": ["8", "9", "404"], "channel_id": "11", "guild_id": "1"}),
        &known,
    );
    assert_eq!(
        recalled(bulk),
        [
            (Some("10".to_string()), "301".to_string(), 8),
            (Some("10".to_string()), ME.to_string(), 9),
        ],
        "没记着是谁发的那一条不交"
    );
    // 不是场所的频道里的不交。
    assert!(
        deleted(
            &me(),
            &json!({"id": "7", "channel_id": "20", "guild_id": "1"}),
            &known
        )
        .is_empty()
    );
    // 私聊：对方发的记，她自己发的不记（不知道记在谁头上）。
    let mut private = said("50", "70", "300", "在吗");
    private.as_object_mut().expect("是对象").remove("guild_id");
    assert!(event(&me(), &private, &known).is_some());
    let gone = deleted(&me(), &json!({"id": "50", "channel_id": "70"}), &known);
    assert_eq!(recalled(gone), [(None, "300".to_string(), 50)]);
    known.placed(
        "51",
        Place {
            channel: "70".to_string(),
            author: ME.to_string(),
        },
    );
    assert!(deleted(&me(), &json!({"id": "51", "channel_id": "70"}), &known).is_empty());
}

#[test]
fn a_fetched_message_says_who_said_it_and_carries_its_pictures() {
    // 施工 I-325：引用的那一条照编号取回来，宿主照它写谁说的、取它带的图（编号同收到的：频道、消息、附件三个号）。
    let known = Known::default();
    let me = Id::new("900").expect("是号");
    let message = json!({
        "id": "70", "type": 0, "channel_id": "10", "content": "看这张图",
        "author": {"id": "300", "username": "ice", "global_name": "ice_sheep"},
        "attachments": [{"id": "5", "filename": "a.png", "content_type": "image/png", "size": 9}],
    });
    let group = miyu_im::chat::To::Group(Id::new("10").expect("是号"));
    let found = fetched(&me, &message, &known, &group);
    assert!(!found.private);
    assert_eq!(found.group.as_ref().map(Id::as_str), Some("10"));
    assert_eq!(found.user.as_ref().map(Id::as_str), Some("300"));
    assert_eq!(found.name.as_deref(), Some("ice_sheep"));
    assert_eq!(found.segments.media.len(), 1);
    assert_eq!(found.segments.media[0].id, "10/70/5");
    // 私聊里问的写私聊。
    let private = miyu_im::chat::To::Private(Id::new("300").expect("是号"));
    let found = fetched(&me, &message, &known, &private);
    assert!(found.private && found.group.is_none());
}

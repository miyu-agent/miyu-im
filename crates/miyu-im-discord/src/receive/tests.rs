use serde_json::{Value, json};

use miyu_im::chat::{Event, Id, MediaKind, Piece, Posted};

use super::event;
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
            text(" 看 #子区 @管理 :wave: "),
            at("301"),
            text(" 1970-01-01 00:00 UTC"),
        ]
    );
    assert_eq!(posted.text, " 看 #子区 @管理 :wave:  1970-01-01 00:00 UTC");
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

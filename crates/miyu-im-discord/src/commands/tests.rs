use serde_json::json;

use miyu_im::chat::MenuItem;

use super::{ack, build, said, typed};

fn item(name: &str, summary: &str) -> MenuItem {
    MenuItem {
        name: name.to_string(),
        summary: summary.to_string(),
    }
}

#[test]
fn commands_are_registered_the_way_discord_wants_them() {
    let built = build(&[
        item("stop", "停下这个会话里在跑的"),
        item("clear-memory", ""),
        item("Bad Name", "名字不合规矩的不登记"),
        item("stop", "重了的只登记一次"),
        // 给终端看的、别的平台的不登记。
        item("todo", "待办"),
        item("qq-friends", "QQ 私聊"),
        item("qq-groups", "QQ 群"),
    ]);
    let names: Vec<&str> = built
        .iter()
        .filter_map(|one| one["name"].as_str())
        .collect();
    assert_eq!(names, ["stop", "clear-memory"]);
    assert_eq!(built[0]["description"], "停下这个会话里在跑的");
    assert_eq!(built[1]["description"], "clear-memory", "没有说明的照名字");
    // 默认只给服务器的管理员看；带一个可以不填的文字参数。
    assert_eq!(built[0]["default_member_permissions"], "0");
    assert_eq!(built[0]["options"][0]["name"], "args");
    assert_eq!(built[0]["options"][0]["required"], false);
    // 说明太长的截到 100 个字。
    let long = build(&[item("context", &"字".repeat(150))]);
    assert_eq!(
        long[0]["description"]
            .as_str()
            .map(|text| text.chars().count()),
        Some(100)
    );
}

#[test]
fn a_used_command_becomes_what_that_person_said_there() {
    let used = json!({
        "id": "90", "token": "tok", "type": 2, "channel_id": "10", "guild_id": "1",
        "member": {"nick": "小明", "user": {"id": "300", "username": "alice"}},
        "data": {"name": "remember", "options": [{"name": "args", "type": 3, "value": " 周五开会 "}]},
    });
    assert_eq!(typed(&used).as_deref(), Some("/remember 周五开会"));
    let message = said(&used).expect("是命令");
    assert_eq!(message["content"], "/remember 周五开会");
    assert_eq!(
        (&message["id"], &message["channel_id"]),
        (&json!("90"), &json!("10"))
    );
    assert_eq!(message["author"]["id"], "300");
    assert_eq!(message["member"]["nick"], "小明");
    assert_eq!(message["guild_id"], "1");
    // 答掉它：只有他看得见的一句，写他用的那条。
    let (path, body) = ack(&used).expect("答得了");
    assert_eq!(path, "/interactions/90/tok/callback");
    assert_eq!(
        body,
        json!({"type": 4, "data": {"content": "/remember 周五开会", "flags": 64}})
    );
    // 私聊里用的没有成员，人在 `user`；没填参数的只有名字。
    let direct = json!({
        "id": "91", "token": "tok", "type": 2, "channel_id": "77",
        "user": {"id": "300", "username": "alice"}, "data": {"name": "stop"},
    });
    let message = said(&direct).expect("是命令");
    assert_eq!(message["content"], "/stop");
    assert_eq!(message["author"]["id"], "300");
    assert!(message.get("guild_id").is_none());
    // 别的互动（按钮这些）不管。
    assert!(said(&json!({"id": "92", "token": "t", "type": 3})).is_none());
    assert!(ack(&json!({"id": "92", "token": "t", "type": 3})).is_none());
}

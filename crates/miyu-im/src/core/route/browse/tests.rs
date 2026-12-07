//! 平台会话页的纯逻辑（施工 I-34 上）：会话照机器人号分组。

use super::*;

/// 桥认得的会话：`(会话, 机器人号, 对方, 是不是主线)`。
fn known(pairs: &[(&str, (&'static str, i64), To, bool)]) -> HashMap<String, Known> {
    pairs
        .iter()
        .map(|(session, (platform, bot), to, main)| {
            let known = Known {
                platform,
                bot: Id::from(*bot),
                to: to.clone(),
                main: *main,
            };
            (session.to_string(), known)
        })
        .collect()
}

#[test]
fn sessions_are_grouped_by_the_bot_that_took_them_in() {
    let sessions = vec![
        json!({"session": "s1", "venue": "qq:30003:group:31"}),
        json!({"session": "s2", "venue": "qq:30003:private:7"}),
        json!({"session": "s3", "venue": "qq:30003:group:32"}),
        json!({"session": "s5", "venue": "dc:100:group:31"}),
        json!({"session": "s4", "venue": "qq:30003:private:10001"}),
    ];
    let known = known(&[
        ("s1", ("qq", 100), To::Group(Id::from(31)), true),
        ("s2", ("qq", 200), To::Private(Id::from(7)), true),
        // 别的平台上号一样的机器人、群（施工 I-321）：另一组，平台写它自己的，名字不串。
        ("s5", ("dc", 100), To::Group(Id::from(31)), true),
        // 群 32 并行时的一条支线（施工 I-232：「查看会话」打开主线）。
        ("s3", ("qq", 100), To::Group(Id::from(32)), false),
    ]);
    let groups = HashMap::from([
        (("qq", Id::from(31)), "测试群".to_string()),
        (("dc", Id::from(31)), "服 #闲聊".to_string()),
    ]);
    let friends = HashMap::from([(("qq", Id::from(7)), "小明".to_string())]);
    let answer = grouped(&sessions, &known, (&groups, &friends), "qq");
    assert_eq!(
        answer,
        json!({"connections": [
            {"platform": "qq", "bot": 100, "sessions": [
                {"session": "s1", "venue": "qq:30003:group:31", "kind": "group", "id": 31, "name": "测试群", "main": true},
                {"session": "s3", "venue": "qq:30003:group:32", "kind": "group", "id": 32, "name": null, "main": false},
            ]},
            {"platform": "qq", "bot": 200, "sessions": [
                {"session": "s2", "venue": "qq:30003:private:7", "kind": "private", "id": 7, "name": "小明", "main": true},
            ]},
            {"platform": "dc", "bot": 100, "sessions": [
                {"session": "s5", "venue": "dc:100:group:31", "kind": "group", "id": 31, "name": "服 #闲聊", "main": true},
            ]},
            {"platform": "qq", "bot": null, "sessions": [
                {"session": "s4", "venue": "qq:30003:private:10001", "kind": "unknown", "id": null, "name": null, "main": false},
            ]},
        ]})
    );
}

#[test]
fn a_session_the_core_lists_can_be_deleted_even_if_the_bridge_does_not_know_it() {
    // 施工 I-236：从旧版导进来、没有机器人号接着的群会话，列表里是 unknown，照核心的 venue.sessions 认。
    let reply = json!({"result": {"sessions": [
        {"session": "s-old", "venue": "qq:30003:group:31"},
        {"session": "s-new", "venue": "qq:30003:group:32"},
    ]}});
    assert!(listed_by_core(&reply, "s-old"));
    assert!(!listed_by_core(&reply, "s-gone"), "核心没列的不删");
    let refused = json!({"error": {"code": -32010, "data": {"reason": "forbidden"}}});
    assert!(!listed_by_core(&refused, "s-old"), "核心拒了的不删");
}

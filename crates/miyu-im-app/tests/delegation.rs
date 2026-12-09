//! 跨会话发消息（施工 I-334，设计 15）：真核心拉起真桥、假 NapCat。群里终端管理员叫她去别的群办一件事，她调 `qq_send` 写
//! `request`：答 `handed-over`，那个群的会话开一轮、带一块 `delegated`（从哪来、请办的事、要说的话），那边的她照台词发到那个群。
//! `request` 写到私聊的当场拒；发到当前会话的只传文件，字叫她直接回。

use serde_json::{Value, json};

use crate::support::group::*;
use crate::support::platform::*;
use crate::support::speaking::{Line, Lines};
use crate::support::*;

/// 请办的事发到的别的群。
const ELSEWHERE: i64 = 999;

/// 下一个发到群 `group` 的消息（她在这个群里说的跳过）：交回整个动作。
async fn next_group_send(napcat: &mut Answering, group: i64) -> Value {
    loop {
        let action = napcat.action().await;
        if action["action"] == "send_group_msg" && action["params"]["group_id"] == group {
            return action;
        }
    }
}

/// 等到她收到的哪一次请求里有 `wanted`：交回那一次请求的样子。
async fn request_with(lines: &Lines, wanted: &str) -> String {
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        if let Some(found) = lines
            .requests()
            .iter()
            .map(|request| format!("{request:?}"))
            .find(|request| request.contains(wanted))
        {
            return found;
        }
        assert!(tokio::time::Instant::now() < deadline, "等不到 {wanted}");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn a_request_opens_a_turn_in_the_other_group_and_she_posts_there() {
    // 第一句是群 31 里她调 `qq_send`；之后两句一句给群 31 这一轮收尾，一句给群 999 开的那一轮（谁先拿到都行，都只说话）。
    let lines = Lines::new([
        Line::uses(
            "",
            "qq_send",
            r#"{"group":999,"request":"引用小明问驱动的那条回他","text":"驱动装好了"}"#,
        ),
        Line::says("交过去了"),
        Line::says("驱动装好了"),
    ]);
    let (home, mut napcat) = up(&lines).await;
    says(
        &home,
        &napcat,
        (ADMIN, "member"),
        101,
        json!([at(BOT), plain(" 去 999 回一下小明")]),
    )
    .await;
    assert_eq!(ended(&home, 1).await, done("handed-over", &[]));
    let there = request_with(&lines, "You in QQ group 31 asked you to do this here.").await;
    assert!(
        there.contains("Request: 引用小明问驱动的那条回他"),
        "{there}"
    );
    assert!(there.contains("Words to use: 驱动装好了"), "{there}");
    assert!(there.contains("Already uploaded here: none"), "{there}");
    // 那边的她说的话发到群 999（委托不另外直接发原话：999 只收到她在那一轮里说的）。
    next_group_send(&mut napcat, ELSEWHERE).await;
    stopped(home).await;
}

#[tokio::test]
async fn a_request_to_a_friend_is_refused_and_words_in_this_chat_are_left_for_her_reply() {
    let lines = Lines::new(
        [
            uses("qq_send", r#"{"user":40005,"request":"跟他说明天开会"}"#),
            uses("qq_send", r#"{"text":"就在这说"}"#),
            uses("qq_send", r#"{"group":31,"request":"这里"}"#),
            uses("qq_send", r#"{"group":31}"#),
        ]
        .into_iter()
        .flatten(),
    );
    let (home, napcat) = up(&lines).await;
    for (turn, wanted) in [
        (1, refused("request-group-only", &[])),
        (2, refused("send-here", &[])),
        (3, refused("send-here", &[])),
        (
            4,
            refused(
                "bad-args",
                &[(
                    "detail",
                    "write text, request or files (at most 8), and at most one of user and group",
                )],
            ),
        ),
    ] {
        says(
            &home,
            &napcat,
            (ADMIN, "member"),
            100 + turn,
            json!([at(BOT), plain(" 发一下")]),
        )
        .await;
        assert_eq!(ended(&home, turn as usize).await, wanted, "第 {turn} 轮");
    }
    stopped(home).await;
}

//! 撤回了叫她的那一条（施工 I-353，接 I-16）：群里这一轮只在回它的打断，再记一块 `recalled` 事实告诉她撤回了；私聊里还没听到的
//! 退回、这一轮照常跑，在回的那一条撤回了打断、记事实。支线、并进别人那一轮的几种在投影的单元测试里（`projection/recalled_tests.rs`）。

use serde_json::{Value, json};

use miyu_session::testkit::{Play, Script};

use crate::support::group::*;
use crate::support::judge::*;
use crate::support::*;

/// 一个群。
const GROUP: i64 = 556;

/// 群里的别人。
const LIN: i64 = 20002;

/// 假 NapCat 认得的群成员：她自己。
const MEMBERS: &[Member] = &[(BOT, "米尤", "miyu")];

/// 系统的场所规则：只有一条配群的空规则。
const RULES: &str = "[[rule]]\nmatch = { kind = \"group\" }\n";

/// 场所编号。
fn venue() -> String {
    format!("qq:30003:group:{GROUP}")
}

/// 记下的撤回提醒的字。
fn noted(events: &[Value]) -> Vec<String> {
    of_kind(events, "context.injected")
        .into_iter()
        .filter(|event| event["body"]["kind"] == "recalled")
        .filter_map(|event| event["body"]["text"].as_str().map(str::to_string))
        .collect()
}

#[tokio::test]
async fn a_recalled_call_in_the_group_stops_her_and_tells_her_why() {
    let server = judge(vec![yes("asked her")]).await;
    let script = Script::new([Play::Stalls]);
    let (home, napcat, _) = started_judged(&script, &server, (RULES, ""), "", MEMBERS).await;
    napcat.send(group_frame(
        GROUP,
        LIN,
        1,
        json!([at(BOT), plain(" 明天几点开会")]),
        ("小林", "lin"),
    ));
    until_event(&home.root, &venue(), |event| {
        event["kind"] == "turn.started"
    })
    .await;
    napcat.send(group_recall(GROUP, LIN, LIN, 1));
    let events = until_events(&home.root, &venue(), |events| {
        !of_kind(events, "turn.ended").is_empty() && !noted(events).is_empty()
    })
    .await;
    let ended = of_kind(&events, "turn.ended");
    assert_eq!(ended[0]["body"]["reason"], "interrupted", "{ended:#?}");
    let noted = noted(&events);
    assert_eq!(noted.len(), 1, "{noted:?}");
    assert!(
        noted[0]
            .starts_with("<recalled by=\"小林\">This message was recalled. Do not reply to it: ")
            && noted[0].contains("明天几点开会"),
        "{noted:?}"
    );
    stopped(home).await;
}

/// 私聊会话推来的事件里种类是 `kind` 的那几条，等到 `enough` 为真。
async fn private_events(home: &Home, enough: impl Fn(&[Value]) -> bool) -> Vec<Value> {
    within("等私聊的事件", async {
        loop {
            if let Some(session) = home.sessions().first() {
                let events = home.events(session);
                if enough(&events) {
                    return events;
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
}

#[tokio::test]
async fn in_private_an_unheard_recall_is_withdrawn_and_the_one_she_answers_stops_her() {
    // 第二条进来、退回时核心会放下在等的那次请求重发（`session.withdraw`），每次都卡住。
    let script = Script::new([Play::Stalls, Play::Stalls, Play::Stalls, Play::Stalls]);
    let home = Home::new(&script);
    let bridge = bridge(&home).await;
    let mut napcat = admin_napcat(bridge.port).await;
    napcat.admin_says(501, "在吗").await;
    private_events(&home, |events| !of_kind(events, "turn.started").is_empty()).await;
    // 她还卡在第一条上，第二条排着：撤回它只退回，这一轮照常跑。
    napcat.admin_says(502, "帮我看看").await;
    private_events(&home, |events| {
        said(events)
            .iter()
            .any(|one| one["body"]["venue"]["msg"] == "502")
    })
    .await;
    napcat.send(friend_recall(ADMIN, 502)).await;
    let events = private_events(&home, |events| {
        !of_kind(events, "message.withdrawn").is_empty()
    })
    .await;
    assert!(of_kind(&events, "turn.ended").is_empty(), "退回不打断");
    assert!(noted(&events).is_empty(), "没听到的不用告诉她");
    // 她在回的那一条撤回了：打断，告诉她。
    napcat.send(friend_recall(ADMIN, 501)).await;
    let events = private_events(&home, |events| {
        !of_kind(events, "turn.ended").is_empty() && !noted(events).is_empty()
    })
    .await;
    assert_eq!(
        of_kind(&events, "turn.ended")[0]["body"]["reason"],
        "interrupted"
    );
    let noted = noted(&events);
    assert_eq!(noted.len(), 1, "{noted:?}");
    assert!(
        noted[0]
            .trim_end()
            .ends_with("Do not reply to it: 在吗</recalled>"),
        "{noted:?}"
    );
    bridge.stop().await.expect("停得下");
}

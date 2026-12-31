//! 群改了名（施工 I-361，2026-12-31 项目主人报：群改名以后 im 里记的、AI 查到的还是老名字）：真核心拉起真桥、假 QQ 端照 SnowLuma
//! 记着一份不会自己变的群列表（`support/roster.rs`）。问群名、列群都要现取的；推来 `group_name` 通知的当场换；QQ 那头取不到的，
//! 知道的名字不丢、不换回老的，列群照 QQ 端记着的列。

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};

use miyu_session::testkit::{Play, Script};

use crate::support::answering::GROUP_NAME;
use crate::support::group::*;
use crate::support::head::Head;
use crate::support::platform::{asks, rules, uses};
use crate::support::spawning::{bridge_up, cli, forget_status, text};
use crate::support::speaking::Lines;
use crate::support::*;

/// 群号：假 QQ 端的群列表里头一个，改得了名。
const GROUP: i64 = 777;

/// 群里说话的人。
const LIN: i64 = 20002;

/// 改成的名字。
const NEW: &str = "直播通知群";

/// 假 QQ 端认得的群成员：她自己。
const MEMBERS: &[Member] = &[(BOT, "米尤", "miyu")];

/// 每条消息都问群名。
fn every_time() -> Value {
    json!({"group_info_seconds": 0})
}

/// 起一套，群名照 `tuned` 隔多久问。
async fn up(tuned: &Value) -> (Home, Answering) {
    let script = Script::new([]);
    let rules = format!("[[rule]]\nmatch = {{ kind = \"group\", group = [{GROUP}] }}\n");
    let (home, napcat, _) = started_tuned(Arc::new(script), &rules, tuned, |napcat| {
        napcat.answering(MEMBERS)
    })
    .await;
    (home, napcat)
}

/// QQ 端推来的群改名：群 `group` 改成 `name`。照 SnowLuma 的样子，认不出是谁改的 `user_id` 是 0。
fn renamed(group: i64, name: Value) -> Value {
    json!({
        "post_type": "notice", "notice_type": "notify", "sub_type": "group_name", "time": TIME,
        "self_id": BOT, "group_id": group, "user_id": 0, "name_new": name,
    })
}

/// 小林说第 `msg` 条，等它记进场所会话，交回那一条带的群名。
async fn place(home: &Home, napcat: &Answering, msg: i64) -> Value {
    napcat.send(group_frame(
        GROUP,
        LIN,
        msg,
        json!([plain("在吗")]),
        ("小林", "lin"),
    ));
    let id = msg.to_string();
    let events = until_event(&home.root, &venue(), |event| {
        event["kind"] == "message.user" && event["body"]["venue"]["msg"] == id.as_str()
    })
    .await;
    said(&events)
        .iter()
        .find(|event| event["body"]["venue"]["msg"] == id.as_str())
        .map(|event| event["body"]["venue"]["place"].clone())
        .expect("记下了")
}

/// 群的场所。
fn venue() -> String {
    format!("qq:30003:group:{GROUP}")
}

/// 等到群会话的标题设成 `name`。
async fn until_title(home: &Home, name: &str) {
    until_event(&home.root, &venue(), |event| {
        event["kind"] == "session.meta_changed" && event["body"]["title"] == name
    })
    .await;
}

/// 后台「消息记录」页列的群会话叫什么。
async fn listed(home: &Home) -> Value {
    let mut head = Head::connect(&home.root).await;
    head.until("status", |status| status["napcat"]["connected"] == true)
        .await;
    let listed = head.page_call("sessions.list").await;
    listed["result"]["connections"][0]["sessions"][0]["name"].clone()
}

#[tokio::test]
async fn asking_again_gets_the_new_name_without_a_notice() {
    let (home, napcat) = up(&every_time()).await;
    assert_eq!(place(&home, &napcat, 1).await, GROUP_NAME);
    napcat.rename(NEW);
    assert_eq!(place(&home, &napcat, 2).await, NEW, "问的是现在的");
    until_title(&home, NEW).await;
    stopped(home).await;
}

#[tokio::test]
async fn the_page_lists_the_new_name_and_falls_back_to_the_kept_one() {
    let (home, napcat) = up(&json!({})).await;
    assert_eq!(place(&home, &napcat, 1).await, GROUP_NAME);
    napcat.rename(NEW);
    napcat.unreachable(true);
    assert_eq!(listed(&home).await, GROUP_NAME, "取不到的照记着的列");
    napcat.unreachable(false);
    assert_eq!(listed(&home).await, NEW, "列的是现在的");
    stopped(home).await;
}

#[tokio::test]
async fn she_finds_the_group_by_its_new_name() {
    let lines = Lines::new(uses(
        "qq_contacts",
        r#"{"kind":"groups","query":"直播通知"}"#,
    ));
    let (home, napcat, _) = started_tuned(Arc::new(lines), &rules(), &json!({}), |napcat| {
        napcat.ranked(
            crate::support::platform::MEMBERS,
            crate::support::platform::RANKS,
        )
    })
    .await;
    napcat.rename(NEW);
    let words = json!([plain("直播通知群的群号是多少")]);
    let manager = crate::support::platform::MANAGER;
    let (answer, _) = asks(&home, &napcat, manager, 1201, words, 1).await;
    assert!(answer.contains(&format!("{GROUP} {NEW}")), "{answer}");
    stopped(home).await;
}

#[tokio::test]
async fn a_notice_renames_the_group_at_once() {
    // 群名一小时问一次（出厂）：没到时候也照通知换，不多问。
    let (home, napcat) = up(&json!({})).await;
    assert_eq!(place(&home, &napcat, 1).await, GROUP_NAME);
    napcat.send(renamed(GROUP, json!(format!("直播\n{}", &NEW[6..]))));
    until_title(&home, NEW).await;
    assert_eq!(place(&home, &napcat, 2).await, NEW, "洗法同问到的");
    // 读不出名字的、别的群的都不碰它。
    for odd in [json!(""), json!(" \n"), json!(null), json!(5)] {
        napcat.send(renamed(GROUP, odd));
    }
    napcat.send(renamed(666, json!("别的群")));
    assert_eq!(place(&home, &napcat, 3).await, NEW);
    // 连着改几次，照最后一次的。
    for name in ["一", "二", "三"] {
        napcat.send(renamed(GROUP, json!(name)));
    }
    assert_eq!(place(&home, &napcat, 4).await, "三");
    assert_eq!(napcat.listings(), [true], "通知来了不另外问");
    stopped(home).await;
}

#[tokio::test]
async fn a_failed_ask_keeps_the_name_already_known() {
    let (home, napcat) = up(&every_time()).await;
    napcat.unreachable(true);
    assert_eq!(
        place(&home, &napcat, 1).await,
        GROUP_NAME,
        "从没问到的，照 QQ 端记着的"
    );
    // 通知说了新名字，QQ 端记着的还是老的：现取的取不到，不换回老的。
    napcat.send(renamed(GROUP, json!(NEW)));
    assert_eq!(place(&home, &napcat, 2).await, NEW);
    assert_eq!(
        napcat.listings(),
        [true, false, true],
        "知道名字的不再问记着的那一份"
    );
    stopped(home).await;
}

#[tokio::test]
async fn a_notice_starts_the_hour_again_and_keeps_the_note() {
    // 问的时候到了，QQ 端的列表却慢一拍还是老名字：刚照通知换的不被盖回去。附加提示词还在。
    let rules = format!(
        "[[rule]]\nmatch = {{ kind = \"group\", group = [{GROUP}] }}\nextra_prompt = \"说话短一点\"\n"
    );
    let script = Script::new([Play::Says("在")]);
    let tuned = json!({"group_info_seconds": 5});
    let (home, mut napcat, _) = started_tuned(Arc::new(script.clone()), &rules, &tuned, |napcat| {
        napcat.answering(MEMBERS)
    })
    .await;
    assert_eq!(place(&home, &napcat, 1).await, GROUP_NAME);
    tokio::time::sleep(Duration::from_secs(5)).await;
    napcat.send(renamed(GROUP, json!(NEW)));
    let words = json!([at(BOT), plain(" 这个群叫什么")]);
    napcat.send(group_frame(GROUP, ADMIN, 2, words, ("老板", "boss")));
    assert_eq!(napcat.group_reply(GROUP).await, "在");
    assert_eq!(napcat.listings(), [true], "刚换过，不问");
    let system = script.requests()[0].1.system.clone();
    assert!(system.contains(&format!("\"{NEW}\"")), "{system}");
    assert!(!system.contains(GROUP_NAME), "{system}");
    assert_eq!(system.matches("说话短一点").count(), 1, "{system}");
    stopped(home).await;
}

#[tokio::test]
async fn a_rename_right_after_a_restart_puts_the_note_back_too() {
    // 桥重启以后手里没有附加提示词，还没来过消息就改名：先放好提示词再放群名，不拿光有群名的一段把提示词盖掉。
    let rules = format!(
        "[[rule]]\nmatch = {{ kind = \"group\", group = [{GROUP}] }}\nextra_prompt = \"说话短一点\"\n"
    );
    let script = Arc::new(Script::new([]));
    let (home, napcat, port) = started_tuned(script, &rules, &json!({}), |napcat| {
        napcat.answering(MEMBERS)
    })
    .await;
    assert_eq!(place(&home, &napcat, 1).await, GROUP_NAME);
    let set = || run_log(&home.root).matches("venue tail set").count();
    within("放好群名、提示词", async {
        while set() < 2 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    drop(napcat);
    forget_status(&home.root).await;
    let again = cli(&home.root, &["restart"]).await;
    assert_eq!(again.status.code(), Some(0), "{}", text(&again.stderr));
    bridge_up(&home.root, port).await.expect("桥重新起来");
    let napcat = admin_napcat(port).await.answering(MEMBERS);
    napcat.send(renamed(GROUP, json!(NEW)));
    until_title(&home, NEW).await;
    assert_eq!(set(), 4, "提示词、提示词加群名各放一次");
    stopped(home).await;
}

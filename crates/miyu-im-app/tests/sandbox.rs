//! 卡片上的沙盒开关（施工 I-287，核心 SEC-10，2026-12-03 项目主人定）：真核心照开关拉起真桥，假 NapCat 里群友一次次 @ 她，
//! 中间存卡片开关沙盒。
//!
//! - 会话造好以前卡片就关了沙盒：造会话时带上（核心记进 `session.created`），群友叫的这一轮照会话的级别跑（`why=unsandboxed`）。
//! - 存卡开回来：核心记 `session.policy_changed {"sandbox": true}`，群友叫的一轮又关着（`why=member`）。再关掉，照样当场生效。
//!
//! 全局装一个写进内存的订阅者（核心在测试进程里跑），一个进程只能装一次，所以这个文件单独一个测试程序，只有一个测试。

mod support;

use serde_json::{Value, json};

use miyu_log::{LevelFilter, Memory};
use miyu_session::testkit::{Play, Script};

use support::group::*;
use support::head::Head;
use support::*;

/// 群里的人。
const LIN: i64 = 20004;

/// 群。
const GROUP: i64 = 778;

/// 假 NapCat 认得的群成员：她自己。
const MEMBERS: &[Member] = &[(BOT, "米尤", "miyu")];

/// 核心运行日志里 `turn trust` 那几行的 `why`，照先后。
fn trust_whys(memory: &Memory) -> Vec<String> {
    memory
        .lines()
        .into_iter()
        .filter(|line| line.contains("turn trust"))
        .filter_map(|line| {
            let why = line
                .split_whitespace()
                .find_map(|word| word.strip_prefix("why="))?;
            Some(why.trim_matches('"').to_string())
        })
        .collect()
}

/// 会话日志里改沙盒开关的几条：照先后的值。
fn switched(events: &[Value]) -> Vec<Value> {
    events
        .iter()
        .filter(|event| {
            event["kind"] == "session.policy_changed" && event["body"].get("sandbox").is_some()
        })
        .map(|event| event["body"]["sandbox"].clone())
        .collect()
}

/// 存这个群的卡片：沙盒开关是卡上 `rules` 里的一个键（`rules.sandbox`，没有单独一格）。
async fn save(head: &mut Head, sandbox: bool) {
    let set = json!({"rules": {"sandbox": sandbox}});
    let cards = json!({"groups": [{"id": GROUP, "set": set}]});
    let saved = head
        .page_call_with("cards.save", json!({"cards": cards}))
        .await;
    assert_eq!(saved["result"], json!({"saved": true}), "{saved}");
}

#[tokio::test]
async fn the_card_switch_turns_the_sandbox_off_and_on_at_once() {
    let memory = Memory::new();
    tracing::subscriber::set_global_default(miyu_log::subscriber(
        memory.clone(),
        LevelFilter::INFO,
        None,
    ))
    .expect("这个测试程序只装这一次");
    let script = Script::new([Play::Says("在的"), Play::Says("嗯"), Play::Says("来了")]);
    let rules = "[[rule]]\nmatch = { kind = \"group\" }\n";
    let (home, mut napcat, _) = started(&script, rules, "", MEMBERS).await;
    let mut head = Head::connect(&home.root).await;
    head.until("status", |status| status["napcat"]["connected"] == true)
        .await;
    let venue = format!("qq:30003:group:{GROUP}");
    save(&mut head, false).await;
    // 一个一个叫，等上一轮完了再存卡、再叫。说的话各不相同，不算复读。
    let calls = [
        (None, " 在吗"),
        (Some(true), " 你好呀"),
        (Some(false), " 来一下"),
    ];
    for (turns, (number, (switch, text))) in (1..).zip((1..).zip(calls)) {
        if let Some(sandbox) = switch {
            save(&mut head, sandbox).await;
            until_events(&home.root, &venue, |events| {
                switched(events).last() == Some(&json!(sandbox))
            })
            .await;
        }
        napcat.send(group_frame(
            GROUP,
            LIN,
            number,
            json!([at(BOT), plain(text)]),
            ("小林", "lin"),
        ));
        napcat.group_reply(GROUP).await;
        until_events(&home.root, &venue, |events| {
            of_kind(events, "turn.ended").len() == turns
        })
        .await;
    }
    let events = venue_events(&home.root, &venue);
    assert_eq!(events[0]["kind"], "session.created");
    assert_eq!(events[0]["body"]["sandbox"], false, "{}", events[0]);
    assert_eq!(
        switched(&events),
        [json!(true), json!(false)],
        "造会话时带上的不再记，变了才记：{events:#?}"
    );
    assert_eq!(
        trust_whys(&memory),
        ["unsandboxed", "member", "unsandboxed"],
        "{:#?}",
        memory.lines()
    );
    assert!(napcat.pending().is_none(), "别的什么都不发");
    stopped(home).await;
}

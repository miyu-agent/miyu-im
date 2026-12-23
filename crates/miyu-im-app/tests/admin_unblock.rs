//! 群黑名单（施工 I-357，2026-12-23 项目主人定）：真核心拉起真桥、假 NapCat，她照台词调 `qq_unblock`。没写人的翻完每一页列出来；写了的
//! 只移在名单上的，成了的记进管理记录，移不掉的、不在名单上的照实说；她不是管理员的不做；实现没有这个动作的照它的原话答。

use std::sync::Arc;

use serde_json::{Value, json};

use crate::support::answering::{Answering, Rank};
use crate::support::group::*;
use crate::support::platform::*;
use crate::support::speaking::Lines;
use crate::support::*;

/// 起核心、桥、假 NapCat：她在群里的身份照 `ranks`，照 `calls` 一轮调一次 `qq_unblock`。
async fn unblocking(ranks: &'static [Rank], calls: &[&'static str]) -> (Home, Answering) {
    let lines = Lines::new(calls.iter().flat_map(|args| uses("qq_unblock", args)));
    let people = (MEMBERS, ranks);
    let (home, napcat, _) = started_ranked(Arc::new(lines), &rules(), &onebot(), people).await;
    (home, napcat)
}

/// 这个群的管理记录，照先后（同 `admin.rs`）。
fn records(home: &Home) -> Vec<Value> {
    let path = miyu_im::dirs::state(&home.root)
        .join("qq/admin")
        .join(format!("{GROUP}.jsonl"));
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).expect("一行一条 JSON"))
        .collect()
}

/// 接下来的平台动作一直取到移出黑名单的那一个：交回它的参数。
async fn removal(napcat: &mut Answering) -> Value {
    loop {
        let action = next_platform(napcat).await;
        if action["action"] == "delete_group_blacklist" {
            return action["params"].clone();
        }
        assert_eq!(action["action"], "get_group_blacklist", "{action}");
    }
}

#[tokio::test]
async fn she_lists_everyone_blocked_and_lets_some_back_in() {
    let calls = [
        "{}",
        r#"{"users":[40101,40103,40099],"reason":"误踢"}"#,
        r#"{"users":[40102]}"#,
        r#"{"users":[40103]}"#,
        "{}",
    ];
    let (home, mut napcat) = unblocking(RANKS, &calls).await;
    let words = |said: &str| json!([plain(said)]);
    // 三个人两页：都列出来，没昵称的写号。
    let list = "阿广 (40101); 40102; 赖着的 (40103)";
    let fields = [("shown", "3"), ("total", "3"), ("list", list)];
    assert_eq!(
        asks(&home, &napcat, MANAGER, 1501, words("黑名单有谁"), 1).await,
        done("blocked", &fields)
    );
    // 一次几个：移成的、QQ 说没移成的、本来就不在名单上的各说各的；不在名单上的没交给 QQ。
    let (text, state) = asks(&home, &napcat, MANAGER, 1502, words("放他们"), 2).await;
    let wanted = [
        sentence("batch", &[("done", "1"), ("total", "3")]),
        sentence("unblocked", &[("who", "阿广 (40101)")]),
        format!(
            "赖着的 (40103): {}",
            sentence("failed", &[("detail", "not removed")])
        ),
        sentence("not-blocked", &[("who", "40099")]),
    ];
    assert_eq!((text, state), (wanted.join("\n"), "ok".to_string()));
    let asked = removal(&mut napcat).await;
    assert_eq!(asked, json!({"group_id": GROUP, "user_id": [40101, 40103]}));
    // 一个人的照一句答；一个都没移成的照 QQ 的原话。
    assert_eq!(
        asks(&home, &napcat, MANAGER, 1503, words("还有那个"), 3).await,
        done("unblocked", &[("who", "40102")])
    );
    let (text, state) = asks(&home, &napcat, MANAGER, 1504, words("他也放了"), 4).await;
    assert_eq!(state, "error");
    assert!(
        text.contains("remove from group blacklist failed"),
        "{text}"
    );
    let fields = [("shown", "1"), ("total", "1"), ("list", "赖着的 (40103)")];
    assert_eq!(
        asks(&home, &napcat, MANAGER, 1505, words("还剩谁"), 5).await,
        done("blocked", &fields)
    );
    // 只记移成了的，带名单上的昵称和理由。
    let written = records(&home);
    let kept: Vec<_> = written
        .iter()
        .map(|record| (&record["action"], &record["user"], &record["name"]))
        .collect();
    assert_eq!(
        kept,
        [
            (&json!("unblock"), &json!(40101), &json!("阿广")),
            (&json!("unblock"), &json!(40102), &Value::Null),
        ]
    );
    assert_eq!(written[0]["reason"], "误踢");
    stopped(home).await;
}

#[tokio::test]
async fn only_an_admin_can_look_at_or_change_the_list() {
    let (home, mut napcat) = unblocking(&[(OWNER, "owner")], &["{}", r#"{"users":[40101]}"#]).await;
    for (turn, message) in [(1, 1601), (2, 1602)] {
        let words = json!([plain(&format!("放他 {turn}"))]);
        assert_eq!(
            asks(&home, &napcat, OWNER, message, words, turn).await,
            refused("admin-off", &[])
        );
    }
    no_platform(&mut napcat);
    assert!(records(&home).is_empty());
    stopped(home).await;
}

#[tokio::test]
async fn wrong_numbers_are_refused_before_asking_qq() {
    let (home, mut napcat) = unblocking(RANKS, &[r#"{"users":["小明"]}"#]).await;
    let words = json!([plain("放小明")]);
    let detail = "users must be 1 to 32 QQ numbers";
    assert_eq!(
        asks(&home, &napcat, MANAGER, 1701, words, 1).await,
        refused("bad-args", &[("detail", detail)])
    );
    no_platform(&mut napcat);
    stopped(home).await;
}

//! 群里主人、白名单成员直接叫她的那一轮照会话的级别跑（施工 I-286，核心 SEC-9，2026-12-03 项目主人定）：真核心照开关拉起
//! 真桥（系统配置写 `im.whitelist`），假 NapCat 在一个群里依次 @ 她。
//!
//! - 白名单成员说的话记成 `by.trusted`，别人的不带。
//! - 别人 @ 她（问判官，判不了照回）的一轮关着（`why=member`）；白名单成员 @ 她的一轮可信（`why=trusted`）；终端管理员的照
//!   主人（`why=owner`）。核心每开一轮在运行日志记一行 `turn trust`。
//!
//! 全局装一个写进内存的订阅者（核心在测试进程里跑），一个进程只能装一次，所以这个文件单独一个测试程序，只有一个测试。

mod support;

use serde_json::json;

use miyu_log::{LevelFilter, Memory};
use miyu_session::testkit::{Play, Script};

use support::group::*;
use support::*;

/// 白名单成员。
const JIE: i64 = 20003;

/// 群里的别人。
const LIN: i64 = 20004;

/// 群。
const GROUP: i64 = 777;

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

#[tokio::test]
async fn only_the_owner_and_the_whitelist_calling_her_run_unconfined() {
    let memory = Memory::new();
    tracing::subscriber::set_global_default(miyu_log::subscriber(
        memory.clone(),
        LevelFilter::INFO,
        None,
    ))
    .expect("这个测试程序只装这一次");
    let script = Script::new([Play::Says("在的"), Play::Says("来了"), Play::Says("嗯")]);
    let whitelist = format!("whitelist = [\"qq:{JIE}\"]\n");
    let rules = "[[rule]]\nmatch = { kind = \"group\" }\n";
    let (home, mut napcat, _) = started(&script, rules, &whitelist, MEMBERS).await;
    let venue = format!("qq:30003:group:{GROUP}");
    // 一个一个叫，等上一轮完了再叫：不并进一轮。说的话各不相同，不算复读。
    let callers = [
        (LIN, ("小林", "lin"), " 在吗"),
        (JIE, ("阿杰", "jie"), " 你好呀"),
        (ADMIN, ("终端管理员", "o"), " 来一下"),
    ];
    for (turns, (number, (user, names, text))) in (1..).zip((1..).zip(callers)) {
        napcat.send(group_frame(
            GROUP,
            user,
            number,
            json!([at(BOT), plain(text)]),
            names,
        ));
        napcat.group_reply(GROUP).await;
        until_events(&home.root, &venue, |events| {
            of_kind(events, "turn.ended").len() == turns
        })
        .await;
    }
    let events = venue_events(&home.root, &venue);
    let spoken = said(&events);
    let by = |user: i64| {
        spoken
            .iter()
            .find(|event| event["by"]["id"] == format!("qq:{user}"))
            .map(|event| event["by"].clone())
            .expect("记了")
    };
    assert_eq!(by(JIE)["trusted"], true, "{spoken:#?}");
    assert!(by(LIN).get("trusted").is_none(), "{spoken:#?}");
    assert_eq!(by(ADMIN)["owner"], true, "{spoken:#?}");
    assert!(
        by(ADMIN).get("trusted").is_none(),
        "主人不用写：{spoken:#?}"
    );
    assert_eq!(
        trust_whys(&memory),
        ["member", "trusted", "owner"],
        "{:#?}",
        memory.lines()
    );
    assert!(napcat.pending().is_none(), "别的什么都不发");
    stopped(home).await;
}

//! Discord 的贴表情、撤回（施工 I-312，设计 14 第 3.6 节）：真核心拉起真程序，连本机的假 Discord。她调 `dc_react` 在那一条上贴
//! 表情；调 `dc_recall` 一次撤几条，同一个频道里新的两条照批量删一次办、记录里没有的那一条不交给平台，逐条说结局；别人删了消息
//! 记成撤回。

use serde_json::json;

use miyu_session::testkit::{Play, Script};

use crate::support::discord::{CHANNEL, GUILD, WHEN_CALLED, guild, said, started_ruled, until_dc};
use crate::support::discord_api::{BOT_ID, FakeDiscord};
use crate::support::events::{of_kind, until_events};
use crate::support::*;

/// Discord 的「其他群」打开、每一步都发。
const CARDS: &str = r#"{"others": {"dc": {"groups": {"on": true, "final_only": false}}}}"#;

/// 频道的场所编号。
fn venue() -> String {
    format!("dc:{BOT_ID}:group:{CHANNEL}")
}

/// 此刻往前 `back` 秒的一个雪花号（批量删只收不到两周的，编号里带着时刻）；`salt` 让同一秒的几个不重。
fn fresh(back: u64, salt: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("过了 1970 年")
        .as_millis();
    let millis = u64::try_from(now).expect("放得下") - back * 1000 - 1_420_070_400_000;
    ((millis << 22) + salt).to_string()
}

/// 起：Alice 先说 `earlier` 这几条（只记下），等它们进了记录。
async fn started_after(fake: &FakeDiscord, script: Script, earlier: &[&str]) -> Home {
    let (home, mut open) = started_ruled(fake, script, Some(CARDS), WHEN_CALLED).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    for id in earlier {
        fake.dispatch("MESSAGE_CREATE", said(id, CHANNEL, "今晚吃火锅"));
    }
    until_events(&home.root, &venue(), |events| {
        of_kind(events, "message.user").len() >= earlier.len()
    })
    .await;
    home
}

/// 等这个频道的头一轮完：交回工具结果的字。
async fn result(home: &Home) -> String {
    let events = until_events(&home.root, &venue(), |events| {
        !of_kind(events, "turn.ended").is_empty()
    })
    .await;
    of_kind(&events, "tool.result")[0]["body"]["blocks"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .trim_end()
        .to_string()
}

/// 到现在的 REST 调用里方法是 `method` 的：路径和参数。
fn called(fake: &FakeDiscord, method: &str) -> Vec<(String, serde_json::Value)> {
    fake.calls()
        .into_iter()
        .filter(|(used, _, _)| used == method)
        .map(|(_, path, body)| (path, body))
        .collect()
}

#[tokio::test]
async fn dc_react_puts_the_emoji_on_that_message() {
    let fake = FakeDiscord::start(true).await;
    let first = fresh(60, 1);
    let args: &'static str = format!(r#"{{"msg":"{first}","emoji":"👀"}}"#).leak();
    let script = Script::new([Play::calls(&[("dc_react", args)]), Play::Says("好")]);
    let home = started_after(&fake, script, &[&first]).await;
    fake.dispatch(
        "MESSAGE_CREATE",
        said(&fresh(5, 2), CHANNEL, &format!("<@{BOT_ID}> 贴一个")),
    );
    assert_eq!(result(&home).await, "Reacted.");
    // 判过要回的那一条上宿主自己也贴一个（出厂的 👀，回完摘掉）：这里只看她要贴的那一条贴上了。
    let wanted = format!("/channels/{CHANNEL}/messages/{first}/reactions/%F0%9F%91%80/@me");
    assert!(
        called(&fake, "PUT")
            .iter()
            .any(|(path, body)| *path == wanted && body.is_null()),
        "{:?}",
        fake.calls()
    );
    home.stop_extensions().await;
}

#[tokio::test]
async fn dc_recall_deletes_several_at_once_and_says_each_outcome() {
    let fake = FakeDiscord::start(true).await;
    let (first, second) = (fresh(60, 1), fresh(50, 2));
    let unknown = "1300000000000000404";
    let args: &'static str = format!(r#"{{"msgs":["{first}","{second}","{unknown}"]}}"#).leak();
    let script = Script::new([Play::calls(&[("dc_recall", args)]), Play::Says("撤了")]);
    let home = started_after(&fake, script, &[&first, &second]).await;
    fake.dispatch(
        "MESSAGE_CREATE",
        said(&fresh(5, 3), CHANNEL, &format!("<@{BOT_ID}> 把那两条撤了")),
    );
    assert_eq!(
        result(&home).await,
        format!(
            "Done for 2 of 3:\nmsg={first}: Recalled.\nmsg={second}: Recalled.\nmsg={unknown}: Not found: no message with that msg in this chat."
        )
    );
    // 同一个频道里新的两条：照批量删一次办；记录里没有的那一条不交给平台，也没有一条一条删。
    let bulk: Vec<(String, serde_json::Value)> = called(&fake, "POST")
        .into_iter()
        .filter(|(path, _)| path.ends_with("/bulk-delete"))
        .collect();
    assert_eq!(
        bulk,
        [(
            format!("/channels/{CHANNEL}/messages/bulk-delete"),
            json!({"messages": [first, second]})
        )]
    );
    // 没有一条一条删消息的调用（判过要回的那一条上宿主贴的表情回完会摘，那一次也是 DELETE，不算）。
    assert!(
        called(&fake, "DELETE")
            .iter()
            .all(|(path, _)| path.contains("/reactions/")),
        "{:?}",
        fake.calls()
    );
    home.stop_extensions().await;
}

#[tokio::test]
async fn a_message_someone_deleted_is_recorded_as_recalled() {
    let fake = FakeDiscord::start(true).await;
    let first = fresh(60, 1);
    let home = started_after(&fake, Script::new([Play::Says("在")]), &[&first]).await;
    fake.dispatch(
        "MESSAGE_DELETE",
        json!({"id": first, "channel_id": CHANNEL, "guild_id": GUILD}),
    );
    let records = miyu_im::dirs::state(&home.root).join("records.db");
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let recalled: Option<Option<i64>> =
            rusqlite::Connection::open(&records)
                .ok()
                .and_then(|connection| {
                    connection
                        .query_row(
                            "SELECT recalled_at FROM messages WHERE venue = ?1 AND msg = ?2",
                            rusqlite::params![venue(), first],
                            |row| row.get(0),
                        )
                        .ok()
                });
        if recalled.flatten().is_some() {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "没记成撤回：{recalled:?}"
        );
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    home.stop_extensions().await;
}

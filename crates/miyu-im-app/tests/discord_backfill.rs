//! Discord 的补拉、正在输入（施工 I-313，设计 14 第 3.7、3.8 节）：真核心拉起真程序，连本机的假 Discord。桥重启以后照每个频道记着的
//! 最后一条往后翻，漏掉的补进聊天记录、不交给她回，她自己发的不补；频道里叫她、私聊里找她（施工 I-318），她回以前先显示正在输入。

use serde_json::json;

use miyu_session::testkit::{Play, Script};

use crate::support::discord::{
    ALICE, CHANNEL, WHEN_CALLED, guild, said, started_chatting, started_ruled, until_dc,
};
use crate::support::discord_api::{BOT_ID, FakeDiscord};
use crate::support::events::{of_kind, until_events};
use crate::support::spawning::{cli, text};

/// Discord 的「其他群」打开、每一步都发。
const CARDS: &str = r#"{"others": {"dc": {"groups": {"on": true, "final_only": false}}}}"#;

/// 频道的场所编号。
fn venue() -> String {
    format!("dc:{BOT_ID}:group:{CHANNEL}")
}

/// 记录库里这个频道的字，照先后。
fn recorded(home: &crate::support::Home) -> Vec<String> {
    let records = miyu_im::dirs::state(&home.root).join("records.db");
    let Ok(connection) = rusqlite::Connection::open(&records) else {
        return Vec::new();
    };
    let Ok(mut query) =
        connection.prepare("SELECT text FROM messages WHERE venue = ?1 ORDER BY at, id")
    else {
        return Vec::new();
    };
    query
        .query_map([venue()], |row| row.get::<_, String>(0))
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default()
}

#[tokio::test]
async fn messages_missed_across_a_restart_are_backfilled_into_the_records_only() {
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([Play::Says("不该说话")]);
    let (home, mut open) = started_ruled(&fake, script.clone(), Some(CARDS), WHEN_CALLED).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    let (first, missed, hers) = (
        "1300000000000000050",
        "1300000000000000060",
        "1300000000000000070",
    );
    fake.dispatch("MESSAGE_CREATE", said(first, CHANNEL, "重启以前说的"));
    until_events(&home.root, &venue(), |events| {
        !of_kind(events, "message.user").is_empty()
    })
    .await;
    // 桥不在的时候频道里又说了两条：一条别人的（还 @ 了她），一条她自己的。翻历史回的消息不带 `guild_id`。
    let strip = |mut message: serde_json::Value| {
        message.as_object_mut().expect("是对象").remove("guild_id");
        message
    };
    let mut own = said(hers, CHANNEL, "她自己说的");
    own["author"] = json!({"id": BOT_ID, "username": "miyu_test", "bot": true});
    fake.history(
        CHANNEL,
        vec![
            strip(said(first, CHANNEL, "重启以前说的")),
            strip(said(missed, CHANNEL, &format!("<@{BOT_ID}> 漏掉的这一条"))),
            strip(own),
        ],
    );
    let before = fake.heard().len();
    let restarted = cli(&home.root, &["restart"]).await;
    assert_eq!(
        restarted.status.code(),
        Some(0),
        "{}",
        text(&restarted.stderr)
    );
    // 重新报到以后平台把服务器推一遍：那时照记着的补拉。
    fake.until_heard(before, |frame| frame["op"] == 2).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
    while !recorded(&home)
        .iter()
        .any(|text| text.contains("漏掉的这一条"))
    {
        assert!(
            tokio::time::Instant::now() < deadline,
            "没补进聊天记录：{:?}\n{:?}",
            recorded(&home),
            fake.calls()
        );
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let asked: Vec<String> = fake
        .calls()
        .into_iter()
        .filter(|(method, path, _)| method == "GET" && path.contains("/messages?"))
        .map(|(_, path, _)| path)
        .collect();
    assert_eq!(
        asked,
        [format!(
            "/channels/{CHANNEL}/messages?after={first}&limit=100"
        )],
        "照记着的最后一条往后翻，一页不满不再翻"
    );
    // 补回来的只记下：她自己说的不补，@ 了她的也不开回合、不回。
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    let texts = recorded(&home);
    assert!(
        !texts.iter().any(|text| text.contains("她自己说的")),
        "{texts:?}"
    );
    assert!(fake.messages().is_empty(), "{:?}", fake.messages());
    assert!(script.requests().is_empty(), "没请求过模型");
    home.stop_extensions().await;
}

#[tokio::test]
async fn she_shows_typing_before_she_answers() {
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([Play::Says("在呢")]);
    let (home, mut open) = started_ruled(&fake, script, Some(CARDS), WHEN_CALLED).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000080", CHANNEL, &format!("<@{BOT_ID}> 在吗")),
    );
    fake.until_message(1).await;
    let posts: Vec<String> = fake
        .calls()
        .into_iter()
        .filter(|(method, _, _)| method == "POST")
        .map(|(_, path, _)| path)
        .collect();
    let typing = posts
        .iter()
        .position(|path| *path == format!("/channels/{CHANNEL}/typing"));
    let answer = posts
        .iter()
        .position(|path| *path == format!("/channels/{CHANNEL}/messages"));
    assert!(
        typing.is_some() && typing < answer,
        "先显示正在输入、再发出去：{posts:?}"
    );
    home.stop_extensions().await;
}

#[tokio::test]
async fn she_shows_typing_in_private_before_she_answers() {
    const DM: &str = "7700000000000000009";
    let fake = FakeDiscord::start(true).await;
    let owner = format!("\"dc:{ALICE}\" = \"owner\"\n");
    let script = Script::new([Play::Says("在呢")]);
    let (home, mut open) = started_chatting(&fake, script, None, &owner).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    let mut message = said("1300000000000000081", DM, "在吗");
    let fields = message.as_object_mut().expect("是对象");
    fields.remove("guild_id");
    fields.remove("member");
    fake.dispatch("MESSAGE_CREATE", message);
    fake.until_message(1).await;
    // 「正在输入」在交成了的那一刻另起任务发，假模型当场就答：慢机器上发出去的那一段可能先记下（12-09 macOS CI 红过一次），
    // 先后不断言，只断言私聊里显示过（施工 I-337）。
    let typing = format!("/channels/{DM}/typing");
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let posts: Vec<String> = fake
            .calls()
            .into_iter()
            .filter(|(method, _, _)| method == "POST")
            .map(|(_, path, _)| path)
            .collect();
        if posts.contains(&typing) {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "私聊里显示过正在输入：{posts:?}"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    home.stop_extensions().await;
}

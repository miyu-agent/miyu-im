//! Discord 收发字（施工 I-307，设计 14 第 3.2 到 3.4 节）：真核心拉起真程序，连本机的假 Discord（`support::discord_api`）。频道里
//! 叫她，她回在那个频道；子区里叫她，回在那个子区；私聊她，回在私聊；别的机器人说的只记下、不回；发出去的只叫得到该叫的人。

use serde_json::json;

use miyu_session::testkit::{Play, Script};

use crate::support::discord::{
    ALICE, CHANNEL, GUILD, THREAD, guild, said, started_chatting, until_dc,
};
use crate::support::discord_api::{BOT_ID, FakeDiscord};

/// Discord 的「其他群」打开、每一步都发（同 Telegram 的测试）。
const CARDS: &str = r#"{"others": {"dc": {"groups": {"on": true, "final_only": false}}}}"#;

/// 叫她的一句：@ 她。
fn calling(text: &str) -> String {
    format!("<@{BOT_ID}> {text}")
}

#[tokio::test]
async fn called_in_a_channel_she_answers_there_and_pings_nobody_else() {
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([Play::Says("@everyone 在呢")]);
    let (home, mut open) = started_chatting(&fake, script, Some(CARDS), "").await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000050", CHANNEL, &calling("在吗")),
    );
    let (channel, sent) = fake.until_message(1).await;
    assert_eq!(channel, CHANNEL, "{sent}");
    assert!(
        sent["content"]
            .as_str()
            .is_some_and(|said| said.ends_with("在呢")),
        "{sent}"
    );
    // 她的字里写了 @everyone 也叫不到人：只叫得到列出来的人。
    assert_eq!(sent["allowed_mentions"]["parse"], json!([]), "{sent}");
    home.stop_extensions().await;
}

#[tokio::test]
async fn called_in_a_thread_she_answers_in_that_thread() {
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([Play::Says("在呢")]);
    let (home, mut open) = started_chatting(&fake, script, Some(CARDS), "").await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000051", THREAD, &calling("子区里问一句")),
    );
    let (channel, sent) = fake.until_message(1).await;
    assert_eq!(channel, THREAD, "回在原来的子区里：{sent}");
    // 子区算在所属频道里：会话是频道的。
    let venue = format!("dc:{BOT_ID}:group:{CHANNEL}");
    let log = std::fs::read_to_string(miyu_im::dirs::log_file(&home.root)).unwrap_or_default();
    assert!(log.contains(&venue), "场所是所属的频道：{log}");
    home.stop_extensions().await;
}

#[tokio::test]
async fn someone_talks_to_her_in_private_and_she_answers_there() {
    let fake = FakeDiscord::start(true).await;
    let owner = format!("\"dc:{ALICE}\" = \"owner\"\n");
    let script = Script::new([Play::Says("在呢")]);
    let (home, mut open) = started_chatting(&fake, script, None, &owner).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    let mut message = said("1300000000000000052", "7700000000000000009", "在吗");
    let fields = message.as_object_mut().expect("是对象");
    fields.remove("guild_id");
    fields.remove("member");
    fake.dispatch("MESSAGE_CREATE", message);
    let (channel, sent) = fake.until_message(1).await;
    // 她来过的私聊频道记着，不用再开。
    assert_eq!(channel, "7700000000000000009", "{sent}");
    assert_eq!(sent["content"], "在呢", "{sent}");
    assert!(
        fake.calls()
            .iter()
            .all(|(_, path, _)| path != "/users/@me/channels"),
        "{:?}",
        fake.calls()
    );
    home.stop_extensions().await;
}

#[tokio::test]
async fn another_bot_is_recorded_but_not_answered() {
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([Play::Says("在呢")]);
    let (home, mut open) = started_chatting(&fake, script, Some(CARDS), "").await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    // 别的机器人 @ 她：只记下。
    let mut bot = said("1300000000000000053", CHANNEL, &calling("机器人叫你"));
    bot["author"] = json!({"id": "4400000000000000099", "username": "other_bot", "bot": true});
    fake.dispatch("MESSAGE_CREATE", bot);
    // 接着人叫她：她只回这一条。
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000054", CHANNEL, &calling("人叫你")),
    );
    fake.until_message(1).await;
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert_eq!(fake.messages().len(), 1, "{:?}", fake.messages());
    let records = miyu_im::dirs::state(&home.root).join("records.db");
    let texts: Vec<String> = {
        let connection = rusqlite::Connection::open(&records).expect("开得了记录库");
        let mut query = connection
            .prepare("SELECT text FROM messages WHERE venue = ?1 ORDER BY id")
            .expect("查得了");
        let venue = format!("dc:{BOT_ID}:group:{CHANNEL}");
        query
            .query_map([venue], |row| row.get::<_, String>(0))
            .expect("查得了")
            .filter_map(Result::ok)
            .collect()
    };
    assert!(
        texts.iter().any(|text| text.contains("机器人叫你")),
        "别的机器人说的记进了聊天记录：{texts:?}（服务器 {GUILD}）"
    );
    home.stop_extensions().await;
}

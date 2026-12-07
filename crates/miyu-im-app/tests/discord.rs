//! Discord 驱动的骨架（施工 I-306，设计 14 第二、三节）：真核心拉起真程序，配置写一个机器人令牌，REST、Gateway 指本机的假服务器
//! （`support::discord_api`）。连上了报号、名字、用户名、后台开没开读消息内容、在几个服务器里；报到要的权限照后台的开关；心跳带
//! 序号；断了带着会话续接；要了不让要的权限（4014）去掉它重新报到；令牌不对（REST 的 401、Gateway 的 4004）报「令牌失效」。

use serde_json::json;

use crate::support::discord::{started, until_dc};
use crate::support::discord_api::{BOT_ID, FakeDiscord};

/// 报到要的权限：服务器、服务器里的消息、私聊。
const BASE: u64 = 1 | 1 << 9 | 1 << 12;

/// 读消息内容。
const CONTENT: u64 = 1 << 15;

#[tokio::test]
async fn a_bot_connects_identifies_and_keeps_its_heart_beating() {
    let fake = FakeDiscord::start(true).await;
    // 配置里没写 Gateway 的地址：照 `GET /gateway/bot` 问。
    let (home, mut open) = started(&fake, false).await;
    let connected = until_dc(&mut open, |one| one["connected"] == true).await;
    assert_eq!(
        connected,
        json!({
            "index": 0, "token": "set", "proxy": "env", "connected": true,
            "bot": BOT_ID, "username": "miyu_test", "name": "Miyu Bot",
            "content": true, "guilds": 2,
        })
    );
    let asked: Vec<String> = fake
        .calls()
        .into_iter()
        .map(|(method, path, _)| format!("{method} {path}"))
        .collect();
    // 连上以前照先后问这三样；连上以后在旁边登记斜杠命令的菜单（施工 I-324），那两次不在这里数。
    assert_eq!(
        asked.iter().take(3).collect::<Vec<_>>(),
        [
            "GET /users/@me",
            "GET /applications/@me",
            "GET /gateway/bot"
        ]
    );
    let identify = fake.until_heard(0, |frame| frame["op"] == 2).await;
    assert_eq!(identify["d"]["intents"], BASE | CONTENT, "{identify}");
    assert_eq!(identify["d"]["properties"]["browser"], "miyu-im");
    // 心跳带着最近收到的序号（`READY` 是第 1 件）。头一次心跳的时刻是错开的，可能比 `READY` 早、带的是空的（施工 I-317：原来
    // 断言头一次就带 1，慢机器上偶发红），所以等到带着 1 的那一次。
    fake.until_heard(0, |frame| frame["op"] == 1 && frame["d"] == 1)
        .await;
    home.stop_extensions().await;
}

#[tokio::test]
async fn a_cut_connection_resumes_with_its_session() {
    let fake = FakeDiscord::start(false).await;
    let (home, mut open) = started(&fake, true).await;
    let connected = until_dc(&mut open, |one| one["connected"] == true).await;
    // 后台没开读消息内容：不要它，照样连。
    assert_eq!(connected["content"], false, "{connected}");
    let identify = fake.until_heard(0, |frame| frame["op"] == 2).await;
    assert_eq!(identify["d"]["intents"], BASE, "{identify}");
    fake.dispatch("GUILD_CREATE", json!({"id": "2200000000000000001"}));
    fake.until_heard(0, |frame| frame["op"] == 1 && frame["d"] == 2)
        .await;
    let before = fake.heard().len();
    fake.cut();
    let resume = fake.until_heard(before, |frame| frame["op"] == 6).await;
    assert_eq!(resume["d"]["session_id"], "fake-session", "{resume}");
    assert_eq!(resume["d"]["seq"], 2, "带着断以前最后收到的序号：{resume}");
    // 续接的不重新报到，一直算连着。
    assert!(
        fake.heard()
            .iter()
            .skip(before)
            .all(|frame| frame["op"] != 2)
    );
    let still = until_dc(&mut open, |one| one["connected"] == true).await;
    assert!(still.get("trouble").is_none(), "{still}");
    home.stop_extensions().await;
}

#[tokio::test]
async fn a_session_that_is_gone_identifies_again() {
    let fake = FakeDiscord::start(true).await;
    let (home, mut open) = started(&fake, true).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.until_heard(0, |frame| frame["op"] == 2).await;
    let before = fake.heard().len();
    // 4009：会话过期，不许续接。
    fake.close(4009);
    let again = fake.until_heard(before, |frame| frame["op"] == 2).await;
    assert_eq!(again["d"]["intents"], BASE | CONTENT, "{again}");
    assert!(
        fake.heard()
            .iter()
            .skip(before)
            .all(|frame| frame["op"] != 6)
    );
    home.stop_extensions().await;
}

#[tokio::test]
async fn content_the_gateway_refuses_is_dropped_and_the_bot_still_connects() {
    // 后台说开了、Gateway 却不让要（刚关掉、还没生效这类）：4014 以后去掉读消息内容重新报到。
    let fake = FakeDiscord::start(true).await;
    fake.refuse_content(true);
    let (home, mut open) = started(&fake, true).await;
    let connected = until_dc(&mut open, |one| one["connected"] == true).await;
    assert_eq!(connected["content"], false, "{connected}");
    let asked: Vec<u64> = fake
        .heard()
        .iter()
        .filter(|frame| frame["op"] == 2)
        .filter_map(|frame| frame["d"]["intents"].as_u64())
        .collect();
    assert_eq!(asked, [BASE | CONTENT, BASE]);
    home.stop_extensions().await;
}

#[tokio::test]
async fn a_refused_token_is_reported_and_not_retried() {
    let fake = FakeDiscord::start(true).await;
    fake.unauthorized();
    let (home, mut open) = started(&fake, true).await;
    let refused = until_dc(&mut open, |one| one["trouble"] == "token").await;
    assert_eq!(refused["connected"], false, "{refused}");
    // 401 以后不再发：只问过那一次，Gateway 没连过。
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(fake.calls().len(), 1, "{:?}", fake.calls());
    assert!(fake.heard().is_empty());
    home.stop_extensions().await;
}

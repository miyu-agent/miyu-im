//! Discord 的连接在页面上新建、查、删（施工 I-308，设计 14 第 3.1 节）：真核心拉起真程序，REST 指本机的假服务器，经 im 网页的通道走一遍
//! 页面用的几个方法。令牌不对的说 `bad_token`、连不上的说 `unreachable`；对的查到机器人（号、名字、用户名、后台开没开读消息内容、在几个
//! 服务器里）、存成密钥、连接表多一项，驱动照它连上；重新检查交回同样的几格；同一个机器人再加不收；删了以后状态里没有了。

use std::time::Duration;

use serde_json::{Value, json};

use miyu_session::testkit::{Play, Script};

use crate::support::browser::{Channel, call};
use crate::support::discord::until_dc;
use crate::support::discord_api::{BOT_ID, FakeDiscord};
use crate::support::telegram::started_configured;
use crate::support::*;

/// 起一个核心和桥：Discord 的连接表空着，REST 指 `api`。交回数据根和登录好的 im 网页通道。
async fn started_at(api: &str) -> (Home, Channel) {
    let extra = format!("dc.api = \"{api}\"");
    let script = Script::new([Play::Says("在")]);
    started_configured(&extra, script, (None, ""), ("", None)).await
}

/// 问 `connections`，直到 Discord 的卡合 `wanted`：交回那一张。
async fn until_card(open: &mut Channel, wanted: impl Fn(&Value) -> bool) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    let mut id = 1000;
    loop {
        id += 1;
        let reply = call(open, id, "connections", json!({})).await;
        let found = reply["result"]["connections"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|card| card["platform"] == "dc" && wanted(card))
            .cloned();
        if let Some(card) = found {
            return card;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "等不到 Discord 的连接卡：{reply}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn a_discord_connection_is_checked_added_and_removed_from_the_page() {
    // 后台没开读消息内容：页面要照实提醒。
    let fake = FakeDiscord::start(false).await;
    let (home, mut open) = started_at(&fake.api).await;
    // 令牌不对：Discord 回 401，什么都不存。
    let wrong = call(
        &mut open,
        2,
        "connection.add",
        json!({"platform": "dc", "token": "wrong-token", "proxy": ""}),
    )
    .await;
    assert_eq!(wrong["error"]["reason"], "bad_token", "{wrong}");
    let none = call(&mut open, 3, "status", json!({"platform": "dc"})).await;
    assert_eq!(none["result"]["connections"], json!([]), "{none}");
    // 对的：查到的交回，存进连接表。
    let added = call(
        &mut open,
        4,
        "connection.add",
        json!({"platform": "dc", "token": DC_TOKEN, "proxy": "direct"}),
    )
    .await;
    assert_eq!(
        added["result"],
        json!({
            "saved": true, "bot": BOT_ID, "name": "Miyu Bot", "username": "miyu_test",
            "content": false, "guilds": 2,
        }),
        "{added}"
    );
    // 驱动照新的连接表连上：状态里出现这个连接，代理照页面交的存，卡上带用户名。
    let connected = until_dc(&mut open, |one| one["connected"] == true).await;
    assert_eq!(connected["bot"], BOT_ID, "{connected}");
    assert_eq!(connected["proxy"], "direct", "{connected}");
    assert_eq!(connected["content"], false, "{connected}");
    let card = until_card(&mut open, |card| card["connected"] == true).await;
    assert_eq!(card["username"], "miyu_test", "{card}");
    // 同一个机器人再加：不收。
    let again = call(
        &mut open,
        5,
        "connection.add",
        json!({"platform": "dc", "token": DC_TOKEN, "proxy": ""}),
    )
    .await;
    assert_eq!(again["error"]["reason"], "bot_taken", "{again}");
    // 重新检查：照表里那一个现在的令牌再查。
    let checked = call(
        &mut open,
        6,
        "connection.check",
        json!({"platform": "dc", "bot": BOT_ID}),
    )
    .await;
    assert_eq!(checked["result"]["content"], false, "{checked}");
    assert_eq!(checked["result"]["guilds"], 2, "{checked}");
    // 删了以后状态里没有了。
    let removed = call(
        &mut open,
        7,
        "connection.remove",
        json!({"platform": "dc", "bot": BOT_ID}),
    )
    .await;
    assert_eq!(removed["result"], json!({"saved": true}), "{removed}");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    let mut asked = 10;
    loop {
        asked += 1;
        let status = call(&mut open, asked, "status", json!({"platform": "dc"})).await;
        if status["result"]["connections"] == json!([]) {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "连接表没空：{status}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    home.stop_extensions().await;
}

#[tokio::test]
async fn an_unreachable_discord_is_told_apart_from_a_wrong_token() {
    // 一个没人听的端口：连不上。
    let closed = {
        let socket = std::net::TcpListener::bind("127.0.0.1:0").expect("能绑");
        socket.local_addr().expect("有地址").port()
    };
    let (home, mut open) = started_at(&format!("http://127.0.0.1:{closed}")).await;
    let lost = call(
        &mut open,
        2,
        "connection.add",
        json!({"platform": "dc", "token": DC_TOKEN, "proxy": "direct"}),
    )
    .await;
    assert_eq!(lost["error"]["reason"], "unreachable", "{lost}");
    let none = call(&mut open, 3, "status", json!({"platform": "dc"})).await;
    assert_eq!(none["result"]["connections"], json!([]), "{none}");
    home.stop_extensions().await;
}

#[tokio::test]
async fn the_chat_page_lists_servers_with_their_channels_and_only_fitting_plugins() {
    use crate::support::discord::{CHANNEL, GUILD, guild, started};
    let fake = FakeDiscord::start(true).await;
    let (home, mut open) = started(&fake, true).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    // 会话页问 Discord 那个连接的卡片：她在的服务器一行、它的文字频道一行（带着在哪个服务器）。
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    let mut id = 2000;
    let got = loop {
        id += 1;
        let got = call(&mut open, id, "cards.get", json!({"platform": "dc"})).await;
        if got["result"]["groups"]
            .as_array()
            .is_some_and(|rows| rows.len() == 2)
        {
            break got["result"].clone();
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "等不到服务器和频道：{got}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    let row = |id: &str| {
        let rows = got["groups"].as_array().expect("是数组");
        rows.iter()
            .find(|row| row["id"] == id)
            .cloned()
            .expect("有这一行")
    };
    assert_eq!(row(GUILD)["name"], "Miyu 测试服");
    assert!(row(GUILD).get("within").is_none(), "服务器没有上一层");
    assert_eq!(row(CHANNEL)["name"], "Miyu 测试服 #闲聊");
    assert_eq!(row(CHANNEL)["within"], GUILD);
    // 只给 QQ 的插件（群管理）在 Discord 的卡上用不了：页面照它不画那一页。
    let plugins = got["plugins"].as_array().expect("是数组");
    let elsewhere: Vec<&Value> = plugins
        .iter()
        .filter(|plugin| plugin["platforms"] == json!(["qq"]))
        .collect();
    assert!(!elsewhere.is_empty(), "{plugins:?}");
    assert!(
        elsewhere
            .iter()
            .all(|plugin| plugin["unusable"] == "other_platforms"),
        "{elsewhere:?}"
    );
    // 服务器的卡关着回复：给频道另设的卡抄它的。
    let server = call(
        &mut open,
        3000,
        "cards.add",
        json!({"platform": "dc", "value": GUILD}),
    )
    .await;
    assert_eq!(server["result"]["id"], GUILD, "{server}");
    let off = call(
        &mut open,
        3001,
        "cards.save_one",
        json!({"platform": "dc", "card": {"kind": "group", "id": GUILD}, "values": {"on": false}}),
    )
    .await;
    assert!(off["error"].is_null(), "{off}");
    let channel = call(
        &mut open,
        3002,
        "cards.add",
        json!({"platform": "dc", "value": CHANNEL}),
    )
    .await;
    assert_eq!(channel["result"]["id"], CHANNEL, "{channel}");
    let after = call(&mut open, 3003, "cards.get", json!({"platform": "dc"})).await;
    let cards = after["result"]["cards"]["groups"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let added = cards
        .iter()
        .find(|card| card["id"] == CHANNEL)
        .expect("有频道的卡");
    assert_eq!(added["set"]["on"], false, "{after}");
    home.stop_extensions().await;
}

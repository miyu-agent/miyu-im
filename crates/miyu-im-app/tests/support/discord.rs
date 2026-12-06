//! 起 Discord 的测试（施工 I-306）：真核心拉起真程序，配置写一个机器人令牌，REST、Gateway 指本机的假服务器（[`super::discord_api`]）。

use std::time::Duration;

use serde_json::{Value, json};

use miyu_session::testkit::{Play, Script};

use super::Home;
use super::browser::{Channel, call};
use super::discord_api::FakeDiscord;
use super::telegram::started_configured;

/// 起一个核心和桥：Discord 的连接表一个令牌，连到 `fake`；`fixed` 的把 Gateway 的地址写进配置，不然驱动照 `GET /gateway/bot` 问。
/// 交回数据根和登录好的 im 网页通道（问 Discord 的状态用）。
pub async fn started(fake: &FakeDiscord, fixed: bool) -> (Home, Channel) {
    let mut extra = format!(
        "dc.tokens = [{{ secret = \"dc\" }}]\ndc.api = \"{}\"",
        fake.api
    );
    if fixed {
        extra.push_str(&format!("\ndc.gateway = \"{}\"", fake.gateway));
    }
    let script = Script::new([Play::Says("在")]);
    started_configured(&extra, script, (None, ""), ("", None)).await
}

/// 同 [`started`]（Gateway 的地址写进配置），模型照 `script` 答，起来以前照 `cards` 写好卡片，主人对应表多 `bindings` 那几行。
pub async fn started_chatting(
    fake: &FakeDiscord,
    script: Script,
    cards: Option<&str>,
    bindings: &str,
) -> (Home, Channel) {
    let extra = format!(
        "dc.tokens = [{{ secret = \"dc\" }}]\ndc.api = \"{}\"\ndc.gateway = \"{}\"",
        fake.api, fake.gateway
    );
    started_configured(&extra, script, (cards, bindings), ("", None)).await
}

/// 测试服务器、它的文字频道、频道里的一个子区、一个论坛频道。
pub const GUILD: &str = "2200000000000000001";
/// 文字频道（场所）。
pub const CHANNEL: &str = "3300000000000000001";
/// [`CHANNEL`] 里的子区。
pub const THREAD: &str = "3300000000000000002";

/// 说话的人。
pub const ALICE: &str = "4400000000000000001";

/// 测试服务器（`GUILD_CREATE` 的内容）：机器人的身份组是 `5500000000000000001`。
pub fn guild(bot: &str) -> Value {
    json!({
        "id": GUILD, "name": "Miyu 测试服",
        "channels": [{"id": CHANNEL, "type": 0, "name": "闲聊"}],
        "threads": [{"id": THREAD, "type": 11, "name": "装机", "parent_id": CHANNEL}],
        "roles": [{"id": "5500000000000000001", "name": "Miyu", "tags": {"bot_id": bot}}],
    })
}

/// 服务器频道 `channel` 里 [`ALICE`] 说的一条（`MESSAGE_CREATE` 的内容）：编号 `id`、正文 `content`。
pub fn said(id: &str, channel: &str, content: &str) -> Value {
    json!({
        "id": id, "type": 0, "channel_id": channel, "guild_id": GUILD, "content": content,
        "author": {"id": ALICE, "username": "alice_x", "global_name": "Alice"},
        "member": {"nick": "小明"},
        "mentions": [], "mention_roles": [], "attachments": [],
    })
}

/// 问 Discord 那个驱动的状态，直到头一个连接合 `wanted`：交回那一个连接。
pub async fn until_dc(open: &mut Channel, wanted: impl Fn(&Value) -> bool) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    let mut id = 100;
    loop {
        id += 1;
        let reply = call(open, id, "status", json!({"platform": "dc"})).await;
        let first = &reply["result"]["connections"][0];
        if wanted(first) {
            return first.clone();
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "等不到 Discord 的状态：{reply}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// 同 [`started_chatting`]，场所规则（`venues.d/80-test.toml`）照 `rules` 写：工具的测试里频道只在被叫时回，别人随口说的只记下。
pub async fn started_ruled(
    fake: &FakeDiscord,
    script: Script,
    cards: Option<&str>,
    rules: &str,
) -> (Home, Channel) {
    let extra = format!(
        "dc.tokens = [{{ secret = \"dc\" }}]\ndc.api = \"{}\"\ndc.gateway = \"{}\"",
        fake.api, fake.gateway
    );
    started_configured(&extra, script, (cards, ""), (rules, None)).await
}

/// 频道只在被叫时回（不过判官）：别人随口说的只记下（同 Telegram 的 `WHEN_CALLED`，施工 I-310）。
pub const WHEN_CALLED: &str =
    "[[rule]]\nmatch = { kind = \"group\" }\ndiscipline = \"when-called\"\n";

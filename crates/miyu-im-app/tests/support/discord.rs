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

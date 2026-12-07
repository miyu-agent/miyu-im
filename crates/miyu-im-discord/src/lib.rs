//! 接入通讯平台的 Discord 驱动（施工 I-306 起，设计 14）：机器人令牌，REST 办事、Gateway（一条往外连的 WebSocket）收消息，im 不开
//! 端口；每个连接一个令牌、能单独设代理。宿主 `miyu-im` 不依赖这里；程序 `miyu-im`（`miyu-im-app`）把 [`Discord`] 和 OneBot、
//! Telegram 一起交给宿主。
//!
//! 骨架（I-306）：认出机器人（`GET /users/@me`）、后台开没开读消息内容、连 Gateway（报到、心跳、续接、重连、关闭码）、登记进宿主、
//! 限流、代理、状态、查令牌。I-307 收发字（频道、子区、私聊、引用、@、拆条、Markdown 原样发）。页面 I-308，服务器的卡片 I-309，工具 I-310，图和文件 I-311，贴表情、撤回 I-312，
//! 补拉、正在输入 I-313（设计 14 第五节）。

mod acts;
mod backfill;
mod bot;
mod commands;
mod content;
mod gateway;
mod known;
mod link;
mod media;
mod probe;
mod reactions;
mod receive;
mod rest;
mod running;
mod send;
mod session;
pub mod settings;
mod socket;
pub mod tools;

use std::sync::Arc;

use miyu_im::chat::{Cap, Platform};
use miyu_im::driver::{Driver, Gate, Probing, Reaction, Started, TokenTable};
use miyu_im::toolset::ToolSet;
use miyu_im::tuning::Tuning;
use serde_json::{Map, Value};

pub use rest::Failure;

/// 平台：场所、人、命令编号照它的名字拼（`dc:<号>`）。
pub const PLATFORM: Platform = Platform::new("dc").labeled("Discord");

/// Discord 的驱动。
#[derive(Debug, Clone, Copy, Default)]
pub struct Discord;

impl Driver for Discord {
    fn platform(&self) -> Platform {
        PLATFORM
    }

    fn caps(&self) -> &'static [Cap] {
        // Markdown 原样发、长文不画图（I-307）；取带的图、传图和文件（I-311）；撤回、贴表情（I-312）；正在输入（I-313）；斜杠命令的菜单（I-324）；别的随后面几步加（设计 14 第五节）。
        &[
            Cap::Markdown,
            Cap::Media,
            Cap::Upload,
            Cap::Recall,
            Cap::React,
            Cap::Typing,
            Cap::Menu,
        ]
    }

    fn reactions(&self) -> &'static [Reaction] {
        reactions::REACTIONS
    }

    fn reaction(&self) -> Option<&'static str> {
        // 判过要回的那一条上贴的：编号就是那个字（同 Telegram）。
        Some(reactions::SEEN)
    }

    fn settings(&self) -> &'static [&'static str] {
        settings::NAMES
    }

    fn secrets(&self) -> &'static [&'static str] {
        settings::SECRETS
    }

    fn token_table(&self) -> Option<TokenTable> {
        // 一个连接一个机器人令牌，另带代理（同 Telegram）。
        Some(TokenTable {
            tokens: "tokens",
            columns: &[("proxies", "proxy", "env")],
        })
    }

    fn probe(&self, params: Value, config: Map<String, Value>) -> Probing {
        Box::pin(probe::probe(params, config))
    }

    fn toolset(&self, tuning: &Tuning) -> Option<Arc<dyn ToolSet>> {
        // 说话、记录八件（I-310），传文件（I-311，照 `bridge.json` 的 `upload_seconds` 清 `outbox/`）；撤回、贴表情随 I-312。
        Some(Arc::new(tools::DcTools::new(tuning.upload())))
    }

    fn start(&self, gate: Arc<Gate>) -> Started {
        Box::pin(running::start(gate))
    }
}

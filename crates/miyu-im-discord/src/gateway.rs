//! Gateway 的报文（施工 I-306，设计 14 第二节，照官方文档 API v10）：纯逻辑，不碰网络。
//!
//! 一条 WebSocket 上一帧一个 JSON：`{"op", "d", "s", "t"}`。
//!
//! 1. 连上先收到 Hello（op 10），带心跳间隔；过「间隔 × 0 到 1 之间的一个数」发头一次心跳，之后每个间隔一次。
//! 2. 报到（Identify，op 2）：令牌、要的权限（[`intents`]）。成了收到 `READY`（会话号、续接用的地址）。
//! 3. 心跳（op 1）带最近收到的序号，平台回 ACK（op 11）；下一次心跳前没等到 ACK 的当连接半死，断开续接。
//! 4. 断了带着会话号和序号续接（Resume，op 6）：平台把漏的事件重放，末了 `RESUMED`。续不上（op 9 `d` 为假）就重新报到。
//! 5. 关闭码（[`closed`]）：4004 令牌不对、4014 要了没开的权限，都不许重连；4010 到 4013 是写错了；别的续接。

use serde_json::{Value, json};

/// 服务器的事（进了哪些服务器、频道表）。
const GUILDS: u64 = 1 << 0;

/// 服务器频道里的消息。
const GUILD_MESSAGES: u64 = 1 << 9;

/// 私聊里的消息。
const DIRECT_MESSAGES: u64 = 1 << 12;

/// 读消息内容：要在开发者后台手动打开，没开却要了的连接被关（4014）。
const MESSAGE_CONTENT: u64 = 1 << 15;

/// 报到时要的权限：`content` 是后台开了读消息内容。
pub fn intents(content: bool) -> u64 {
    let base = GUILDS | GUILD_MESSAGES | DIRECT_MESSAGES;
    if content {
        base | MESSAGE_CONTENT
    } else {
        base
    }
}

/// Gateway 地址 `base` 加上版本和编码（JSON、不压缩）。
pub fn address(base: &str) -> String {
    format!("{}/?v=10&encoding=json", base.trim_end_matches('/'))
}

/// 续接要带的：`READY` 给的会话号、续接用的地址，最近收到的序号。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// 会话号。
    pub id: String,
    /// 续接连哪（`resume_gateway_url`）。
    pub resume: String,
    /// 最近收到的序号。
    pub seq: u64,
}

/// 收到的一帧。
#[derive(Debug, Clone, PartialEq)]
pub enum Received {
    /// Hello：心跳间隔（毫秒）。
    Hello(u64),
    /// 一件事：名字、内容、序号。
    Dispatch {
        /// 事的名字（`READY`、`MESSAGE_CREATE`……）。
        kind: String,
        /// 内容。
        data: Value,
        /// 序号。
        seq: u64,
    },
    /// 平台要一次心跳，马上发。
    Beat,
    /// 心跳收到了。
    Acked,
    /// 平台叫重连：断开，续接。
    Reconnect,
    /// 会话不作数了：`true` 的还能续接，`false` 的重新报到。
    Invalid(bool),
}

/// 读一帧的字；读不懂的、不认识的操作码是空的。
pub fn received(text: &str) -> Option<Received> {
    let frame: Value = serde_json::from_str(text).ok()?;
    match frame["op"].as_u64()? {
        0 => Some(Received::Dispatch {
            kind: frame["t"].as_str()?.to_string(),
            data: frame["d"].clone(),
            seq: frame["s"].as_u64()?,
        }),
        1 => Some(Received::Beat),
        7 => Some(Received::Reconnect),
        9 => Some(Received::Invalid(frame["d"] == true)),
        10 => Some(Received::Hello(frame["d"]["heartbeat_interval"].as_u64()?)),
        11 => Some(Received::Acked),
        _ => None,
    }
}

/// 报到：令牌 `token`、要的权限 `intents`。
pub fn identify(token: &str, intents: u64) -> Value {
    json!({
        "op": 2,
        "d": {
            "token": token,
            "intents": intents,
            "properties": {"os": std::env::consts::OS, "browser": "miyu-im", "device": "miyu-im"},
        },
    })
}

/// 续接：令牌 `token`、会话 `session`。
pub fn resume(token: &str, session: &Session) -> Value {
    json!({
        "op": 6,
        "d": {"token": token, "session_id": session.id, "seq": session.seq},
    })
}

/// 心跳：带最近收到的序号，一件事都没收到过的带空的。
pub fn heartbeat(seq: Option<u64>) -> Value {
    json!({"op": 1, "d": seq})
}

/// `READY` 里的会话（序号照这一帧的 `seq`）；缺会话号、续接地址的是空的。
pub fn ready(data: &Value, seq: u64) -> Option<Session> {
    Some(Session {
        id: data["session_id"].as_str()?.to_string(),
        resume: data["resume_gateway_url"].as_str()?.to_string(),
        seq,
    })
}

/// 连接关了以后怎么办。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closed {
    /// 带着会话续接。
    Resume,
    /// 会话不作数了，重新报到。
    Identify,
    /// 令牌不对（4004）：不再连，等换令牌。
    Token,
    /// 要了后台没开的权限（4014）：去掉读消息内容重新报到。
    Intents,
    /// 我们写错了（4010 到 4013）：不再连。
    Fatal,
}

/// 照关闭码 `code`（没给的是空的）认怎么办。
pub fn closed(code: Option<u16>) -> Closed {
    match code {
        Some(4004) => Closed::Token,
        Some(4014) => Closed::Intents,
        Some(4010..=4013) => Closed::Fatal,
        // 正常关（1000、1001）、序号不对（4007）、会话过期（4009）：会话不作数了。
        Some(1000 | 1001 | 4007 | 4009) => Closed::Identify,
        _ => Closed::Resume,
    }
}

/// 头一次心跳等多久：间隔 `interval`（毫秒）乘 0 到 1 之间的一个数（`fraction` 是千分之几，照 999 封顶）。
pub fn first_beat(interval: u64, fraction: u32) -> std::time::Duration {
    let fraction = u64::from(fraction.min(999));
    std::time::Duration::from_millis(interval.saturating_mul(fraction) / 1000)
}

#[cfg(test)]
mod tests;

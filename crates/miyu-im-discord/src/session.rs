//! 一条连着的 Gateway（施工 I-306，报文见 [`crate::gateway`]）：连上、等 Hello、照间隔发心跳、读帧。报到还是续接、断了以后怎么办
//! 由拿着它的那一头定（[`crate::bot`]）。
//!
//! - 心跳没回应：下一次心跳该发时上一次的还没等到 ACK，当连接半死（对端不说话、TCP 也不断），交回断了（[`Ended::Lost`]）。
//! - 读帧和发心跳在同一个 [`Conn::next`] 里等：拿着它的那一头处理一件事的那一小会儿不发心跳，事要办得快（交给宿主的通道就回来）。

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::time::{Instant, Interval, MissedTickBehavior};
use tokio_tungstenite::tungstenite::Message;

use miyu_im::driver::Proxy;

use crate::gateway::{self, Closed, Received};
use crate::socket::{self, Socket};

/// 连上以后等 Hello 最多等多久。
const HELLO: Duration = Duration::from_secs(30);

/// 这条连接到头了。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    /// 平台关的、叫重连的：照它认的办（[`gateway::closed`]）。
    Closed(Closed),
    /// 连不上、读不到、心跳没回应：原因。带着会话续接。
    Lost(String),
}

/// [`Conn::next`] 等到的。
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// 一件事：名字、内容、序号。
    Event {
        /// 事的名字。
        kind: String,
        /// 内容。
        data: Value,
        /// 序号。
        seq: u64,
    },
    /// 到头了。
    Ended(Ended),
}

/// 一条连着的 Gateway。
pub struct Conn {
    socket: Socket,
    /// 心跳的钟。
    beat: Interval,
    /// 上一次心跳等到 ACK 了（还没发过的也算）。
    acked: bool,
    /// 最近收到的序号：心跳带它。
    seq: Option<u64>,
}

impl Conn {
    /// 连到 `url`（照代理 `proxy`），等到 Hello，照它给的间隔定好心跳的钟。续接的带上原来的序号 `seq`。
    ///
    /// # Errors
    ///
    /// 连不上、等不到 Hello：原因。
    pub async fn open(url: &str, proxy: &Proxy, seq: Option<u64>) -> Result<Conn, String> {
        let mut socket = socket::connect(url, proxy).await?;
        let interval = tokio::time::timeout(HELLO, hello(&mut socket))
            .await
            .map_err(|_| "hello: timeout".to_string())??;
        let period = Duration::from_millis(interval.max(1));
        let mut beat = tokio::time::interval_at(
            Instant::now() + gateway::first_beat(interval, jitter()),
            period,
        );
        beat.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Ok(Conn {
            socket,
            beat,
            acked: true,
            seq,
        })
    }

    /// 发一帧（报到、续接）。
    ///
    /// # Errors
    ///
    /// 发不出去：原因。
    pub async fn say(&mut self, payload: &Value) -> Result<(), String> {
        self.socket
            .send(Message::text(payload.to_string()))
            .await
            .map_err(|error| format!("send: {error}"))
    }

    /// 等下一件事，等的时候照钟发心跳。
    pub async fn next(&mut self) -> Step {
        loop {
            tokio::select! {
                frame = self.socket.next() => {
                    let text = match frame {
                        Some(Ok(Message::Text(text))) => text,
                        Some(Ok(Message::Close(frame))) => {
                            let code = frame.map(|frame| u16::from(frame.code));
                            return Step::Ended(Ended::Closed(gateway::closed(code)));
                        }
                        // 二进制的（没要压缩，不该有）、Ping、Pong 不管：Pong 由库自己回。
                        Some(Ok(_)) => continue,
                        Some(Err(error)) => return Step::Ended(Ended::Lost(format!("read: {error}"))),
                        None => return Step::Ended(Ended::Lost("read: closed".to_string())),
                    };
                    match gateway::received(text.as_str()) {
                        Some(Received::Dispatch { kind, data, seq }) => {
                            self.seq = Some(seq);
                            return Step::Event { kind, data, seq };
                        }
                        Some(Received::Beat) => {
                            if let Err(reason) = self.say(&gateway::heartbeat(self.seq)).await {
                                return Step::Ended(Ended::Lost(reason));
                            }
                        }
                        Some(Received::Acked) => self.acked = true,
                        Some(Received::Reconnect) => {
                            return Step::Ended(Ended::Closed(Closed::Resume));
                        }
                        Some(Received::Invalid(resumable)) => {
                            let next = if resumable { Closed::Resume } else { Closed::Identify };
                            return Step::Ended(Ended::Closed(next));
                        }
                        Some(Received::Hello(_)) | None => {}
                    }
                }
                _ = self.beat.tick() => {
                    if !self.acked {
                        return Step::Ended(Ended::Lost("heartbeat: no ack".to_string()));
                    }
                    self.acked = false;
                    if let Err(reason) = self.say(&gateway::heartbeat(self.seq)).await {
                        return Step::Ended(Ended::Lost(reason));
                    }
                }
            }
        }
    }
}

/// 读到 Hello，交回心跳间隔（毫秒）。
async fn hello(socket: &mut Socket) -> Result<u64, String> {
    loop {
        match socket.next().await {
            Some(Ok(Message::Text(text))) => {
                if let Some(Received::Hello(interval)) = gateway::received(text.as_str()) {
                    return Ok(interval);
                }
            }
            Some(Ok(Message::Close(_))) | None => return Err("hello: closed".to_string()),
            Some(Ok(_)) => {}
            Some(Err(error)) => return Err(format!("hello: {error}")),
        }
    }
}

/// 千分之几：头一次心跳错开用（文档：间隔乘 0 到 1 之间的一个数），照此刻的纳秒取，不为它带随机数的包。
fn jitter() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(500, |now| now.subsec_nanos() % 1000)
}

#[cfg(test)]
mod tests;

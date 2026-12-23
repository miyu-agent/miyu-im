//! 假 Gateway 的一条连接：报到、续接、心跳，把测试交的事照序号发出去。续接的照它带来的序号补发没收到的（真的 Discord 也这样；
//! 施工 I-358：原来不补，桥在慢机器上重连的那一下交的消息就没了，测试等不到回话）。

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

use super::super::DC_TOKEN;
use super::{BEAT, FakeDiscord, MESSAGE_CONTENT, Order};

/// 一条连进来的 Gateway。
pub(super) async fn session(stream: TcpStream, fake: FakeDiscord) {
    let Ok(mut socket) = tokio_tungstenite::accept_async(stream).await else {
        return;
    };
    let (orders, mut ordered) = mpsc::unbounded_channel();
    // 重新报到的从连上这一刻起收；以前的事是上一个会话的。
    let opened = {
        let mut state = fake.lock();
        state.live = Some(orders);
        state.seq
    };
    let hello = json!({"op": 10, "d": {"heartbeat_interval": BEAT}});
    if !said(&mut socket, &hello).await {
        return;
    }
    // 发到第几件了：报到、续接成了才有，没有的先不发。
    let mut sent = None;
    loop {
        tokio::select! {
            frame = socket.next() => {
                let Some(Ok(Message::Text(text))) = frame else {
                    return;
                };
                let Ok(frame) = serde_json::from_str::<Value>(text.as_str()) else {
                    continue;
                };
                fake.lock().heard.push(frame.clone());
                match frame["op"].as_u64() {
                    Some(1) => {
                        if !said(&mut socket, &json!({"op": 11})).await {
                            return;
                        }
                    }
                    Some(2) => {
                        if let Some(code) = refused(&fake, &frame) {
                            closed(&mut socket, code).await;
                            return;
                        }
                        let ready = json!({"op": 0, "t": "READY", "s": next_seq(&fake), "d": {
                            "session_id": "fake-session",
                            "resume_gateway_url": fake.gateway,
                            "guilds": [{"id": "2200000000000000001", "unavailable": true}, {"id": "2200000000000000002", "unavailable": true}],
                        }});
                        if !said(&mut socket, &ready).await
                            || !deliver(&mut socket, &fake, sent.insert(opened)).await
                        {
                            return;
                        }
                    }
                    Some(6) => {
                        let seen = frame["d"]["seq"].as_u64().unwrap_or_default();
                        if !deliver(&mut socket, &fake, sent.insert(seen)).await {
                            return;
                        }
                        let resumed = json!({"op": 0, "t": "RESUMED", "s": next_seq(&fake), "d": {}});
                        if !said(&mut socket, &resumed).await {
                            return;
                        }
                    }
                    _ => {}
                }
            }
            order = ordered.recv() => match order {
                Some(Order::Cut) | None => return,
                Some(Order::Close(code)) => {
                    closed(&mut socket, code).await;
                    return;
                }
                Some(Order::Deliver) => {
                    if let Some(sent) = sent.as_mut()
                        && !deliver(&mut socket, &fake, sent).await
                    {
                        return;
                    }
                }
            }
        }
    }
}

/// 报到 `frame` 让不让：令牌不对的关 4004，要了不让要的读消息内容关 4014。
fn refused(fake: &FakeDiscord, frame: &Value) -> Option<u16> {
    let wants = frame["d"]["intents"].as_u64().unwrap_or_default() & MESSAGE_CONTENT != 0;
    match (
        frame["d"]["token"] == DC_TOKEN,
        wants && fake.lock().refuse_content,
    ) {
        (false, _) => Some(4004),
        (true, true) => Some(4014),
        (true, false) => None,
    }
}

/// 第 `sent` 件以后的照先后发出去，记下发到第几件；连接断了的交回假。
async fn deliver(
    socket: &mut WebSocketStream<TcpStream>,
    fake: &FakeDiscord,
    sent: &mut u64,
) -> bool {
    let waiting: Vec<(u64, Value)> = fake
        .lock()
        .events
        .iter()
        .filter(|(seq, _)| *seq > *sent)
        .cloned()
        .collect();
    for (seq, frame) in waiting {
        if !said(socket, &frame).await {
            return false;
        }
        *sent = seq;
    }
    true
}

/// 发一帧；连接断了的交回假。
async fn said(socket: &mut WebSocketStream<TcpStream>, frame: &Value) -> bool {
    socket.send(Message::text(frame.to_string())).await.is_ok()
}

/// 照关闭码 `code` 关：发了关闭帧以后等对方读到、回了关闭（至多一秒）再放下连接。发完就断的话，对方（Windows 上尤其）可能还没读到
/// 关闭帧就先看到连接被重置，当成掉线（施工 I-313：`content_the_gateway_refuses…` 在 Windows 的 CI 上偶发多报到一次）。
async fn closed(socket: &mut WebSocketStream<TcpStream>, code: u16) {
    if socket.send(closing(code)).await.is_ok() {
        let drained = async { while let Some(Ok(_)) = socket.next().await {} };
        drop(tokio::time::timeout(Duration::from_secs(1), drained).await);
    }
}

/// 下一个序号。
fn next_seq(fake: &FakeDiscord) -> u64 {
    let mut state = fake.lock();
    state.seq += 1;
    state.seq
}

/// 关闭帧。
fn closing(code: u16) -> Message {
    Message::Close(Some(CloseFrame {
        code: CloseCode::from(code),
        reason: "".into(),
    }))
}

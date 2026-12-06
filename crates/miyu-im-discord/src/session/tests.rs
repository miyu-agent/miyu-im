use std::future::Future;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

use miyu_im::driver::Proxy;

use super::{Conn, Ended, Step};
use crate::gateway::Closed;

type Server = WebSocketStream<TcpStream>;

/// 起一个假 Gateway：连进来的那一条交给 `play`。交回连它的地址。
async fn gateway<F, Fut>(play: F) -> String
where
    F: FnOnce(Server) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("开得了");
    let port = listener.local_addr().expect("有地址").port();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("连进来了");
        play(
            tokio_tungstenite::accept_async(stream)
                .await
                .expect("握上了"),
        )
        .await;
    });
    format!("ws://127.0.0.1:{port}/?v=10&encoding=json")
}

async fn say(server: &mut Server, frame: Value) {
    server
        .send(Message::text(frame.to_string()))
        .await
        .expect("发得出");
}

async fn heard(server: &mut Server) -> Value {
    let frame = server.next().await.expect("有一帧").expect("读得到");
    serde_json::from_str(frame.to_text().expect("是字")).expect("是 JSON")
}

#[tokio::test]
async fn events_come_through_and_heartbeats_carry_the_last_sequence() {
    let url = gateway(|mut server| async move {
        say(
            &mut server,
            json!({"op": 10, "d": {"heartbeat_interval": 40}}),
        )
        .await;
        assert_eq!(heard(&mut server).await["op"], 2);
        say(
            &mut server,
            json!({"op": 0, "t": "READY", "s": 1, "d": {"session_id": "s"}}),
        )
        .await;
        // 之后的心跳带着收到的序号；回了 ACK 的接着跳。头一次心跳的时刻是错开的，可能比 `READY` 早、带的是空的（施工 I-317：
        // 原来断言每一次都带 1，慢机器上偶发红）：等到带着 1 的两次，早到的那一次照样回 ACK。
        let mut carried = 0;
        while carried < 2 {
            let beat = heard(&mut server).await;
            assert_eq!(beat["op"], 1, "{beat}");
            if beat["d"] == 1 {
                carried += 1;
            } else {
                assert_eq!(beat["d"], Value::Null, "{beat}");
            }
            say(&mut server, json!({"op": 11})).await;
        }
        // 平台要一次心跳的马上发。
        say(&mut server, json!({"op": 1, "d": null})).await;
        assert_eq!(heard(&mut server).await["op"], 1);
        say(&mut server, json!({"op": 11})).await;
        say(&mut server, json!({"op": 7, "d": null})).await;
        tokio::time::sleep(Duration::from_millis(200)).await;
    })
    .await;
    let mut conn = Conn::open(&url, &Proxy::Direct, None)
        .await
        .expect("连上了");
    conn.say(&json!({"op": 2, "d": {}})).await.expect("发得出");
    assert_eq!(
        conn.next().await,
        Step::Event {
            kind: "READY".to_string(),
            data: json!({"session_id": "s"}),
            seq: 1,
        }
    );
    assert_eq!(
        conn.next().await,
        Step::Ended(Ended::Closed(Closed::Resume))
    );
}

#[tokio::test]
async fn a_heartbeat_nobody_acks_ends_the_connection() {
    let url = gateway(|mut server| async move {
        say(
            &mut server,
            json!({"op": 10, "d": {"heartbeat_interval": 30}}),
        )
        .await;
        // 收心跳，不回 ACK。
        while server.next().await.is_some() {}
    })
    .await;
    let mut conn = Conn::open(&url, &Proxy::Direct, Some(9))
        .await
        .expect("连上了");
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(5), conn.next()).await,
        Ok(Step::Ended(Ended::Lost("heartbeat: no ack".to_string())))
    );
}

#[tokio::test]
async fn close_codes_and_invalid_sessions_say_what_to_do() {
    for (frame, close, wanted) in [
        (None, Some(4004), Closed::Token),
        (None, Some(4014), Closed::Intents),
        (None, Some(4009), Closed::Identify),
        (None, Some(4000), Closed::Resume),
        (Some(json!({"op": 9, "d": false})), None, Closed::Identify),
        (Some(json!({"op": 9, "d": true})), None, Closed::Resume),
    ] {
        let url = gateway(move |mut server| async move {
            say(
                &mut server,
                json!({"op": 10, "d": {"heartbeat_interval": 60000}}),
            )
            .await;
            if let Some(frame) = frame {
                say(&mut server, frame).await;
            }
            if let Some(code) = close {
                let frame = CloseFrame {
                    code: CloseCode::from(code),
                    reason: "".into(),
                };
                server
                    .send(Message::Close(Some(frame)))
                    .await
                    .expect("发得出");
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        })
        .await;
        let mut conn = Conn::open(&url, &Proxy::Direct, None)
            .await
            .expect("连上了");
        assert_eq!(
            conn.next().await,
            Step::Ended(Ended::Closed(wanted)),
            "{close:?}"
        );
    }
}

#[tokio::test]
async fn a_dropped_connection_is_lost_not_closed() {
    let url = gateway(|mut server| async move {
        say(
            &mut server,
            json!({"op": 10, "d": {"heartbeat_interval": 60000}}),
        )
        .await;
        // 不发关闭帧，直接断。
        drop(server);
    })
    .await;
    let mut conn = Conn::open(&url, &Proxy::Direct, None)
        .await
        .expect("连上了");
    assert!(matches!(conn.next().await, Step::Ended(Ended::Lost(_))));
}

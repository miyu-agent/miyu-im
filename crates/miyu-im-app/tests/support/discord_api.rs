//! 假的 Discord（施工 I-306）：本机回环上一个最小的 REST（HTTP/1）和一个 Gateway（WebSocket 服务端）。
//!
//! - REST：认头里的 `Authorization: Bot <令牌>`，不对的答 401。`GET /users/@me` 答机器人，`GET /applications/@me` 答后台的开关
//!   （[`FakeDiscord::content`]）和在几个服务器里，`GET /gateway/bot` 答假 Gateway 的地址，别的答 `{}`。每次调用记下方法、路径、
//!   参数（[`FakeDiscord::calls`]）。一个请求一条连接，答完就关。
//! - Gateway：连进来先发 Hello（心跳间隔 [`BEAT`] 毫秒，真的四十几秒，测试不等那么久）。报到的令牌不对关 4004；要了读消息内容、
//!   后台又没让的（[`FakeDiscord::refuse_content`]）关 4014；成了发 `READY`。续接的发 `RESUMED`。心跳回 ACK。收到的每一帧记下
//!   （[`FakeDiscord::heard`]）。测试能把连着的那一条掐断（[`FakeDiscord::cut`]）、照关闭码关（[`FakeDiscord::close`]）、交一件事
//!   （[`FakeDiscord::dispatch`]）。

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

use super::DC_TOKEN;

/// 机器人的号（雪花号，是字）。
pub const BOT_ID: &str = "1100000000000000001";

/// 假 Gateway 给的心跳间隔（毫秒）。
pub const BEAT: u64 = 150;

/// 读消息内容那一样权限的位。
const MESSAGE_CONTENT: u64 = 1 << 15;

/// 叫连着的那一条 Gateway 做的事。
enum Order {
    /// 不说一声就断。
    Cut,
    /// 照关闭码关。
    Close(u16),
    /// 交一件事。
    Dispatch(String, Value),
}

#[derive(Default)]
struct State {
    /// 后台开了读消息内容（`GET /applications/@me` 的开关）。
    content: bool,
    /// Gateway 不让要读消息内容（要了的关 4014），不管后台怎么说。
    refuse_content: bool,
    /// REST 都答 401。
    unauthorized: bool,
    calls: Vec<(String, String, Value)>,
    heard: Vec<Value>,
    /// 连着的那一条。
    live: Option<mpsc::UnboundedSender<Order>>,
    /// 发出去的序号。
    seq: u64,
    /// 经 REST 发了几条消息。
    sent: u64,
    /// 取得到的消息：`/channels/<频道>/messages/<编号>` → 内容。
    stocked: HashMap<String, Value>,
    /// 附件的地址（路径）→ 字节。
    files: HashMap<String, Vec<u8>>,
    /// 翻得到的历史：频道 → 消息。
    histories: HashMap<String, Vec<Value>>,
}

/// 一个跑着的假 Discord。
#[derive(Clone)]
pub struct FakeDiscord {
    /// REST 的地址：配置 `dc.api` 写它。
    pub api: String,
    /// Gateway 的地址：配置 `dc.gateway` 写它（不写的驱动照 `GET /gateway/bot` 问到的也是它）。
    pub gateway: String,
    state: Arc<Mutex<State>>,
}

impl FakeDiscord {
    /// 起一个：后台开没开读消息内容照 `content`。
    pub async fn start(content: bool) -> FakeDiscord {
        let rest = TcpListener::bind("127.0.0.1:0").await.expect("听得上");
        let socket = TcpListener::bind("127.0.0.1:0").await.expect("听得上");
        let api = format!("http://{}/api/v10", rest.local_addr().expect("有地址"));
        let gateway = format!("ws://{}", socket.local_addr().expect("有地址"));
        let state = Arc::new(Mutex::new(State {
            content,
            ..State::default()
        }));
        let fake = FakeDiscord {
            api,
            gateway,
            state,
        };
        let serving = fake.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = rest.accept().await {
                tokio::spawn(answer(stream, serving.clone()));
            }
        });
        let serving = fake.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = socket.accept().await {
                tokio::spawn(session(stream, serving.clone()));
            }
        });
        fake
    }

    /// Gateway 不让要读消息内容（`true`）：要了的关 4014。
    pub fn refuse_content(&self, refuse: bool) {
        self.lock().refuse_content = refuse;
    }

    /// REST 都答 401（令牌被重置了）。
    pub fn unauthorized(&self) {
        self.lock().unauthorized = true;
    }

    /// 放一条取得到的消息（施工 I-311，`GET /channels/<频道>/messages/<编号>` 答它）。
    pub fn stock(&self, channel: &str, message: &Value) {
        let id = message["id"].as_str().expect("有编号");
        self.lock().stocked.insert(
            format!("/channels/{channel}/messages/{id}"),
            message.clone(),
        );
    }

    /// 频道 `channel` 翻得到的历史是 `messages`（施工 I-313，`GET /channels/<频道>/messages?after=…` 照它答）。
    pub fn history(&self, channel: &str, messages: Vec<Value>) {
        self.lock().histories.insert(channel.to_string(), messages);
    }

    /// 放一份附件，交回它的地址（假的签名地址，在这台假服务器上）。
    pub fn file(&self, name: &str, bytes: Vec<u8>) -> String {
        let path = format!("/attachments/{name}");
        self.lock().files.insert(path.clone(), bytes);
        format!("{}{path}", self.api.trim_end_matches("/api/v10"))
    }

    /// 到现在的 REST 调用：方法、路径、参数。
    pub fn calls(&self) -> Vec<(String, String, Value)> {
        self.lock().calls.clone()
    }

    /// 到现在经 REST 发的消息：发到哪个频道、参数。
    pub fn messages(&self) -> Vec<(String, Value)> {
        self.calls()
            .into_iter()
            .filter(|(method, path, _)| method == "POST" && path.ends_with("/messages"))
            .filter_map(|(_, path, body)| {
                let channel = path.strip_prefix("/channels/")?.strip_suffix("/messages")?;
                Some((channel.to_string(), body))
            })
            .collect()
    }

    /// 等到经 REST 发了第 `count` 条消息（最多 30 秒）：交回那一条发到哪个频道、参数。
    pub async fn until_message(&self, count: usize) -> (String, Value) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(found) = self.messages().into_iter().nth(count.saturating_sub(1)) {
                return found;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "等不到第 {count} 条消息：{:?}",
                self.calls()
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Gateway 到现在收到的帧。
    pub fn heard(&self) -> Vec<Value> {
        self.lock().heard.clone()
    }

    /// 把连着的那一条掐断，不发关闭帧。
    pub fn cut(&self) {
        self.order(Order::Cut);
    }

    /// 照关闭码 `code` 关掉连着的那一条。
    pub fn close(&self, code: u16) {
        self.order(Order::Close(code));
    }

    /// 给连着的那一条交一件事。
    pub fn dispatch(&self, kind: &str, data: Value) {
        self.order(Order::Dispatch(kind.to_string(), data));
    }

    /// 等到 Gateway 收到的帧里第 `from` 帧（从 0 数）以后有一帧合 `wanted`（最多 30 秒）：交回那一帧。
    pub async fn until_heard(&self, from: usize, wanted: impl Fn(&Value) -> bool) -> Value {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(frame) = self
                .heard()
                .into_iter()
                .skip(from)
                .find(|frame| wanted(frame))
            {
                return frame;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "等不到那一帧：{:?}",
                self.heard()
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    fn order(&self, order: Order) {
        let live = self.lock().live.clone().expect("有连着的");
        drop(live.send(order));
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// 答一个 REST 请求。
async fn answer(stream: TcpStream, fake: FakeDiscord) {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    if reader.read_line(&mut line).await.is_err() {
        return;
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();
    let (mut length, mut authorization, mut kind) = (0, String::new(), String::new());
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).await.unwrap_or(0) == 0 || header == "\r\n" {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            } else if name.eq_ignore_ascii_case("authorization") {
                authorization = value.trim().to_string();
            } else if name.eq_ignore_ascii_case("content-type") {
                kind = value.trim().to_string();
            }
        }
    }
    let mut body = vec![0; length];
    if reader.read_exact(&mut body).await.is_err() {
        return;
    }
    // 发图、发文件是 `multipart/form-data`（施工 I-311）：`payload_json` 那一格照 JSON 读，文件那一格记成 `file`。
    let params: Value = match kind.split_once("boundary=") {
        Some((_, boundary)) => form(&body, boundary),
        None => serde_json::from_slice(&body).unwrap_or(Value::Null),
    };
    // 附件的地址（[`FakeDiscord::file`]）：不带令牌，交回字节。
    let stocked = fake.lock().files.get(&path).cloned();
    if let Some(bytes) = stocked {
        fake.lock().calls.push((method, path, Value::Null));
        let mut response = format!(
            "HTTP/1.1 200 X\r\ncontent-type: application/octet-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            bytes.len()
        )
        .into_bytes();
        response.extend_from_slice(&bytes);
        let mut stream = reader.into_inner();
        if stream.write_all(&response).await.is_ok() {
            drop(stream.shutdown().await);
        }
        return;
    }
    let path = path.strip_prefix("/api/v10").unwrap_or(&path).to_string();
    let (status, reply) = {
        let mut state = fake.lock();
        state.calls.push((method.clone(), path.clone(), params));
        if authorization != format!("Bot {DC_TOKEN}") || state.unauthorized {
            (401, json!({"message": "401: Unauthorized", "code": 0}))
        } else {
            let reply = match (method.as_str(), path.as_str()) {
                ("GET", "/users/@me") => {
                    json!({"id": BOT_ID, "username": "miyu_test", "global_name": "Miyu Bot", "bot": true})
                }
                ("GET", "/applications/@me") => json!({
                    "id": BOT_ID,
                    "flags": if state.content { 1u64 << 19 } else { 0 },
                    "approximate_guild_count": 2,
                }),
                ("GET", "/gateway/bot") => json!({"url": fake.gateway, "shards": 1}),
                // 翻历史（施工 I-313）：照 [`FakeDiscord::history`] 放的答，`after` 以后的、新的在前、至多 `limit` 条。
                ("GET", path)
                    if history_of(path)
                        .is_some_and(|(channel, _, _)| state.histories.contains_key(channel)) =>
                {
                    let (channel, after, limit) = history_of(path).expect("刚认过");
                    let mut found: Vec<Value> = state.histories[channel]
                        .iter()
                        .filter(|message| number(&message["id"]) > after)
                        .cloned()
                        .collect();
                    found.sort_by_key(|message| number(&message["id"]));
                    found.truncate(limit);
                    found.reverse();
                    Value::Array(found)
                }
                // 取一条消息（施工 I-311）：照 [`FakeDiscord::stock`] 放的答。
                ("GET", path) if state.stocked.contains_key(path) => state.stocked[path].clone(),
                // 开私聊频道（施工 I-307）：号照对方的号编。
                ("POST", "/users/@me/channels") => {
                    json!({"id": format!("77{}", state.calls.len()), "type": 1})
                }
                // 发消息：回一条带编号的（从 9000000000000000001 数）。
                ("POST", path) if path.starts_with("/channels/") && path.ends_with("/messages") => {
                    state.sent += 1;
                    json!({"id": (9_000_000_000_000_000_000u64 + state.sent).to_string()})
                }
                _ => json!({}),
            };
            (200, reply)
        }
    };
    let bytes = reply.to_string().into_bytes();
    let mut response = format!(
        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        bytes.len()
    )
    .into_bytes();
    response.extend_from_slice(&bytes);
    let mut stream = reader.into_inner();
    if stream.write_all(&response).await.is_ok() {
        drop(stream.shutdown().await);
    }
}

/// 雪花号写成数；读不出的是 0。
fn number(id: &Value) -> u64 {
    id.as_str()
        .and_then(|id| id.parse().ok())
        .unwrap_or_default()
}

/// 路径是不是翻历史的（`/channels/<频道>/messages?…`）：交回频道、`after`（没写的 0）、`limit`（没写的 50）。
fn history_of(path: &str) -> Option<(&str, u64, usize)> {
    let (route, query) = path.split_once('?')?;
    let channel = route
        .strip_prefix("/channels/")?
        .strip_suffix("/messages")?;
    let pick = |key: &str| {
        query
            .split('&')
            .find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
    };
    let after = pick("after")
        .and_then(|after| after.parse().ok())
        .unwrap_or(0);
    let limit = pick("limit")
        .and_then(|limit| limit.parse().ok())
        .unwrap_or(50);
    Some((channel, after, limit))
}

/// 读 `multipart/form-data` 的正文：`payload_json` 那一格的 JSON，加上文件那一格记成 `file: {filename, bytes（几个字节）, base64}`。
fn form(body: &[u8], boundary: &str) -> Value {
    use base64::Engine;
    let find =
        |hay: &[u8], needle: &[u8]| hay.windows(needle.len()).position(|part| part == needle);
    let mark = format!("--{boundary}");
    let mut read = json!({});
    let mut rest = body;
    while let Some(at) = find(rest, mark.as_bytes()) {
        rest = &rest[at + mark.len()..];
        let Some(head_end) = find(rest, b"\r\n\r\n") else {
            break;
        };
        let head = String::from_utf8_lossy(&rest[..head_end]).to_string();
        let content = &rest[head_end + 4..];
        let Some(end) = find(content, format!("\r\n{mark}").as_bytes()) else {
            break;
        };
        let value = &content[..end];
        let pick = |key: &str| {
            head.split(&format!("{key}=\""))
                .nth(1)
                .and_then(|tail| tail.split('"').next())
                .map(str::to_string)
        };
        match (pick("name").as_deref(), pick("filename")) {
            (Some("payload_json"), _) => {
                if let Ok(Value::Object(fields)) = serde_json::from_slice::<Value>(value) {
                    for (key, field) in fields {
                        read[key] = field;
                    }
                }
            }
            (Some(_), Some(filename)) => {
                read["file"] = json!({
                    "filename": filename,
                    "bytes": value.len(),
                    "base64": base64::engine::general_purpose::STANDARD.encode(value),
                });
            }
            _ => {}
        }
    }
    read
}

/// 一条连进来的 Gateway。
async fn session(stream: TcpStream, fake: FakeDiscord) {
    let Ok(mut socket) = tokio_tungstenite::accept_async(stream).await else {
        return;
    };
    let (orders, mut ordered) = mpsc::unbounded_channel();
    fake.lock().live = Some(orders);
    let hello = json!({"op": 10, "d": {"heartbeat_interval": BEAT}});
    if socket.send(Message::text(hello.to_string())).await.is_err() {
        return;
    }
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
                let reply = match frame["op"].as_u64() {
                    Some(1) => json!({"op": 11}),
                    Some(2) => {
                        let wants = frame["d"]["intents"].as_u64().unwrap_or_default() & MESSAGE_CONTENT != 0;
                        let refused = fake.lock().refuse_content;
                        let code = match (frame["d"]["token"] == DC_TOKEN, wants && refused) {
                            (false, _) => Some(4004),
                            (true, true) => Some(4014),
                            (true, false) => None,
                        };
                        if let Some(code) = code {
                            closed(&mut socket, code).await;
                            return;
                        }
                        let seq = next_seq(&fake);
                        json!({"op": 0, "t": "READY", "s": seq, "d": {
                            "session_id": "fake-session",
                            "resume_gateway_url": fake.gateway,
                            "guilds": [{"id": "2200000000000000001", "unavailable": true}, {"id": "2200000000000000002", "unavailable": true}],
                        }})
                    }
                    Some(6) => json!({"op": 0, "t": "RESUMED", "s": next_seq(&fake), "d": {}}),
                    _ => continue,
                };
                if socket.send(Message::text(reply.to_string())).await.is_err() {
                    return;
                }
            }
            order = ordered.recv() => match order {
                Some(Order::Cut) | None => return,
                Some(Order::Close(code)) => {
                    closed(&mut socket, code).await;
                    return;
                }
                Some(Order::Dispatch(kind, data)) => {
                    let frame = json!({"op": 0, "t": kind, "s": next_seq(&fake), "d": data});
                    if socket.send(Message::text(frame.to_string())).await.is_err() {
                        return;
                    }
                }
            }
        }
    }
}

/// 照关闭码 `code` 关：发了关闭帧以后等对方读到、回了关闭（至多一秒）再放下连接。发完就断的话，对方（Windows 上尤其）可能还没读到
/// 关闭帧就先看到连接被重置，当成掉线（施工 I-313：`content_the_gateway_refuses…` 在 Windows 的 CI 上偶发多报到一次）。
async fn closed(socket: &mut tokio_tungstenite::WebSocketStream<TcpStream>, code: u16) {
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

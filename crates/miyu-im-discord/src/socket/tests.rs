use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

use miyu_im::driver::Proxy;

use super::{Target, connect, target};

#[test]
fn websocket_addresses_are_read() {
    let secure = |host: &str, port| Target {
        secure: true,
        host: host.to_string(),
        port,
    };
    assert_eq!(
        target("wss://gateway.discord.gg"),
        Some(secure("gateway.discord.gg", 443))
    );
    assert_eq!(
        target("wss://gateway.discord.gg/?v=10&encoding=json"),
        Some(secure("gateway.discord.gg", 443))
    );
    assert_eq!(
        target("wss://resume.example.invalid:8443/x"),
        Some(secure("resume.example.invalid", 8443))
    );
    assert_eq!(
        target("ws://127.0.0.1:9001/?v=10"),
        Some(Target {
            secure: false,
            host: "127.0.0.1".to_string(),
            port: 9001,
        })
    );
    assert_eq!(
        target("ws://[::1]:9001").map(|target| target.host),
        Some("::1".to_string())
    );
    for bad in [
        "https://gateway.discord.gg",
        "gateway.discord.gg",
        "ws://",
        "ws://h:port",
    ] {
        assert_eq!(target(bad), None, "{bad}");
    }
}

#[tokio::test]
async fn a_plain_websocket_is_connected_directly() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("开得了");
    let port = listener.local_addr().expect("有地址").port();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("连进来了");
        let mut socket = tokio_tungstenite::accept_async(stream)
            .await
            .expect("握上了");
        socket
            .send(Message::text(r#"{"op":10}"#))
            .await
            .expect("发得出");
        socket.next().await
    });
    let url = format!("ws://127.0.0.1:{port}/?v=10&encoding=json");
    let mut socket = connect(&url, &Proxy::Direct).await.expect("连上了");
    let hello = socket.next().await.expect("有一帧").expect("读得到");
    assert_eq!(hello.to_text().expect("是字"), r#"{"op":10}"#);
    socket.send(Message::text("hi")).await.expect("发得出");
    let got = server
        .await
        .expect("跑完了")
        .expect("有一帧")
        .expect("读得到");
    assert_eq!(got.to_text().expect("是字"), "hi");
}

#[tokio::test]
async fn a_plain_websocket_is_reached_through_an_http_proxy() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let target = TcpListener::bind("127.0.0.1:0").await.expect("开得了");
    let target_port = target.local_addr().expect("有地址").port();
    let proxy = TcpListener::bind("127.0.0.1:0").await.expect("开得了");
    let proxy_port = proxy.local_addr().expect("有地址").port();
    tokio::spawn(async move {
        let (stream, _) = target.accept().await.expect("连进来了");
        let mut socket = tokio_tungstenite::accept_async(stream)
            .await
            .expect("握上了");
        socket.send(Message::text("through")).await.expect("发得出");
        socket.next().await
    });
    let asked = tokio::spawn(async move {
        let (mut client, _) = proxy.accept().await.expect("连进来了");
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(client.read_u8().await.expect("读得到"));
        }
        let mut upstream = tokio::net::TcpStream::connect(("127.0.0.1", target_port))
            .await
            .expect("连得上");
        client
            .write_all(b"HTTP/1.1 200 OK\r\n\r\n")
            .await
            .expect("写得出");
        let head = String::from_utf8(head).expect("是字");
        tokio::spawn(
            async move { tokio::io::copy_bidirectional(&mut client, &mut upstream).await },
        );
        head
    });
    let url = format!("ws://127.0.0.1:{target_port}/");
    let proxy = Proxy::Address(format!("http://127.0.0.1:{proxy_port}"));
    let mut socket = connect(&url, &proxy).await.expect("连上了");
    let first = socket.next().await.expect("有一帧").expect("读得到");
    assert_eq!(first.to_text().expect("是字"), "through");
    let head = asked.await.expect("跑完了");
    assert!(
        head.starts_with(&format!("CONNECT 127.0.0.1:{target_port} HTTP/1.1\r\n")),
        "{head}"
    );
}

#[tokio::test]
async fn nothing_listening_is_said_as_not_connected() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("开得了");
    let port = listener.local_addr().expect("有地址").port();
    drop(listener);
    let said = connect(&format!("ws://127.0.0.1:{port}/"), &Proxy::Direct)
        .await
        .err()
        .expect("连不上");
    assert!(said.starts_with("connect: "), "{said}");
    assert_eq!(
        connect("http://127.0.0.1/", &Proxy::Direct)
            .await
            .err()
            .expect("读不懂"),
        "bad gateway address"
    );
}

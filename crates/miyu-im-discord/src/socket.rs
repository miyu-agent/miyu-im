//! 连到 Gateway 的 WebSocket（施工 I-306，设计 14 第四节）：这个仓库头一个往外连的 WebSocket 客户端。
//!
//! 流自己连好：TCP 直连，或者先连代理、握好手（[`tunnel`]）；`wss://` 的再做 TLS（配置照门面整个进程共用的那一份，协议只报
//! `http/1.1`：WebSocket 的握手是 HTTP/1.1 的升级）。连好的流交给 `tokio-tungstenite` 做 WebSocket 握手。每一步都有时限，
//! 等不到的当连不上。

pub mod tunnel;

use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio_tungstenite::WebSocketStream;

use miyu_im::driver::Proxy;

/// 连上、握好手最多等多久。
const CONNECT: Duration = Duration::from_secs(20);

/// 连好的流：直连的、经代理的、套了 TLS 的都是它。
pub trait Io: AsyncRead + AsyncWrite + Unpin + Send {}

impl<T: AsyncRead + AsyncWrite + Unpin + Send> Io for T {}

/// 连上的 Gateway。
pub type Socket = WebSocketStream<Box<dyn Io>>;

/// 连到哪：走不走 TLS、主机、端口。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// `wss://`。
    pub secure: bool,
    /// 主机。
    pub host: String,
    /// 端口：没写的照协议（443、80）。
    pub port: u16,
}

/// 认 WebSocket 的地址（`ws://`、`wss://`）；读不懂的是空的。
pub fn target(url: &str) -> Option<Target> {
    let (scheme, rest) = url.trim().split_once("://")?;
    let secure = match scheme {
        "wss" => true,
        "ws" => false,
        _ => return None,
    };
    let authority = rest.split(['/', '?']).next()?;
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) if !port.ends_with(']') => (host, port.parse().ok()?),
        _ => (authority, if secure { 443 } else { 80 }),
    };
    let host = host.trim_matches(['[', ']']);
    (!host.is_empty()).then(|| Target {
        secure,
        host: host.to_string(),
        port,
    })
}

/// 连到 `url`，照这个连接的代理 `proxy`。
///
/// # Errors
///
/// 地址、代理读不懂，连不上、握不上、等不到：原因（不带令牌：令牌不在地址里）。
pub async fn connect(url: &str, proxy: &Proxy) -> Result<Socket, String> {
    let target = target(url).ok_or("bad gateway address")?;
    let hop = tunnel::via(proxy, (&target.host, target.secure), |name| {
        std::env::var(name).ok()
    })?;
    let opened = async {
        let broken = |error: std::io::Error| format!("connect: {error}");
        let mut stream = match &hop {
            Some(hop) => TcpStream::connect((hop.host.as_str(), hop.port)).await,
            None => TcpStream::connect((target.host.as_str(), target.port)).await,
        }
        .map_err(broken)?;
        stream.set_nodelay(true).map_err(broken)?;
        if let Some(hop) = &hop {
            tunnel::through(&mut stream, hop, (&target.host, target.port)).await?;
        }
        let io: Box<dyn Io> = if target.secure {
            let mut config = miyu_client::http::tls();
            config.alpn_protocols = vec![b"http/1.1".to_vec()];
            let name = rustls::pki_types::ServerName::try_from(target.host.clone())
                .map_err(|_| "bad gateway address".to_string())?;
            let secured = tokio_rustls::TlsConnector::from(Arc::new(config))
                .connect(name, stream)
                .await
                .map_err(|error| format!("tls: {error}"))?;
            Box::new(secured)
        } else {
            Box::new(stream)
        };
        let (socket, _) = tokio_tungstenite::client_async(url, io)
            .await
            .map_err(|error| format!("websocket: {error}"))?;
        Ok::<Socket, String>(socket)
    };
    tokio::time::timeout(CONNECT, opened)
        .await
        .map_err(|_| "connect: timeout".to_string())?
}

#[cfg(test)]
mod tests;

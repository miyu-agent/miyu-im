//! 经代理连到 Gateway 的那一段（施工 I-306）：认代理的地址、照环境变量找代理、HTTP 代理的 `CONNECT`、SOCKS5 的握手。握手成了以后
//! 这条流就是直通对端的，TLS、WebSocket 在它上面接着做。
//!
//! 只做用得上的：HTTP 代理（`http://`，能带用户名密码）、SOCKS5（`socks5://`、`socks5h://`，不验证或用户名密码，域名交代理解析）。
//! 代理自己走 TLS 的（`https://`）不做，报读不懂。

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use miyu_im::driver::Proxy;

/// 代理回的头最多读多少字节。
const HEAD: usize = 8 * 1024;

/// 一个代理。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hop {
    /// SOCKS5 的；不然是 HTTP 的。
    pub socks: bool,
    /// 主机。
    pub host: String,
    /// 端口。
    pub port: u16,
    /// 用户名、密码。
    pub login: Option<(String, String)>,
}

/// 认代理的地址（`http://[用户:密码@]主机[:端口]`、`socks5://…`、`socks5h://…`）。
///
/// # Errors
///
/// 读不懂、不做的写法。
pub fn hop(address: &str) -> Result<Hop, String> {
    let bad = || {
        format!(
            "bad proxy: {}",
            address.split("://").next().unwrap_or_default()
        )
    };
    let (scheme, rest) = address.trim().split_once("://").ok_or_else(bad)?;
    let socks = match scheme.to_ascii_lowercase().as_str() {
        "http" => false,
        "socks5" | "socks5h" => true,
        _ => return Err(bad()),
    };
    let rest = rest.split('/').next().unwrap_or_default();
    let (login, authority) = match rest.rsplit_once('@') {
        Some((login, authority)) => {
            let (user, password) = login.split_once(':').unwrap_or((login, ""));
            (Some((user.to_string(), password.to_string())), authority)
        }
        None => (None, rest),
    };
    let (host, port) = match authority.rsplit_once(':') {
        // 带方括号的 IPv6 地址里的冒号不是端口。
        Some((host, port)) if !port.ends_with(']') => (host, port.parse().map_err(|_| bad())?),
        _ => (authority, if socks { 1080 } else { 80 }),
    };
    let host = host.trim_matches(['[', ']']);
    if host.is_empty() {
        return Err(bad());
    }
    Ok(Hop {
        socks,
        host: host.to_string(),
        port,
        login,
    })
}

/// 连 `host`（走 TLS 的 `secure`）经哪个代理：照连接的设置 `proxy`；跟随联网设置的照环境变量（`env` 照名字给值，同 reqwest 认的那几个：
/// `HTTPS_PROXY`、`HTTP_PROXY`、`ALL_PROXY`、`NO_PROXY`，大小写都认）。直连的是空的。
///
/// # Errors
///
/// 代理的地址读不懂。
pub fn via(
    proxy: &Proxy,
    (host, secure): (&str, bool),
    env: impl Fn(&str) -> Option<String>,
) -> Result<Option<Hop>, String> {
    let either = |names: [&str; 2]| {
        names
            .iter()
            .find_map(|name| env(name))
            .filter(|v| !v.trim().is_empty())
    };
    match proxy {
        Proxy::Direct => Ok(None),
        Proxy::Address(address) => hop(address).map(Some),
        Proxy::Environment => {
            if either(["NO_PROXY", "no_proxy"]).is_some_and(|list| spared(&list, host)) {
                return Ok(None);
            }
            let own = if secure {
                ["HTTPS_PROXY", "https_proxy"]
            } else {
                ["HTTP_PROXY", "http_proxy"]
            };
            match either(own).or_else(|| either(["ALL_PROXY", "all_proxy"])) {
                Some(address) => hop(&address).map(Some),
                None => Ok(None),
            }
        }
    }
}

/// `NO_PROXY` 的单子 `list`（逗号隔开）里有没有 `host`：`*` 是全部，别的照整个主机名或它的后缀（`.example.com`、`example.com` 都认）。
fn spared(list: &str, host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    list.split(',').map(str::trim).any(|entry| {
        let entry = entry.trim_start_matches('.').to_ascii_lowercase();
        entry == "*"
            || (!entry.is_empty() && (host == entry || host.ends_with(&format!(".{entry}"))))
    })
}

/// 在连到代理的流 `stream` 上握手，握完这条流直通 `host:port`。
///
/// # Errors
///
/// 代理不答应、回的读不懂、流断了。
pub async fn through<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    hop: &Hop,
    (host, port): (&str, u16),
) -> Result<(), String> {
    if hop.socks {
        socks(stream, hop, (host, port)).await
    } else {
        connect(stream, hop, (host, port)).await
    }
}

/// HTTP 代理的 `CONNECT`。
async fn connect<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    hop: &Hop,
    (host, port): (&str, u16),
) -> Result<(), String> {
    let mut request = format!("CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\n");
    if let Some((user, password)) = &hop.login {
        let login = STANDARD.encode(format!("{user}:{password}"));
        request.push_str(&format!("Proxy-Authorization: Basic {login}\r\n"));
    }
    request.push_str("\r\n");
    let broken = |error: std::io::Error| format!("proxy: {error}");
    stream.write_all(request.as_bytes()).await.map_err(broken)?;
    // 一个字节一个字节读到空行：多读了的是对端的 TLS，不能吃掉。
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= HEAD {
            return Err("proxy: reply too long".to_string());
        }
        head.push(stream.read_u8().await.map_err(broken)?);
    }
    let line = String::from_utf8_lossy(&head);
    let status = line.split_whitespace().nth(1).unwrap_or_default();
    if status == "200" {
        Ok(())
    } else {
        Err(format!("proxy: connect refused ({status})"))
    }
}

/// SOCKS5 的握手（RFC 1928，用户名密码照 RFC 1929）：域名交代理解析。
async fn socks<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    hop: &Hop,
    (host, port): (&str, u16),
) -> Result<(), String> {
    let broken = |error: std::io::Error| format!("proxy: {error}");
    let short = |len: usize| u8::try_from(len).map_err(|_| "proxy: name too long".to_string());
    let methods: &[u8] = if hop.login.is_some() {
        &[5, 2, 0, 2]
    } else {
        &[5, 1, 0]
    };
    stream.write_all(methods).await.map_err(broken)?;
    let mut chosen = [0u8; 2];
    stream.read_exact(&mut chosen).await.map_err(broken)?;
    match (chosen, &hop.login) {
        ([5, 0], _) => {}
        ([5, 2], Some((user, password))) => {
            let mut login = vec![1, short(user.len())?];
            login.extend_from_slice(user.as_bytes());
            login.push(short(password.len())?);
            login.extend_from_slice(password.as_bytes());
            stream.write_all(&login).await.map_err(broken)?;
            let mut answered = [0u8; 2];
            stream.read_exact(&mut answered).await.map_err(broken)?;
            if answered[1] != 0 {
                return Err("proxy: login refused".to_string());
            }
        }
        _ => return Err("proxy: no usable method".to_string()),
    }
    let mut request = vec![5, 1, 0, 3, short(host.len())?];
    request.extend_from_slice(host.as_bytes());
    request.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&request).await.map_err(broken)?;
    let mut reply = [0u8; 4];
    stream.read_exact(&mut reply).await.map_err(broken)?;
    if reply[1] != 0 {
        return Err(format!("proxy: connect refused ({})", reply[1]));
    }
    // 回的绑定地址读掉：IPv4 4 字节、域名前一个字节是长度、IPv6 16 字节，再加 2 字节端口。
    let rest = match reply[3] {
        1 => 4,
        3 => usize::from(stream.read_u8().await.map_err(broken)?),
        4 => 16,
        _ => return Err("proxy: bad reply".to_string()),
    } + 2;
    let mut bound = vec![0u8; rest];
    stream.read_exact(&mut bound).await.map_err(broken)?;
    Ok(())
}

#[cfg(test)]
mod tests;

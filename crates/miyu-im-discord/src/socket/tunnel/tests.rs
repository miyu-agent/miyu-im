use tokio::io::{AsyncReadExt, AsyncWriteExt};

use miyu_im::driver::Proxy;

use super::{Hop, hop, through, via};

fn plain(socks: bool, host: &str, port: u16) -> Hop {
    Hop {
        socks,
        host: host.to_string(),
        port,
        login: None,
    }
}

#[test]
fn proxy_addresses_are_read() {
    assert_eq!(
        hop("http://127.0.0.1:7890"),
        Ok(plain(false, "127.0.0.1", 7890))
    );
    assert_eq!(
        hop(" socks5://proxy.example.invalid "),
        Ok(plain(true, "proxy.example.invalid", 1080))
    );
    assert_eq!(hop("socks5h://[::1]:1081/"), Ok(plain(true, "::1", 1081)));
    assert_eq!(hop("http://[::1]"), Ok(plain(false, "::1", 80)));
    assert_eq!(
        hop("http://me:p%40ss@10.0.0.1:3128"),
        Ok(Hop {
            login: Some(("me".to_string(), "p%40ss".to_string())),
            ..plain(false, "10.0.0.1", 3128)
        })
    );
    // 代理自己走 TLS 的、没写协议的、端口不是数的读不懂；说原因时不带用户名密码。
    for bad in [
        "https://user:secret@p.example.invalid",
        "127.0.0.1:7890",
        "http://h:port",
        "http://",
    ] {
        let said = hop(bad).expect_err(bad);
        assert!(!said.contains("secret"), "{said}");
    }
}

#[test]
fn the_proxy_follows_the_setting_then_the_environment() {
    let env = |pairs: &'static [(&'static str, &'static str)]| {
        move |name: &str| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_string())
        }
    };
    let host = ("gateway.discord.gg", true);
    assert_eq!(
        via(&Proxy::Direct, host, env(&[("HTTPS_PROXY", "http://p:1")])),
        Ok(None)
    );
    assert_eq!(
        via(&Proxy::Address("socks5://s:2".to_string()), host, env(&[])),
        Ok(Some(plain(true, "s", 2)))
    );
    // 跟随联网设置：走 TLS 的照 HTTPS_PROXY（小写的也认），没有的照 ALL_PROXY；一个都没有的直连。
    assert_eq!(
        via(
            &Proxy::Environment,
            host,
            env(&[("https_proxy", "http://p:1"), ("ALL_PROXY", "socks5://s:2")])
        ),
        Ok(Some(plain(false, "p", 1)))
    );
    assert_eq!(
        via(
            &Proxy::Environment,
            host,
            env(&[("HTTP_PROXY", "http://h:3"), ("ALL_PROXY", "socks5://s:2")])
        ),
        Ok(Some(plain(true, "s", 2)))
    );
    assert_eq!(
        via(
            &Proxy::Environment,
            ("127.0.0.1", false),
            env(&[("HTTP_PROXY", "http://h:3")])
        ),
        Ok(Some(plain(false, "h", 3)))
    );
    assert_eq!(
        via(&Proxy::Environment, host, env(&[("HTTPS_PROXY", " ")])),
        Ok(None)
    );
    assert_eq!(via(&Proxy::Environment, host, env(&[])), Ok(None));
    // NO_PROXY 里有的直连：整个主机名、后缀、`*`。
    for spared in [
        "discord.gg",
        ".discord.gg",
        "x.invalid, gateway.discord.gg",
        "*",
    ] {
        let pairs: &'static [(&str, &str)] = Box::leak(Box::new([
            ("HTTPS_PROXY", "http://p:1"),
            ("NO_PROXY", spared),
        ]));
        assert_eq!(
            via(&Proxy::Environment, host, env(pairs)),
            Ok(None),
            "{spared}"
        );
    }
    let pairs = env(&[
        ("HTTPS_PROXY", "http://p:1"),
        ("NO_PROXY", "notdiscord.gg,gg.example"),
    ]);
    assert_eq!(
        via(&Proxy::Environment, host, pairs),
        Ok(Some(plain(false, "p", 1)))
    );
    assert!(
        via(
            &Proxy::Environment,
            host,
            env(&[("HTTPS_PROXY", "nonsense")])
        )
        .is_err()
    );
}

#[tokio::test]
async fn an_http_proxy_is_asked_to_connect() {
    let (mut near, mut far) = tokio::io::duplex(1024);
    let proxy = tokio::spawn(async move {
        let mut asked = Vec::new();
        while !asked.ends_with(b"\r\n\r\n") {
            asked.push(far.read_u8().await.expect("读得到"));
        }
        far.write_all(b"HTTP/1.1 200 Connection established\r\n\r\nTLS")
            .await
            .expect("写得出");
        (String::from_utf8(asked).expect("是字"), far)
    });
    let hop = Hop {
        login: Some(("me".to_string(), "pw".to_string())),
        ..plain(false, "p", 1)
    };
    through(&mut near, &hop, ("gateway.discord.gg", 443))
        .await
        .expect("握上了");
    let (asked, _far) = proxy.await.expect("跑完了");
    assert_eq!(
        asked,
        "CONNECT gateway.discord.gg:443 HTTP/1.1\r\nHost: gateway.discord.gg:443\r\nProxy-Authorization: Basic bWU6cHc=\r\n\r\n"
    );
    // 空行后面的是对端的，没被吃掉。
    let mut next = [0u8; 3];
    near.read_exact(&mut next).await.expect("读得到");
    assert_eq!(&next, b"TLS");
}

#[tokio::test]
async fn an_http_proxy_that_refuses_is_said() {
    let (mut near, mut far) = tokio::io::duplex(1024);
    tokio::spawn(async move {
        let mut asked = [0u8; 16];
        drop(far.read(&mut asked).await);
        far.write_all(b"HTTP/1.1 407 Proxy Authentication Required\r\n\r\n")
            .await
            .expect("写得出");
        far
    });
    let said = through(&mut near, &plain(false, "p", 1), ("h", 443))
        .await
        .expect_err("没握上");
    assert_eq!(said, "proxy: connect refused (407)");
}

#[tokio::test]
async fn a_socks5_proxy_is_greeted_logged_into_and_asked() {
    let (mut near, mut far) = tokio::io::duplex(1024);
    let proxy = tokio::spawn(async move {
        let mut greeting = [0u8; 4];
        far.read_exact(&mut greeting).await.expect("读得到");
        far.write_all(&[5, 2]).await.expect("写得出");
        let mut login = [0u8; 7];
        far.read_exact(&mut login).await.expect("读得到");
        far.write_all(&[1, 0]).await.expect("写得出");
        let mut request = [0u8; 4 + 1 + 3 + 2];
        far.read_exact(&mut request).await.expect("读得到");
        // 回的绑定地址是域名的也读得掉。
        far.write_all(&[5, 0, 0, 3, 2, b'o', b'k', 0, 80, b'!'])
            .await
            .expect("写得出");
        (greeting, login, request, far)
    });
    let hop = Hop {
        login: Some(("me".to_string(), "pw".to_string())),
        ..plain(true, "s", 2)
    };
    through(&mut near, &hop, ("a.b", 443))
        .await
        .expect("握上了");
    let (greeting, login, request, _far) = proxy.await.expect("跑完了");
    assert_eq!(greeting, [5, 2, 0, 2]);
    assert_eq!(login, [1, 2, b'm', b'e', 2, b'p', b'w']);
    assert_eq!(request, [5, 1, 0, 3, 3, b'a', b'.', b'b', 1, 187]);
    assert_eq!(near.read_u8().await.expect("读得到"), b'!');
}

#[tokio::test]
async fn a_socks5_proxy_that_refuses_is_said() {
    let (mut near, mut far) = tokio::io::duplex(1024);
    tokio::spawn(async move {
        let mut greeting = [0u8; 3];
        far.read_exact(&mut greeting).await.expect("读得到");
        far.write_all(&[5, 0]).await.expect("写得出");
        let mut request = [0u8; 4 + 1 + 1 + 2];
        far.read_exact(&mut request).await.expect("读得到");
        far.write_all(&[5, 5, 0, 1]).await.expect("写得出");
        far
    });
    let said = through(&mut near, &plain(true, "s", 2), ("h", 443))
        .await
        .expect_err("没握上");
    assert_eq!(said, "proxy: connect refused (5)");
}

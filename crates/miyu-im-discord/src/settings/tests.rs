use serde_json::{Map, Value, json};

use miyu_im::driver::Proxy;

use super::{OFFICIAL, read};

fn config(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

#[test]
fn connections_follow_the_token_column() {
    let config = config(json!({
        "tokens": ["a.b.c", "", "a.b.c", "d.e.f", 7],
        "proxies": ["direct", "env", "direct", "socks5://127.0.0.1:1080"],
    }));
    let (all, endpoints) = read(&config, |_| None);
    // 同一个令牌写了两次的只认第一个；空的、不是字的照旧算一个连接。
    let seen: Vec<(usize, bool)> = all
        .iter()
        .map(|one| (one.index, one.token.is_some()))
        .collect();
    assert_eq!(seen, [(0, true), (1, false), (3, true), (4, false)]);
    assert_eq!(all[0].proxy, Proxy::Direct);
    assert_eq!(
        all[2].proxy,
        Proxy::Address("socks5://127.0.0.1:1080".to_string())
    );
    // 代理那一列少了的照跟随联网设置。
    assert_eq!(all[3].proxy, Proxy::Environment);
    assert_eq!(endpoints.api, OFFICIAL);
    assert_eq!(endpoints.gateway, None);
}

#[test]
fn addresses_are_read_and_bad_ones_fall_back() {
    let written = config(json!({
        "api": " http://127.0.0.1:9000/api/v10/ ",
        "gateway": "ws://127.0.0.1:9001/",
    }));
    let (_, endpoints) = read(&written, |_| None);
    assert_eq!(endpoints.api, "http://127.0.0.1:9000/api/v10");
    assert_eq!(endpoints.gateway.as_deref(), Some("ws://127.0.0.1:9001"));
    // 读不懂的照清单的默认值，默认值也没有的照出厂的；Gateway 读不懂的照 REST 问。
    let bad = config(json!({"api": "ftp://x", "gateway": "http://x"}));
    let (_, endpoints) = read(&bad, |name| {
        (name == "api").then(|| json!("https://example.invalid/api"))
    });
    assert_eq!(endpoints.api, "https://example.invalid/api");
    assert_eq!(endpoints.gateway, None);
    assert_eq!(read(&bad, |_| None).1.api, OFFICIAL);
}

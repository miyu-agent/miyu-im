use std::time::Duration;

use serde_json::{Value, json};

use super::{Failure, Read, read, route, spent};

#[test]
fn routes_keep_the_top_id_and_fold_the_rest() {
    // 桶照最上面那个号分：频道号留着，消息号换掉。
    assert_eq!(
        route("POST", "/channels/123/messages"),
        "POST/channels/123/messages"
    );
    assert_eq!(
        route("DELETE", "/channels/123/messages/456"),
        "DELETE/channels/123/messages/_"
    );
    assert_eq!(
        route("GET", "/channels/123/messages?limit=100&after=9"),
        "GET/channels/123/messages"
    );
    // 贴的表情不分：后面的都换掉。
    assert_eq!(
        route(
            "PUT",
            "/channels/123/messages/456/reactions/%F0%9F%91%80/@me"
        ),
        "PUT/channels/123/messages/_/reactions/_/_"
    );
    assert_eq!(
        route("GET", "/guilds/7/members/8"),
        "GET/guilds/7/members/_"
    );
    // 不带号的照原样；方法不同的不是一条路线。
    assert_eq!(route("GET", "/users/@me"), "GET/users/@me");
    assert_ne!(route("GET", "/users/@me"), route("PATCH", "/users/@me"));
}

#[test]
fn a_spent_bucket_says_how_long_to_wait() {
    assert_eq!(
        spent(Some("0"), Some("1.5")),
        Some(Duration::from_millis(1500))
    );
    assert_eq!(spent(Some("3"), Some("1.5")), None);
    assert_eq!(spent(None, Some("1.5")), None);
    assert_eq!(spent(Some("0"), None), None);
    assert_eq!(spent(Some("0"), Some("soon")), None);
    assert_eq!(spent(Some("0"), Some("-1")), None);
}

#[test]
fn responses_are_read_by_status() {
    assert_eq!(
        read(200, br#"{"id":"1"}"#),
        Read::Done(Ok(json!({"id": "1"})))
    );
    // 没有正文的（204）是空的。
    assert_eq!(read(204, b""), Read::Done(Ok(Value::Null)));
    assert_eq!(
        read(401, br#"{"message":"401: Unauthorized","code":0}"#),
        Read::Done(Err(Failure::Unauthorized))
    );
    assert_eq!(
        read(403, br#"{"message":"Missing Permissions","code":50013}"#),
        Read::Done(Err(Failure::Failed {
            status: 403,
            code: 50013,
            message: "Missing Permissions".to_string(),
        }))
    );
    // 回的不是 JSON 的当网络出错（代理、网关的错误页）。
    assert_eq!(
        read(502, b"<html>bad gateway</html>"),
        Read::Done(Err(Failure::Network("http 502, not json".to_string())))
    );
    assert_eq!(
        read(200, b"<html>"),
        Read::Done(Err(Failure::Network("http 200, not json".to_string())))
    );
}

#[test]
fn a_429_says_how_long_and_whether_everything_waits() {
    assert_eq!(
        read(
            429,
            br#"{"message":"You are being rate limited.","retry_after":0.25,"global":false}"#
        ),
        Read::Limited {
            after: Duration::from_millis(250),
            global: false,
        }
    );
    assert_eq!(
        read(429, br#"{"retry_after":2,"global":true}"#),
        Read::Limited {
            after: Duration::from_secs(2),
            global: true,
        }
    );
    // 没说等多久的（代理回的 429）等一秒。
    assert_eq!(
        read(429, b""),
        Read::Limited {
            after: Duration::from_secs(1),
            global: false,
        }
    );
}

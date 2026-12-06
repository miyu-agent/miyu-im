use std::time::Duration;

use serde_json::json;

use super::{
    Closed, Received, Session, address, closed, first_beat, heartbeat, identify, intents, ready,
    received, resume,
};

#[test]
fn intents_ask_for_content_only_when_it_is_switched_on() {
    // GUILDS、GUILD_MESSAGES、DIRECT_MESSAGES；读消息内容是 1 << 15。
    assert_eq!(intents(false), 1 | 512 | 4096);
    assert_eq!(intents(true), 1 | 512 | 4096 | 32768);
}

#[test]
fn the_address_carries_version_and_encoding() {
    assert_eq!(
        address("wss://gateway.discord.gg/"),
        "wss://gateway.discord.gg/?v=10&encoding=json"
    );
    assert_eq!(
        address("ws://127.0.0.1:9001"),
        "ws://127.0.0.1:9001/?v=10&encoding=json"
    );
}

#[test]
fn frames_are_read_by_their_opcode() {
    assert_eq!(
        received(r#"{"op":10,"d":{"heartbeat_interval":41250}}"#),
        Some(Received::Hello(41250))
    );
    assert_eq!(
        received(r#"{"op":0,"t":"MESSAGE_CREATE","s":7,"d":{"id":"1"}}"#),
        Some(Received::Dispatch {
            kind: "MESSAGE_CREATE".to_string(),
            data: json!({"id": "1"}),
            seq: 7,
        })
    );
    assert_eq!(received(r#"{"op":1,"d":null}"#), Some(Received::Beat));
    assert_eq!(received(r#"{"op":11}"#), Some(Received::Acked));
    assert_eq!(received(r#"{"op":7,"d":null}"#), Some(Received::Reconnect));
    assert_eq!(
        received(r#"{"op":9,"d":true}"#),
        Some(Received::Invalid(true))
    );
    assert_eq!(
        received(r#"{"op":9,"d":false}"#),
        Some(Received::Invalid(false))
    );
    // 读不懂的、不认识的操作码、缺序号的事不认。
    assert_eq!(received("not json"), None);
    assert_eq!(received(r#"{"op":99}"#), None);
    assert_eq!(received(r#"{"op":0,"t":"X","d":{}}"#), None);
    assert_eq!(received(r#"{"op":10,"d":{}}"#), None);
}

#[test]
fn identify_resume_and_heartbeat_are_written_as_documented() {
    let said = identify("tok", 4609);
    assert_eq!(said["op"], 2);
    assert_eq!(said["d"]["token"], "tok");
    assert_eq!(said["d"]["intents"], 4609);
    assert_eq!(said["d"]["properties"]["browser"], "miyu-im");
    let session = Session {
        id: "abc".to_string(),
        resume: "wss://resume.example.invalid".to_string(),
        seq: 1337,
    };
    assert_eq!(
        resume("tok", &session),
        json!({"op": 6, "d": {"token": "tok", "session_id": "abc", "seq": 1337}})
    );
    assert_eq!(heartbeat(Some(42)), json!({"op": 1, "d": 42}));
    assert_eq!(heartbeat(None), json!({"op": 1, "d": null}));
}

#[test]
fn ready_gives_the_session_to_resume_with() {
    let data = json!({"session_id": "abc", "resume_gateway_url": "wss://r.example.invalid"});
    assert_eq!(
        ready(&data, 1),
        Some(Session {
            id: "abc".to_string(),
            resume: "wss://r.example.invalid".to_string(),
            seq: 1,
        })
    );
    assert_eq!(ready(&json!({"session_id": "abc"}), 1), None);
}

#[test]
fn close_codes_say_what_to_do_next() {
    assert_eq!(closed(Some(4004)), Closed::Token);
    assert_eq!(closed(Some(4014)), Closed::Intents);
    for code in 4010..=4013 {
        assert_eq!(closed(Some(code)), Closed::Fatal, "{code}");
    }
    for code in [1000, 1001, 4007, 4009] {
        assert_eq!(closed(Some(code)), Closed::Identify, "{code}");
    }
    // 没给关闭码的、别的（4000 到 4003、4005、4008、1006……）带着会话续接。
    for code in [
        None,
        Some(1006),
        Some(4000),
        Some(4003),
        Some(4005),
        Some(4008),
    ] {
        assert_eq!(closed(code), Closed::Resume, "{code:?}");
    }
}

#[test]
fn the_first_heartbeat_waits_a_fraction_of_the_interval() {
    assert_eq!(first_beat(40_000, 0), Duration::ZERO);
    assert_eq!(first_beat(40_000, 500), Duration::from_secs(20));
    // 千分之几照 999 封顶：不会等满一个间隔。
    assert_eq!(first_beat(40_000, 5000), Duration::from_millis(39_960));
}

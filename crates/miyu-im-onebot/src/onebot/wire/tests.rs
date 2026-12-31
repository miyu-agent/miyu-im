//! OneBot 的一条连接（施工 I-2 上）：被顶掉时在等的当场失败、写一帧关闭；取东西照给的时限等，比一次调用久。钟是停住的
//! （`start_paused`）。

use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

use super::{Wire, avatar_url};
use miyu_im::chat::{CallError, Face, Fetch, Id, Lead, Link, Outgoing, To};

/// 一次调用最多等 10 秒。
const TIMEOUT: Duration = Duration::from_secs(10);

/// 写出去的一帧动作。
async fn frame(frames: &mut mpsc::Receiver<Message>) -> Value {
    match frames.recv().await {
        Some(Message::Text(text)) => serde_json::from_str(&text).expect("是 JSON"),
        other => panic!("不是一帧动作：{other:?}"),
    }
}

#[tokio::test(start_paused = true)]
async fn closing_fails_what_waits_and_tells_the_peer() {
    let (out, mut frames) = mpsc::channel(8);
    let wire = Wire::new(out, TIMEOUT, (String::new(), String::new()));
    let pending = wire
        .calls
        .begin(&wire.out, "get_msg", json!({}))
        .await
        .expect("放进去了");
    let _ = frame(&mut frames).await;
    wire.close();
    assert_eq!(
        pending.wait().await,
        Err(CallError::Closed),
        "当场失败，不等到时限"
    );
    assert!(
        matches!(frames.recv().await, Some(Message::Close(_))),
        "写了一帧关闭"
    );
    assert_eq!(
        wire.recall(&To::Group(Id::from(1)), "1").await,
        Err(CallError::Closed)
    );
}

#[tokio::test(start_paused = true)]
async fn fetching_waits_as_long_as_it_was_given() {
    let (out, mut frames) = mpsc::channel(8);
    let wire = std::sync::Arc::new(Wire::new(out, TIMEOUT, (String::new(), String::new())));
    let fetching = tokio::spawn({
        let wire = std::sync::Arc::clone(&wire);
        async move { wire.fetch(Fetch::File, "f", Duration::from_secs(60)).await }
    });
    let sent = frame(&mut frames).await;
    assert_eq!(sent["action"], "get_file");
    tokio::time::sleep(Duration::from_secs(30)).await;
    let data = json!({"file_name": " a.mp4 ", "base64": "base64://AA=="});
    assert!(
        wire.calls
            .answer(json!({"status": "ok", "data": data, "echo": sent["echo"]}))
    );
    let located = fetching
        .await
        .expect("没崩")
        .expect("一次调用的时限过了也还在等");
    assert_eq!(located.name.as_deref(), Some("a.mp4"));
}

#[tokio::test(start_paused = true)]
async fn a_picture_waits_longer_than_a_line_of_text() {
    // 施工 I-129：发图 NapCat 要先传上 QQ 才回，偶尔过了一次调用的时限，图其实到了；发图等 `media_wait`，文字照一次调用的时限。
    let (out, mut frames) = mpsc::channel(8);
    let wire = std::sync::Arc::new(
        Wire::new(out, TIMEOUT, (String::new(), String::new())).media_wait(Duration::from_secs(30)),
    );
    let to = || To::Group(Id::from(1));
    let picture = tokio::spawn({
        let wire = std::sync::Arc::clone(&wire);
        async move {
            let lead = Lead::default();
            let outgoing = Outgoing::Image {
                file: "base64://AA==",
                sticker: false,
                lead: &lead,
            };
            wire.send(to(), outgoing).await
        }
    });
    let sent = frame(&mut frames).await;
    let text = tokio::spawn({
        let wire = std::sync::Arc::clone(&wire);
        async move {
            let lead = Lead::default();
            let outgoing = Outgoing::Text {
                text: "在",
                lead: &lead,
            };
            wire.send(to(), outgoing).await
        }
    });
    let _ = frame(&mut frames).await;
    tokio::time::sleep(Duration::from_secs(20)).await;
    let data = json!({"message_id": 7});
    assert!(
        wire.calls
            .answer(json!({"status": "ok", "data": data, "echo": sent["echo"]}))
    );
    assert_eq!(
        picture.await.expect("没崩"),
        Ok(Some("7".to_string())),
        "过了一次调用的时限，图还在等"
    );
    assert_eq!(
        text.await.expect("没崩"),
        Err(CallError::Timeout),
        "文字照一次调用的时限"
    );
}

/// 发一段带着引用和 @ 的语音，交回等它的那个任务。
fn voiced(
    wire: &std::sync::Arc<Wire>,
) -> tokio::task::JoinHandle<Result<Option<String>, CallError>> {
    let wire = std::sync::Arc::clone(wire);
    tokio::spawn(async move {
        let lead = Lead {
            reply: Some("77".into()),
            at: Some("1001".into()),
            more: Vec::new(),
            answers: None,
        };
        let outgoing = Outgoing::Voice {
            file: "base64://AA==",
            media_type: "audio/mpeg",
            name: "say.mp3",
            lead: &lead,
        };
        wire.send(To::Group(Id::from(1)), outgoing).await
    })
}

#[tokio::test(start_paused = true)]
async fn a_voice_that_went_out_is_followed_by_its_quote_and_mention() {
    // 施工 I-315（12-07 项目主人报）：QQ 的语音带不了引用和 @，发成了以后紧跟着补一条只有引用和 @ 的。
    let (out, mut frames) = mpsc::channel(8);
    let wire = std::sync::Arc::new(Wire::new(out, TIMEOUT, (String::new(), String::new())));
    let voice = voiced(&wire);
    let sent = frame(&mut frames).await;
    assert_eq!(
        sent["params"]["message"],
        json!([{"type": "record", "data": {"file": "base64://AA=="}}]),
        "语音单独一条"
    );
    assert!(frames.try_recv().is_err(), "语音回了以前不补");
    assert!(
        wire.calls
            .answer(json!({"status": "ok", "data": {"message_id": 7}, "echo": sent["echo"]}))
    );
    let after = frame(&mut frames).await;
    assert_eq!(
        after["params"]["message"],
        json!([
            {"type": "reply", "data": {"id": "77"}},
            {"type": "at", "data": {"qq": "1001"}},
            {"type": "text", "data": {"text": " "}},
        ])
    );
    assert!(
        wire.calls
            .answer(json!({"status": "ok", "data": {"message_id": 8}, "echo": after["echo"]}))
    );
    assert_eq!(
        voice.await.expect("没崩"),
        Ok(Some("7".to_string())),
        "交回的是语音那一条的编号"
    );
}

#[tokio::test(start_paused = true)]
async fn a_voice_that_failed_is_not_followed_by_a_lone_mention() {
    let (out, mut frames) = mpsc::channel(8);
    let wire = std::sync::Arc::new(Wire::new(out, TIMEOUT, (String::new(), String::new())));
    let voice = voiced(&wire);
    let sent = frame(&mut frames).await;
    assert!(
        wire.calls
            .answer(json!({"status": "failed", "retcode": 1200, "message": "语音转码失败", "echo": sent["echo"]}))
    );
    assert!(matches!(
        voice.await.expect("没崩"),
        Err(CallError::Failed { .. })
    ));
    assert!(frames.try_recv().is_err(), "语音没发成的不补");
}

#[test]
fn qq_avatars_come_from_the_templates() {
    // 施工 I-82：QQ 的头像照地址模板拼，号要是正整数；模板空着的没有。
    let templates = (
        "https://u/{id}.png".to_string(),
        "https://g/{id}.png".to_string(),
    );
    let url = |face| avatar_url(&templates, &face);
    assert_eq!(
        url(Face::User(Id::from(10001))).as_deref(),
        Some("https://u/10001.png")
    );
    assert_eq!(
        url(Face::Group(Id::from(777))).as_deref(),
        Some("https://g/777.png")
    );
    assert_eq!(url(Face::Group(Id::from(-100))), None, "不是正整数");
    assert_eq!(url(Face::User(Id::new("abc").expect("合写法"))), None);
    let empty = (String::new(), String::new());
    assert_eq!(
        avatar_url(&empty, &Face::User(Id::from(1))),
        None,
        "模板空着"
    );
}

#[test]
fn message_ids_napcat_gives_are_read_as_text() {
    // 施工 I-82：NapCat 回的编号数、字都读成字；写回去照原样（`delete_msg`，施工 O-31）。
    use crate::onebot::{delete_msg, message_id};
    assert_eq!(message_id(&json!(77)).as_deref(), Some("77"));
    assert_eq!(message_id(&json!(" 78 ")).as_deref(), Some("78"));
    assert_eq!(message_id(&json!("")), None);
    assert_eq!(message_id(&json!(null)), None);
    assert_eq!(delete_msg("77").1, json!({"message_id": "77"}));
}

#[tokio::test(start_paused = true)]
async fn groups_are_asked_fresh_and_the_kept_list_answers_when_that_fails() {
    // 施工 I-361：先要现取的；QQ 端说没成、等不到的，再要它记着的；连接断了的不再问。
    let (out, mut frames) = mpsc::channel(8);
    let wire = std::sync::Arc::new(Wire::new(out, TIMEOUT, (String::new(), String::new())));
    let asking = || {
        let wire = std::sync::Arc::clone(&wire);
        tokio::spawn(async move { wire.groups().await })
    };
    let kept = json!([{"group_id": 1, "group_name": "老名字"}]);
    for silent in [false, true] {
        let asked = asking();
        let fresh = frame(&mut frames).await;
        assert_eq!(fresh["action"], "get_group_list");
        assert_eq!(fresh["params"], json!({"no_cache": true}));
        if !silent {
            let failed =
                json!({"status": "failed", "message": "refresh failed", "echo": fresh["echo"]});
            assert!(wire.calls.answer(failed));
        }
        let again = frame(&mut frames).await;
        assert_eq!(again["params"], json!({"no_cache": false}));
        assert!(
            wire.calls
                .answer(json!({"status": "ok", "data": kept, "echo": again["echo"]}))
        );
        let listed = asked.await.expect("没崩").expect("照记着的列");
        assert_eq!(listed[0].name.as_deref(), Some("老名字"));
    }
    let asked = asking();
    let _ = frame(&mut frames).await;
    wire.calls.close();
    assert_eq!(asked.await.expect("没崩"), Err(CallError::Closed));
    assert!(frames.try_recv().is_err(), "断了的不再问");
}

#[tokio::test(start_paused = true)]
async fn a_group_name_comes_from_the_list_and_a_failed_fresh_ask_stays_failed() {
    // 施工 I-361：要现取的没成就是没成，退不退由宿主定；列表里没有的、没有名字的是空的。
    let (out, mut frames) = mpsc::channel(8);
    let wire = std::sync::Arc::new(Wire::new(out, TIMEOUT, (String::new(), String::new())));
    let asking = |group: i64, fresh: bool| {
        let wire = std::sync::Arc::clone(&wire);
        tokio::spawn(async move { wire.group_name(&Id::from(group), fresh).await })
    };
    let list = json!([{"group_id": 1, "group_name": " 摸鱼群 "}, {"group_id": 2}]);
    for (group, fresh, name) in [
        (1, true, Some(" 摸鱼群 ")),
        (2, false, None),
        (3, true, None),
    ] {
        let asked = asking(group, fresh);
        let sent = frame(&mut frames).await;
        assert_eq!(sent["action"], "get_group_list");
        assert_eq!(sent["params"], json!({"no_cache": fresh}));
        assert!(
            wire.calls
                .answer(json!({"status": "ok", "data": list, "echo": sent["echo"]}))
        );
        assert_eq!(asked.await.expect("没崩"), Ok(name.map(str::to_string)));
    }
    let asked = asking(1, true);
    let _ = frame(&mut frames).await;
    assert_eq!(asked.await.expect("没崩"), Err(CallError::Timeout));
    assert!(frames.try_recv().is_err(), "不自己退");
}

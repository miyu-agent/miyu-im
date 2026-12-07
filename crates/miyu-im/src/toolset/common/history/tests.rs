//! 查聊天记录的参数、每一行的样子（施工 C-1 下）。

use serde_json::json;

use super::*;

/// 东八区。
fn east8() -> TimeZone {
    TimeZone::fixed(jiff::tz::offset(8))
}

/// `user` 写错时答的（QQ 的那一句）。
const BAD_USER: &str = "user must be a QQ number or a name";

/// 一天的毫秒数。
const DAY: i64 = 86_400_000;

/// 2026-10-20 00:00 东八区的毫秒。
const OCT20: i64 = 1_792_425_600_000;

fn asked() -> Asked {
    Asked {
        text: String::new(),
        user: None,
        from: None,
        to: None,
        everywhere: false,
        before: None,
    }
}

#[test]
fn the_words_the_person_the_span_and_the_scope_are_read() {
    assert_eq!(read(&json!({}), &east8(), BAD_USER), Ok(asked()));
    assert_eq!(
        read(
            &json!({"query": " 团本 ", "user": 40001}),
            &east8(),
            BAD_USER
        ),
        Ok(Asked {
            text: "团本".to_string(),
            user: Some("40001".to_string()),
            ..asked()
        })
    );
    assert_eq!(
        read(
            &json!({"user": "小明", "all_chats": true}),
            &east8(),
            BAD_USER
        ),
        Ok(Asked {
            user: Some("小明".to_string()),
            everywhere: true,
            ..asked()
        })
    );
    assert_eq!(
        read(
            &json!({"from": "2026-10-20", "to": "2026-10-20"}),
            &east8(),
            BAD_USER
        ),
        Ok(Asked {
            from: Some(OCT20),
            to: Some(OCT20 + DAY),
            ..asked()
        }),
        "只写日子的「到」算到那天结束"
    );
    // 施工 I-299：`to` 写消息编号的是翻页的游标，数字的、写成字的都认。
    for to in [json!(-12), json!("-12")] {
        assert_eq!(
            read(&json!({"to": to}), &east8(), BAD_USER),
            Ok(Asked {
                before: Some("-12".to_string()),
                ..asked()
            }),
            "{to}"
        );
    }
    assert_eq!(
        read(
            &json!({"from": "2026-10-20", "to": "555"}),
            &east8(),
            BAD_USER
        ),
        Ok(Asked {
            from: Some(OCT20),
            before: Some("555".to_string()),
            ..asked()
        }),
        "从某天起、到这一条为止"
    );
    assert_eq!(
        read(&json!({"from": "2026-10-20 14:03"}), &east8(), BAD_USER),
        Ok(Asked {
            from: Some(OCT20 + (14 * 60 + 3) * 60_000),
            ..asked()
        })
    );
}

#[test]
fn wrong_arguments_say_which_one() {
    let zone = east8();
    assert_eq!(
        read(&json!({"from": "昨天"}), &zone, BAD_USER),
        Err("from and to must be YYYY-MM-DD or YYYY-MM-DD HH:MM")
    );
    assert_eq!(
        read(
            &json!({"from": "2026-10-21", "to": "2026-10-20"}),
            &zone,
            BAD_USER
        ),
        Err("from must be before to")
    );
    assert_eq!(
        read(&json!({"all_chats": "yes"}), &zone, BAD_USER),
        Err("all_chats must be true or false")
    );
    assert_eq!(
        read(&json!({"user": [1]}), &zone, BAD_USER),
        Err("user must be a QQ number or a name")
    );
    assert_eq!(
        read(&json!({"query": 3}), &zone, BAD_USER),
        Err("query must be text")
    );
}

#[test]
fn a_long_text_is_kept_whole() {
    // 施工 I-254（2026-11-19 项目主人定）：查回来的一条整条给，原来截到 300 个字。
    let long = "长".repeat(600);
    let one = json!({"venue": "qq:30003:group:31", "msg": "7", "sender": "qq:40001", "name": "小明", "at": OCT20, "text": long, "media": [], "mine": false});
    assert!(line(&one, Some("qq:10001"), false).ends_with(&format!("msg=7: {long}")));
}

#[test]
fn a_line_has_time_speaker_id_text_media_quote_and_recall() {
    let at = OCT20 + 60_000;
    let time = clock(u64::try_from(at / 1000).expect("正的"));
    let one = json!({
        "venue": "qq:30003:group:31", "msg": "123", "sender": "qq:40001", "name": "小明\u{7}", "at": at,
        "text": "今晚\n打团本吗", "reply_to": "99", "mine": false, "recalled_at": at + 1,
        "media": [{"kind": "image", "id": "a"}, {"kind": "file", "id": "f", "name": "排班.pdf"}],
    });
    assert_eq!(
        line(&one, Some("qq:10001"), false),
        format!(
            "{time} 小明 (40001) msg=123: 今晚 打团本吗 [image] [file 排班.pdf] (reply to msg=99) (recalled)"
        )
    );
    let mine = json!({"venue": "qq:30003:private:7", "msg": "5", "sender": "qq:10001", "name": null, "at": at, "text": "好", "media": [], "mine": true});
    assert_eq!(
        line(&mine, Some("qq:10001"), true),
        format!("{time} qq private 7, you msg=5: 好")
    );
    let nameless = json!({"venue": "qq:30003:group:31", "msg": "6", "sender": "qq:40002", "name": "  ", "at": at, "text": "", "media": [{"kind": "sticker"}], "mine": false});
    assert_eq!(
        line(&nameless, None, true),
        format!("{time} qq group 31, 40002 msg=6: [sticker]")
    );
}

#[test]
fn only_all_chats_drops_the_venue() {
    let here = query_of(&asked(), "qq:30003:group:31");
    assert_eq!(here.venue.as_deref(), Some("qq:30003:group:31"));
    assert_eq!(
        here.limit,
        SHOWN + 1,
        "多取一条看更早还有没有（施工 I-299）"
    );
    let everywhere = Asked {
        everywhere: true,
        user: Some("小明".to_string()),
        ..asked()
    };
    let all = query_of(&everywhere, "qq:30003:group:31");
    assert_eq!(all.venue, None, "跨场所的不按场所筛");
    assert_eq!(all.sender.as_deref(), Some("小明"));
}

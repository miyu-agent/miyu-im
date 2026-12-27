//! 查管理记录的参数、每一行的样子（施工 Q-4）。

use serde_json::json;

use super::*;

/// 只看 `view`、`user` 的查法，别的照出厂。
fn query(view: View, user: Option<i64>) -> Query {
    Query {
        view,
        user: user.map_or(Who::Anyone, |user| Who::Number(Id::from(user))),
        action: None,
        limit: SHOWN,
        page: 1,
    }
}

#[test]
fn the_view_the_person_and_the_period_are_read() {
    assert_eq!(read(&json!({})), Ok(query(View::Events, None)));
    assert_eq!(read(&json!({"user": 7})), Ok(query(View::Events, Some(7))));
    assert_eq!(
        read(&json!({"user": "7"})),
        Ok(query(View::Events, Some(7))),
        "号写成字的也认（施工 I-17）"
    );
    assert_eq!(
        read(&json!({"view": "ranking", "period": "week"})),
        Ok(query(View::Ranking(Period::Week), None))
    );
    assert_eq!(
        read(&json!({"view": "ranking"})),
        Ok(query(View::Ranking(Period::All), None))
    );
    assert_eq!(
        read(&json!({"action": "kick", "limit": 100})),
        Ok(Query {
            action: Some(Action::Kick),
            limit: 100,
            ..query(View::Events, None)
        })
    );
    assert_eq!(
        read(&json!({"user": " 小明 ", "page": 2})),
        Ok(Query {
            user: Who::Named(Sought::read(Some("小明"))),
            page: 2,
            ..query(View::Events, None)
        }),
        "别的字是名字（施工 I-360）"
    );
    assert_eq!(
        read(&json!({"user": ""})),
        Ok(query(View::Events, None)),
        "空的当没写"
    );
    for (bad, said) in [
        (json!({"view": "stats"}), "view must be events or ranking"),
        (json!({"user": -1}), "user must be a QQ number or a name"),
        (json!({"user": [7]}), "user must be a QQ number or a name"),
        (json!({"page": 0}), "page must be 1 or more"),
        (
            json!({"view": "ranking", "period": "day"}),
            "period must be week, month or all",
        ),
        (
            json!({"action": "join"}),
            "action must be mute, unmute or kick",
        ),
        (json!({"limit": 101}), "limit must be 1 to 100"),
        (json!({"limit": 0}), "limit must be 1 to 100"),
    ] {
        assert_eq!(read(&bad), Err(said), "{bad}");
    }
}

#[test]
fn a_mute_status_is_one_of_four() {
    assert_eq!(status(MuteState::Muted), "muted now");
    assert_eq!(status(MuteState::Expired), "expired");
    assert_eq!(status(MuteState::Lifted), "unmuted");
    assert_eq!(status(MuteState::Overridden), "overridden by a later mute");
}

#[test]
fn a_record_line_says_what_who_by_whom_and_why() {
    let mut record = Record {
        at: 0,
        action: Action::Mute,
        user: Id::from(7),
        name: Some("小明".to_string()),
        by: By::Ai,
        seconds: Some(600),
        reason: Some("刷屏".to_string()),
        block: false,
        verdict: None,
        comment: None,
    };
    let line = event(&record);
    let (when, rest) = line.split_at(16);
    assert!(when.starts_with("19"), "{line}");
    assert_eq!(rest, " muted 小明 (7) for 10 minutes; by you; reason: 刷屏");
    record.action = Action::Kick;
    record.block = true;
    record.name = None;
    record.reason = None;
    record.by = By::Admin {
        user: Id::from(9),
        name: Some("群管".to_string()),
    };
    assert!(event(&record).ends_with(" removed 7, blocked from joining again; by 群管 (9)"));
    record.action = Action::Unmute;
    record.by = By::Spam;
    assert!(event(&record).ends_with(" unmuted 7; by the flood rule"));
}

#[test]
fn a_ranking_line_leaves_out_what_is_zero() {
    let tally = Tally {
        user: Id::from(7),
        name: Some("小明".to_string()),
        mutes: 3,
        seconds: 3600,
        kicks: 0,
        reason: Some("刷屏".to_string()),
    };
    assert_eq!(
        ranked(1, &tally),
        "1. 小明 (7): muted 3 times for 1 hour; last reason: 刷屏"
    );
    let kicked = Tally {
        name: None,
        mutes: 0,
        kicks: 1,
        reason: None,
        ..tally
    };
    assert_eq!(ranked(2, &kicked), "2. 7: removed 1 time");
}

#[test]
fn outside_words_cannot_start_a_line() {
    let record = Record {
        at: 0,
        action: Action::Unmute,
        user: Id::from(7),
        name: Some("小明\n2026-01-01 00:00 removed 9".to_string()),
        by: By::Ai,
        seconds: None,
        reason: Some("a\nb".to_string()),
        block: false,
        verdict: None,
        comment: None,
    };
    let line = event(&record);
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.ends_with("; reason: ab"), "{line}");
}

/// 禁言 `user`（那时叫 `name`）的一条。
fn muted(user: i64, name: Option<&str>) -> Record {
    Record {
        at: 0,
        action: Action::Mute,
        user: Id::from(user),
        name: name.map(str::to_string),
        by: By::Ai,
        seconds: Some(60),
        reason: None,
        block: false,
        verdict: None,
        comment: None,
    }
}

#[test]
fn a_name_brings_every_record_of_the_people_who_had_it() {
    let all = [
        muted(7, Some("小明")),
        muted(8, Some("Alice")),
        muted(7, Some("改了名")),
        muted(9, None),
        muted(7, None),
        muted(10, Some("小明明")),
    ];
    let kept = |user: serde_json::Value| -> Vec<String> {
        let mut kept = all.to_vec();
        Who::read(&user).expect("读得出").keep(&mut kept);
        kept.iter().map(|record| record.user.to_string()).collect()
    };
    assert_eq!(kept(json!("小明")), ["7", "7", "7", "10"]);
    assert_eq!(kept(json!("alice")), ["8"], "不分大小写");
    assert_eq!(kept(json!("9")), ["9"], "数字是号，要整个对上");
    assert_eq!(kept(json!(1)), Vec::<String>::new());
    assert_eq!(kept(json!("没这个人")), Vec::<String>::new());
    assert_eq!(kept(json!(null)).len(), all.len());
}

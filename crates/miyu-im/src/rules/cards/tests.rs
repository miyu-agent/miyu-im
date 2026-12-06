//! 卡片拼出来的规则（施工 O-58 上）：交群聊内核读得出、零问题；每一格落到对的属性；「其他群」不漏进名单里的群；没写的格什么
//! 都不设；字照原样读回；文件名认得出是哪一张卡；读卡片的样子只认这几格；「其他私聊」管陌生人、排开白名单成员和终端管理员。

use serde_json::json;

use miyu_chat::{Rules, Source, Venue, VenueKind};
use miyu_config::Value;

use super::*;

/// 卡片上没写平台的那一个。
fn qq() -> Scope {
    Scope::platform(crate::rules::OLD_PLATFORM)
}

/// 群 `number`。
fn group(number: &str) -> Venue {
    Venue::new("qq", VenueKind::Group, number).expect("合写法")
}

/// 私聊 `number`。
fn private(number: &str) -> Venue {
    Venue::new("qq", VenueKind::Private, number).expect("合写法")
}

/// 照 JSON 读一份卡片。
fn cards(json: serde_json::Value) -> Cards {
    serde_json::from_value(json).expect("卡片的样子")
}

/// 拼好、读出来，断定没有问题；交回套到 `venue` 上每一项的值。私聊卡的号当白名单成员：「其他私聊」不管他们（施工 O-60）。
fn values(cards: &Cards, venue: &Venue) -> Vec<(String, Value)> {
    let listed: Vec<String> = cards
        .privates
        .iter()
        .map(|card| format!("{}:{}", card.platform, card.id))
        .collect();
    let parsed = Rules::parse(&cards.files_for(&[], &listed));
    assert_eq!(parsed.problems, []);
    parsed
        .rules
        .resolve(venue)
        .entries
        .into_iter()
        .map(|(key, entry)| {
            assert_eq!(entry.origin.source, Source::Settings);
            (key.to_string(), entry.value)
        })
        .collect()
}

/// 字的值。
fn text(value: &str) -> Value {
    Value::Text(value.to_string().into())
}

#[test]
fn without_cards_other_groups_are_off_and_private_chats_untouched() {
    let empty = Cards::default();
    let names: Vec<String> = empty.files().into_iter().map(|file| file.name).collect();
    assert_eq!(names, ["70-card-a.toml", "70-card-b.toml"]);
    // 「其他群」没写限流的照旧版非白名单群 5 轮/300 秒（施工 I-16）。
    assert_eq!(
        values(&empty, &group("1")),
        [
            ("allow".to_string(), Value::Bool(false)),
            ("rate".to_string(), text("5/300s"))
        ]
    );
    // 「其他私聊」出厂不回复（施工 O-60）。
    assert_eq!(
        values(&empty, &private("1")),
        [("allow".to_string(), Value::Bool(false))]
    );
}

#[test]
fn every_group_field_lands_on_its_attribute() {
    let full = cards(json!({"groups": [{"id": 7, "set": {
        "on": false,
        "persona": "engineer",
        "model": "deepseek/v4",
        "extra_prompt": "第一行\n\"第二行\"",
        "keywords": ["miyu", "小羽"],
        "managers": ["qq:1001"],
        "sleep": "23:00-07:00",
        "rate": "3/60s",
        "show_ids": true,
        "recent": 30,
        "long_text": "split",
        "long_chars": 500,
        "final_only": true,
    }}]}));
    assert_eq!(
        values(&full, &group("7")),
        [
            ("allow".to_string(), Value::Bool(false)),
            ("extra_prompt".to_string(), text("第一行\n\"第二行\"")),
            (
                "keywords".to_string(),
                Value::List(vec![text("miyu"), text("小羽")].into())
            ),
            (
                "managers".to_string(),
                Value::List(vec![text("qq:1001")].into())
            ),
            ("model".to_string(), text("deepseek/v4")),
            ("outbound.final_only".to_string(), Value::Bool(true)),
            ("outbound.long_chars".to_string(), Value::Int(500)),
            ("outbound.long_text".to_string(), text("split")),
            ("persona".to_string(), text("engineer")),
            ("rate".to_string(), text("3/60s")),
            ("recent".to_string(), Value::Int(30)),
            ("show_ids".to_string(), Value::Bool(true)),
            ("sleep".to_string(), text("23:00-07:00")),
        ]
    );
}

#[test]
fn retired_joining_in_and_sampling_read_as_unwritten() {
    // 施工 I-88：旧卡片上的插嘴四档、`rules` 里的抽样、跳过纯图片照没写读，不拼进规则、不报；存回去插嘴那一格不写。
    for level in ["never", "few", "some", "many"] {
        let rules = json!({"chatty.probability": 300, "chatty.skip_media": false});
        let one = cards(json!({"groups": [{"id": 1, "set": {"chatty": level, "rules": rules}}]}));
        // 群卡没写 `on` 的回复（拼成 `allow`），别的都没有。
        assert_eq!(
            values(&one, &group("1")),
            [("allow".to_string(), Value::Bool(true))],
            "{level}"
        );
        let saved = serde_json::to_value(&one).expect("写得出");
        assert!(saved["groups"][0]["set"].get("chatty").is_none(), "{saved}");
    }
}

#[test]
fn a_listed_group_does_not_inherit_the_other_groups_card() {
    let set = cards(json!({
        "other_groups": {"on": true, "rate": "1/60s", "persona": "engineer"},
        "groups": [{"id": 7}],
    }));
    assert_eq!(
        values(&set, &group("7")),
        [("allow".to_string(), Value::Bool(true))]
    );
    assert_eq!(
        values(&set, &group("8")),
        [
            ("allow".to_string(), Value::Bool(true)),
            ("persona".to_string(), text("engineer")),
            ("rate".to_string(), text("1/60s")),
        ]
    );
}

#[test]
fn glancing_is_set_by_listed_group_cards_and_defaults_but_not_the_other_groups_card() {
    // 施工 I-89：群卡的「时不时看一眼」拼成 `glance`；「其他群」写了也不拼（名单以外的群不一个一个计时）。
    let set = cards(json!({
        "other_groups": {"on": true, "glance": true},
        "groups": [{"id": 7, "set": {"glance": true}}],
    }));
    let glance = |venue: &str| {
        values(&set, &group(venue))
            .into_iter()
            .find(|(key, _)| key == "glance")
            .map(|(_, value)| value)
    };
    assert_eq!(glance("7"), Some(Value::Bool(true)));
    assert_eq!(glance("8"), None);
    assert!(set.lists_group(&group("7")));
    assert!(!set.lists_group(&group("8")));
    // 会话默认值那张拼进它自己的一份（`defaults_file`），名单里没写这一格的照它。
    let rules = Rules::parse(&[set.defaults_file()]);
    assert_eq!(rules.problems, []);
    let with_default = cards(json!({"defaults": {"glance": true}}));
    let parsed = Rules::parse(&[with_default.defaults_file()]);
    assert_eq!(
        parsed
            .rules
            .resolve(&group("9"))
            .entries
            .get("glance")
            .map(|entry| &entry.value),
        Some(&Value::Bool(true))
    );
}

#[test]
fn private_cards_set_only_their_own_chat() {
    let set = cards(
        json!({"privates": [{"id": 9, "set": {"persona": "engineer", "long_text": "image", "model": "@fast"}}]}),
    );
    assert_eq!(
        values(&set, &private("9")),
        [
            ("model".to_string(), text("@fast")),
            ("outbound.long_text".to_string(), text("image")),
            ("persona".to_string(), text("engineer")),
        ]
    );
    assert_eq!(
        values(&set, &private("10")),
        [("allow".to_string(), Value::Bool(false))],
        "陌生人照「其他私聊」"
    );
    assert_eq!(
        values(&set, &group("9")),
        [
            ("allow".to_string(), Value::Bool(false)),
            ("rate".to_string(), text("5/300s"))
        ]
    );
}

#[test]
fn a_number_written_twice_keeps_the_first_card() {
    let twice = cards(
        json!({"groups": [{"id": 7, "set": {"rate": "1/60s"}}, {"id": 7, "set": {"rate": "2/60s"}}]}),
    );
    assert_eq!(twice.files().len(), 3);
    let rate = values(&twice, &group("7"))
        .into_iter()
        .find(|(key, _)| key == "rate");
    assert_eq!(rate, Some(("rate".to_string(), text("1/60s"))));
}

#[test]
fn file_names_say_which_card() {
    for card in [
        Card::OtherGroups(qq()),
        Card::Group(qq(), Id::from(7)),
        Card::Private(qq(), Id::from(123_456_789)),
    ] {
        assert_eq!(Card::parse(&card.file_name()), Some(card));
    }
    for other in [
        "60-settings.toml",
        "70-card-x-1.toml",
        "70-card-g-.toml",
        "70-card-g-1",
        "80-test.toml",
        "70-card-p-a%2.toml",
        "70-card-p-a%3Ab.toml",
    ] {
        assert_eq!(Card::parse(other), None, "{other}");
    }
    assert_eq!(
        Card::Group(qq(), Id::from(7)).json(),
        json!({"kind": "group", "platform": "qq", "id": 7})
    );
}

#[test]
fn problems_name_the_card() {
    let wrong = cards(
        json!({"groups": [{"id": 7, "set": {"rate": "abc"}}], "privates": [{"id": 9, "set": {"persona": "Bad"}}]}),
    );
    let named: Vec<_> = wrong
        .problems()
        .iter()
        .map(|problem| (Card::parse(&problem.file), problem.key.clone()))
        .collect();
    assert_eq!(
        named,
        [
            (
                Some(Card::Group(qq(), Id::from(7))),
                Some("rate".to_string())
            ),
            (
                Some(Card::Private(qq(), Id::from(9))),
                Some("persona".to_string())
            )
        ]
    );
}

#[test]
fn only_known_fields_are_read_and_unset_ones_are_not_written() {
    for bad in [
        json!({"groups": [{"id": 1, "set": {"colour": "red"}}]}),
        json!({"groups": [{"id": "a b"}]}),
        json!({"groups": [{"id": 1.5}]}),
        json!({"privates": [{"id": 1, "set": {"rate": "1/60s"}}]}),
        json!({"extra": true}),
    ] {
        assert!(
            serde_json::from_value::<Cards>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    let some = cards(json!({"groups": [{"id": 1, "set": {"rate": "1/60s"}}]}));
    assert_eq!(
        serde_json::to_value(&some).expect("写得出"),
        json!({"other_groups": {}, "groups": [{"id": 1, "set": {"rate": "1/60s"}}], "privates": [], "other_privates": {}})
    );
}

#[test]
fn long_text_alone_is_one_outbound_table_and_forward_is_taken() {
    let set = cards(json!({"groups": [{"id": 7, "set": {"long_chars": 0}}]}));
    assert_eq!(
        values(&set, &group("7")),
        [
            ("allow".to_string(), Value::Bool(true)),
            ("outbound.long_chars".to_string(), Value::Int(0)),
        ]
    );
    // 合并转发（施工 O-59 下）。
    let set = cards(json!({"groups": [{"id": 7, "set": {"long_text": "forward"}}]}));
    assert_eq!(
        values(&set, &group("7")),
        [
            ("allow".to_string(), Value::Bool(true)),
            ("outbound.long_text".to_string(), text("forward")),
        ]
    );
    assert!(
        serde_json::from_value::<Cards>(
            json!({"groups": [{"id": 7, "set": {"long_text": "fax"}}]})
        )
        .is_err()
    );
}

#[test]
fn the_final_period_is_no_longer_a_card_field() {
    // 去句号是通用的配置项（施工 O-58 补二）：卡片不收。
    assert!(
        serde_json::from_value::<Cards>(
            json!({"groups": [{"id": 7, "set": {"strip_period": false}}]})
        )
        .is_err()
    );
}

#[test]
fn other_private_chats_have_their_own_card_that_leaves_known_people_alone() {
    // 「其他私聊」（施工 O-60）：回复、人格、附加提示词、限流、出站的几格；白名单成员和认出来的终端管理员排开。
    let set = cards(json!({"other_privates": {
        "on": true,
        "persona": "engineer",
        "model": "deepseek/v4",
        "extra_prompt": "陌生人",
        "rate": "3/60s",
        "final_only": true,
        "long_text": "split",
    }}));
    let parsed = Rules::parse(&set.files_for(&[], &["qq:20".to_string(), "qq:30".to_string()]));
    assert_eq!(parsed.problems, []);
    let strangers: Vec<String> = parsed
        .rules
        .resolve(&private("10"))
        .entries
        .into_keys()
        .map(|key| key.to_string())
        .collect();
    assert_eq!(
        strangers,
        [
            "allow",
            "extra_prompt",
            "model",
            "outbound.final_only",
            "outbound.long_text",
            "persona",
            "rate"
        ]
    );
    assert!(
        parsed.rules.resolve(&private("20")).entries.is_empty(),
        "白名单成员不套"
    );
    assert!(
        parsed.rules.resolve(&private("30")).entries.is_empty(),
        "终端管理员不套"
    );
    assert_eq!(
        Card::parse("70-card-b.toml"),
        Some(Card::OtherPrivates(qq()))
    );
    assert_eq!(
        Card::OtherPrivates(qq()).json(),
        json!({"kind": "other_privates", "platform": "qq"})
    );
    assert!(
        serde_json::from_value::<Cards>(json!({"other_privates": {"keywords": ["x"]}})).is_err(),
        "触发词是群的"
    );
}

/// 号是字、带平台的卡（施工 I-79、I-80）。
mod platforms;

/// 服务器的卡片（施工 I-309）。
mod servers;

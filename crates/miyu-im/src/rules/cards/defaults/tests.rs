//! 卡片默认值（[`super`]）的测试：群聊/私聊默认值里的 `model` 透给各卡，并且卡片结构的每一格都不会漏列。

use serde_json::{Value, json};

use miyu_chat::{File, Params, Rules, Source, Venue, VenueKind};

use super::{group, other_private, private};
use crate::rules::Applied;
use crate::rules::cards::{Cards, GroupSet, LongText, OtherPrivateSet, PrivateSet};

/// 最小出厂参数，够 [`Applied`] 用。
fn factory_params() -> Params {
    let text = include_str!("../../../../../../im/data/defaults.toml");
    let file = File {
        source: Source::Factory,
        name: "defaults.toml".into(),
        text: text.into(),
    };
    Params::read(&file).expect("出厂参数合法")
}

/// 把规则文件套到场所上。
fn apply(files: &[File], venue: &Venue) -> Applied {
    let parsed = Rules::parse(files);
    assert_eq!(parsed.problems, [], "规则文件无误");
    let resolved = parsed.rules.resolve(venue);
    let params = factory_params().at(&resolved);
    Applied { resolved, params }
}

/// 群聊默认值里设了对话模型，群卡和陌生群的默认值都能拿到它；私聊默认值（包括未单独设时继承群聊默认值）亦然。
#[test]
fn model_in_defaults_reaches_group_private_and_other_cards() {
    let cards: Cards = serde_json::from_value(json!({
        "defaults": { "model": "magpie/ocgo/muse-ember-1.1-free" }
    }))
    .expect("卡片合法");
    let files = vec![cards.defaults_file(), cards.private_defaults_file()];

    let group_venue = Venue::new("qq", VenueKind::Group, "10001").expect("群场所");
    let got_group = group(&apply(&files, &group_venue));
    assert_eq!(
        got_group["model"],
        json!({"value": "magpie/ocgo/muse-ember-1.1-free", "from": "setting"}),
        "群卡应继承群聊默认值的 model：{got_group}"
    );

    let private_venue = Venue::new("qq", VenueKind::Private, "20002").expect("私聊场所");
    let got_private = private(&apply(&files, &private_venue));
    assert_eq!(
        got_private["model"],
        json!({"value": "magpie/ocgo/muse-ember-1.1-free", "from": "setting"}),
        "私聊卡应继承默认值的 model：{got_private}"
    );
    let got_other_private = other_private(&apply(&files, &private_venue));
    assert_eq!(
        got_other_private["model"],
        json!({"value": "magpie/ocgo/muse-ember-1.1-free", "from": "setting"}),
        "陌生私聊应继承默认值的 model：{got_other_private}"
    );

    // 私聊默认值单独改了模型后，群卡与私聊卡各自继承各自的默认值。
    let split: Cards = serde_json::from_value(json!({
        "defaults": { "model": "provider/group-model" },
        "private_defaults": { "model": "provider/private-model" }
    }))
    .expect("卡片合法");
    let split_files = vec![split.defaults_file(), split.private_defaults_file()];
    assert_eq!(
        group(&apply(&split_files, &group_venue))["model"],
        json!({"value": "provider/group-model", "from": "setting"})
    );
    assert_eq!(
        private(&apply(&split_files, &private_venue))["model"],
        json!({"value": "provider/private-model", "from": "setting"})
    );
    assert_eq!(
        other_private(&apply(&split_files, &private_venue))["model"],
        json!({"value": "provider/private-model", "from": "setting"})
    );
}

/// `GroupSet`、`PrivateSet`、`OtherPrivateSet` 中除 `plugins`/`rules` 外的每一格都必须出现在对应的默认值对象里，防以后加格漏改。
#[test]
fn every_card_field_is_present_in_defaults() {
    let empty_group = Venue::new("qq", VenueKind::Group, "1").expect("群");
    let empty_private = Venue::new("qq", VenueKind::Private, "1").expect("私聊");
    let group_defaults = group(&apply(&[], &empty_group));
    let private_defaults = private(&apply(&[], &empty_private));
    let other_private_defaults = other_private(&apply(&[], &empty_private));

    let full_group = GroupSet {
        on: Some(true),
        persona: Some("p".into()),
        model: Some("a/b".into()),
        preset: Some("pr".into()),
        extra_prompt: Some("e".into()),
        keywords: Some(vec!["k".into()]),
        retired_chatty: (),
        managers: Some(vec!["qq:1".into()]),
        sleep: Some("01:00-02:00".into()),
        rate: Some("5/60s".into()),
        show_ids: Some(true),
        recent: Some(20),
        long_text: Some(LongText::Image),
        long_chars: Some(300),
        final_only: Some(true),
        glance: Some(true),
        glance_minutes: Some(15),
        glance_records: Some(20),
        plugins: None,
        rules: None,
    };
    let full_private = PrivateSet {
        show_ids: Some(true),
        persona: Some("p".into()),
        model: Some("a/b".into()),
        preset: Some("pr".into()),
        extra_prompt: Some("e".into()),
        long_text: Some(LongText::Image),
        long_chars: Some(300),
        final_only: Some(true),
        glance: Some(true),
        glance_minutes: Some(15),
        plugins: None,
        rules: None,
    };
    let full_other_private = OtherPrivateSet {
        on: Some(true),
        persona: Some("p".into()),
        model: Some("a/b".into()),
        preset: Some("pr".into()),
        extra_prompt: Some("e".into()),
        rate: Some("5/60s".into()),
        sleep: Some("01:00-02:00".into()),
        show_ids: Some(true),
        long_text: Some(LongText::Image),
        long_chars: Some(300),
        final_only: Some(true),
        plugins: None,
        rules: None,
    };

    for (name, serialized, defaults) in [
        ("GroupSet", json!(full_group), &group_defaults),
        ("PrivateSet", json!(full_private), &private_defaults),
        (
            "OtherPrivateSet",
            json!(full_other_private),
            &other_private_defaults,
        ),
    ] {
        let map = serialized.as_object().expect("对象");
        for key in map.keys() {
            assert!(
                defaults.get(key).is_some_and(Value::is_object),
                "{name} 的字段 `{key}` 漏在 defaults.rs 里：{defaults}"
            );
        }
    }
}

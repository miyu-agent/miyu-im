//! 服务器的卡片（施工 I-309，设计 14 第 3.2 节）：群卡的号写服务器号的管它所有的频道（场所带着上一层，`Venue::within`）；写频道号
//! 的盖过服务器那张，没写的格照服务器的；服务器在名单里，它的频道不归「其他群」；没有上一层的（QQ）照旧。

use super::*;

/// Discord 上号 `bot` 收发的频道 `channel`，带着它的服务器 `server`（驱动答的）；`server` 是空的是还不知道在哪个服务器里。
fn channel(bot: &str, channel: &str, server: Option<&str>) -> Venue {
    let venue = Venue::with_bot("dc", bot, VenueKind::Group, channel).expect("合写法");
    match server {
        Some(server) => venue.within(server).expect("合写法"),
        None => venue,
    }
}

/// 挂着 Discord，拼好读出来，断定没有问题；交回套到 `venue` 上每一项的值。
fn on_dc(cards: &Cards, venue: &Venue) -> Vec<(String, Value)> {
    let parsed = Rules::parse(&cards.files_for(&["dc"], &[]));
    assert_eq!(parsed.problems, []);
    parsed
        .rules
        .resolve(venue)
        .entries
        .into_iter()
        .map(|(key, entry)| (key.to_string(), entry.value))
        .collect()
}

/// 套出来的 `key` 那一项。
fn one(values: &[(String, Value)], key: &str) -> Option<Value> {
    values
        .iter()
        .find(|(one, _)| one == key)
        .map(|(_, value)| value.clone())
}

#[test]
fn a_server_card_holds_for_every_channel_in_the_server() {
    let set = cards(json!({"groups": [
        {"platform": "dc", "id": 900, "set": {"persona": "engineer", "rate": "1/60s"}},
    ]}));
    let listed = [
        ("allow".to_string(), Value::Bool(true)),
        ("persona".to_string(), text("engineer")),
        ("rate".to_string(), text("1/60s")),
    ];
    assert_eq!(on_dc(&set, &channel("5", "1", Some("900"))), listed);
    assert_eq!(on_dc(&set, &channel("5", "2", Some("900"))), listed);
    // 别的服务器的频道、还不知道在哪个服务器里的频道照「其他群」（出厂不回复）。
    let stranger = [
        ("allow".to_string(), Value::Bool(false)),
        ("rate".to_string(), text("5/300s")),
    ];
    assert_eq!(on_dc(&set, &channel("5", "1", Some("901"))), stranger);
    assert_eq!(on_dc(&set, &channel("5", "1", None)), stranger);
}

#[test]
fn a_channel_card_overrides_its_server_card_and_falls_back_to_it() {
    // 频道的号排在服务器的号前面（1）、后面（950）都一样。服务器卡只管一个号（71- 的文件）、频道卡管整个平台（70- 的文件）
    // 也一样：写着频道的卡都盖过写着服务器的。
    for bot in [None, Some("5")] {
        let set = cards(json!({"groups": [
            {"platform": "dc", "bot": bot, "id": 900,
             "set": {"on": false, "persona": "server", "rate": "1/60s", "keywords": ["miyu"]}},
            {"platform": "dc", "id": 1, "set": {"persona": "channel"}},
            {"platform": "dc", "id": 950, "set": {"persona": "channel", "rate": "2/60s"}},
        ]}));
        let first = on_dc(&set, &channel("5", "1", Some("900")));
        assert_eq!(one(&first, "persona"), Some(text("channel")), "{bot:?}");
        assert_eq!(
            one(&first, "rate"),
            Some(text("1/60s")),
            "没写的格照服务器的"
        );
        assert_eq!(
            one(&first, "keywords"),
            one(&on_dc(&set, &channel("5", "7", Some("900"))), "keywords")
        );
        // 「是否回复」群卡一定写（名单里的群没写的接，施工 O-58 上），频道卡上没写的也是接。
        assert_eq!(one(&first, "allow"), Some(Value::Bool(true)), "{bot:?}");
        let last = on_dc(&set, &channel("5", "950", Some("900")));
        assert_eq!(one(&last, "persona"), Some(text("channel")), "{bot:?}");
        assert_eq!(one(&last, "rate"), Some(text("2/60s")), "{bot:?}");
        // 同一个服务器里没有自己的卡的频道照服务器的。
        let sibling = on_dc(&set, &channel("5", "7", Some("900")));
        assert_eq!(one(&sibling, "persona"), Some(text("server")), "{bot:?}");
        assert_eq!(one(&sibling, "allow"), Some(Value::Bool(false)), "{bot:?}");
    }
}

#[test]
fn groups_without_an_upper_level_resolve_as_before() {
    // QQ 的群没有上一层：一张卡只管它自己的号，别的群照「其他群」，和没有这一步以前逐项一样。
    let set = cards(json!({
        "other_groups": {"on": true, "persona": "stranger"},
        "groups": [
            {"id": 900, "set": {"persona": "server", "rate": "1/60s"}},
            {"id": 1, "set": {"persona": "channel"}},
        ],
    }));
    assert_eq!(
        values(&set, &group("1")),
        [
            ("allow".to_string(), Value::Bool(true)),
            ("persona".to_string(), text("channel")),
        ]
    );
    assert_eq!(
        values(&set, &group("2")),
        [
            ("allow".to_string(), Value::Bool(true)),
            ("persona".to_string(), text("stranger")),
            ("rate".to_string(), text("5/300s")),
        ]
    );
    // 卡片拼出来的文件一个字节都不变（服务器的卡就是一张普通的群卡，`cards.json` 不加格）。
    let names: Vec<String> = set.files().into_iter().map(|file| file.name).collect();
    assert_eq!(
        names,
        [
            "70-card-a.toml",
            "70-card-b.toml",
            "70-card-g-900.toml",
            "70-card-g-1.toml"
        ]
    );
}

#[test]
fn channels_of_a_listed_server_are_listed() {
    // 看一眼、定时任务照名单：服务器卡管着的频道算在名单里；号对不上的、别的服务器的、还不知道在哪的不算。
    let set = cards(json!({"groups": [{"platform": "dc", "bot": "5", "id": 900}]}));
    assert!(set.lists_group(&channel("5", "1", Some("900"))));
    assert!(
        set.lists_group(&channel("5", "900", None)),
        "服务器自己的号照旧"
    );
    assert!(!set.lists_group(&channel("6", "1", Some("900"))));
    assert!(!set.lists_group(&channel("5", "1", Some("901"))));
    assert!(!set.lists_group(&channel("5", "1", None)));
    assert!(!cards(json!({"groups": [{"id": 900}]})).lists_group(&group("1")));
}

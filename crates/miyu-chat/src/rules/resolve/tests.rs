//! 套到一个场所上（`chat.md` 第一条「守着它的」）：后面的规则盖前面的，来处的来源、文件、第几条、第几行都对；没设到的不在
//! 结果里；六种匹配条件各自的对与不对（`not_group`、`not_user` 施工 O-58 上），都写了的要同时满足；整数和字的编号一样；`group` 只配群、`user` 只配私聊；两个都写、
//! 空列表不匹配；不写 `match`、空表匹配所有。仓库里的出厂规则文件读得出、零问题，套到群、私聊上的值对（O-15 下）。

use miyu_config::Value;

use super::super::test_support::{factory, group, private, rules, system, text, value};
use super::{Entry, Origin, Venue};
use crate::rules::{File, Source};

/// 一条规则：设一个 `allow = true`，`match` 那一格写成 `condition`（放在后面：`[rule.match]` 的表头也能写）。
fn allow_when(condition: &str) -> [File; 1] {
    [system(
        "a.toml",
        &format!("[[rule]]\nallow = true\n{condition}\n"),
    )]
}

/// 套到 `venue` 上设到了 `allow`。
fn matches(files: &[File], venue: &Venue) -> bool {
    value(files, venue, "allow").is_some()
}

/// 仓库里的出厂规则文件（`include_str!` 读进来：数据改了，测试跟着变）。
const FACTORY: &str = include_str!("../../../../../im/data/venues.d/50-defaults.toml");

/// 换到平台 `platform` 上的同一个场所。
fn on(platform: &str, venue: Venue) -> Venue {
    Venue::new(platform, venue.kind(), venue.number()).expect(platform)
}

#[test]
fn later_rules_override_earlier_ones_and_the_origin_follows() {
    let files = [factory(
        "50-defaults.toml",
        "# 出厂\n[[rule]]\nmatch = { kind = \"group\" }\npersona = \"miyu\"\nrate = \"5/300s\"\n\n\
         [[rule]]\nmatch = { group = [123] }\nrate = \"30/60s\"\n",
    )];
    let resolved = rules(&files).resolve(&group("123"));
    let origin = |rule, line| Origin {
        source: Source::Factory,
        file: "50-defaults.toml".to_string(),
        rule,
        line,
    };
    assert_eq!(
        resolved.entries["persona"],
        Entry {
            value: text("miyu"),
            origin: origin(1, 4)
        }
    );
    assert_eq!(
        resolved.entries["rate"],
        Entry {
            value: text("30/60s"),
            origin: origin(2, 9)
        }
    );
    // 别的群只配上第一条。
    let other = rules(&files).resolve(&group("999"));
    assert_eq!(other.entries["rate"].origin, origin(1, 5));
}

#[test]
fn later_files_override_earlier_ones_across_sources() {
    let files = [
        system("10-mine.toml", "[[rule]]\nrate = \"1/1s\"\n"),
        factory("50-defaults.toml", "[[rule]]\nrate = \"5/300s\"\n"),
    ];
    let resolved = rules(&files).resolve(&group("1"));
    assert_eq!(resolved.entries["rate"].origin.source, Source::Factory);
    assert_eq!(resolved.entries["rate"].value, text("5/300s"));
}

#[test]
fn unset_items_are_absent() {
    let files = [system(
        "a.toml",
        "[[rule]]\nmatch = { kind = \"private\" }\nallow = false\n[[rule]]\nmatch = { kind = \"group\" }\nrate = \"0\"\n",
    )];
    let resolved = rules(&files).resolve(&group("1"));
    assert_eq!(
        resolved.entries.keys().copied().collect::<Vec<_>>(),
        ["rate"]
    );
    assert!(rules(&[]).resolve(&group("1")).entries.is_empty());
    let none = [system(
        "a.toml",
        "[[rule]]\nmatch = { platform = \"tg\" }\nallow = true\n",
    )];
    assert!(rules(&none).resolve(&group("1")).entries.is_empty());
}

#[test]
fn every_attribute_keeps_its_value() {
    let files = [system(
        "a.toml",
        "[[rule]]\npersona = \"miyu\"\npreset = \"full\"\ndiscipline = \"every-message\"\nallow = true\n\
         keywords = [\"美羽\", \"miyu\"]\nrate = \"30/1m\"\nparallel = 3\nsleep = \"23:00-07:00\"\n\
         managers = [\"qq:10002\", \"tg:alice\"]\nshow_ids = false\nworkspace = \"/srv/miyu\"\n\
         extra_prompt = \"Be brief.\"\n",
    )];
    let resolved = rules(&files).resolve(&private("1"));
    let got: Vec<(&str, Value)> = resolved
        .entries
        .iter()
        .map(|(key, entry)| (*key, entry.value.clone()))
        .collect();
    let list = |items: &[&str]| Value::List(items.iter().map(|item| text(item)).collect());
    assert_eq!(
        got,
        [
            ("allow", Value::Bool(true)),
            ("discipline", text("every-message")),
            ("extra_prompt", text("Be brief.")),
            ("keywords", list(&["美羽", "miyu"])),
            ("managers", list(&["qq:10002", "tg:alice"])),
            ("parallel", Value::Int(3)),
            ("persona", text("miyu")),
            ("preset", text("full")),
            ("rate", text("30/1m")),
            ("show_ids", Value::Bool(false)),
            ("sleep", text("23:00-07:00")),
            ("workspace", text("/srv/miyu")),
        ]
    );
}

#[test]
fn platform_matches_only_its_platform() {
    let files = allow_when("match = { platform = \"qq\" }");
    assert!(matches(&files, &group("1")));
    assert!(matches(&files, &private("1")));
    assert!(!matches(&files, &on("tg", group("1"))));
    assert!(!matches(&files, &on("qqq", group("1"))));
}

#[test]
fn kind_matches_only_its_kind() {
    let files = allow_when("match = { kind = \"group\" }");
    assert!(matches(&files, &group("1")));
    assert!(!matches(&files, &private("1")));
    let files = allow_when("match = { kind = \"private\" }");
    assert!(!matches(&files, &group("1")));
    assert!(matches(&files, &private("1")));
}

#[test]
fn group_matches_only_listed_groups() {
    let files = allow_when("match = { group = [123456, \"234567\"] }");
    assert!(matches(&files, &group("123456")));
    assert!(matches(&files, &group("234567")));
    assert!(!matches(&files, &group("345678")));
    assert!(!matches(&files, &group("12345")));
    assert!(!matches(&files, &private("123456")));
}

#[test]
fn user_matches_only_listed_private_chats() {
    let files = allow_when("[rule.match]\nuser = [10002]");
    assert!(matches(&files, &private("10002")));
    assert!(!matches(&files, &private("10003")));
    assert!(!matches(&files, &group("10002")));
}

#[test]
fn not_group_and_not_user_spare_only_the_listed_ones() {
    // 施工 O-58 上：「其他群」卡写成 `not_group`，名单里的群不配。
    let files = allow_when("match = { kind = \"group\", not_group = [1, \"2\"] }");
    assert!(!matches(&files, &group("1")));
    assert!(!matches(&files, &group("2")));
    assert!(matches(&files, &group("3")));
    assert!(!matches(&files, &private("3")), "kind 照旧算");
    let files = allow_when("match = { not_user = [5] }");
    assert!(!matches(&files, &private("5")));
    assert!(matches(&files, &private("6")));
    assert!(matches(&files, &group("5")), "not_user 不管群");
    let files = allow_when("match = { not_group = [5] }");
    assert!(matches(&files, &private("5")), "not_group 不管私聊");
    for condition in ["match = { not_group = [] }", "match = { not_user = [] }"] {
        let files = allow_when(condition);
        assert!(
            matches(&files, &group("1")),
            "空的列表什么都不排除：{condition}"
        );
        assert!(matches(&files, &private("1")), "{condition}");
    }
}

#[test]
fn integer_and_text_ids_compare_as_decimal_text() {
    for written in ["[123]", "[\"123\"]", "[0x7B]", "[1_2_3]", "[+123]"] {
        let files = allow_when(&format!("match = {{ group = {written} }}"));
        assert!(matches(&files, &group("123")), "{written}");
        assert!(!matches(&files, &group("0123")), "{written}");
    }
    // 字原样比，不当成数。
    let files = allow_when("match = { group = [\"0123\"] }");
    assert!(!matches(&files, &group("123")));
    let files = allow_when("match = { user = [-5] }");
    assert!(matches(&files, &private("-5")));
}

#[test]
fn group_and_user_together_match_nothing() {
    let files = allow_when("match = { group = [1], user = [1] }");
    assert!(!matches(&files, &group("1")));
    assert!(!matches(&files, &private("1")));
}

#[test]
fn empty_list_matches_nothing() {
    for condition in ["match = { group = [] }", "match = { user = [] }"] {
        let files = allow_when(condition);
        assert!(!matches(&files, &group("1")), "{condition}");
        assert!(!matches(&files, &private("1")), "{condition}");
    }
}

#[test]
fn no_match_or_an_empty_one_matches_every_venue() {
    for condition in ["", "match = {}", "[rule.match]"] {
        let files = allow_when(condition);
        for venue in [group("1"), private("2"), on("tg", group("3"))] {
            assert!(matches(&files, &venue), "{condition} {venue:?}");
        }
    }
}

#[test]
fn every_written_condition_must_hold() {
    let files = allow_when("match = { platform = \"qq\", kind = \"group\", group = [1] }");
    assert!(matches(&files, &group("1")));
    assert!(!matches(&files, &on("tg", group("1"))));
    assert!(!matches(&files, &group("2")));
    let files = allow_when("match = { kind = \"private\", group = [1] }");
    assert!(!matches(&files, &group("1")));
    assert!(!matches(&files, &private("1")));
}

#[test]
fn the_repository_factory_rules_set_groups_and_private_chats() {
    let files = [factory("50-defaults.toml", FACTORY)];
    let rules = rules(&files);
    let set = |venue: &Venue| {
        let resolved = rules.resolve(venue);
        for entry in resolved.entries.values() {
            assert_eq!(entry.origin.source, Source::Factory);
            assert_eq!(entry.origin.file, "50-defaults.toml");
        }
        resolved
            .entries
            .into_iter()
            .map(|(key, entry)| (key, entry.value))
            .collect::<Vec<_>>()
    };
    let group_set = [
        ("discipline", text("chatty")),
        ("outbound.final_only", Value::Bool(true)),
        ("parallel", Value::Int(3)),
        // 施工 I-285（项目主人 12-03）：原来 30/60s。
        ("rate", text("10/60s")),
        ("recent", Value::Int(30)),
        ("show_ids", Value::Bool(true)),
    ];
    let private_set = [
        ("discipline", text("every-message")),
        ("parallel", Value::Int(0)),
        ("rate", text("5/300s")),
        ("show_ids", Value::Bool(true)),
    ];
    // 不写 `persona`、`preset`、参数：跟着核心的默认和出厂参数走（第一条施工时定的第 16 条）；群的仅发送最终消息例外（施工 O-57：
    // 群、私聊出厂不一样）。平台不挑。
    for platform in ["qq", "tg"] {
        assert_eq!(set(&on(platform, group("1"))), group_set);
        assert_eq!(set(&on(platform, private("1"))), private_set);
    }
}

#[test]
fn a_bot_condition_matches_only_venues_of_those_bots() {
    // im 施工 I-81 中：卡片照连接分，规则能写 `bot`。
    let files = allow_when("match = { bot = [10001, \"tgbot_x\"] }");
    let mine = Venue::with_bot("qq", "10001", super::VenueKind::Group, "777").expect("造得出");
    let text_bot =
        Venue::with_bot("tg", "tgbot_x", super::VenueKind::Private, "5").expect("造得出");
    let other = Venue::with_bot("qq", "10002", super::VenueKind::Group, "777").expect("造得出");
    assert!(matches(&files, &mine));
    assert!(matches(&files, &text_bot));
    assert!(!matches(&files, &other), "别的号不配");
    assert!(!matches(&files, &group("777")), "不带机器人号的老写法不配");
    assert!(
        !matches(&allow_when("match = { bot = [] }"), &mine),
        "空列表谁也不配"
    );
}

#[test]
fn a_not_bot_condition_spares_only_those_bots() {
    let files = allow_when("match = { not_bot = [10001] }");
    let mine = Venue::with_bot("qq", "10001", super::VenueKind::Group, "777").expect("造得出");
    let other = Venue::with_bot("qq", "10002", super::VenueKind::Group, "777").expect("造得出");
    assert!(!matches(&files, &mine), "排开的号不配");
    assert!(matches(&files, &other));
    assert!(matches(&files, &group("777")), "不带机器人号的照旧配");
    assert!(
        matches(&allow_when("match = { not_bot = [] }"), &mine),
        "空列表什么都不排"
    );
}

/// 群 `number` 带上上一层 `upper`（im 施工 I-309：Discord 的频道在服务器里）。
fn within(number: &str, upper: &str) -> Venue {
    group(number).within(upper).expect("造得出")
}

#[test]
fn a_rule_naming_the_upper_level_covers_the_groups_within_it() {
    // im 施工 I-309：服务器的卡片管它所有的频道；没带上一层的（QQ 的群）照旧只认自己的号。
    let files = allow_when("match = { group = [900] }");
    assert!(matches(&files, &within("1", "900")));
    assert!(!matches(&files, &within("1", "901")), "别的服务器的不配");
    assert!(!matches(&files, &group("1")), "没带上一层的照旧");
    let files = allow_when("match = { group = [900], platform = \"tg\" }");
    assert!(!matches(&files, &within("1", "900")), "别的条件照旧要满足");
    let files = allow_when("match = { kind = \"group\" }");
    assert!(matches(&files, &within("1", "900")));
}

#[test]
fn a_not_group_naming_the_upper_level_spares_the_groups_within_it() {
    // 服务器在名单里，它的频道就不是「其他群」。
    let files = allow_when("match = { kind = \"group\", not_group = [900] }");
    assert!(!matches(&files, &within("1", "900")));
    assert!(matches(&files, &within("1", "901")));
    assert!(matches(&files, &group("1")), "没带上一层的照旧");
}

#[test]
fn the_group_itself_overrides_its_upper_level_whatever_the_file_order() {
    // 频道的号排在服务器的号前面、后面都一样：写着频道的盖过写着服务器的，没写的项照服务器的。
    for (channel, server) in [("1", "900"), ("950", "900")] {
        let files = [
            system(
                &format!("70-g-{server}.toml"),
                &format!(
                    "[[rule]]\nmatch = {{ group = [{server}] }}\npersona = \"server\"\nrate = \"1/60s\"\n"
                ),
            ),
            system(
                &format!("70-g-{channel}.toml"),
                &format!("[[rule]]\nmatch = {{ group = [{channel}] }}\npersona = \"channel\"\n"),
            ),
        ];
        let venue = within(channel, server);
        assert_eq!(
            value(&files, &venue, "persona"),
            Some(text("channel")),
            "{channel}"
        );
        assert_eq!(
            value(&files, &venue, "rate"),
            Some(text("1/60s")),
            "{channel}"
        );
        let resolved = rules(&files).resolve(&venue);
        assert_eq!(
            resolved.entries["rate"].origin.file,
            format!("70-g-{server}.toml")
        );
        // 同一个服务器里别的频道照服务器的。
        let sibling = within("7", server);
        assert_eq!(value(&files, &sibling, "persona"), Some(text("server")));
    }
}

#[test]
fn rules_naming_no_group_keep_their_place_around_the_upper_level() {
    // 照上一层配上的挪到头一条写着这个群的规则前面，不挪过别的规则：中间那条不分群的照旧盖过它。
    let files = [system(
        "a.toml",
        "[[rule]]\nmatch = { group = [1] }\nsleep = \"off\"\n\n\
         [[rule]]\nmatch = { kind = \"group\" }\npersona = \"every\"\n\n\
         [[rule]]\nmatch = { group = [900] }\npersona = \"server\"\nsleep = \"01:00-02:00\"\n",
    )];
    let venue = within("1", "900");
    assert_eq!(value(&files, &venue, "persona"), Some(text("every")));
    assert_eq!(value(&files, &venue, "sleep"), Some(text("off")));
    // 没有写着这个群的规则的，照文件的先后。
    assert_eq!(
        value(&files, &within("2", "900"), "persona"),
        Some(text("server"))
    );
}

#[test]
fn only_groups_have_an_upper_level_and_it_is_not_part_of_the_venue() {
    assert!(private("1").within("900").is_err());
    assert!(group("1").within("").is_err());
    let venue = within("1", "900");
    assert_eq!(venue.upper(), Some("900"));
    assert_eq!(venue.id().as_str(), "qq:group:1", "编号不变");
    assert_eq!(venue, group("1"), "一不一样只照编号比");
    assert_eq!(group("1").upper(), None);
}

#[test]
fn a_rule_naming_the_upper_level_still_spares_the_groups_it_excludes() {
    let files = allow_when("match = { group = [900], not_group = [1] }");
    assert!(!matches(&files, &within("1", "900")), "排开的频道照旧排开");
    assert!(matches(&files, &within("2", "900")));
}

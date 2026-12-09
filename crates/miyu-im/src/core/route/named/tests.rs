//! 照名字找号（施工 I-339）：写成号的不找；Discord 的频道认「频道」「服务器 #频道」，服务器本身不挑；先认一模一样的、再认包含的；
//! 几个、没有的列出认得的。

use super::*;

fn group(id: &str, name: &str, within: Option<&str>) -> Group {
    Group {
        id: Id::new(id).expect("号"),
        name: Some(name.to_string()),
        members: None,
        within: within.and_then(Id::new),
        section: None,
    }
}

fn discord() -> Vec<Choice> {
    group_choices(&[
        group("100", "Shorinの交流群", None),
        group("101", "主频道", Some("100")),
        group("102", "ai-话题", Some("100")),
        group("103", "主频道-存档", Some("100")),
    ])
}

#[test]
fn numbers_are_left_alone_and_names_are_looked_up() {
    for value in [
        serde_json::json!(31),
        serde_json::json!("1578801709042376736"),
        serde_json::json!("-1001234"),
        serde_json::Value::Null,
    ] {
        assert!(numeric(&value), "{value}");
    }
    for value in [
        serde_json::json!("主频道"),
        serde_json::json!("#主频道"),
        serde_json::json!("-"),
    ] {
        assert!(!numeric(&value), "{value}");
    }
}

#[test]
fn a_discord_channel_is_found_by_its_name_or_with_its_server() {
    let choices = discord();
    for asked in [
        "主频道",
        "#主频道",
        " 主频道 ",
        "Shorinの交流群 #主频道",
        "shorinの交流群 主频道",
    ] {
        assert_eq!(
            find(&choices, asked),
            Found::One(Id::new("101").expect("号")),
            "{asked}"
        );
    }
    assert_eq!(
        find(&choices, "AI"),
        Found::One(Id::new("102").expect("号")),
        "包含的也认"
    );
    // 服务器本身不是能发的地方：不挑。
    assert!(
        matches!(find(&choices, "Shorinの交流群"), Found::Several(_)),
        "服务器名照包含认到几个频道"
    );
}

#[test]
fn several_or_none_list_what_is_known() {
    let choices = discord();
    let Found::Several(list) = find(&choices, "频道") else {
        panic!("几个都像");
    };
    assert!(
        list.contains("Shorinの交流群 #主频道 (101)") && list.contains("(103)"),
        "{list}"
    );
    let Found::None(list) = find(&choices, "公告") else {
        panic!("一个都不像");
    };
    assert!(
        list.contains("(101)") && list.contains("(102)") && !list.contains("(100)"),
        "{list}"
    );
    assert_eq!(find(&[], "公告"), Found::None(String::new()));
}

#[test]
fn people_and_flat_groups_match_by_name() {
    let people = friend_choices(&[
        Friend {
            id: Id::new("7").expect("号"),
            name: Some("小明".to_string()),
        },
        Friend {
            id: Id::new("8").expect("号"),
            name: None,
        },
    ]);
    assert_eq!(
        find(&people, "@小明"),
        Found::One(Id::new("7").expect("号"))
    );
    let groups = group_choices(&[
        group("-1001", "摸鱼群", None),
        group("-1002", "Arch 交流群", None),
    ]);
    assert_eq!(
        find(&groups, "arch"),
        Found::One(Id::new("-1002").expect("号"))
    );
}

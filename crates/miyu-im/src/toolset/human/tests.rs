//! 给人看的那一句（施工 I-344）：表里的每一句英文那一份都有、占位对得上，中文、日文一句不少、占位一样；三个平台答模型的每一句
//! 要么出一句、要么写明不出；禁言照能整除的单位写；数是 1 的接 `/one`；`{platform}` 照驱动的目录换。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::*;

/// 只拼在别的结果前后的几句（哪个场所、更早还有），本身不是一个结果，不出给人看的那一句；要另外补值的两句由办的那一处造。
const UNMAPPED: [&str; 6] = [
    "chat-in-group",
    "chat-in-private",
    "history-more",
    "more",
    "handed-over",
    "muted",
];

/// 包文件夹。
fn package() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../im")
}

/// 包文件夹 `human/<language>.json` 的 `said`。
fn said(language: &str) -> BTreeMap<String, String> {
    let path = package().join(format!("human/{language}.json"));
    let text = std::fs::read_to_string(&path).expect("读得到");
    let whole: Value = serde_json::from_str(&text).expect("是 JSON");
    serde_json::from_value(whole["said"].clone()).expect("said 是名字到字")
}

/// 模板里的占位。
fn placeholders(template: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let Some(end) = rest[start..].find('}') else {
            break;
        };
        found.insert(rest[start + 1..start + end].to_string());
        rest = &rest[start + end + 1..];
    }
    found
}

/// 办的那一处自己造的几句和它们的占位（[`Said::muted`]、发到哪、转交给谁、几个文件、取到的图）。
fn made_elsewhere() -> Vec<(String, BTreeSet<String>)> {
    let set = |names: &[&str]| names.iter().map(ToString::to_string).collect();
    let mut made = vec![
        ("sent-to".to_string(), set(&["to"])),
        ("handed-over".to_string(), set(&["to"])),
        ("uploading-several".to_string(), set(&["count"])),
        ("image".to_string(), set(&[])),
    ];
    for unit in ["days", "hours", "minutes", "seconds"] {
        made.push((format!("muted-{unit}"), set(&["who", "count"])));
    }
    made
}

#[test]
fn every_line_is_in_english_with_the_fields_it_is_given() {
    let english = said("en");
    let mut used = BTreeSet::new();
    for (answer, key, fields, counts) in LINES {
        let template = english
            .get(key)
            .unwrap_or_else(|| panic!("{answer} 的 {key} 不在 en.json"));
        let wanted: BTreeSet<String> = fields.iter().map(ToString::to_string).collect();
        assert_eq!(placeholders(template), wanted, "{key}");
        if let Some(counts) = counts {
            assert!(fields.contains(&counts), "{key} 管着数的那一格要带上");
        }
        used.insert(key.to_string());
    }
    for (key, wanted) in made_elsewhere() {
        let template = english
            .get(&key)
            .unwrap_or_else(|| panic!("{key} 不在 en.json"));
        assert_eq!(placeholders(template), wanted, "{key}");
        used.insert(key);
    }
    let written: BTreeSet<String> = english
        .keys()
        .filter(|key| !key.ends_with("/one"))
        .cloned()
        .collect();
    assert_eq!(written, used, "en.json 里没人用的、用了却没写的");
}

#[test]
fn singular_lines_keep_the_placeholders_of_their_plural() {
    let english = said("en");
    for (key, template) in &english {
        if let Some(plural) = key.strip_suffix("/one") {
            let base = english.get(plural).expect("单数有对应的那一句");
            assert_eq!(placeholders(template), placeholders(base), "{key}");
        }
    }
}

#[test]
fn chinese_and_japanese_have_every_line_with_the_same_placeholders() {
    let english = said("en");
    for language in ["zh", "ja"] {
        let other = said(language);
        let plain: BTreeSet<&String> = english
            .keys()
            .filter(|key| !key.ends_with("/one"))
            .collect();
        assert_eq!(other.keys().collect::<BTreeSet<_>>(), plain, "{language}");
        for (key, template) in &other {
            assert_eq!(
                placeholders(template),
                placeholders(&english[key]),
                "{language} {key}"
            );
        }
    }
}

#[test]
fn every_platform_answer_either_has_a_line_or_is_listed_as_none() {
    let mapped: BTreeSet<&str> = LINES.iter().map(|(answer, ..)| *answer).collect();
    for dir in ["onebot", "telegram", "discord"] {
        let results = package().join(format!("data/{dir}/tool-results"));
        for entry in std::fs::read_dir(&results).expect("读得到") {
            let name = entry.expect("读得到").file_name();
            let name = name.to_string_lossy();
            let answer = name.strip_suffix(".txt").expect("都是 .txt");
            assert!(
                mapped.contains(answer) || UNMAPPED.contains(&answer),
                "{dir} 的 {answer} 既没有给人看的一句、也没写明不出"
            );
        }
    }
    for answer in UNMAPPED {
        assert!(!mapped.contains(answer), "{answer} 写明不出，表里却有");
    }
}

#[test]
fn a_mute_is_written_in_the_largest_whole_unit() {
    let key = |said: &Said| said.value()["key"].as_str().unwrap_or_default().to_string();
    let count = |said: &Said| said.value()["fields"]["count"].clone();
    for (seconds, wanted, number) in [
        (86_400 * 3, "software/im/muted-days", "3"),
        (86_400 + 3_600 * 12, "software/im/muted-hours", "36"),
        (3_600, "software/im/muted-hours/one", "1"),
        (5_400, "software/im/muted-minutes", "90"),
        (61, "software/im/muted-seconds", "61"),
    ] {
        let said = Said::muted("Alice", seconds);
        assert_eq!(key(&said), wanted, "{seconds}");
        assert_eq!(count(&said), json!(number), "{seconds}");
        assert_eq!(said.value()["fields"]["who"], json!("Alice"));
    }
}

#[test]
fn a_line_takes_only_its_fields_and_the_platform_name() {
    let given = [
        ("hours", "24"),
        ("tokens", "12.3k"),
        ("requests", "7"),
        ("cost", "no cost recorded"),
    ];
    let said = Said::of("usage", &given, Some("QQ")).expect("有这一句");
    assert_eq!(
        said.value(),
        json!({"key": "software/im/usage", "fields": {"hours": "24", "tokens": "12.3k", "requests": "7"}})
    );
    let failed = Said::of("failed", &[("detail", "群已解散")], Some("Telegram")).expect("有这一句");
    assert_eq!(
        failed.value(),
        json!({"key": "software/im/failed", "fields": {"platform": "Telegram"}})
    );
    assert_eq!(Said::of("failed", &[], None), None, "不知道平台的不出");
    assert_eq!(
        Said::of("chat-in-group", &[("group", "1")], Some("QQ")),
        None
    );
    let none = Said::of("recalled", &[], Some("QQ")).expect("有这一句");
    assert_eq!(
        none.value(),
        json!({"key": "software/im/recalled"}),
        "没有字段的不写 fields"
    );
}

#[test]
fn a_count_of_one_takes_the_singular_key() {
    let one = Said::of("history", &[("count", "1")], None).expect("有这一句");
    assert_eq!(one.value()["key"], json!("software/im/history/one"));
    let two = Said::of("history", &[("count", "2")], None).expect("有这一句");
    assert_eq!(two.value()["key"], json!("software/im/history"));
}

#[test]
fn the_platform_comes_from_the_driver_directory() {
    assert_eq!(platform("onebot"), Some("QQ"));
    assert_eq!(platform("telegram"), Some("Telegram"));
    assert_eq!(platform("discord"), Some("Discord"));
    assert_eq!(platform("facts"), None);
}

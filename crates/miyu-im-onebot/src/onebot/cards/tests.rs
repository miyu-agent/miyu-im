use serde_json::{Value, json};

use super::{json as card, xml};

/// 卡片的 JSON 写成字，放进 `json` 段的 `data`（NapCat 给的样子）。
fn data(card: Value) -> Value {
    json!({"data": card.to_string()})
}

#[test]
fn a_shared_link_reads_as_source_title_text_and_link() {
    // 12-07 主群那一张小黑盒的分享（链接截短了）。
    let shared = data(json!({
        "app": "com.tencent.tuwen.lua",
        "meta": {"news": {
            "app_type": 1,
            "desc": "手柄买回来就一直吃灰，让我放机箱里面了，今天想拿出来在电视上试下，就发现rb和l…",
            "jumpUrl": "https://api.xiaoheihe.cn/v3/bbs/app/api/web/share?link_id=6",
            "tag": "小黑盒",
            "tagIcon": "https://open.gtimg.cn/open/app_icon/x.png",
            "title": "垃圾小鸡手柄，没用几次就坏了",
        }},
        "prompt": "[分享]垃圾小鸡手柄，没用几次就坏了",
    }));
    assert_eq!(
        card(&shared),
        "[card: 小黑盒 | 垃圾小鸡手柄，没用几次就坏了 | 手柄买回来就一直吃灰，让我放机箱里面了，今天想拿出来在电视上试下，就发现rb和l… | https://api.xiaoheihe.cn/v3/bbs/app/api/web/share?link_id=6]"
    );
}

#[test]
fn a_mini_program_card_names_the_app_and_gives_the_real_link() {
    // 12-07 主群那一张哔哩哔哩小程序：`title` 是小程序的名字，`desc` 才是内容，`qqdocurl` 是真的链接。
    let shared = data(json!({
        "prompt": "[QQ小程序]华为首款鸿蒙台式机来了里面百分之百国产",
        "app": "com.tencent.miniapp_01",
        "meta": {"detail_1": {
            "appType": 0, "title": "哔哩哔哩",
            "desc": "华为首款鸿蒙台式机来了里面百分之百国产",
            "url": "m.q.qq.com/a/s/83ba09bfe75a3734a68a2c9a2f94d3c9",
            "qqdocurl": "https://b23.tv/AGtn6cU",
        }},
    }));
    assert_eq!(
        card(&shared),
        "[card: 哔哩哔哩 | 华为首款鸿蒙台式机来了里面百分之百国产 | https://b23.tv/AGtn6cU]"
    );
}

#[test]
fn other_cards_fall_back_to_what_they_carry() {
    // 位置：地名、地址。
    let place = data(json!({
        "app": "com.tencent.map",
        "meta": {"Location.Search": {"name": "东京塔", "address": "东京都港区芝公园", "lat": "35.6", "lng": "139.7"}},
        "prompt": "[位置]东京塔",
    }));
    assert_eq!(card(&place), "[card: 东京塔 | 东京都港区芝公园]");
    // 不认识的卡片照 `prompt`；对象写的 `data` 也认。
    assert_eq!(
        card(&json!({"data": {"app": "com.example.unknown", "prompt": "[投票]今晚吃什么"}})),
        "[card: ［投票］今晚吃什么]"
    );
    // 简介和标题一样的不写两遍。
    let same = data(json!({"meta": {"news": {"title": "标题", "desc": "标题", "tag": "来源"}}}));
    assert_eq!(card(&same), "[card: 来源 | 标题]");
    // 什么都读不出的照旧是占位。
    for empty in [
        json!({"data": "{}"}),
        json!({"data": "not json"}),
        json!({}),
        json!({"data": 7}),
    ] {
        assert_eq!(card(&empty), "[card]", "{empty}");
    }
}

#[test]
fn what_others_wrote_is_cleaned_and_kept_short() {
    let long = "长".repeat(500);
    let shared = data(json!({"meta": {"news": {
        "tag": "来源]|[假的",
        "title": "第一行\n第二行\t\u{7}结尾",
        "desc": long,
        "jumpUrl": format!("https://example.invalid/{}", "a".repeat(500)),
    }}}));
    let read = card(&shared);
    // 方括号、竖线换成全角的：整段只有外面一对方括号，分隔只有自己拼的三处以内。
    assert!(
        read.starts_with("[card: 来源］｜［假的 | 第一行 第二行 结尾 | 长长"),
        "{read}"
    );
    assert!(read.ends_with("长…]"), "简介截到上限、链接太长不写：{read}");
    assert_eq!(read.matches('[').count(), 1, "{read}");
    assert_eq!(read.matches(']').count(), 1, "{read}");
    assert_eq!(read.matches(" | ").count(), 2, "{read}");
    assert!(read.chars().count() < 400, "{}", read.chars().count());
}

#[test]
fn an_old_xml_card_gives_its_brief() {
    let old = json!({"data": "<?xml version='1.0'?><msg serviceID=\"1\" brief=\" [分享] 一首歌 \" url=\"https://y.example.invalid\"><item/></msg>"});
    assert_eq!(xml(&old), "[card: ［分享］ 一首歌]");
    assert_eq!(xml(&json!({"data": "<x/>"})), "[card]");
    assert_eq!(xml(&json!({})), "[card]");
}

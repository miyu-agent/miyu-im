//! 卡片里读得出的字（施工 I-316，12-07 项目主人报：群里发了小黑盒的分享卡片，她说「卡片我这边看不到内容，是空的」）：纯逻辑。
//!
//! QQ 的分享卡片是 `json` 段，`data.data` 是卡片的 JSON（字，也认对象）。原来正文里只写占位 `[card]`，标题、简介、来源、链接都丢了。
//! 这里把读得出的拼成一段：`[card: 来源 | 标题 | 简介 | 链接]`，读不出的那几样不写，一样都读不出的照旧是 `[card]`。照 12-07 从主群
//! 取回的真卡片认两种写法，别的卡片照 `prompt`（QQ 给消息列表看的那一句）兜底：
//!
//! - 图文分享（`com.tencent.tuwen.lua`、`com.tencent.structmsg`）：`meta.news`、`meta.music` 这类，`tag` 是来源、`title` 是标题、
//!   `desc` 是简介、`jumpUrl` 是链接。
//! - 小程序（`com.tencent.miniapp_01`）：`meta.detail_1`，`title` 是小程序的名字（来源）、`desc` 才是内容的标题、`qqdocurl` 是真的链接
//!   （`url` 是小程序自己的地址，没有 `qqdocurl` 才用）。
//! - 位置（`com.tencent.map`）：`name` 是地名、`address` 是地址。
//!
//! 老的 `xml` 卡片只取 `brief`（同 `prompt`）。整段外面一对方括号：宿主照「`[card` 开头、`]` 结尾的一段」认它是占位，只有卡片的
//! 消息照旧算没有字（`Segments::wordless`）。读出来的字是别人写的，洗控制字符、限长短在这里做，方括号换成全角的免得断开占位。

use serde_json::Value;

use miyu_im::chat::CARD;

/// 来源、标题、简介、链接各最多留多少个字。
const MOST: [usize; 4] = [40, 120, 200, 400];

/// `json` 段的 `data` 读成的那一段字。
pub fn json(data: &Value) -> String {
    let parsed;
    let card = match &data["data"] {
        Value::String(text) => match serde_json::from_str::<Value>(text) {
            Ok(card) => {
                parsed = card;
                &parsed
            }
            Err(_) => return CARD.to_string(),
        },
        other => other,
    };
    // `meta` 里一般只有一格（`news`、`detail_1`、`music`、`Location.Search`……）：取头一个是对象的。
    let detail = card["meta"]
        .as_object()
        .and_then(|meta| meta.values().find(|value| value.is_object()))
        .unwrap_or(&Value::Null);
    let word = |key: &str| {
        detail[key]
            .as_str()
            .map(str::trim)
            .filter(|word| !word.is_empty())
    };
    let (source, title, text) =
        if card["app"] == "com.tencent.miniapp_01" || word("qqdocurl").is_some() {
            (word("title"), word("desc"), None)
        } else {
            (
                word("tag"),
                word("title").or(word("name")),
                word("desc").or(word("address")),
            )
        };
    let link = word("qqdocurl").or(word("jumpUrl")).or(word("url"));
    // 标题没读出来的照 `prompt`；简介和标题一样的不写两遍。
    let title = title.or_else(|| {
        card["prompt"]
            .as_str()
            .map(str::trim)
            .filter(|word| !word.is_empty())
    });
    let text = text.filter(|text| Some(*text) != title);
    written([source, title, text, link])
}

/// `xml` 段的 `data` 读成的那一段字：只取 `brief="…"`。
pub fn xml(data: &Value) -> String {
    let brief = data["data"]
        .as_str()
        .and_then(|xml| xml.split_once("brief=\"")?.1.split('"').next())
        .map(str::trim)
        .filter(|brief| !brief.is_empty());
    written([None, brief, None, None])
}

/// 来源、标题、简介、链接（有的才写）拼成 `[card: … | …]`；一样都没有的是 `[card]`。
fn written(parts: [Option<&str>; 4]) -> String {
    let kept: Vec<String> = parts
        .into_iter()
        .zip(MOST)
        .enumerate()
        .filter_map(|(at, (part, most))| {
            let part = clean(part?);
            // 链接太长的截了也打不开，干脆不写；别的截到上限。
            match (at == 3, part.chars().count() > most) {
                (_, false) => Some(part),
                (true, true) => None,
                (false, true) => Some(part.chars().take(most).chain(['…']).collect()),
            }
        })
        .filter(|part| !part.is_empty())
        .collect();
    match kept.is_empty() {
        true => CARD.to_string(),
        false => format!("[card: {}]", kept.join(" | ")),
    }
}

/// 洗一段别人写的字：控制字符、换行并成一个空格，方括号、竖线换成全角的（不断开占位、不混进分隔）。
fn clean(text: &str) -> String {
    let mapped: String = text
        .chars()
        .map(|ch| match ch {
            '[' => '［',
            ']' => '］',
            '|' => '｜',
            ch if ch.is_control() => ' ',
            ch => ch,
        })
        .collect();
    mapped.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests;

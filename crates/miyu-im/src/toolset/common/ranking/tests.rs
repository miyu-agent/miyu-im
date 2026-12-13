use std::path::Path;

use serde_json::{Value, json};

use super::{Counted, answered, wanted};
use crate::toolset::Answers;

#[test]
fn days_and_limit_are_read_with_their_defaults() {
    assert_eq!(wanted(&json!({})), Ok((7, 10)));
    assert_eq!(wanted(&json!({"days": 30, "limit": "5"})), Ok((30, 5)));
    assert_eq!(wanted(&json!({"days": 1})), Ok((1, 10)));
    assert_eq!(wanted(&json!({"days": 15})), Ok((15, 10)));
    assert_eq!(wanted(&json!({"days": "3"})), Ok((3, 10)));
    assert!(wanted(&json!({"days": 31})).is_err());
    assert!(wanted(&json!({"days": 0})).is_err());
    assert!(wanted(&json!({"limit": 51})).is_err());
    assert!(wanted(&json!({"limit": 0})).is_err());
}

/// 仓库里 QQ 那一套答的话（Telegram 的字节一样，登记簿对账管着）。
fn answers() -> Answers {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../im/data");
    Answers::load(
        &data,
        "onebot",
        &[
            (
                "activity",
                &["from", "to", "total", "people", "daily", "count", "list"],
            ),
            ("no-activity", &["days"]),
        ],
    )
    .expect("读得到")
}

fn text(answer: &Value) -> &str {
    answer["blocks"][0]["text"].as_str().unwrap_or_default()
}

#[test]
fn the_answer_says_which_days_the_total_and_each_day_before_the_top() {
    let daily = [
        ("2026-12-04".to_string(), 6169),
        ("2026-12-05".to_string(), 3747),
        ("2026-12-06".to_string(), 12),
    ];
    let ranked = [
        ("2945202118".to_string(), Some("Anthrop".to_string()), 9000),
        ("1457936".to_string(), None, 900),
        ("3888705871".to_string(), Some("Aromatic09".to_string()), 28),
    ];
    let counted = Counted {
        daily: &daily,
        ranked: &ranked,
    };
    let answer = answered(&answers(), 3, &counted, 2);
    assert_eq!(answer["error"], false);
    // 给人看的那一句（施工 I-344）：只带模板要的四格，不带英文拼的每天、排行。
    assert_eq!(
        answer["human"],
        json!({"key": "software/im/activity", "fields": {
            "from": "2026-12-04", "to": "2026-12-06", "total": "9928", "people": "3"}})
    );
    assert_eq!(
        text(&answer).trim_end(),
        "2026-12-04 to 2026-12-06 (today so far): 9928 messages from 3 people.\n\
         By day: 12-04 6169, 12-05 3747, 12-06 12\n\
         Top 2: 1. Anthrop (2945202118): 9000; 2. 1457936: 900"
    );
}

#[test]
fn nobody_counted_says_so() {
    let daily = [("2026-12-06".to_string(), 0)];
    let counted = Counted {
        daily: &daily,
        ranked: &[],
    };
    let answer = answered(&answers(), 7, &counted, 10);
    assert_eq!(
        text(&answer).trim_end(),
        "No messages counted in the last 7 day(s)."
    );
    let counted = Counted {
        daily: &[],
        ranked: &[],
    };
    assert_eq!(
        text(&answered(&answers(), 7, &counted, 10)).trim_end(),
        "No messages counted in the last 7 day(s)."
    );
}

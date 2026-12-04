//! 一条消息归哪条线（施工 I-295，`onebot.md` 第一条「一条消息归哪条线」）：真核心拉起真桥、假 NapCat、她照台词说。主线在回 A，
//! 支线挑了 A 那一条引用：不记、答一句叫她回自己那几条，她接着回的那一句照常引用 B 那一条。夹具借 `lanes.rs` 的。

use std::sync::Arc;

use serde_json::json;
use tokio::sync::oneshot;

use crate::lanes::{A, B, GROUP, MEMBERS, calls, next_said, rules, until_lanes, until_requests};
use crate::support::group::*;
use crate::support::speaking::{Line, Lines};
use crate::support::*;

#[tokio::test]
async fn a_lane_may_not_quote_what_the_main_line_is_answering() {
    // 施工 I-295（12-04 17:51 主群：主线回了分给支线的那一条，两边各回一次）：主线在回 A，支线挑了 A 那一条引用，不记、答一句叫
    // 她回自己那几条；她接着回的那一句照常引用 B 那一条。
    let (release_a, hold_a) = oneshot::channel();
    let lines = Lines::new([
        Line::says("回A").released_by(hold_a),
        Line::uses("", "qq_quote", r#"{"msg":"101"}"#),
        Line::says("回B"),
    ]);
    let (home, mut napcat, _) =
        started_by(Arc::new(lines.clone()), &rules("100/1h"), MEMBERS).await;
    napcat.stock_message(
        101,
        json!({"message_type": "group", "group_id": GROUP, "user_id": A, "message": []}),
    );
    calls(&napcat, A, 101, "在吗", &[]);
    until_requests(&lines, 1).await;
    calls(&napcat, B, 201, "你好", &[]);
    let lanes = until_lanes(&home, |lanes| {
        lanes.len() == 1 && !of_kind(&lanes[0].1, "tool.result").is_empty()
    })
    .await;
    let result = &of_kind(&lanes[0].1, "tool.result")[0];
    let refused = std::fs::read_to_string(
        resources().join("packages/im/data/onebot/tool-results/quote-elsewhere.txt"),
    )
    .expect("读得出");
    assert_eq!(
        result["body"]["blocks"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .trim_end(),
        refused.trim_end(),
        "{result}"
    );
    assert_eq!(
        next_said(&mut napcat).await,
        (Some("201".to_string()), "回B".to_string())
    );
    release_a.send(()).expect("还在等");
    assert_eq!(next_said(&mut napcat).await.1, "回A");
    stopped(home).await;
}

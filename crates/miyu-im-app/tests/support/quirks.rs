//! 假 NapCat 照实测的毛病回的几种：踢人（`kicking`，施工 I-17）、大视频（`videos`，施工 I-356）、群黑名单（`blocking`，施工 I-357）。别的动作交回空的照常回。

use std::collections::HashSet;

use serde_json::Value;

/// 照毛病回 `action`（踢走了的人记在 `gone`）：没有毛病的是空的。
pub fn quirk(action: &Value, gone: &mut HashSet<i64>) -> Option<Value> {
    super::kicking::kicking(action, gone)
        .or_else(|| super::videos::too_large(action))
        .or_else(|| super::blocking::blocking(action, gone))
}

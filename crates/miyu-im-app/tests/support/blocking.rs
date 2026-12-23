//! 假 NapCat 的群黑名单（施工 I-357），照 SnowLuma 的 `get_group_blacklist`、`delete_group_blacklist` 回：一页 [`PAGE`] 个，翻完了再问回
//! 空的一页。移出去的记进 `gone`，再列就没有了；[`STUBBORN`] 移不掉，别的群说没这个权限。

use std::collections::HashSet;

use serde_json::{Value, json};

use super::platform::GROUP;

/// 黑名单上的人：号、昵称。
pub const BLOCKED: [(i64, &str); 3] = [(40101, "阿广"), (40102, ""), (STUBBORN, "赖着的")];

/// QQ 说没移成的那一个。
pub const STUBBORN: i64 = 40103;

/// 一页几个。
const PAGE: usize = 2;

/// 回 `action`：不是这两个动作的是空的。
pub fn blocking(action: &Value, gone: &mut HashSet<i64>) -> Option<Value> {
    let params = &action["params"];
    let ok = |data: Value| json!({"status": "ok", "retcode": 0, "data": data, "message": "", "wording": "", "echo": action["echo"]});
    let failed = |message: &str| json!({"status": "failed", "retcode": 100, "data": null, "message": message, "wording": "", "echo": action["echo"]});
    let kind = action["action"].as_str()?;
    if !["get_group_blacklist", "delete_group_blacklist"].contains(&kind) {
        return None;
    }
    if params["group_id"] != GROUP {
        return Some(failed("no permission"));
    }
    if kind == "get_group_blacklist" {
        let start = params["start"].as_u64().unwrap_or_default();
        let start = usize::try_from(start).expect("放得下");
        let page: Vec<Value> = BLOCKED
            .iter()
            .filter(|(user, _)| !gone.contains(user))
            .skip(start)
            .take(PAGE)
            .map(|(user, name)| json!({"user_id": user, "nickname": name}))
            .collect();
        let next = start + page.len();
        return Some(ok(json!({"members": page, "next_start": next})));
    }
    let asked: Vec<i64> = serde_json::from_value(params["user_id"].clone()).expect("一串号");
    let (stuck, moved): (Vec<i64>, Vec<i64>) =
        asked.into_iter().partition(|user| *user == STUBBORN);
    if moved.is_empty() {
        return Some(failed("remove from group blacklist failed: 40103"));
    }
    gone.extend(moved);
    Some(ok(json!({"failed": stuck})))
}

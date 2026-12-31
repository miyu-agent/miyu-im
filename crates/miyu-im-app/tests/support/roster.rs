//! 假 QQ 端的群列表（`get_group_list`，施工 O-58 上；群名也从这里来）。照 SnowLuma 2.4.2 的样子（施工 I-361）：它记着
//! 一份群列表，群在 QQ 上改了名（[`Answering::rename`]）这一份不变，动作带 `no_cache: true` 才去 QQ 重取；重取不到的
//! （[`Answering::unreachable`]）回失败，不带的照记着的回。

use serde_json::{Value, json};

use super::answering::Answering;

/// 假 NapCat 列的头一个群的群名，没改名的时候。
pub const GROUP_NAME: &str = "测试群";

/// 假 NapCat 回的她在的群：群号、群名、人数。
pub const LISTED_GROUPS: &[(i64, &str, u64)] = &[(777, GROUP_NAME, 12), (666, "另一个群", 30)];

/// 头一个群的群名：记着的、QQ 上现在的。
pub struct Roster {
    kept: String,
    real: String,
    /// QQ 那头取不到。
    unreachable: bool,
    /// 问过的带没带 `no_cache`，照先后。
    asked: Vec<bool>,
}

impl Default for Roster {
    fn default() -> Roster {
        Roster {
            kept: GROUP_NAME.to_string(),
            real: GROUP_NAME.to_string(),
            unreachable: false,
            asked: Vec::new(),
        }
    }
}

impl Roster {
    /// 回 `get_group_list`；别的动作是空的。
    pub fn answer(&mut self, action: &Value) -> Option<Value> {
        if action["action"] != "get_group_list" {
            return None;
        }
        let fresh = action["params"]["no_cache"] == true;
        self.asked.push(fresh);
        if fresh && self.unreachable {
            return Some(
                json!({"status": "failed", "retcode": 1200, "data": null, "message": "group list refresh failed", "wording": "", "echo": action["echo"]}),
            );
        }
        if fresh {
            self.kept.clone_from(&self.real);
        }
        let first = LISTED_GROUPS[0].0;
        let data: Value = LISTED_GROUPS
            .iter()
            .map(|(id, name, count)| {
                let name = if *id == first { &self.kept } else { *name };
                json!({"group_id": id, "group_name": name, "member_count": count})
            })
            .collect();
        Some(
            json!({"status": "ok", "retcode": 0, "data": data, "message": "", "wording": "", "echo": action["echo"]}),
        )
    }
}

impl Answering {
    /// 头一个群在 QQ 上改名叫 `name`：QQ 端记着的那一份不变。
    pub fn rename(&self, name: &str) {
        self.roster.lock().expect("没 panic").real = name.to_string();
    }

    /// QQ 那头取不取得到群列表。
    pub fn unreachable(&self, unreachable: bool) {
        self.roster.lock().expect("没 panic").unreachable = unreachable;
    }

    /// 桥问过几次群列表、要没要现取的，照先后。
    pub fn listings(&self) -> Vec<bool> {
        self.roster.lock().expect("没 panic").asked.clone()
    }
}

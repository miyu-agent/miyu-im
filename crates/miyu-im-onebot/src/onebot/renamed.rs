//! 群名片改了（施工 I-38）：NapCat 推来的 `group_card` 通知（`card_new`、`card_old`）认成 [`Event::Renamed`]，im 拿它更新群成员
//! 的名字缓存；改的是她自己的，下一条场所消息的 `my_name` 就带新的。`card_new` 空白的是清掉了（显示回昵称）。
//!
//! 群改了名（施工 I-361）：`notify` 通知里 `sub_type` 是 `group_name` 的（`name_new`，NapCat、SnowLuma 一样）认成
//! [`Event::GroupRenamed`]。谁改的不看：实现认不出的写 0。

use serde_json::Value;

use miyu_im::chat::Event;

use super::id;

/// 认一帧通知；不是 `group_card` 的、号读不出的是空的。
pub(super) fn renamed(frame: &Value) -> Option<Event> {
    if frame["notice_type"] != "group_card" {
        return None;
    }
    let card = frame["card_new"]
        .as_str()
        .filter(|card| !card.trim().is_empty())
        .map(str::to_string);
    Some(Event::Renamed {
        bot: id(&frame["self_id"])?,
        group: id(&frame["group_id"])?,
        user: id(&frame["user_id"])?,
        card,
    })
}

/// 认一帧群改名的通知；别的通知、号或者名字读不出的是空的。
pub(super) fn group_renamed(frame: &Value) -> Option<Event> {
    if frame["notice_type"] != "notify" || frame["sub_type"] != "group_name" {
        return None;
    }
    Some(Event::GroupRenamed {
        bot: id(&frame["self_id"])?,
        group: id(&frame["group_id"])?,
        name: frame["name_new"].as_str()?.to_string(),
    })
}

#[cfg(test)]
mod tests;

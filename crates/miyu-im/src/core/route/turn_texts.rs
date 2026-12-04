//! 群里每开一轮时 im 自己加的两样字（从 `lanes.rs` 挪出来，施工 I-172）：会话的说话方式那一块事实（施工 I-140，卡片上写了才有，
//! 排在这一轮的事实最前面），每一轮最末尾的尾巴（施工 I-172，核心 RT-1 的 `tail`：别照历史里的话、包括她自己的长回复学说话，
//! 不进历史）。都只有群会话有，字是出厂的模板（`facts/style-note.txt`、`tail/context-style.txt`），登记在 `docs/ledger.md`。
//! 这一轮「你只回这几条」那一块（`facts/another-line.txt`）也照原字接在尾巴最后（施工 I-290，[`with_own_line`]）。

use miyu_chat::{Venue, VenueKind};
use miyu_client::ids::VenueId;
use serde_json::{Value, json};

use super::{Route, applied};
use crate::TARGET;

/// 会话的说话方式那一块事实的 `kind`（施工 I-140）。
const STYLE_NOTE: &str = "style-note";

/// 尾巴 `tail` 后面接上 `facts` 里「你只回这几条」那一块（施工 I-290，`kind` 是 [`super::lanes::ANOTHER_LINE`]）的原字，去掉行尾
/// 换行、两句之间不加字（照 12-04 回放量过的写法）。没有那一块的照原样；没有尾巴的只交那一块。
pub(super) fn with_own_line(tail: Option<String>, facts: &[&Value]) -> Option<String> {
    let own = facts
        .iter()
        .find(|fact| fact["kind"] == super::lanes::ANOTHER_LINE)
        .and_then(|fact| fact["text"].as_str())
        .map(str::trim_end)
        .filter(|text| !text.is_empty());
    match (tail, own) {
        (Some(tail), Some(own)) => Some(format!("{tail}{own}")),
        (tail, own) => tail.or_else(|| own.map(str::to_string)),
    }
}

impl Route {
    /// 群会话每一轮的尾巴（施工 I-172）：场所 `venue` 是群的才有，照出厂的那一句；写不出的（照说不会：起来时查过）记一行、不带。
    pub(super) fn context_style_tail(&self, venue: &str) -> Option<String> {
        let venue = VenueId::parse(venue)
            .ok()
            .and_then(|id| Venue::parse(&id))?;
        if venue.kind() != VenueKind::Group {
            return None;
        }
        let fields: [(&str, &str); 0] = [];
        match self
            .rules
            .context_style()
            .render(&fields.iter().copied().collect())
        {
            Ok(text) => Some(text.trim_end().to_string()),
            Err(error) => {
                tracing::warn!(target: TARGET, error = %error, "context style tail not written");
                None
            }
        }
    }

    /// 群里看一眼那一轮的尾巴（施工 I-243）：说话方式那一句后面再接看一眼的一句（照回放，两句都放、看一眼的在最后）。写不出的记一行、
    /// 只交说话方式那一句。
    pub(super) fn glance_tail(&self, venue: &str) -> Option<String> {
        let style = self.context_style_tail(venue);
        let fields: [(&str, &str); 0] = [];
        let glance = match self
            .rules
            .glance_tail()
            .render(&fields.iter().copied().collect())
        {
            Ok(text) => Some(text.trim_end().to_string()),
            Err(error) => {
                tracing::warn!(target: TARGET, error = %error, "glance tail not written");
                None
            }
        };
        match (style, glance) {
            (Some(style), Some(glance)) => Some(format!("{style}\n{glance}")),
            (style, glance) => style.or(glance),
        }
    }

    /// 会话的说话方式那一块事实（施工 I-140）：场所 `venue` 是群、卡片上写了「这个会话的说话方式」的才有，写的那段照模板转义填进去；模板
    /// 写不出的（照说不会：起来时查过字段）记一行、不带。
    pub(super) fn style_note_fact(&mut self, venue: &str) -> Option<Value> {
        let venue = VenueId::parse(venue)
            .ok()
            .and_then(|id| Venue::parse(&id))?;
        if venue.kind() != VenueKind::Group {
            return None;
        }
        let applied = self.applied(&venue);
        let note = applied::style_note(&applied)?;
        match self
            .rules
            .style_note()
            .render(&[("text", note)].into_iter().collect())
        {
            Ok(text) => Some(json!({"kind": STYLE_NOTE, "text": text})),
            Err(error) => {
                tracing::warn!(target: TARGET, error = %error, "style note not written");
                None
            }
        }
    }
}

#[cfg(test)]
mod tests;

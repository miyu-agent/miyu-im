//! 群里一条被撤回了，各条线怎么办（施工 I-353，接 I-16；纯逻辑，`recall.rs` 照它调核心）：
//!
//! - 哪条线这一轮只在回它：打断那条线（原来只看主线，支线在回的照样回完）。
//! - 她已经听过它的线：记一块 `recalled` 事实，告诉她这条撤回了、别回它。在回几条、它是其中一条的，这一轮下一次请求就看到；
//!   主线这一轮打断了的也记，它还留在历史里，下一轮不再接它的话。听过照这条线开过、并进过的轮的触发认（[`super::track::Track::seen`]）：
//!   近况那一块收到触发为止，比它晚的她还没看到，下一轮的近况里核心自己标撤回。
//! - 支线只记在跑的那一轮：一轮完了就封存，记了也没人看。
//!
//! 丢出窗口（`window.rs`）、认不出的那一条什么都不做：太早的，她多半也看不到了。

use super::Projection;
use super::track::Track;

/// 撤回了的那一条：序号、谁发的、正文的开头，要打断的线、要记事实的线（会话编号，主线在前）。
#[derive(Debug, Default, PartialEq, Eq)]
pub(in crate::core::route) struct Recalled {
    /// 主线序号。
    pub(in crate::core::route) seq: u64,
    /// 发的人这一条时叫什么，没写的是平台身份。
    pub(in crate::core::route) who: String,
    /// 正文的开头（`echo.rs` 留着的），没有字的、太早的是空的。
    pub(in crate::core::route) text: String,
    /// 这一轮只在回它的线。
    pub(in crate::core::route) stop: Vec<String>,
    /// 听过它、要告诉她撤回了的线。
    pub(in crate::core::route) note: Vec<String>,
}

impl Projection {
    /// 平台编号是 `msg` 的那一条被撤回了：各条线怎么办（模块的说明）；不认得的是空的。
    pub(in crate::core::route) fn recalled(&self, msg: &str) -> Option<Recalled> {
        let (seq, speaker) = self
            .said
            .iter()
            .find(|(_, speaker)| speaker.msg.as_deref() == Some(msg))?;
        let seq = *seq;
        let mut recalled = Recalled {
            seq,
            who: speaker
                .name
                .clone()
                .unwrap_or_else(|| speaker.id.as_str().to_string()),
            text: self.heads.get(&seq).cloned().unwrap_or_default(),
            ..Recalled::default()
        };
        let lanes = self
            .lanes
            .iter()
            .map(|lane| (&lane.session, &lane.track, false));
        for (line, track, main) in std::iter::once((&self.session, &self.main, true)).chain(lanes) {
            let only = only_on(track, seq);
            if only {
                recalled.stop.push(line.clone());
            }
            let live = main || (track.running.is_some() && !only);
            if live && seq <= track.seen {
                recalled.note.push(line.clone());
            }
        }
        Some(recalled)
    }
}

/// 线 `track` 这一轮只在回 `seq` 这一条。
fn only_on(track: &Track, seq: u64) -> bool {
    track
        .running
        .as_ref()
        .is_some_and(|running| running.msgs == [seq])
}

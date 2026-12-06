//! 私聊里的「正在输入」（施工 I-318，设计 14 第 3.8 节）：平台显示得了的（`Cap::Typing`，Discord），私聊交给她的那一条交成了就显示，
//! 到她发出去一段、这一轮结束、过了最多续的时候（先到哪个算哪个）为止。群里的挂在贴表情的那个任务上（`reaction.rs`，施工 I-313）；
//! 私聊不贴表情、每一条都开回合，所以另接在交成了的那一刻，等的还是同一个任务（[`mark`]，不贴、只续「正在输入」）。
//!
//! 只记下的（陌生人睡觉时间、限流满了）、命令、被拒的不显示。上一条还在跑时又来一条的：显示的换成新的那一次，上一轮结束时跟着停
//! （新的那一条进的是下一轮也是这样，少显示一小会儿，不为它多记一层）。

use serde_json::Value;

use super::Route;
use super::reaction::{Mark, TYPING_MOST, mark};
use crate::chat::Cap;

impl Route {
    /// 私聊场所 `venue` 里平台编号是 `message` 的那一条交给她了：平台显示得了的开始显示「正在输入」。
    pub(super) fn typing_privately(&mut self, venue: &str, message: i64) {
        let Some(session) = self.venues.get(venue).cloned() else {
            return;
        };
        let Some(peer) = self.peers.get(&session).cloned() else {
            return;
        };
        if !self.platforms.can(peer.platform, Cap::Typing) {
            return;
        }
        let off = self.reactions.typing(&session);
        let bots = self.platforms.bots(peer.platform);
        let target = Mark {
            peer,
            message: message.to_string(),
            emoji: None,
            typing: true,
        };
        self.chores.spawn(mark(target, off, bots, TYPING_MOST));
    }

    /// 私聊会话 `session` 推来的一条事件 `event`：她发出去一段（`venue.delivered`）、这一轮结束了（`turn.ended`）的不再显示。
    pub(super) fn typed_privately(&mut self, session: &str, event: &Value) {
        if matches!(
            event["kind"].as_str(),
            Some("venue.delivered" | "turn.ended")
        ) {
            self.reactions.typed(session);
        }
    }
}

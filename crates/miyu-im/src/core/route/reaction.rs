//! 贴表情（施工 O-25 下，`onebot.md` 第一条「贴表情」；18 第七节那张表的「贴表情」一列，旧版的效果）：群里冲她来、续聊她的那一条，
//! 判过要回的，先在那条消息上贴一个表情（`bridge.json` 的 `reaction_emoji`，出厂 QQ 表情 289；驱动另给的照驱动的，施工 I-185 下上：
//! Telegram 的 👀），让人知道她看到了、在回；收了它的
//! 那一轮发出去第一段、那一轮结束、贴了以后过了 `reaction_seconds`，先到哪个算哪个，摘掉。
//!
//! - 什么时候贴（[`Route::react`]）：`called.rs` 判下来要回、`session.respond` 成了以后（「施工时定的」第 133 条），主触发是冲她来、
//!   续聊、跟进（施工 I-21）的；贴在判的几条里最后一条上（和引用同一条）。顶替接过去的，前一条贴着的摘掉（第 134 条）。
//! - 贴着的几条（[`Reactions`]）：会话、序号 → 进了哪条线的哪一轮、摘的信号。推来的事件（[`Reactions::seen`]）：`turn.started`、
//!   `turn.joined` 记下进了哪一轮，那一轮的 `venue.delivered`、`turn.ended` 发摘的信号。支线（施工 O-36）推来的由 `lanes.rs`
//!   换回主线序号交进来（[`Reactions::taken`]、[`Reactions::done`]）：照 `(line, turn)` 认，两条线的回合编号撞上也不串。
//! - 贴、等、摘是一个另起的任务（[`mark`]，放进 `Route` 的 `chores`）：三种摘法谁先到算谁，放在一个任务里自己就只摘一次
//!   （第 131 条）。不入出站队列、不记事件：贴、摘没成的记一行运行日志就算了；桥停下时贴着的不摘（施工单「要定的」第 3 条）。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use miyu_chat::{Kind, Supersede, Venue};
use miyu_client::events::{Body, Event};
use miyu_client::ids::Seq;
use tokio::sync::oneshot;

use super::decide::Decision;
use super::{Peer, Route, applied};
use crate::TARGET;
use crate::chat::Bots;
use crate::chat::{CallError, Cap, Platform};

/// 规则 `reaction` 写成它是不贴（施工 I-7 中三下二）。
const OFF: &str = "off";

/// 贴着的几条，和贴什么、多久摘。
pub(crate) struct Reactions {
    /// 贴哪个表情（`bridge.json` 的 `reaction_emoji`）。
    emoji: String,
    /// 驱动另给的（施工 I-185 下上，`Driver::reaction`）：平台 → 贴哪个。
    platforms: HashMap<Platform, String>,
    /// 贴了以后过多久还没摘的摘掉（`reaction_seconds`）。
    after: Duration,
    /// （会话编号，序号）→ 贴着的那一条。任务已经完了的（到时候摘了、贴不上）下一次记新的时拿掉。
    held: HashMap<(String, u64), Held>,
    /// 私聊会话编号 → 停下「正在输入」的信号（施工 I-318，`typing.rs`）。
    private: HashMap<String, oneshot::Sender<()>>,
}

/// 贴着的一条。
struct Held {
    /// 收了它的那一轮：那条线的会话编号、回合编号（施工 O-36）；还没进哪一轮的是空的。
    turn: Option<(String, u64)>,
    /// 摘的信号：发给贴它的那个任务。
    off: oneshot::Sender<()>,
}

/// 贴在哪、贴什么。
#[derive(Debug, Clone)]
pub(super) struct Mark {
    /// 那个群：收进它的机器人号、群号，场所只记运行日志。
    pub(super) peer: Peer,
    /// 那一条的平台编号，原样（`venue.msg`）。
    pub(super) message: String,
    /// 表情的编号；不贴的（规则写了 `off`、平台贴不了）是空的。
    pub(super) emoji: Option<String>,
    /// 等的时候显示「正在输入」（施工 I-313：平台做得到的，Discord）。
    pub(super) typing: bool,
}

/// 「正在输入」隔多久续一次（Discord 一次管 10 秒）。
const TYPING_EVERY: Duration = Duration::from_secs(8);

/// 「正在输入」最多续多久（设计 14 第 3.8 节）。
pub(super) const TYPING_MOST: Duration = Duration::from_secs(120);

impl Reactions {
    /// 一条都没贴：贴 `emoji`，贴了以后过了 `after` 摘。
    pub(crate) fn new(emoji: String, after: Duration) -> Reactions {
        Reactions {
            emoji,
            platforms: HashMap::new(),
            after,
            held: HashMap::new(),
            private: HashMap::new(),
        }
    }

    /// 平台 `platform` 出厂贴 `emoji`（驱动给的，施工 I-185 下上）。
    #[must_use]
    pub(crate) fn on(mut self, platform: Platform, emoji: &str) -> Reactions {
        self.platforms.insert(platform, emoji.to_string());
        self
    }

    /// 平台 `platform` 出厂贴哪个：驱动给了的照它，没给的照 `bridge.json`。
    fn emoji_for(&self, platform: Platform) -> String {
        self.platforms
            .get(&platform)
            .cloned()
            .unwrap_or_else(|| self.emoji.clone())
    }

    /// 私聊会话 `session` 开始显示「正在输入」：交回停的信号的那一头；前一次还显示着的跟着停（它的那一头放下了）。
    pub(super) fn typing(&mut self, session: &str) -> oneshot::Receiver<()> {
        let (off, signal) = oneshot::channel();
        self.private.insert(session.to_string(), off);
        signal
    }

    /// 私聊会话 `session` 不用显示「正在输入」了（她发出去一段、这一轮结束了）。没显示着的不管。
    pub(super) fn typed(&mut self, session: &str) {
        if let Some(off) = self.private.remove(session)
            && off.send(()).is_err()
        {
            // 任务已经完了（到了最多续的时候）：没什么可停的。
        }
    }

    /// 记下会话 `session` 里序号是 `msg` 的那一条贴上了：交回摘的信号的那一头，交给贴它的任务。
    pub(super) fn hold(&mut self, session: &str, msg: u64) -> oneshot::Receiver<()> {
        self.held.retain(|_, held| !held.off.is_closed());
        let (off, signal) = oneshot::channel();
        let held = Held { turn: None, off };
        self.held.insert((session.to_string(), msg), held);
        signal
    }

    /// 摘会话 `session` 里序号是 `msg` 的那一条：发摘的信号，不再记着。没贴着的不管。
    pub(super) fn off(&mut self, session: &str, msg: u64) {
        if let Some(held) = self.held.remove(&(session.to_string(), msg))
            && held.off.send(()).is_err()
        {
            // 任务已经完了（到时候摘过了、贴不上）：没什么可摘的。
        }
    }

    /// 群会话 `session`（主线）推来的一条事件：`turn.started`、`turn.joined` 的触发里有贴着的，记下进了主线的哪一轮（先进的那一轮
    /// 算）；那条线的那一轮发出去一段（`venue.delivered`，照它的 `line`）、主线那一轮结束了（`turn.ended`），摘它收了的那几条。
    pub(super) fn seen(&mut self, session: &str, event: &Event) {
        let turn = event.turn.map(|turn| turn.started().get());
        let seqs = |triggers: &[Seq]| triggers.iter().map(|seq| seq.get()).collect::<Vec<_>>();
        match (&event.body, turn) {
            (Body::TurnStarted(started), Some(turn)) => {
                self.taken(session, session, &seqs(&started.triggers), turn);
            }
            (Body::TurnJoined(joined), Some(turn)) => {
                self.taken(session, session, &seqs(&joined.triggers), turn);
            }
            (Body::VenueDelivered(delivered), _) => {
                let line = delivered.line.as_str();
                self.done(session, line, delivered.turn.started().get());
            }
            (Body::TurnEnded(_), Some(turn)) => self.done(session, session, turn),
            _ => {}
        }
    }

    /// 群会话 `session` 里那几条（`msgs`，主线序号）进了线 `line`（主线或者支线）回合编号是 `turn` 的那一轮。
    pub(super) fn taken(&mut self, session: &str, line: &str, msgs: &[u64], turn: u64) {
        for msg in msgs {
            if let Some(held) = self.held.get_mut(&(session.to_string(), *msg))
                && held.turn.is_none()
            {
                held.turn = Some((line.to_string(), turn));
            }
        }
    }

    /// 群会话 `session` 里线 `line` 回合编号是 `turn` 的那一轮发出去了、完了：摘它收了的那几条。
    pub(super) fn done(&mut self, session: &str, line: &str, turn: u64) {
        let key = Some((line.to_string(), turn));
        let taken: Vec<u64> = self
            .held
            .iter()
            .filter(|((one, _), held)| one == session && held.turn == key)
            .map(|((_, msg), _)| *msg)
            .collect();
        for msg in taken {
            self.off(session, msg);
        }
    }
}

impl Route {
    /// 群会话 `session` 判下来要回、`session.respond` 成了的 `decision`（「贴表情」第 1 条）：主触发是冲她来、续聊的，在判的几条里
    /// 最后一条上贴，另起任务等着摘；顶替接过去的，前一条贴着的摘掉。那一条没有平台编号的（照说不会）不贴。
    pub(super) fn react(&mut self, session: &str, decision: &Decision) {
        let Some(passed) = &decision.passed else {
            return;
        };
        if !matches!(
            passed.conditions.primary(),
            Some(Kind::Direct | Kind::Continuation | Kind::FollowUp)
        ) {
            return;
        }
        if let Supersede::Inherit { msg, .. } = &passed.supersede {
            self.reactions.off(session, msg.get());
        }
        let (Some(&seq), Some(peer)) = (decision.msgs.last(), self.peers.get(session).cloned())
        else {
            return;
        };
        // 平台贴不了表情的不贴（施工 I-82：照驱动报的能力先查）；显示得了「正在输入」的显示（施工 I-313），两样都做不到的不管。
        let can_react = self.platforms.can(peer.platform, Cap::React);
        let typing = self.platforms.can(peer.platform, Cap::Typing);
        if !can_react && !typing {
            return;
        }
        let Some(message) = self
            .groups
            .get(session)
            .and_then(|group| group.msg(seq))
            .map(str::to_string)
        else {
            return;
        };
        // 拍一拍没有平台上的那一条，贴不了（施工 I-248）。
        if crate::chat::is_poke(&message) {
            return;
        }
        // 这个群贴哪个（施工 I-7 中三下二，规则的 `reaction`）：`off` 不贴，没写的照桥的出厂。
        let chosen = Venue::parse(&peer.venue)
            .and_then(|venue| applied::reaction(&self.applied(&venue)).map(str::to_string));
        let emoji = match chosen.as_deref() {
            _ if !can_react => None,
            Some(OFF) => None,
            Some(id) => Some(id.to_string()),
            None => Some(self.reactions.emoji_for(peer.platform)),
        };
        if emoji.is_none() && !typing {
            return;
        }
        let target = Mark {
            peer,
            message,
            emoji,
            typing,
        };
        let off = self.reactions.hold(session, seq);
        let bots = self.platforms.bots(target.peer.platform);
        self.chores
            .spawn(mark(target, off, bots, self.reactions.after));
    }
}

/// 贴上 `target`，等摘的信号 `off` 或者过了 `after`，摘掉（「贴表情」第 2、3 条）：贴、摘都经 `bots` 里那个机器人号那时的连接。
/// 贴不上的不摘；信号的一头放下了（桥在停）的不摘（「贴表情」第 4 条）。
pub(super) async fn mark(
    target: Mark,
    off: oneshot::Receiver<()>,
    bots: Arc<Bots>,
    after: Duration,
) {
    let put_on = target.emoji.is_some() && put(&target, &bots, true).await;
    if !put_on && !target.typing {
        return;
    }
    // 等的时候显示「正在输入」（施工 I-313）：当场一次，之后隔 [`TYPING_EVERY`] 续，最多续 [`TYPING_MOST`]。
    let mut typing = tokio::time::interval(TYPING_EVERY);
    let started = tokio::time::Instant::now();
    let timed_out = tokio::time::sleep(after);
    tokio::pin!(off, timed_out);
    let due = loop {
        // 照写的先后看：摘的信号已经到了的不再续一次（她的话发出去以后不该又显示正在输入）。
        tokio::select! {
            biased;
            signalled = &mut off => break signalled.is_ok(),
            () = &mut timed_out => break true,
            _ = typing.tick(), if target.typing && started.elapsed() < TYPING_MOST => {
                show_typing(&target, &bots).await;
            }
        }
    };
    if due && put_on {
        put(&target, &bots, false).await;
    }
}

/// 在 `target` 那里显示一会儿「正在输入」：没成的记一行调试日志就算了（下一次再续）。
async fn show_typing(target: &Mark, bots: &Bots) {
    let Some(link) = bots.get(&target.peer.bot) else {
        return;
    };
    if let Err(error) = link.typing(&target.peer.to, &target.message).await {
        tracing::debug!(target: TARGET, venue = %target.peer.venue, error = ?error, "typing not shown");
    }
}

/// 在 `target` 上贴（`on`）、摘一次，记一行运行日志；成了交回真。那时没连着的照断了算（`Closed`）。
async fn put(target: &Mark, bots: &Bots, on: bool) -> bool {
    let Some(emoji) = &target.emoji else {
        return false;
    };
    let result = match bots.get(&target.peer.bot) {
        Some(link) => {
            link.react(&target.peer.to, &target.message, emoji, on)
                .await
        }
        None => Err(CallError::Closed),
    };
    let (venue, message) = (&target.peer.venue, &target.message);
    match (&result, on) {
        (Ok(_), true) => tracing::info!(target: TARGET, venue = %venue, message, "reaction set"),
        (Ok(_), false) => {
            tracing::info!(target: TARGET, venue = %venue, message, "reaction removed")
        }
        (Err(error), true) => {
            tracing::warn!(target: TARGET, venue = %venue, message, error = ?error, "reaction not set");
        }
        (Err(error), false) => {
            tracing::warn!(target: TARGET, venue = %venue, message, error = ?error, "reaction not removed");
        }
    }
    result.is_ok()
}

#[cfg(test)]
mod tests;

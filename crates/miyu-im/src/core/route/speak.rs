//! 她的话发回去（施工 O-23，`onebot.md` 第一条「群里怎么叫她」第 1、9 条；O-25 上接上出站链，私聊的「怎么走」第 10 条也在
//! 这里）：群会话推来的事件（订阅时从头补来的、之后推来的）走同一条路收进这个群的投影（`projection`）；补来的她的话交给补来的
//! 那一段（`backlog`，施工 O-32：期限以内、没入队的由 `revive` 补发），补完以前推来的新的也是（施工 O-32 补）；之后她新说的话
//! 先过出站链（`outbound`），丢了的记一行，过了的照纯文本拆段，一段一条入队（`sending`，O-25 中：先记
//! `ext.im.venues.queued` 再照先后交 NapCat，群里的成了记 `venue.delivered`），第一段带引用和 @。私聊里她的话也过出站链、
//! 拆段、入队，不记 `venue.delivered`。这一轮她调过 `skip_reply` 的（施工 O-26，`quiet`）不过链、不入队，记一行
//! `reply dropped why=skipped`。支线推来的（施工 O-36）由 `lanes.rs` 收进主线的投影，她在支线说的话也从这里照主线发。

use miyu_chat::{OutCtx, Venue};
use miyu_client::events::Event;
use miyu_client::ids::VenueId;
use serde_json::Value;

use super::backlog::queued_reply;
use super::outbound::{Passed, group_ctx, kept_for_own_mention, pass, private_ctx, why_name};
use super::projection::{Aim, Speaking};
use super::quiet::{Held, has_calls};
use super::sending::{Body, Piece, What};
use super::voicing::Voice;
use super::{Route, applied, reply_text};
use crate::TARGET;
use crate::core::Gone;

impl Route {
    /// 群会话 `session` 推来的一条 `pushed`（`event` 推送）：落了盘的收进投影（瞬时的没有序号，不看），交给贴着的表情看要不要摘
    /// （施工 O-25 下，`reaction`）、交给 `quiet` 看这一轮说不说话（施工 O-26），她新说的话发回群里，这一轮不说话了的不发。
    ///
    /// # Errors
    ///
    /// 她的话入队时写不出去、等的时候核心断开（施工 O-25 中）。
    pub(super) async fn heard(&mut self, session: &str, pushed: &Value) -> Result<(), Gone> {
        let raw = &pushed["params"]["event"];
        if raw["seq"].as_u64().is_none() {
            return Ok(());
        }
        let event: Event = match serde_json::from_value(raw.clone()) {
            Ok(event) => event,
            Err(error) => {
                tracing::warn!(target: TARGET, session, error = %error, "event not understood");
                return Ok(());
            }
        };
        let Some(group) = self.groups.get_mut(session) else {
            return Ok(());
        };
        // 每人的用量（施工 I-134）：照这一轮回的人记。
        let turn = event.turn.map(|turn| turn.started().get());
        let venue = self
            .peers
            .get(session)
            .map_or("", |peer| peer.venue.as_str());
        let payers = group.payers(session, turn);
        self.limits.charging.group(session, venue, &event, &payers);
        let speaking = group.take(&event);
        self.reactions.seen(session, &event);
        let quiet = self.quiet.heard(session, raw);
        let backlog = self
            .backlogs
            .get_mut(session)
            .filter(|backlog| backlog.replayed(raw));
        let replayed = backlog.is_some();
        if let Some(backlog) = backlog {
            backlog.take(raw);
        }
        // 她给人看的文件、发出去的图发进群里（施工 O-46，`shown`；O-51，`stickers`）：补来的、这一轮不说话的不发。
        if !replayed && !quiet {
            self.show((session, session), raw);
            self.stickers((session, session), raw).await?;
        }
        match speaking {
            // 补来的不照常发：这一轮没说不说话的交给补来的那一段，期限以内、没入队的补完了补发（施工 O-32，`revive`）。补完以前
            // 推来的新的也一样（施工 O-32 补）：核心带 `after` 订阅时回应以前就可能推来，起来时列出来的会话这时还不知道发到哪，
            // 照常发就丢了；交给补来的那一段，补完了认出发到哪再照先后发。
            Some(speaking)
                if speaking.replayed || (self.backlogs.contains_key(session) && !quiet) =>
            {
                // 仅发送最终消息的场所（施工 O-57）：中间那几步不补。
                let middle = has_calls(raw) && self.final_only(session);
                if let Some(backlog) = self.backlogs.get_mut(session)
                    && !quiet
                    && !middle
                {
                    backlog.said(raw, reply_text(raw), Some(speaking));
                }
                Ok(())
            }
            Some(_) if quiet => {
                self.hushed(session, &reply_text(raw));
                Ok(())
            }
            Some(speaking) => {
                let voice = Voice::Group(speaking);
                self.say_or_hold((session, session), raw, voice, reply_text(raw))
                    .await
            }
            None if !replayed => self.turn_closed(session, raw).await,
            None => Ok(()),
        }
    }

    /// 场所会话 `session` 仅发送最终消息（施工 O-57，场所规则的 `outbound.final_only`：群出厂开、私聊出厂关）。
    pub(super) fn final_only(&mut self, session: &str) -> bool {
        let Some(venue) = self
            .peers
            .get(session)
            .and_then(|peer| Venue::parse(&peer.venue))
        else {
            return false;
        };
        self.applied(&venue).params.final_only
    }

    /// 她在线 `line`（主线、支线、私聊）说的一段 `text`，发回会话 `session`（施工 O-57）：仅发送最终消息的场所里，带工具调用的
    /// 回复先扣着（同一回合后面再扣的换掉它，空的不扣），不带工具调用的当场发、扣着的丢掉（它没有字的发扣着的）；别的场所当场发。
    ///
    /// # Errors
    ///
    /// 同 [`Route::voice`]。
    pub(super) async fn say_or_hold(
        &mut self,
        (session, line): (&str, &str),
        raw: &Value,
        voice: Voice,
        text: String,
    ) -> Result<(), Gone> {
        // 被打断的回复（施工 I-52，项目主人 10-27 在群里撞到：中转把 Google 的拒绝说明当正文流回来又断开，核心记成被打断的一条，
        // 桥照常发了出去）：不完整，不发，记一行 `reply dropped`（`why=interrupted`，不记原文）。
        if raw["body"]["interrupted"] == true {
            if let Some(peer) = self.peers.get(session) {
                let chars = text.chars().count();
                tracing::info!(target: TARGET, venue = %peer.venue, why = "interrupted", chars, "reply dropped");
            }
            return Ok(());
        }
        if let Some(turn) = raw["turn"].as_u64()
            && self.final_only(session)
        {
            if has_calls(raw) {
                if !text.trim().is_empty() {
                    let held = Held {
                        session: session.to_string(),
                        voice,
                        text,
                    };
                    self.quiet.hold(line, turn, held);
                }
                return Ok(());
            }
            // 不带工具调用的是最后那段：扣着的丢掉；这一段没有字的（字都在前一步里），照扣着的发。
            if let Some(held) = self.quiet.release(line, turn)
                && text.trim().is_empty()
            {
                return self.voice(&held.session, held.voice, held.text).await;
            }
        }
        self.voice(session, voice, text).await
    }

    /// 线 `line` 推来的一条是回合结束（`turn.ended`）的：仅发送最终消息时扣着的那段（她最后一步带着工具调用，例如发表情包结束
    /// 这一轮）这时发出去（施工 O-57）。
    ///
    /// # Errors
    ///
    /// 同 [`Route::voice`]。
    pub(super) async fn turn_closed(&mut self, line: &str, raw: &Value) -> Result<(), Gone> {
        if raw["kind"] != "turn.ended" {
            return Ok(());
        }
        if let Some(turn) = raw["turn"].as_u64()
            && let Some(held) = self.quiet.release(line, turn)
        {
            self.voice(&held.session, held.voice, held.text).await?;
        }
        // 群的主线这一轮结束了：排着的开下一轮（施工 I-16，`waiting`）。
        if self.groups.contains_key(line) {
            self.next_waiting(line).await?;
        }
        // 时不时看一眼（施工 I-89）：看一眼开的那一轮再排下一次，等着这一轮结束的那一次再过一遍（群的主线、私聊；支线的什么都
        // 不做）。群里排着的先开，过一遍时又在跑的接着等。
        self.glance_turn_ended(line).await?;
        Ok(())
    }

    /// 会话 `session` 这一轮不说话了，她说的 `text` 不发：记一行 `reply dropped`（`why=skipped`，不记原文，施工 O-26）。
    pub(super) fn hushed(&self, session: &str, text: &str) {
        if let Some(peer) = self.peers.get(session) {
            let chars = text.chars().count();
            tracing::info!(target: TARGET, venue = %peer.venue, why = "skipped", chars, "reply dropped");
        }
    }

    /// 把群会话 `session` 留着没办的推送照先后收进投影（第 3 条：判以前；第 1 条：订阅以后），它的几条支线推来的也一起（施工
    /// O-36，`lanes.rs`）。
    ///
    /// # Errors
    ///
    /// 同 [`Route::heard`]。
    pub(super) async fn catch_up(&mut self, session: &str) -> Result<(), Gone> {
        let lanes = self
            .groups
            .get(session)
            .map(|group| group.lanes())
            .unwrap_or_default();
        let wanted = |one: &str| one == session || lanes.iter().any(|lane| lane == one);
        for pushed in self.core.take_events_of(wanted) {
            match pushed["params"]["session"].as_str() {
                Some(one) if one == session => self.heard(session, &pushed).await?,
                Some(lane) => {
                    let lane = lane.to_string();
                    self.lane_heard(session, &lane, &pushed).await?;
                }
                None => continue,
            }
            self.recall_again(session, &pushed["params"]["event"])
                .await?;
        }
        Ok(())
    }

    /// 群里她的一段话 `text` 过出站链（情形照投影交出的 `speaking`、本机此刻、这个群此刻的参数），过了的一段一条入队。本机的钟读
    /// 不出的（照说不会）记一行、不发。
    pub(super) async fn speak_now(
        &mut self,
        session: &str,
        speaking: Speaking,
        text: &str,
    ) -> Result<(), Gone> {
        let Some(peer) = self.peers.get(session).cloned() else {
            unknown_peer(session, text);
            return Ok(());
        };
        let Some(venue) = Venue::parse(&peer.venue) else {
            return Ok(());
        };
        let Some(clock) = applied::clock() else {
            tracing::warn!(target: TARGET, venue = %peer.venue, "clock not readable, reply dropped");
            return Ok(());
        };
        let params = self.applied(&venue).params;
        // 这个群里别的线刚说过的话也算进去重（施工 I-217）：两个人前后脚叫她、主线支线各回各的，不发两句一样的。
        let mut speaking = speaking;
        let line = speaking.line.clone();
        if let Some(group) = self.groups.get(session) {
            speaking.sent.extend(group.nearby(clock.now, &line));
        }
        let ctx = group_ctx(&speaking, clock.now, params.outbound);
        let aim = speaking.aim.as_ref();
        let Some(passed) = passed(&peer.venue, text, &ctx, aim, params.split_chars) else {
            return Ok(());
        };
        if let Some(group) = self.groups.get_mut(session) {
            group.said_nearby(clock.now, &line, &passed.text);
        }
        let what = What::Reply {
            line: speaking.line,
            turn: speaking.turn,
            to: speaking.to,
        };
        self.say(session, passed, what).await
    }

    /// 私聊会话 `session` 推来的一条事件 `event`：先交给 `quiet` 看这一轮说不说话（施工 O-26），人说的话记下引用（施工 O-31）；是她的回话的（「怎么走」第 10
    /// 条），这一轮不说话了的不发，别的过出站链（两样都是假，这一轮发出去的照桥入队时自己记的 `Spoken`），过了的一段一条入队。
    ///
    /// # Errors
    ///
    /// 同 [`Route::heard`]。
    pub(super) async fn say_privately(&mut self, session: &str, event: &Value) -> Result<(), Gone> {
        let quiet = self.quiet.heard(session, event);
        // 撤回时认是哪一条（施工 I-353）。
        self.privates.heard(session, event);
        self.charge_privately(session, event);
        self.typed_privately(session, event);
        // 时不时看一眼照它认这个私聊有没有一轮在跑（施工 I-89 下）。
        self.glance_heard(session, event);
        // 驱动的工具照回合数一轮调了几次（施工 O-35、T-3）：私聊没有投影，推来的事件的回合记下来。
        if let Some(turn) = event["turn"].as_u64() {
            self.turns.insert(session.to_string(), Some(turn));
        }
        if event["kind"] == "message.user" {
            // 平台工具（一）照它找私聊里叫她做的那条引用的是哪一条（施工 O-31，`acting`）。
            let quote = event["body"]["venue"]["reply_to"]
                .as_str()
                .map(str::to_string);
            self.quotes.insert(session.to_string(), quote);
        }
        // 仅发送最终消息的私聊（施工 O-57）：补来的中间那几步不补。
        let middle = has_calls(event) && self.final_only(session);
        if let Some(backlog) = self.backlogs.get_mut(session)
            && event["seq"].as_u64().is_some()
        {
            // 补来的（桥起来时从头订阅，施工 O-32）：不照常发。这一轮入队了的照日志补回 `Spoken`，重启以后同一轮里照旧去重；她的话
            // 交给补来的那一段，期限以内、没入队的补完了补发（`revive`）。补完以前推来的新的（施工 O-32 补，同群里的 `heard`）
            // 只把她的话交过去：这时还不知道发到哪。
            if backlog.replayed(event) {
                backlog.take(event);
                if let Some((turn, text)) = queued_reply(event) {
                    self.spoken
                        .entry(session.to_string())
                        .or_default()
                        .add(turn, text);
                }
            }
            if event["kind"] == "message.assistant" && !quiet && !middle {
                backlog.said(event, reply_text(event), None);
            }
            return Ok(());
        }
        // 她给人看的文件、发出去的图发进私聊（施工 O-46，`shown`；O-51，`stickers`）：补来的上面已经交回去了，这一轮不说话的不发。
        if !quiet {
            self.show((session, session), event);
            self.stickers((session, session), event).await?;
        }
        if event["kind"] != "message.assistant" {
            return self.turn_closed(session, event).await;
        }
        if quiet {
            self.hushed(session, &reply_text(event));
            return Ok(());
        }
        // 先问出站挂接点（施工 O-43 下，`voicing`），再 `say_privately_now`；仅发送最终消息的先扣着中间那几步（施工 O-57）。
        let turn = event["turn"].as_u64().unwrap_or(0);
        let voice = Voice::Private { turn };
        self.say_or_hold((session, session), event, voice, reply_text(event))
            .await
    }

    /// 私聊里她第 `turn` 个回合的一段话 `text` 过出站链（去重照这一回合发过的，`Spoken`），过了的一段一条入队。
    ///
    /// # Errors
    ///
    /// 入队时写不出去、核心断开。
    pub(super) async fn say_privately_now(
        &mut self,
        session: &str,
        turn: u64,
        text: &str,
    ) -> Result<(), Gone> {
        let Some(peer) = self.peers.get(session).cloned() else {
            unknown_peer(session, text);
            return Ok(());
        };
        let Some(venue) = Venue::parse(&peer.venue) else {
            return Ok(());
        };
        let params = self.applied(&venue).params;
        let spoken = self.spoken.get(session).map(|spoken| spoken.of(turn));
        let ctx = private_ctx(spoken.unwrap_or_default(), params.outbound);
        let Some(passed) = passed(&peer.venue, text, &ctx, None, params.split_chars) else {
            return Ok(());
        };
        let what = What::Reply {
            line: session.to_string(),
            turn,
            to: Vec::new(),
        };
        self.say(session, passed, what).await
    }

    /// 把过了链的 `passed` 一段一条照先后入队（施工 O-25 中，`sending`），第一段带上引用和 @；她这一轮在这条线上用 `mention`
    /// 指定了要 @ 的（施工 O-55，`aims`），第一段也带上、用掉；用 `quote` 指定了要引用的（施工 I-31），第一段引用那一条、@ 发那一条
    /// 的人（施工 I-258，驱动交回的，同 QQ 客户端，不看智能艾特）。她挑了
    /// 其中哪一样，这一句都不再自动引用、自动 @（施工 I-45）；只 @ 了她回的那一个人的照常自动引用、不再自动 @（施工 I-174）。
    /// 照场所参数是长文的先试着画成图（施工 O-59 上）。
    pub(super) async fn say(
        &mut self,
        session: &str,
        mut passed: Passed,
        what: What,
    ) -> Result<(), Gone> {
        let mut lead = passed.lead.clone();
        let mut aimed = passed.aimed.clone();
        if let What::Reply { line, turn, .. } = &what {
            let aim = self.take_aim(line, *turn);
            // 她自己挑了引用（施工 I-31）或者 @ 了人（施工 I-45）的：照她挑的，这一句不再自动引用、自动 @（自动引用的那一条
            // 和她 @ 的人会对不上）。只 @ 了她回的那一个人、没挑引用的照常自动引用，不再自动 @（施工 I-174）。
            let kept = match (&aim.quote, &aimed) {
                (None, Some(aimed)) => kept_for_own_mention(aimed, &aim.users),
                _ => None,
            };
            if aim.spent {
                // 她指定的引用、@ 已经跟着她发的表情包、语音出去了（施工 I-315）：这一句不再带，也不自动引用、自动 @。
                (lead.reply, lead.at, aimed) = (None, None, None);
            } else if let Some(kept) = kept {
                lead.at = None;
                aimed = Some(kept);
            } else if aim.quote.is_some() || !aim.users.is_empty() {
                lead.reply = aim.quote;
                // 她自己 @ 了人的，引用只引用、不再顺带 @ 发那一条的人（施工 I-296，12-04 项目主人：Black Cat 叫她 @ Shorin，发出去
                // 成了「@Black Cat @Shorin」）；只引用、没 @ 人的照 QQ 客户端顺带 @（施工 I-258）。
                lead.at = aim.quote_author.filter(|_| aim.users.is_empty());
                aimed = None;
            }
            lead.more = aim.users;
            // @ 全体成员的这一句不照真人的样子拆（施工 I-355）：拆了只有第一段带 @，问的话落在后面光秃秃的几段里。
            if lead
                .more
                .iter()
                .any(|user| user == crate::chat::MENTION_ALL)
            {
                passed.pieces = std::mem::take(&mut passed.whole);
                passed.pauses = Vec::new();
            }
            // 最后一道保险（施工 I-295，`projection/claimed.rs`）：这一句引用的那一条，别的线不久前已经引用着回过的不发；发的记下。
            if let (Some(msg), Some(group)) = (lead.reply.clone(), self.groups.get_mut(session)) {
                if group.answered_elsewhere(line, &msg) {
                    tracing::warn!(target: TARGET, session, line, msg, "reply dropped why=answered_elsewhere");
                    return Ok(());
                }
                group.claim(line, &msg);
            }
        }
        // 长文画成图（施工 O-59 上，`long`）：画成了的一页一段入队；不是长文、画不成的照拆段。
        if self.say_long(session, (&passed, &what), &mut lead).await? {
            return Ok(());
        }
        // 第一段也照想加打的工夫等（施工 I-49），从这个场所上一次发出去的时刻算（施工 I-58，出站队列）：刚发过的（这条线前面
        // 的几段、别的线并着回的）不紧跟着冲出去，早就发过的不用等。
        for (index, text) in passed.pieces.into_iter().enumerate() {
            let pause = match index {
                0 => passed.typed,
                _ => passed.pauses.get(index).copied().unwrap_or_default(),
            };
            let piece = Piece {
                what: what.clone(),
                text,
                lead: std::mem::take(&mut lead),
                body: Body::Text,
                pause,
                aimed: aimed.take(),
            };
            self.enqueue(session, None, piece).await?;
        }
        Ok(())
    }
}

/// 她在会话 `session` 说的一句 `text` 不知道发到哪（例如起来时列出来的会话日志里认不出机器人号、那个场所还没来过消息；补完以前
/// 推来的照补发那条路，不走到这里，施工 O-32 补）：记一行 `reply dropped`（`why=unknown_peer`，不记原文），不悄悄丢。
fn unknown_peer(session: &str, text: &str) {
    let chars = text.chars().count();
    tracing::warn!(target: TARGET, session, why = "unknown_peer", chars, "reply dropped");
}

/// 她在场所 `venue` 的一句 `text` 过出站链（情形 `ctx`，她回的那一条 `aim`，一段最多 `split_chars` 个字符）：丢了的记一行
/// `reply dropped`（原因，不记原文）、交回空的（第 9 条第 2 项）。
fn passed(
    venue: &VenueId,
    text: &str,
    ctx: &OutCtx,
    aim: Option<&Aim>,
    split_chars: usize,
) -> Option<Passed> {
    match pass(text, ctx, aim, split_chars) {
        Ok(passed) => Some(passed),
        Err(why) => {
            let chars = text.chars().count();
            tracing::info!(target: TARGET, venue = %venue, why = why_name(why), chars, "reply dropped");
            None
        }
    }
}

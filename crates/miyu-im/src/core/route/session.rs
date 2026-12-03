//! 找会话（`onebot.md` 第一条「怎么走」第 7、9 条，「群消息」第 3 条；施工 O-22 从 `route.rs` 挪出来，群也走这里）：场所
//! → 会话编号只记在内存里，每个场所桥起来以后第一次要用时问一次 `venue.session`（起来时经 `venue.sessions` 订阅了的群不再问，
//! 施工 O-32，`revive`）；会话不在了忘掉、再问一次。
//!
//! - 私聊：`venue.session {venue, kind: "private", peer, profile?}`；不是白名单成员的多带 `profile: true`（施工 O-39：终端管理员
//!   本人的私聊要「关于你」，核心照属主挑；白名单成员的、群的不写）；对方不在白名单里、`venue.binding` 认不出是终端管理员的（施工 I-65；
//!   问不到的照核心的：不是桥的连接核心回 `needs_approval`，施工 I-71）：不接，不问 `venue.session`、会话编号不记、不订阅（「施工时
//!   定的」第 49 条）。白名单成员
//!   的照接（施工 O-27，2026-10-10 项目主人定），`venue.session` 照场所规则带人格、预设、工作区（同群）。问到了订阅（第 9 条）。
//! - 群：`venue.session {venue, kind: "group", persona?, preset?, cwd?}`（照场所规则，`applied`）；群的会话核心关在沙盒里，
//!   不照对应表认陌生人。规则写了不存在的人格、预设（`unknown_persona`、`unknown_preset`、`preset_invalid`）：不接。
//!   问到了从头订阅（`after: 0`，施工 O-23，「群里怎么叫她」第 1 条）：补来的收进这个群的投影；会话不在了连投影一起忘掉。
//!   订阅回应的 `persona`（这个群会话用的人格）交给判官那边记下（施工 O-23 补）。
//! - 场所规则设了模型、人格、预设的，订阅上了以后先发（`session.configure`，施工 O-58 补三、补四，`policy`）：找回的已有
//!   会话也照这时的规则对上。
//! - 不接的同一个场所只记一行运行日志（桥起来以后；「施工时定的」第 66 条）。

use miyu_chat::Venue;
use miyu_client::ids::{ExternalId, VenueId};
use serde_json::{Value, json};

use super::policy::Wanted;
use super::projection::Projection;
use super::{Message, Route};
use crate::TARGET;
use crate::chat::{Id, Platform, To};
use crate::core::{Gone, reason};
use crate::rules::Applied;

/// 一个场所会话的回执、回话发到哪：哪个平台（施工 I-70 上：开会话时照场所记下）、收进它的机器人号、私聊的对方或者群；场所只拿来
/// 记运行日志。（从 `route.rs` 挪来：那个文件到了行数上限。）
#[derive(Debug, Clone)]
pub(super) struct Peer {
    pub(super) platform: Platform,
    pub(super) bot: Id,
    pub(super) to: To,
    pub(super) venue: VenueId,
}

/// 会话这一刻读不了（`session_unavailable`）的隔多久再调一次：调完这几次还不行的照被拒办。等的时候别的场所也等着，所以短。
const UNAVAILABLE: [std::time::Duration; 2] = [
    std::time::Duration::from_millis(250),
    std::time::Duration::from_secs(1),
];

/// 会话的日志中间坏了、只能看：说话、订阅都被拒这个（核心 YC-6）。
const READ_ONLY: &str = "session_read_only";

/// 会话这一刻读不了：日志没坏，过一会儿再试（核心 YC-2）。
const UNREADABLE: &str = "session_unavailable";

/// 命令编号被拒 `id_reused` 以后再调的那一次接在后面的。
const AGAIN: &str = ":again";

/// 发消息的方法：只有它带场所的格（`command.run` 不收这一格）。
pub(super) const SEND: &str = "session.send";

/// 一个场所：找会话问什么、回执发到哪。
pub(super) struct Place {
    /// `venue.session` 的参数。
    opening: Value,
    /// 回执、回话发到哪；场所编号在这里。
    pub(super) peer: Peer,
    /// 私聊的对方在白名单里（施工 O-27）：会话关在沙盒里的也接。群的是假（群的会话本来就关着，不照对应表认）。
    listed: bool,
    /// 场所规则设的模型、人格、预设（施工 O-58 补三、补四）：找到会话以后发；没设的不碰。
    wanted: Wanted,
}

/// 找会话的参数 `opening` 带上这个平台一段语音至多多少毫秒（施工 I-250，核心 SD-1 的 `voice_max_ms`：记进 `session.created`，
/// 派给扩展的 `tool.call` 原样带，`say` 合成长了的不交、回出错让她重说）。没有上限的平台不写。
fn voice_limit(opening: &mut Value, platform: Platform) {
    if let Some(millis) = platform.voice_max_ms() {
        opening["voice_max_ms"] = json!(millis);
    }
}

impl Place {
    /// 平台 `platform` 上机器人号 `bot` 收进来的、和号 `user`（平台上是 `external`）的私聊 `venue`（第 7 条）。对方是白名单成员的，`listed` 是
    /// 套到这个私聊上的场所规则：`venue.session` 照它带人格、预设、工作区（施工 O-27，同群），会话关在沙盒里的也接。
    pub(super) fn private(
        (platform, venue): (Platform, &Venue),
        external: &ExternalId,
        (bot, user): (Id, Id),
        listed: Option<&Applied>,
    ) -> Place {
        // 场所会话不自动起标题（施工 O-43）：群名、对方就是它的名字，起出来的只是第一句话的概括。
        let mut opening =
            json!({"venue": venue.id(), "kind": "private", "peer": external, "titles": false});
        match listed {
            Some(applied) => {
                for (key, value) in super::applied::opening(applied) {
                    opening[key] = json!(value);
                }
                opening["sandbox"] = json!(super::applied::sandbox(applied));
            }
            // 不是白名单成员：问以前认不出是不是终端管理员，都要「关于你」，核心照会话的属主挑（属主不是管理员的不带，
            // 陌生人的会话本来就不接）。白名单成员的会话关在沙盒里、群的不写（不写，不是写假；`onebot.md` 第 241 条）。
            None => opening["profile"] = json!(true),
        }
        voice_limit(&mut opening, platform);
        Place {
            opening,
            peer: Peer {
                platform,
                bot,
                to: To::Private(user),
                venue: venue.id().clone(),
            },
            listed: listed.is_some(),
            wanted: listed.map(Wanted::of).unwrap_or_default(),
        }
    }

    /// 平台 `platform` 上机器人号 `bot` 收进来的、群号是 `group` 的群 `venue`，场所规则照 `applied`（「群消息」第 3 条）。
    pub(super) fn group(
        (platform, venue): (Platform, &Venue),
        applied: &Applied,
        bot: Id,
        group: Id,
    ) -> Place {
        let mut opening = json!({"venue": venue.id(), "kind": "group", "titles": false});
        for (key, value) in super::applied::opening(applied) {
            opening[key] = json!(value);
        }
        // 关不关沙盒（施工 I-287，核心 SEC-10）：造会话时照卡片；找回的由 `pin_found` 照卡片对上。
        opening["sandbox"] = json!(super::applied::sandbox(applied));
        // 群聊近况带多少条（施工 O-62）：核心只收群的，造会话时钉进快照。
        if let Some(recent) = super::applied::recent(applied) {
            opening["recent"] = json!(recent);
        }
        voice_limit(&mut opening, platform);
        Place {
            opening,
            wanted: Wanted::of(applied),
            peer: Peer {
                platform,
                bot,
                to: To::Group(group),
                venue: venue.id().clone(),
            },
            listed: false,
        }
    }

    /// 是不是私聊。
    pub(super) fn private_chat(&self) -> bool {
        matches!(self.peer.to, To::Private(_))
    }

    /// 私聊的对方是不是白名单成员（群的是假）。
    pub(super) fn listed(&self) -> bool {
        self.listed
    }
}

impl Route {
    /// 把 `message` 照 `method`（[`SEND`]、`command.run`）交给它那个场所的会话：`{session, text, as}`，[`SEND`] 另带
    /// `venue`，有图的带 `attachments`（施工 O-33），编号是这条消息的命令编号（第 8 条）。交回会话编号和最后一次的回应（接受的、
    /// 拒绝的都原样），这时记下这个会话的回执、回话发给谁（「施工时定的」第 36 条）；不接的、找不到会话的是空的（已经记了运行
    /// 日志）。
    pub(super) async fn deliver(
        &mut self,
        message: &Message,
        method: &str,
        attachments: &[Value],
    ) -> Result<Option<(String, Value)>, Gone> {
        let mut params = json!({"text": message.text, "as": message.acting});
        if method == SEND {
            params["venue"] = message.fields.clone();
        }
        if !attachments.is_empty() {
            params["attachments"] = json!(attachments);
        }
        let found = self
            .on_session(&message.place, Some(&message.id), method, params)
            .await?;
        if let Some((session, reply)) = &found {
            self.peers
                .insert(session.clone(), message.place.peer.clone());
            // 实时日志（施工 I-160 中）：核心不把桥交的消息推回来，这里补。
            if method == SEND {
                self.sent_in(session, message, reply);
            }
        }
        Ok(found)
    }

    /// 在场所 `place` 的会话上调 `method`：`params` 补上 `session`，命令编号是 `id`（空的自己编）。交回会话编号和最后一次的
    /// 回应；不接的、找不到会话的是空的。被拒了这几种的再来（施工 YC-10，各只一次，等的照 [`UNAVAILABLE`]）：
    ///
    /// - 会话不在了（`session_not_found`、`session_stopped`）：忘掉、再找、再调（「施工时定的」第 8 条）。
    /// - 会话的日志中间坏了、只能看（`session_read_only`，核心 YC-6）：忘掉再找，找的时候另开一个新的接着用（[`Route::find`]，
    ///   项目主人 2026-11-10 定），旧的留着能看。
    /// - 会话这一刻读不了（`session_unavailable`，核心 YC-2：打开文件数用光、磁盘出错）：等一会儿再调，这条消息留着。
    /// - 同一个命令编号参数变了（`id_reused`，核心 YC-7）：这是另一条，换一个编号再调，不当成重发丢掉。补记的不算：它撞上的
    ///   是当时已经说进去的同一条。
    pub(super) async fn on_session(
        &mut self,
        place: &Place,
        id: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<Option<(String, Value)>, Gone> {
        let venue = place.peer.venue.as_str();
        let mut id = id.map(str::to_string);
        let (mut refound, mut reopened, mut renamed) = (false, false, false);
        let mut waits = UNAVAILABLE.iter();
        let backfilled = params["venue"]["backfill"] == true;
        loop {
            let session = match self.venues.get(venue) {
                Some(session) => session.clone(),
                None => match self.find(place).await? {
                    Some(session) => session,
                    None => return Ok(None),
                },
            };
            let mut params = params.clone();
            params["session"] = json!(session);
            let reply = match &id {
                Some(id) => self.core.call_as(id, method, params).await?,
                None => self.core.call(method, params).await?,
            };
            match reason(&reply) {
                Some("session_not_found" | "session_stopped") if !refound => refound = true,
                Some(READ_ONLY) if !reopened => {
                    tracing::warn!(target: TARGET, venue, session, "venue session read only, opening another");
                    reopened = true;
                }
                Some(UNREADABLE) => match waits.next() {
                    Some(wait) => {
                        tracing::warn!(target: TARGET, venue, session, method, "venue session unavailable, trying again");
                        tokio::time::sleep(*wait).await;
                        continue;
                    }
                    None => return Ok(Some((session, reply))),
                },
                // 补记的（断着的时候群里说的，`venue.backfill`）撞了编号的是已经说进去的那一条，不再说一遍。
                Some("id_reused") if !renamed && id.is_some() && !backfilled => {
                    tracing::info!(target: TARGET, venue, method, "command id reused with other params, sent under another");
                    renamed = true;
                    id = id.map(|id| format!("{id}{AGAIN}"));
                    continue;
                }
                _ => return Ok(Some((session, reply))),
            }
            self.venues.remove(venue);
            self.groups.remove(&session);
        }
    }

    /// 场所 `place` 的会话找得到（施工 O-33：取图以前先看接不接）：记着的是，没记着的照 [`Route::find`] 找。
    ///
    /// # Errors
    ///
    /// 写不出去、等的时候核心断开。
    pub(super) async fn found(&mut self, place: &Place) -> Result<bool, Gone> {
        if self.venues.contains_key(place.peer.venue.as_str()) {
            return Ok(true);
        }
        Ok(self.find(place).await?.is_some())
    }

    /// 私聊不接（陌生人）：同一个场所只记一行运行日志。
    fn not_taken(&mut self, venue: &impl std::fmt::Display) {
        if self.refused.insert(venue.to_string()) {
            tracing::info!(target: TARGET, venue = %venue, "not admin or whitelisted, not taken");
        }
    }

    /// 找回场所 `place` 的会话，私聊的再订阅它，群的从头订阅（第 7、9 条，「群消息」第 3 条，「群里怎么叫她」第 1 条）。不接的、
    /// 问不到的、订阅不上的是空的（记一行运行日志）。
    pub(in crate::core::route) async fn find(
        &mut self,
        place: &Place,
    ) -> Result<Option<String>, Gone> {
        let venue = &place.peer.venue;
        // 私聊的对方不在白名单里（施工 O-27）、认不出是终端管理员的是陌生人：核心照样会造一个关着的会话，先问、不让它造（施工
        // I-65，「施工时定的」第 49 条）；问不到的照原来办，核心那头不接陌生人。群的会话本来就关着，不照对应表认。
        let stranger = match place.opening["peer"].as_str() {
            Some(peer) if place.private_chat() && !place.listed => {
                self.terminal_admin(peer).await? == Some(false)
            }
            _ => false,
        };
        if stranger {
            self.not_taken(venue);
            return Ok(None);
        }
        // 找回的那个日志中间坏了、只能看的（`session_read_only`，订阅时才知道）：照同样的参数加 `fresh` 另开一个（施工 YC-10，
        // 核心 YC-6补），只开一次。
        // 这一刻读不了的（`session_unavailable`）等一会儿再找，同 [`Route::on_session`]。
        let mut fresh = false;
        let mut waits = UNAVAILABLE.iter();
        let session = loop {
            let mut opening = place.opening.clone();
            if fresh {
                opening["fresh"] = json!(true);
            }
            let reply = self.core.call("venue.session", opening).await?;
            match reason(&reply) {
                None => {}
                Some(reason @ ("unknown_persona" | "unknown_preset" | "preset_invalid")) => {
                    if self.refused.insert(venue.to_string()) {
                        tracing::warn!(target: TARGET, venue = %venue, reason, "group not recorded, fix the venue rules");
                    }
                    return Ok(None);
                }
                Some(READ_ONLY) if !fresh => {
                    fresh = true;
                    continue;
                }
                Some(other) => {
                    if let Some(wait) = waits.next().filter(|_| other == UNREADABLE) {
                        tokio::time::sleep(*wait).await;
                        continue;
                    }
                    tracing::warn!(target: TARGET, venue = %venue, reason = other, "venue session not found");
                    return Ok(None);
                }
            }
            let Some(session) = reply["result"]["session"].as_str().map(str::to_string) else {
                tracing::warn!(target: TARGET, venue = %venue, "venue session without an id");
                return Ok(None);
            };
            let refused = if place.private_chat() {
                self.subscribed(&session, None).await?
            } else {
                // 补来的有她正在说的话的（订阅时有一轮在跑），照这里发回群里。
                self.peers.insert(session.clone(), place.peer.clone());
                self.followed(&session, 0).await?
            };
            match refused.as_deref() {
                None => break session,
                Some(READ_ONLY) if !fresh => {
                    tracing::warn!(target: TARGET, venue = %venue, session, "venue session read only, opening a fresh one");
                    self.peers.remove(&session);
                    fresh = true;
                }
                Some(other) => match waits.next().filter(|_| other == UNREADABLE) {
                    Some(wait) => tokio::time::sleep(*wait).await,
                    None => return Ok(None),
                },
            }
        };
        // 这个场所开着的插件先告诉核心，第一轮的工具表就照它（施工 S-1 上c）。
        self.tell_plugins(
            place.peer.venue.as_str(),
            (
                place.peer.platform,
                place.peer.bot.clone(),
                place.peer.to.clone(),
            ),
        )
        .await?;
        // 规则设了模型、人格、预设的先发，第一轮就照它（施工 O-58 补三、补四）。
        self.pin_found(&session, &place.wanted).await;
        self.venues.insert(venue.to_string(), session.clone());
        // 时不时看一眼开着、还没有定时的群补一个（施工 I-89）。
        self.glance_found(&venue.to_string(), &session).await?;
        Ok(Some(session))
    }

    /// 订阅群会话 `session` 的事件流，补 `after` 以后的（施工 O-23，「群里怎么叫她」第 1 条）：头一次是 0，从头补；掉了队的是
    /// 收到的最后一条。补来的照先后收进这个群的投影，序号不大于回应的 `upto` 的她的话不照常发：期限以内、没入队的补发（施工
    /// O-32，`revive`）。订阅不上的记一行、交回假，这个群的
    /// 会话和投影都忘掉：下一条照第 7 条再找、从头订阅（掉了队再订阅不上的，投影不再跟着日志走，留着会判错）。订阅上了的，
    /// 回应的 `persona`（这个群会话用的人格，没有的是无人格）交给判官那边记下（施工 O-23 补）。
    pub(super) async fn follow(&mut self, session: &str, after: u64) -> Result<bool, Gone> {
        Ok(self.followed(session, after).await?.is_none())
    }

    /// 同 [`Route::follow`]，订阅不上的交回核心拒的原因。
    async fn followed(&mut self, session: &str, after: u64) -> Result<Option<String>, Gone> {
        let params = json!({"session": session, "stream": "events", "after": after});
        let reply = self.core.call("subscribe", params).await?;
        if let Some(reason) = reason(&reply) {
            tracing::warn!(target: TARGET, session, reason, "not subscribed");
            self.groups.remove(session);
            self.venues.retain(|_, found| found != session);
            return Ok(Some(reason.to_string()));
        }
        let upto = reply["result"]["upto"].as_u64().unwrap_or(after);
        self.judges
            .subscribed(session, reply["result"]["persona"].as_str());
        self.groups
            .entry(session.to_string())
            .or_insert_with(|| Projection::new(session, upto).windowed(self.window))
            .caught_up(upto);
        self.replay(session, upto).await?;
        Ok(None)
    }

    /// 订阅私聊会话 `session` 的事件流（第 9 条）：`after` 是空的不写，只要以后的新事件；桥起来时从头补一次（`Some(0)`，施工
    /// O-32，`revive`）：补来的认出发到哪，期限以内、没入队的她的话补发。订阅不上的记一行、交回假。
    pub(super) async fn subscribe(
        &mut self,
        session: &str,
        after: Option<u64>,
    ) -> Result<bool, Gone> {
        Ok(self.subscribed(session, after).await?.is_none())
    }

    /// 同 [`Route::subscribe`]，订阅不上的交回核心拒的原因。
    async fn subscribed(
        &mut self,
        session: &str,
        after: Option<u64>,
    ) -> Result<Option<String>, Gone> {
        let mut params = json!({"session": session, "stream": "events"});
        if let Some(after) = after {
            params["after"] = json!(after);
        }
        let reply = self.core.call("subscribe", params).await?;
        if let Some(reason) = reason(&reply) {
            tracing::warn!(target: TARGET, session, reason, "not subscribed");
            return Ok(Some(reason.to_string()));
        }
        if let Some(upto) = after.and(reply["result"]["upto"].as_u64()) {
            self.replay(session, upto).await?;
        }
        Ok(None)
    }
}

impl Route {
    /// 私聊找过的会话都忘掉，下一条照这一刻的白名单、卡片再找（施工 O-27；O-60：「其他私聊」卡关了的陌生人不再接）。群的留着。
    /// （施工 I-6 下从 `route.rs` 挪来：那个文件到了行数上限。）
    pub(super) fn forget_privates(&mut self) {
        let groups = &self.groups;
        self.venues
            .retain(|_, session| groups.contains_key(session));
    }

    /// 平台上的 `who` 在不在白名单里（`im.whitelist`，施工 O-23、O-27）。
    pub(super) fn whitelisted(&self, who: &ExternalId) -> bool {
        self.whitelist.iter().any(|one| one == who.as_str())
    }

    /// 记成谁（`session.send` 的 `as`）：平台身份 `external`，场所里的身份 `role`（私聊不写）；白名单成员另写 `trusted`
    /// （核心 SEC-9，施工 I-286：关起来的会话里他直接叫她的那一轮照会话的级别跑）。主人本人核心照对应表认，不用写。
    pub(super) fn acting(&self, external: &ExternalId, role: Option<&str>) -> Value {
        let mut acting = json!({"external": external});
        if let Some(role) = role {
            acting["role"] = json!(role);
        }
        if self.whitelisted(external) {
            acting["trusted"] = json!(true);
        }
        acting
    }
}

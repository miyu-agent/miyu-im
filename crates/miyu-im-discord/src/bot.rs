//! 一个连接跑起来（施工 I-306，设计 14 第二、三节）：
//!
//! 1. 没有令牌的不连，报「没有令牌」。代理地址读不懂的不连，报「代理不对」。
//! 2. `GET /users/@me`：认出机器人的号、名字、用户名。401 报「令牌失效」，不再试（换了令牌配置变了才重来）；连不上的退避着再试。
//! 3. `GET /applications/@me`：后台开没开读消息内容（[`content_on`]）。问不到的当没开，不拦着连。
//! 4. Gateway：配置里写了地址的照它，没写的照 `GET /gateway/bot` 问。连上、报到（[`crate::gateway`]、[`crate::session`]）；收到
//!    `READY` 把连接登记进宿主的 `Bots`、告诉宿主这个号连上了。
//! 5. 到头了的（[`Ended`]）：
//!    - 续接：带着会话连 `READY` 给的续接地址；连着两次没成才报「连不上」、拿掉登记，退避着再试。
//!    - 会话不作数：过 [`REIDENTIFY`] 重新报到（文档：报到一天 1000 次，超了令牌被重置）。
//!    - 4004：报「令牌失效」，不再连。
//!    - 4014（要了后台没开的权限）：去掉读消息内容重新报到；已经没要的报「Gateway 不收」，不再连。
//!    - 4010 到 4013：报「Gateway 不收」，不再连。
//!
//! 停（配置换了、桥在停）就是这个任务被放下：放下时拿掉登记（[`Registered`] 的 `Drop`）。

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

use miyu_im::TARGET;
use miyu_im::chat::{Event, Id, Link};
use miyu_im::driver::Gate;

use crate::backfill::{self, Seen};
use crate::gateway::{self, Closed, Session};
use crate::known::Known;
use crate::link::Bot;
use crate::receive;
use crate::rest::{Failure, Rest};
use crate::send::{self, Queue};
use crate::session::{Conn, Ended, Step};
use crate::settings::{Connection, Endpoints};

/// REST 的调用最多等多久。
pub const CALL: Duration = Duration::from_secs(30);

/// 会话不作数以后隔多久重新报到。
const REIDENTIFY: Duration = Duration::from_secs(5);

/// 连不上时退避的头一次、最长。
const BACKOFF: (Duration, Duration) = (Duration::from_secs(1), Duration::from_secs(60));

/// 后台的开关 `GATEWAY_MESSAGE_CONTENT`（百个服务器以上的）、`GATEWAY_MESSAGE_CONTENT_LIMITED`（以下的）。
const CONTENT_FLAGS: u64 = 1 << 18 | 1 << 19;

/// 一个连接报给页面的样子（[`State::fields`]）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    /// 连接表里第几个。
    pub index: usize,
    /// 写了令牌。
    pub token: bool,
    /// 代理（存的写法）。
    pub proxy: String,
    /// 认出来的机器人：号、用户名、名字。
    pub bot: Option<(Id, String, String)>,
    /// 后台开了读消息内容；还没问到的是空的。
    pub content: Option<bool>,
    /// 在几个服务器里（`READY` 数的）；还没连上过的是空的。
    pub guilds: Option<usize>,
    /// 连着（登记在宿主的 `Bots` 里）。
    pub connected: bool,
    /// 毛病：`no_token`、`proxy`、`token`（401、4004）、`gateway`（4010 到 4014）、`network`；没有的是空的。
    pub trouble: Option<&'static str>,
}

impl State {
    /// 报给宿主的一格（`status` 的 `connections` 里一项）。
    pub fn fields(&self) -> Value {
        let mut fields = json!({
            "index": self.index,
            "token": if self.token { "set" } else { "none" },
            "proxy": self.proxy,
            "connected": self.connected,
        });
        if let Some((bot, username, name)) = &self.bot {
            fields["bot"] = json!(bot.as_str());
            fields["username"] = json!(username);
            fields["name"] = json!(name);
        }
        if let Some(content) = self.content {
            fields["content"] = json!(content);
        }
        if let Some(guilds) = self.guilds {
            fields["guilds"] = json!(guilds);
        }
        if let Some(trouble) = self.trouble {
            fields["trouble"] = json!(trouble);
        }
        fields
    }
}

/// 这个连接的状态和改了以后叫谁（[`crate::running`] 照它报给宿主）。
pub struct Shared {
    /// 状态。
    pub state: Mutex<State>,
    /// 改了以后叫一声。
    pub changed: Box<dyn Fn() + Send + Sync>,
}

impl Shared {
    /// 改状态，叫一声。
    fn update(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner));
        (self.changed)();
    }
}

/// 登记在宿主 `Bots` 里的一个号：放下时拿掉（同一个号已经换了别的连接的不动）。
struct Registered {
    gate: Arc<Gate>,
    bot: Id,
    link: Arc<dyn Link>,
}

impl Drop for Registered {
    fn drop(&mut self) {
        self.link.close();
        self.gate.bots().remove(&self.bot, &self.link);
        self.gate.changed();
    }
}

/// 机器人自己：号、名字、用户名。
type Me = (Id, String, String);

/// 跑连接 `connection`（连到 `endpoints`）：放下时停。
pub async fn run(
    gate: Arc<Gate>,
    connection: Connection,
    endpoints: Endpoints,
    shared: Arc<Shared>,
) {
    let Some(token) = connection.token else {
        shared.update(|state| state.trouble = Some("no_token"));
        return;
    };
    let rest = match Rest::new(&endpoints.api, &token, &connection.proxy) {
        Ok(rest) => rest,
        Err(reason) => {
            tracing::warn!(target: TARGET, index = connection.index, reason = %reason, "discord connection not started");
            shared.update(|state| state.trouble = Some("proxy"));
            return;
        }
    };
    let Some((bot, name, _)) = whoami(&rest, &shared).await else {
        return;
    };
    let mut content = match rest.get("/applications/@me", CALL).await {
        Ok(application) => content_on(&application),
        Err(failure) => {
            tracing::warn!(target: TARGET, bot = %bot, failure = ?failure, "discord application unknown");
            false
        }
    };
    shared.update(|state| state.content = Some(content));
    // 收的时候记下频道表、名字、哪一条在哪，发的时候照它们（施工 I-307）；发的那条队整个连接一条，重连不换。
    let known = Arc::new(Known::default());
    let (queue, writer) = send::queue(rest.clone(), Arc::clone(&known), bot.as_str().to_string());
    tokio::spawn(writer);
    // 每个频道收到的最后一条记着（施工 I-313）：重新报到以后照它补拉漏掉的。补拉的任务跟着这个连接，放下时一起停。
    let seen: backfill::Shared = Arc::new(Mutex::new(Seen::load(gate.store(), &bot)));
    let mut chores = tokio::task::JoinSet::new();
    let mut session: Option<Session> = None;
    let mut registered: Option<Registered> = None;
    let (mut backoff, mut lost) = (BACKOFF.0, 0u32);
    loop {
        let ended = async {
            let base = match (&session, &endpoints.gateway) {
                (_, Some(fixed)) => fixed.clone(),
                (Some(session), None) => session.resume.clone(),
                (None, None) => asked(&rest).await?,
            };
            let seq = session.as_ref().map(|session| session.seq);
            let mut conn = Conn::open(&gateway::address(&base), &connection.proxy, seq)
                .await
                .map_err(Ended::Lost)?;
            let hello = match &session {
                Some(session) => gateway::resume(token.expose(), session),
                None => gateway::identify(token.expose(), gateway::intents(content)),
            };
            conn.say(&hello).await.map_err(Ended::Lost)?;
            loop {
                let (kind, data, seq) = match conn.next().await {
                    Step::Event { kind, data, seq } => (kind, data, seq),
                    Step::Ended(ended) => return Err(ended),
                };
                if let Some(session) = &mut session {
                    session.seq = seq;
                }
                match kind.as_str() {
                    "READY" => {
                        session = gateway::ready(&data, seq);
                        let guilds = data["guilds"].as_array().map_or(0, Vec::len);
                        shared.update(|state| state.guilds = Some(guilds));
                    }
                    "RESUMED" => {}
                    // 别的事：频道表照它记，消息认成宿主的事交过去（施工 I-307）。
                    _ => {
                        if kind == "MESSAGE_CREATE"
                            && let (Some(channel), Some(id), true) = (
                                data["channel_id"].as_str(),
                                data["id"].as_str(),
                                data["guild_id"].is_string(),
                            )
                        {
                            backfill::note(&seen, channel, id);
                        }
                        // 有人用了一条斜杠命令（施工 I-324）：先答掉这次互动（在旁边发，不挡着收），再照他说的一句交给宿主（`heard`）。
                        if let Some((path, body)) = crate::commands::ack(&data) {
                            let rest = rest.clone();
                            chores.spawn(async move {
                                if let Err(failure) = rest.call("POST", &path, Some(&body), CALL).await {
                                    tracing::warn!(target: TARGET, failure = ?failure, "discord command not acknowledged");
                                }
                            });
                        }
                        for event in heard(&bot, &kind, &data, &known) {
                            if !gate.inbound(event).await {
                                return Ok(());
                            }
                        }
                        // 平台把一个服务器推过来（重新报到以后每个推一遍）：频道表记好了，照记着的补拉这个服务器漏掉的。
                        let wanted = match kind.as_str() {
                            "GUILD_CREATE" => backfill::wanted(&seen, &data),
                            _ => Vec::new(),
                        };
                        if !wanted.is_empty() {
                            let shared = (rest.clone(), Arc::clone(&known), Arc::clone(&seen));
                            chores.spawn(backfill::run(
                                shared,
                                Arc::clone(&gate),
                                bot.clone(),
                                wanted,
                            ));
                        }
                        continue;
                    }
                }
                (backoff, lost) = (BACKOFF.0, 0);
                if registered.is_none() {
                    registered = register(&gate, (&bot, &name), (&rest, &known, &queue)).await;
                    if registered.is_none() {
                        return Ok(());
                    }
                }
                shared.update(|state| {
                    state.connected = true;
                    state.trouble = None;
                });
                tracing::info!(target: TARGET, bot = %bot, kind = %kind, "discord gateway up");
            }
        };
        let ended = match ended.await {
            // 宿主不收了（桥在停）。
            Ok(()) => return,
            Err(ended) => ended,
        };
        tracing::warn!(target: TARGET, bot = %bot, ended = ?ended, "discord gateway ended");
        let wait = match ended {
            Ended::Closed(Closed::Token) => {
                drop(registered.take());
                return down(&shared, "token");
            }
            Ended::Closed(Closed::Intents) if content => {
                // 后台关掉了读消息内容：不要它重新报到。
                content = false;
                session = None;
                shared.update(|state| state.content = Some(false));
                REIDENTIFY
            }
            Ended::Closed(Closed::Intents | Closed::Fatal) => {
                drop(registered.take());
                return down(&shared, "gateway");
            }
            Ended::Closed(Closed::Identify) => {
                session = None;
                REIDENTIFY
            }
            Ended::Closed(Closed::Resume) => Duration::ZERO,
            Ended::Lost(_) => {
                lost += 1;
                if lost < 2 {
                    Duration::ZERO
                } else {
                    drop(registered.take());
                    down(&shared, "network");
                    let wait = backoff;
                    backoff = (backoff * 2).min(BACKOFF.1);
                    wait
                }
            }
        };
        tokio::time::sleep(wait).await;
    }
}

/// Gateway 推来的一件事 `kind`（内容 `data`）：服务器、频道、身份组的照它记进 `known`；消息、删消息认成宿主的事交回，别的是空的。
fn heard(bot: &Id, kind: &str, data: &Value, known: &Known) -> Vec<Event> {
    let id = || data["id"].as_str().unwrap_or_default();
    match kind {
        "GUILD_CREATE" | "GUILD_UPDATE" => known.guild(data, bot.as_str()),
        // 用了一条斜杠命令（施工 I-324）：照那个人在那个频道说的一句认。
        "INTERACTION_CREATE" => {
            let said = crate::commands::said(data);
            return said
                .and_then(|message| receive::event(bot, &message, known))
                .into_iter()
                .collect();
        }
        // 带 `unavailable` 的是平台那边一时出不来，不是被移出：频道表留着。
        "GUILD_DELETE" if data["unavailable"] != true => known.forget_guild(id()),
        "CHANNEL_CREATE" | "CHANNEL_UPDATE" | "THREAD_CREATE" | "THREAD_UPDATE" => {
            known.channel(data, None);
        }
        "CHANNEL_DELETE" | "THREAD_DELETE" => known.forget_channel(id()),
        "GUILD_ROLE_CREATE" | "GUILD_ROLE_UPDATE" => known.role(&data["role"], bot.as_str()),
        "MESSAGE_CREATE" => return receive::event(bot, data, known).into_iter().collect(),
        // 别人删了消息（施工 I-312）：记成撤回。
        "MESSAGE_DELETE" | "MESSAGE_DELETE_BULK" => return receive::deleted(bot, data, known),
        _ => {}
    }
    Vec::new()
}

/// 报毛病 `trouble`、不连着。
fn down(shared: &Shared, trouble: &'static str) {
    shared.update(|state| {
        state.trouble = Some(trouble);
        state.connected = false;
    });
}

/// 问 Gateway 的地址（`GET /gateway/bot`）：问不到的当这一次连不上（令牌不对的照 4004 办）。
async fn asked(rest: &Rest) -> Result<String, Ended> {
    match rest.get("/gateway/bot", CALL).await {
        Ok(reply) => reply["url"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| Ended::Lost("gateway: no url".to_string())),
        Err(Failure::Unauthorized) => Err(Ended::Closed(Closed::Token)),
        Err(failure) => Err(Ended::Lost(format!("gateway: {failure:?}"))),
    }
}

/// `GET /users/@me`：认出号、名字、用户名，报进状态。401 的报「令牌失效」交回空的；连不上的退避着一直试。
async fn whoami(rest: &Rest, shared: &Shared) -> Option<Me> {
    let mut backoff = BACKOFF.0;
    loop {
        match rest.get("/users/@me", CALL).await {
            Ok(me) => {
                if let Some(known) = me_of(&me) {
                    let (bot, name, username) = known.clone();
                    tracing::info!(target: TARGET, bot = %bot, "discord bot known");
                    shared.update(|state| {
                        state.bot = Some((bot, username, name));
                        state.trouble = None;
                    });
                    return Some(known);
                }
                tracing::warn!(target: TARGET, "discord users/@me without id");
            }
            Err(Failure::Unauthorized) => {
                tracing::warn!(target: TARGET, "discord token refused");
                shared.update(|state| state.trouble = Some("token"));
                return None;
            }
            Err(Failure::Retry(wait)) => {
                tokio::time::sleep(wait).await;
                continue;
            }
            Err(failure) => {
                tracing::warn!(target: TARGET, failure = ?failure, "discord users/@me failed");
            }
        }
        shared.update(|state| state.trouble = Some("network"));
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(BACKOFF.1);
    }
}

/// `GET /users/@me` 回的 `user` 里的号、名字、用户名；没有号的是空的。
pub fn me_of(user: &Value) -> Option<Me> {
    let bot = Id::new(user["id"].as_str()?)?;
    let username = user["username"].as_str().unwrap_or_default().to_string();
    Some((bot, display_name(user), username))
}

/// 一个用户叫什么（没有服务器昵称时）：全局显示名（`global_name`），空的照用户名。
pub fn display_name(user: &Value) -> String {
    let global = user["global_name"].as_str().unwrap_or_default().trim();
    if global.is_empty() {
        user["username"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string()
    } else {
        global.to_string()
    }
}

/// `GET /applications/@me` 回的 `application`：后台开没开读消息内容。
pub fn content_on(application: &Value) -> bool {
    application["flags"].as_u64().unwrap_or_default() & CONTENT_FLAGS != 0
}

/// 把号 `bot` 登记进宿主的 `Bots`，告诉宿主连上了。宿主不收了（桥在停）交回空的。
async fn register(
    gate: &Arc<Gate>,
    (bot, name): (&Id, &str),
    (rest, known, queue): (&Rest, &Arc<Known>, &Queue),
) -> Option<Registered> {
    let link: Arc<dyn Link> = Arc::new(Bot::new(
        (bot.clone(), name.to_string()),
        rest.clone(),
        Arc::clone(known),
        queue.clone(),
    ));
    if let Some(old) = gate.bots().insert(bot.clone(), Arc::clone(&link)) {
        old.close();
    }
    let registered = Registered {
        gate: Arc::clone(gate),
        bot: bot.clone(),
        link,
    };
    gate.inbound(Event::Connected { bot: bot.clone() })
        .await
        .then_some(registered)
}

#[cfg(test)]
mod tests;

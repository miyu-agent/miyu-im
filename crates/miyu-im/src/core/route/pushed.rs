//! 核心推来的一条怎么分（从 `route.rs` 挪出来，施工 O-43 下：那一份行数到了上限）：配置变了、平台工具的调用、总线上的名字、给别的
//! 包调的方法、群会话和私聊会话的事件、掉了队的再订阅。

use serde_json::Value;

use super::{Projection, Route};
use crate::TARGET;
use crate::core::Gone;
use crate::core::methods::{NOTE, SEND};
use crate::settings::{recall_receipts, recall_receipts_key, whitelist, whitelist_key};

impl Route {
    /// 核心推来的一条：配置变了的（`extension.config`）交给 `serve`（施工 O-20），群的七项交给场所规则（施工 O-41），白名单
    /// 成员在里面的换上（施工 O-23），私聊找过的会话都忘掉（施工 O-27：删了的人下一条照新的白名单再找，就不接了；终端管理员的
    /// 找回来还是那一个，再订阅一次不重）；群会话的
    /// 事件收进投影、她新说的话发回群里（施工 O-23）；私聊会话的事件交给 `say_privately`：她的回话发回去（第 10 条），这一轮
    /// 不说话了的不发（施工 O-26，要看 `turn.ended`）；掉了队、会话停了的（`resync`）再订阅一次，群的照收到的最后一条接着补。
    /// 读的一头交来的平台工具的调用（`tool.call`，施工 O-31）交给 `acting`。
    pub(super) async fn pushed(&mut self, pushed: Value) -> Result<(), Gone> {
        let params = &pushed["params"];
        // 时不时看一眼的定时到点了（施工 I-89）：不带会话，下面照会话分的走不到。
        if pushed["method"] == "schedule.fired" {
            // 会话的定时任务（施工 I-198）照 `prompt` 认；别的是看一眼的。
            return match params["prompt"].as_str().and_then(crate::tasks::Task::read) {
                Some(task) => self.task_fired(params, task).await,
                None => self.glance_fired(params).await,
            };
        }
        if pushed["method"] == "extension.config" {
            let Some(keys) = params["keys"].as_object() else {
                return Ok(());
            };
            // 群的七项（施工 O-41）：变了的当场重读，下一条消息照新的。
            self.rules.configure(keys);
            if let Some(value) = keys.get(&whitelist_key()) {
                self.whitelist = whitelist(value);
                self.forget_privates();
                tracing::info!(target: TARGET, count = self.whitelist.len(), "whitelist changed");
                // 私聊页照新的白名单推（施工 O-58 下）。
                self.repush_pages();
            }
            // 撤回回执的命令（施工 O-47）：下一条回执照新的。
            if let Some(value) = keys.get(&recall_receipts_key()) {
                self.recalled = recall_receipts(value, &self.recall_default);
                tracing::info!(target: TARGET, count = self.recalled.len(), "recall receipts changed");
            }
            if self.configured.send(keys.clone()).is_err() {
                // `serve` 不收了：桥在停，没有别处可交。
            }
            return Ok(());
        }
        if pushed["method"] == "tool.call" {
            return self.tool_called(&pushed).await;
        }
        // 场所卡片两页的有人看、没人看了（施工 O-58 下，`pages`）。
        if self.page_pushed(&pushed) {
            return Ok(());
        }
        // 总线上的名字变了、订阅掉了队（施工 O-43 上，`packages`）。
        if self.package_pushed(&pushed).await? {
            return Ok(());
        }
        if pushed["method"] == "method.call" {
            // 给别的包调的方法（施工 O-42，`exports`）：读的一头只把那几个交过来；`chat.send` 要找对方的会话（施工 O-56，`outreach`）。
            if pushed["params"]["method"] == SEND {
                return self.send_exported(&pushed).await;
            }
            // 插件记一句给 AI（施工 I-8 上，`notes`）。
            if pushed["params"]["method"] == NOTE {
                return self.note_exported(&pushed).await;
            }
            // 后台页的场所卡片（施工 O-58 上，`cards`）、两页的三个方法（施工 O-58 下，`pages`）。
            if self.cards_called(&pushed)
                || self.overview_called(&pushed)
                || self.browse_called(&pushed)
                || self.page_called(&pushed).await?
                || self.tasks_called(&pushed).await?
            {
                return Ok(());
            }
            self.exported(&pushed);
            return Ok(());
        }
        let Some(session) = params["session"].as_str() else {
            return Ok(());
        };
        // 实时日志（设计 10，施工 I-160 中）：照原样先交一份，下面照旧分。
        if pushed["method"] == "event" {
            self.watched(session, &params["event"]);
            // 没回成的一轮记进运行日志（施工 I-275，`failed`）。
            self.failure_heard(session, &params["event"]);
        }
        // 支线推来的走支线那条路，不当成私聊（施工 O-36，`lanes`）。
        if let Some(main) = self.main_of_lane(session) {
            let lane = session.to_string();
            self.lane_heard(&main, &lane, &pushed).await?;
            return self.recall_again(&main, &pushed["params"]["event"]).await;
        }
        let group = self.groups.get(session).map(Projection::last);
        match (pushed["method"].as_str(), group) {
            (Some("event"), Some(_)) => {
                let session = session.to_string();
                self.heard(&session, &pushed).await?;
                self.recall_again(&session, &pushed["params"]["event"])
                    .await?;
            }
            (Some("resync"), Some(last)) if params["stream"] == "events" => {
                let session = session.to_string();
                self.follow(&session, last).await?;
            }
            (Some("event"), None) => {
                let session = session.to_string();
                self.say_privately(&session, &params["event"]).await?;
                self.recall_again(&session, &pushed["params"]["event"])
                    .await?;
            }
            (Some("resync"), None) if params["stream"] == "events" => {
                let session = session.to_string();
                self.subscribe(&session, None).await?;
            }
            _ => {}
        }
        Ok(())
    }

    /// 会话 `session`（主线、支线、私聊）推来的一条事件 `event` 交给 `failed`：那一轮没回成的记一行运行日志，出错、步数上限
    /// 这类记 `WARN`，人打断的、重启接着干的记 `INFO`。群里桥起来时补来的旧事件（序号不大于补到的那一条）不记，免得重启一次把
    /// 以前的出错再刷一遍；支线都是起来以后开的，推来的都是新的。
    fn failure_heard(&mut self, session: &str, event: &Value) {
        let main = self.main_of_lane(session);
        let line = main.as_deref().unwrap_or(session);
        if main.is_none()
            && self
                .backlogs
                .get(session)
                .is_some_and(|backlog| backlog.replayed(event))
        {
            return;
        }
        let Some(failed) = self.failures.heard(session, event) else {
            return;
        };
        let venue = self.peers.get(line).map_or("", |peer| peer.venue.as_str());
        let (turn, reason) = (failed.turn, failed.reason.as_str());
        let (class, error) = (failed.class.as_str(), failed.message.as_str());
        if failed.alarming() {
            tracing::warn!(target: TARGET, venue, session, turn, reason, class, error, "turn failed");
        } else {
            tracing::info!(target: TARGET, venue, session, turn, reason, "turn stopped");
        }
    }
}

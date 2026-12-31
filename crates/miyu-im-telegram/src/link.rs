//! 一个 Telegram 机器人的连接（宿主的 `Link`，施工 I-183 中上起）：经 Bot API 办宿主要做的事。I-183 中下起发得出字（排队、拆段、
//! 引用、@、话题，[`crate::send`]），答得出群名（收消息时记下的）；I-185 上起取得到图、答得出引用的那一条，发图、贴表情、撤回随 I-185 下，别的照 `Link` 的默认答「做不到」（宿主
//! 照能力表先查）。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::oneshot;

use serde_json::{Value, json};

use miyu_im::chat::{
    CallError, Fetch, Fetched, Id, Implementation, Lead, Link, Located, Member, MenuItem, Outgoing,
    Pending, Reply, To,
};

use crate::api::Api;
use crate::known::Known;
use crate::media::Upload;
use crate::send::{Body, CAPTION, Job, LIMIT, Queue, parts};

/// 一个机器人的连接。
#[derive(Debug)]
pub struct Bot {
    /// 机器人的号。
    me: Id,
    /// 机器人的名字：`getMe` 的 `first_name`（加 `last_name`）。
    name: String,
    /// 隐私模式开着（`getMe` 的 `can_read_all_group_messages` 为假）。
    privacy: bool,
    /// 调用口：登记命令菜单这类不排队的调用（I-183 下上）。
    api: Api,
    /// 收消息时记下的（话题、名字、群名）。
    known: Arc<Known>,
    /// 发的那条队。
    queue: Queue,
    /// 关掉了（配置换了、桥在停）：再调的都算断了。
    closed: AtomicBool,
}

impl Bot {
    /// 照 `getMe` 回的号和名字、调用口、记着的、发的那条队造一个。
    pub(crate) fn new(
        (me, name, privacy): (Id, String, bool),
        api: Api,
        known: Arc<Known>,
        queue: Queue,
    ) -> Bot {
        Bot {
            me,
            name,
            privacy,
            api,
            known,
            queue,
            closed: AtomicBool::new(false),
        }
    }
}

impl Bot {
    /// `lead` 要 @ 的人写成图、语音的说明：照发字的拼法拼一段（只要 @，没有字）；一个都不 @ 的是空的。
    fn caption(&self, lead: &Lead) -> Option<(String, Vec<Value>)> {
        parts("", lead, &self.known, CAPTION)
            .into_iter()
            .next()
            .filter(|(text, _)| !text.trim().is_empty())
    }
}

/// 发到哪个聊天：私聊的对方、群，照号。
fn chat(to: &To) -> &Id {
    match to {
        To::Private(user) => user,
        To::Group(group) => group,
    }
}

impl Link for Bot {
    fn begin<'a>(&'a self, to: To, outgoing: Outgoing<'a>) -> Reply<'a, Pending> {
        // 话题群里回在她回的那一条的话题里（施工 AUD-2）：字、带 @ 的图带着她回的是哪一条，别的照最近一条的话题。
        let answers = match &outgoing {
            Outgoing::Text { lead, .. } | Outgoing::Picture { lead, .. } => lead.answers.clone(),
            _ => None,
        };
        // 字（I-183 中下）；图、长文画成的图、文件（I-185 中，`crate::media`）；合并转发 Telegram 没有，答做不到（能力表不报）。
        let (body, reply) = match outgoing {
            Outgoing::Text { text, lead } => (
                Ok(Body::Text(parts(text, lead, &self.known, LIMIT))),
                quoted(lead),
            ),
            // 她先指定了引用、@ 的（施工 I-315）：图、语音自己带得了，同长文画成的图（引用照 `reply_parameters`，@ 写进说明）。
            Outgoing::Image { file, lead, .. } => (
                upload(Upload::image(file, self.caption(lead))),
                quoted(lead),
            ),
            Outgoing::Picture { file, lead } => (
                upload(Upload::image(file, self.caption(lead))),
                quoted(lead),
            ),
            Outgoing::Upload { file, name } | Outgoing::Video { file, name } => {
                (upload(Upload::document(file, name)), None)
            }
            Outgoing::Voice {
                file,
                media_type,
                name,
                lead,
            } => {
                let voice = Upload::voice(file, media_type, name).map(|mut voice| {
                    voice.caption = self.caption(lead);
                    voice
                });
                (upload(voice), quoted(lead))
            }
            Outgoing::Forward { .. } => return Box::pin(async { Err(CallError::Unsupported) }),
        };
        let body = match body {
            Ok(body) => body,
            Err(failed) => return Box::pin(async move { Err(failed) }),
        };
        if self.closed.load(Ordering::Relaxed) {
            return Box::pin(async { Err(CallError::Closed) });
        }
        let (answer, answered) = oneshot::channel();
        let chat = chat(&to).as_str().to_string();
        let thread = self.known.thread_for(&chat, answers.as_deref());
        let job = Job {
            chat,
            body,
            reply,
            thread,
            answer,
        };
        let queued = self.queue.send(job).is_ok();
        Box::pin(async move {
            if !queued {
                return Err(CallError::Closed);
            }
            let pending: Pending =
                Box::pin(async move { answered.await.map_err(|_| CallError::Closed)? });
            Ok(pending)
        })
    }

    fn message<'a>(&'a self, to: &'a To, id: &'a str) -> Reply<'a, Fetched> {
        // Telegram 不给机器人照编号取消息：照收的时候记下的答（收到的、它引用的那一条，施工 I-185 上）；没见过的答没找到。
        let found = self.known.message(chat(to).as_str(), id);
        Box::pin(async move {
            found.ok_or_else(|| CallError::Failed {
                said: "message not seen".to_string(),
                message: String::new(),
            })
        })
    }

    fn fetch<'a>(&'a self, fetch: Fetch, id: &'a str, wait: Duration) -> Reply<'a, Located> {
        // 图、静态贴纸（施工 I-185 上）；文件同一个口子（`getFile`），取文件的工具随后面几步。
        let _ = fetch;
        Box::pin(crate::files::located(&self.api, id, wait))
    }

    fn recall<'a>(&'a self, to: &'a To, message: &'a str) -> Reply<'a, ()> {
        // 撤回（I-185 下上）：`deleteMessage`，撤得了撤不了由 Telegram 说。
        let params = json!({"chat_id": chat(to).as_str(), "message_id": number(message)});
        Box::pin(async move { acted(&self.api, "deleteMessage", &params).await })
    }

    fn react<'a>(
        &'a self,
        to: &'a To,
        message: &'a str,
        emoji: &'a str,
        on: bool,
    ) -> Reply<'a, ()> {
        // 贴表情（I-185 下上）：`setMessageReaction`，摘掉的交空的；机器人一条消息只能贴一个。
        let reaction = if on {
            json!([{"type": "emoji", "emoji": emoji}])
        } else {
            json!([])
        };
        let params = json!({"chat_id": chat(to).as_str(), "message_id": number(message), "reaction": reaction});
        Box::pin(async move { acted(&self.api, "setMessageReaction", &params).await })
    }

    fn groups(&self) -> Reply<'_, Vec<miyu_im::chat::Group>> {
        // Telegram 没有「列出机器人在的群」的接口（施工 I-339）：交收消息时见过的群，重启从头记。
        let titles = self.known.titles();
        Box::pin(async move {
            Ok(titles
                .into_iter()
                .filter_map(|(chat, title)| {
                    Some(miyu_im::chat::Group {
                        id: Id::new(&chat)?,
                        name: Some(title).filter(|title| !title.is_empty()),
                        members: None,
                        within: None,
                        section: None,
                    })
                })
                .collect())
        })
    }

    fn friends(&self) -> Reply<'_, Vec<miyu_im::chat::Friend>> {
        // Telegram 的机器人没有好友（施工 I-339）：交收消息时见过的人。
        let people = self.known.people();
        Box::pin(async move {
            Ok(people
                .into_iter()
                .filter_map(|(user, name)| {
                    Some(miyu_im::chat::Friend {
                        id: Id::new(&user)?,
                        name: Some(name).filter(|name| !name.is_empty()),
                    })
                })
                .collect())
        })
    }

    fn group_name<'a>(&'a self, group: &'a Id, _: bool) -> Reply<'a, Option<String>> {
        let title = self.known.title(group.as_str());
        Box::pin(async move { Ok(title) })
    }

    fn member<'a>(&'a self, group: &'a Id, user: &'a Id) -> Reply<'a, Member> {
        // 宿主拼「@某人」、认她自己在群里叫什么时问（I-183 下上：原来答不上，@ 她写成了号）。她自己照 getMe 的名字，别人照收消息时记下的；
        // 没见过的名字是空的（宿主照号写）。Telegram 没有群名片，一个人在哪个群都叫一个名字。
        let _ = group;
        let name = if *user == self.me {
            Some(self.name.clone())
        } else {
            self.known.person(user.as_str()).map(|person| person.name)
        };
        let member = Member {
            user: user.clone(),
            name: name.filter(|name| !name.is_empty()),
            rank: None,
            title: None,
        };
        Box::pin(async move { Ok(member) })
    }

    fn menu<'a>(&'a self, owners: &'a [Id], items: &'a [MenuItem]) -> Reply<'a, ()> {
        Box::pin(async move {
            let (commands, names) = crate::menu::build(items);
            self.known.set_commands(names);
            for owner in owners {
                let scope = json!({"type": "chat", "chat_id": owner.as_str().parse::<i64>().map_or_else(|_| json!(owner.as_str()), |id| json!(id))});
                let params = json!({"commands": commands, "scope": scope});
                if let Err(failure) = self
                    .api
                    .call("setMyCommands", &params, std::time::Duration::from_secs(30))
                    .await
                {
                    return Err(match failure {
                        crate::api::Failure::Failed { code, description } => CallError::Failed {
                            said: format!("{code} {description}"),
                            message: description,
                        },
                        _ => CallError::Closed,
                    });
                }
            }
            Ok(())
        })
    }

    fn nickname(&self) -> Reply<'_, Option<String>> {
        let name = (!self.name.is_empty()).then(|| self.name.clone());
        Box::pin(async move { Ok(name) })
    }

    fn hearing(&self, group: &Id) -> Option<serde_json::Value> {
        // 隐私模式开着、又不是管理员的群收不全（问到了是不是管理员才说）；话题群照消息里的 `is_forum`（I-183 下中）。
        let seen = self.known.group(group.as_str())?;
        let partial = self.privacy && seen.admin == Some(false);
        Some(json!({"partial": partial, "topics": seen.forum}))
    }

    fn local_files(&self) -> bool {
        // 传文件（I-185 下下）：驱动和 im 在同一个进程里，照本机的路径自己读了传。
        true
    }

    fn implementation(&self) -> Option<Implementation> {
        // 对端就是 Telegram，没有「哪个实现」这回事（页面照用户名画，不照实现）。
        None
    }

    fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
    }
}

/// `lead` 要引用的那一条的编号。
fn quoted(lead: &miyu_im::chat::Lead) -> Option<i64> {
    lead.reply.as_deref().and_then(|reply| reply.parse().ok())
}

/// 读好要传的：读不出、太大的照没成答（宿主照原话记）。
fn upload(read: Result<Upload, String>) -> Result<Body, CallError> {
    read.map(Body::File).map_err(|detail| CallError::Failed {
        said: detail.clone(),
        message: detail,
    })
}

/// 消息编号写成数（Telegram 的 `message_id` 是整数）；读不出的照字交，Telegram 自己回没成。
fn number(message: &str) -> serde_json::Value {
    message
        .parse::<i64>()
        .map_or_else(|_| json!(message), |id| json!(id))
}

/// 调一次做动作的方法：成了不要回什么；没成的照 Telegram 的原话。
async fn acted(api: &Api, method: &str, params: &serde_json::Value) -> Result<(), CallError> {
    match api.call(method, params, Duration::from_secs(30)).await {
        Ok(_) => Ok(()),
        Err(crate::api::Failure::Failed { code, description }) => Err(CallError::Failed {
            said: format!("{code} {description}"),
            message: description,
        }),
        Err(crate::api::Failure::Network(reason)) if reason.starts_with("timeout") => {
            Err(CallError::Timeout)
        }
        Err(_) => Err(CallError::Closed),
    }
}

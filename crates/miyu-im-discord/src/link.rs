//! 一个 Discord 机器人的连接（宿主的 `Link`，施工 I-306 起）：经 REST 办宿主要做的事。I-307 起发得出字（排队、拆条、引用、@、发到
//! 子区，[`crate::send`]），答得出群名（照频道表）；别的照 `Link` 的默认答「做不到」（宿主照能力表先查）。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::oneshot;

use miyu_im::chat::{
    CallError, Fetch, Id, Implementation, Lead, Link, Located, Outgoing, Pending, Reply, To,
};

use crate::known::Known;
use crate::media::Upload;
use crate::rest::Rest;
use crate::send::{Job, Queue, Target, prepared};

/// 一个机器人的连接。
#[derive(Debug)]
pub struct Bot {
    /// 机器人的号、名字（全局显示名，没有的照用户名）。
    me: (Id, String),
    /// 调用口：取带的东西（施工 I-311）。
    rest: Rest,
    /// 驱动记着的（频道表、哪一条在哪）。
    known: Arc<Known>,
    /// 发的那条队。
    queue: Queue,
    /// 关掉了（配置换了、桥在停）：再调的都算断了。
    closed: AtomicBool,
}

impl Bot {
    /// 照认出来的名字、记着的、发的那条队造一个。
    pub(crate) fn new(me: (Id, String), rest: Rest, known: Arc<Known>, queue: Queue) -> Bot {
        Bot {
            me,
            rest,
            known,
            queue,
            closed: AtomicBool::new(false),
        }
    }

    /// 关掉了的是断了。
    fn open(&self) -> Result<(), CallError> {
        match self.closed.load(Ordering::Relaxed) {
            true => Err(CallError::Closed),
            false => Ok(()),
        }
    }

    /// 发到场所 `venue`（频道）时实际发到哪个频道：她回的、引用的那一条在这个频道的子区里的，发到那个子区；不然发在频道里。
    fn channel(&self, venue: &Id, messages: [Option<&str>; 2]) -> String {
        messages
            .into_iter()
            .flatten()
            .filter_map(|message| self.known.place(message))
            .map(|place| place.channel)
            .find(|channel| self.known.venue(channel).as_deref() == Some(venue.as_str()))
            .unwrap_or_else(|| venue.as_str().to_string())
    }
}

impl Link for Bot {
    fn begin<'a>(&'a self, to: To, outgoing: Outgoing<'a>) -> Reply<'a, Pending> {
        // 字（I-307）；图、长文画成的图、文件、语音（I-311，`crate::media`：都照附件发，带得了引用和 @）；合并转发 Discord 没有，
        // 答做不到（能力表不报）。
        let none = Lead::default();
        let (text, lead, file) = match outgoing {
            Outgoing::Text { text, lead } => (text, lead, None),
            Outgoing::Image { file, lead, .. } | Outgoing::Picture { file, lead } => {
                ("", lead, Some(Upload::image(file)))
            }
            Outgoing::Upload { file, name } | Outgoing::Video { file, name } => {
                ("", &none, Some(Upload::file(file, name)))
            }
            Outgoing::Voice {
                file, name, lead, ..
            } => ("", lead, Some(Upload::file(file, name))),
            Outgoing::Forward { .. } => return Box::pin(async { Err(CallError::Unsupported) }),
        };
        let file = match file.transpose() {
            Ok(file) => file,
            Err(detail) => {
                return Box::pin(async move {
                    Err(CallError::Failed {
                        said: detail.clone(),
                        message: detail,
                    })
                });
            }
        };
        let (mut parts, users, replied) = prepared(text, lead, &self.known);
        if file.is_some() {
            // 图、文件只一条：说明只有要 @ 的人，拆不出第二段。
            parts.truncate(1);
        }
        let target = match &to {
            To::Private(user) => Target::Private(user.as_str().to_string()),
            To::Group(venue) => Target::Channel(
                self.channel(venue, [lead.reply.as_deref(), lead.answers.as_deref()]),
            ),
        };
        let reply = lead.reply.clone();
        let closed = self.closed.load(Ordering::Relaxed);
        let queue = self.queue.clone();
        Box::pin(async move {
            if closed {
                return Err(CallError::Closed);
            }
            let (answer, answered) = oneshot::channel();
            let job = Job {
                target,
                parts,
                file,
                reply,
                users,
                replied,
                answer,
            };
            queue.send(job).map_err(|_| CallError::Closed)?;
            let pending: Pending =
                Box::pin(async move { answered.await.unwrap_or(Err(CallError::Closed)) });
            Ok(pending)
        })
    }

    fn message<'a>(&'a self, to: &'a To, id: &'a str) -> Reply<'a, miyu_im::chat::Fetched> {
        // 引用的那一条（施工 I-325）：照编号向 Discord 取，它带的图宿主接着照编号取（`fetch`）。
        Box::pin(async move {
            self.open()?;
            let found = crate::acts::fetched(&self.rest, &self.known, to, id).await?;
            Ok(crate::receive::fetched(&self.me.0, &found, &self.known, to))
        })
    }

    fn fetch<'a>(&'a self, fetch: Fetch, id: &'a str, wait: Duration) -> Reply<'a, Located> {
        // 收到的图（施工 I-311）：编号是「频道/消息/附件」，重新取那一条拿新的地址再下。
        let _ = fetch;
        Box::pin(async move {
            if self.closed.load(Ordering::Relaxed) {
                return Err(CallError::Closed);
            }
            crate::media::located(&self.rest, id, wait).await
        })
    }

    fn recall<'a>(&'a self, to: &'a To, message: &'a str) -> Reply<'a, ()> {
        // 撤回（施工 I-312）：撤得了撤不了由 Discord 说。
        Box::pin(async move {
            self.open()?;
            crate::acts::recall(&self.rest, &self.known, to, message).await
        })
    }

    fn recall_many<'a>(
        &'a self,
        to: &'a To,
        messages: &'a [String],
    ) -> Reply<'a, Vec<Result<(), CallError>>> {
        // 几条的（施工 I-312）：同一个频道里不到两周的两条以上照批量删一次办。
        Box::pin(async move {
            self.open()?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| {
                    i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
                });
            Ok(crate::acts::recall_many(&self.rest, &self.known, to, messages, now).await)
        })
    }

    fn react<'a>(
        &'a self,
        to: &'a To,
        message: &'a str,
        emoji: &'a str,
        on: bool,
    ) -> Reply<'a, ()> {
        // 贴表情（施工 I-312）。
        Box::pin(async move {
            self.open()?;
            crate::acts::react(&self.rest, &self.known, (to, message), (emoji, on)).await
        })
    }

    fn typing<'a>(&'a self, to: &'a To, message: &'a str) -> Reply<'a, ()> {
        // 正在输入（施工 I-313）。
        Box::pin(async move {
            self.open()?;
            crate::acts::typing(&self.rest, &self.known, to, message).await
        })
    }

    fn local_files(&self) -> bool {
        // 驱动和 im 在同一个进程：传文件交本机的路径，这里自己读了传（施工 I-311，同 Telegram）。
        true
    }

    fn group_name<'a>(&'a self, group: &'a Id, _: bool) -> Reply<'a, Option<String>> {
        let title = self.known.title(group.as_str());
        Box::pin(async move { Ok(title) })
    }

    fn groups(&self) -> Reply<'_, Vec<miyu_im::chat::Group>> {
        // 她在的服务器和频道（施工 I-308）：照频道表答，不问平台。
        Box::pin(async move {
            let listed = self.known.listed().into_iter();
            Ok(listed
                .filter_map(|one| {
                    Some(miyu_im::chat::Group {
                        id: Id::new(&one.id)?,
                        name: Some(one.name).filter(|name| !name.is_empty()),
                        members: None,
                        within: one.within.as_deref().and_then(Id::new),
                        section: one.section,
                    })
                })
                .collect())
        })
    }

    fn avatar<'a>(
        &'a self,
        face: &'a miyu_im::chat::Face,
    ) -> Reply<'a, Option<miyu_im::chat::Source>> {
        // 头像（施工 I-323）：服务器的图标（频道照它在的服务器的）、人的头像，照这个连接的代理从 Discord 的图床取，交 base64。
        Box::pin(async move { crate::media::avatar(&self.rest, &self.known, face).await })
    }

    fn menu<'a>(
        &'a self,
        _owners: &'a [Id],
        items: &'a [miyu_im::chat::MenuItem],
    ) -> Reply<'a, ()> {
        // 斜杠命令的菜单（施工 I-324）：登记成这个应用的全局命令，整份换掉。Discord 的命令不能只给几个人看，`owners` 用不上。
        Box::pin(async move {
            self.open()?;
            let wait = Duration::from_secs(30);
            let application = self
                .rest
                .get("/applications/@me", wait)
                .await
                .map_err(crate::media::failed)?;
            let Some(id) = application["id"].as_str() else {
                return Err(CallError::Closed);
            };
            let commands = serde_json::Value::Array(crate::commands::build(items));
            self.rest
                .call(
                    "PUT",
                    &format!("/applications/{id}/commands"),
                    Some(&commands),
                    wait,
                )
                .await
                .map(|_| ())
                .map_err(crate::media::failed)
        })
    }

    fn friends(&self) -> Reply<'_, Vec<miyu_im::chat::Friend>> {
        // Discord 的机器人没有好友（施工 I-326）：交见过的人（在她在的频道、私聊里说过话的），页面新建私聊时照它列、私聊卡照它写名字。
        Box::pin(async move {
            let people = self.known.people().into_iter();
            Ok(people
                .filter_map(|(id, name)| {
                    Some(miyu_im::chat::Friend {
                        id: Id::new(&id)?,
                        name: Some(name).filter(|name| !name.is_empty()),
                    })
                })
                .collect())
        })
    }

    fn within(&self, group: &Id) -> Option<Id> {
        // 频道在哪个服务器（施工 I-309）：照频道表答。收消息时频道表里没有的频道不交给宿主（`receive`），所以交出去的消息
        // 宿主都问得到；重连不清表（`Known` 跟着连接的任务，不跟着一条 Gateway）。
        self.known
            .within(group.as_str())
            .and_then(|guild| Id::new(&guild))
    }

    fn nickname(&self) -> Reply<'_, Option<String>> {
        let name = (!self.me.1.is_empty()).then(|| self.me.1.clone());
        Box::pin(async move { Ok(name) })
    }

    fn implementation(&self) -> Option<Implementation> {
        // 对端就是 Discord，没有「哪个实现」这回事。
        None
    }

    fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
    }
}

//! 一个 Discord 机器人的连接（宿主的 `Link`，施工 I-306 起）：经 REST 办宿主要做的事。I-307 起发得出字（排队、拆条、引用、@、发到
//! 子区，[`crate::send`]），答得出群名（照频道表）；别的照 `Link` 的默认答「做不到」（宿主照能力表先查）。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::sync::oneshot;

use miyu_im::chat::{CallError, Id, Implementation, Link, Outgoing, Pending, Reply, To};

use crate::known::Known;
use crate::send::{Job, Queue, Target, prepared};

/// 一个机器人的连接。
#[derive(Debug)]
pub struct Bot {
    /// 机器人的名字（全局显示名，没有的照用户名）。
    name: String,
    /// 驱动记着的（频道表、哪一条在哪）。
    known: Arc<Known>,
    /// 发的那条队。
    queue: Queue,
    /// 关掉了（配置换了、桥在停）：再调的都算断了。
    closed: AtomicBool,
}

impl Bot {
    /// 照认出来的名字、记着的、发的那条队造一个。
    pub(crate) fn new(name: String, known: Arc<Known>, queue: Queue) -> Bot {
        Bot {
            name,
            known,
            queue,
            closed: AtomicBool::new(false),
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
        // 字（I-307）；图、文件随 I-311；合并转发 Discord 没有，答做不到（能力表不报）。
        let job = match outgoing {
            Outgoing::Text { text, lead } => {
                let (parts, users, replied) = prepared(text, lead, &self.known);
                let target = match &to {
                    To::Private(user) => Target::Private(user.as_str().to_string()),
                    To::Group(venue) => Target::Channel(
                        self.channel(venue, [lead.reply.as_deref(), lead.answers.as_deref()]),
                    ),
                };
                Ok((target, parts, lead.reply.clone(), users, replied))
            }
            _ => Err(CallError::Unsupported),
        };
        let closed = self.closed.load(Ordering::Relaxed);
        let queue = self.queue.clone();
        Box::pin(async move {
            let (target, parts, reply, users, replied) = job?;
            if closed {
                return Err(CallError::Closed);
            }
            let (answer, answered) = oneshot::channel();
            let job = Job {
                target,
                parts,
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

    fn group_name<'a>(&'a self, group: &'a Id) -> Reply<'a, Option<String>> {
        let title = self.known.title(group.as_str());
        Box::pin(async move { Ok(title) })
    }

    fn within(&self, group: &Id) -> Option<Id> {
        // 频道在哪个服务器（施工 I-309）：照频道表答。收消息时频道表里没有的频道不交给宿主（`receive`），所以交出去的消息
        // 宿主都问得到；重连不清表（`Known` 跟着连接的任务，不跟着一条 Gateway）。
        self.known
            .within(group.as_str())
            .and_then(|guild| Id::new(&guild))
    }

    fn nickname(&self) -> Reply<'_, Option<String>> {
        let name = (!self.name.is_empty()).then(|| self.name.clone());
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

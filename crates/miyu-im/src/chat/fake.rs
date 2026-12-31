//! 宿主测试用的假连接（施工 I-2 下）：宿主要它做的每一件放进一条队，测试照先后取出来看、答成没成。只认测试用到的几件，别的
//! 一律当断了。驱动的集成测试里假的第二个平台也用它（施工 I-70 中上，特性 `fake` 打开；宿主不因它多依赖什么）：发一句字也进队。

use crate::chat::Id;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::{mpsc, oneshot};

use super::{
    CallError, Fetch, Fetched, Friend, Group, GroupFiles, Implementation, Link, Located, Member,
    Node, Outgoing, Pending, Reply, To,
};

/// 要它做的一件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Did {
    /// 撤回：平台编号（施工 I-82 起是字）。
    Recall(String),
    /// 发一句字（施工 I-70 中上）：发到哪、字（带的引用和 @ 不记）。答成了的，平台回的编号是空的。
    Send {
        /// 发到哪。
        to: To,
        /// 字。
        text: String,
    },
    /// 贴（`on`）、摘表情。
    React {
        /// 平台编号。
        message: String,
        /// 表情。
        emoji: String,
        /// 贴的是真。
        on: bool,
    },
}

/// 一件在等答的。
#[derive(Debug)]
pub struct Asked {
    /// 要做的。
    pub did: Did,
    /// 交答的那一头。
    answer: oneshot::Sender<Result<(), CallError>>,
}

impl Asked {
    /// 答：`ok` 的成了，不然平台回了没成。
    pub fn answer(self, ok: bool) {
        let answer = match ok {
            true => Ok(()),
            false => Err(CallError::Failed {
                said: "no".to_string(),
                message: "no".to_string(),
            }),
        };
        if self.answer.send(answer).is_err() {
            // 等的一头放下了（任务停了）：没人要这个答。
        }
    }
}

/// 假连接。
#[derive(Debug)]
pub struct Fake {
    asked: mpsc::Sender<Asked>,
    /// 群 → 它的上一层（施工 I-309，[`Fake::set_within`]）：[`Link::within`] 照它答。
    uppers: Mutex<HashMap<Id, Id>>,
}

/// 一条假连接和它收到的要做的事。
pub fn fake() -> (Arc<Fake>, mpsc::Receiver<Asked>) {
    let (asked, received) = mpsc::channel(8);
    let uppers = Mutex::default();
    (Arc::new(Fake { asked, uppers }), received)
}

/// 收到的下一件：钟停着，一直没有的，过一小时（停住的钟上的）就算没有，不卡住。
///
/// # Panics
///
/// 一小时里没等到、连接放下了：测试照它红。
pub async fn next(received: &mut mpsc::Receiver<Asked>) -> Asked {
    tokio::time::timeout(Duration::from_secs(3600), received.recv())
        .await
        .expect("要做了一件")
        .expect("连接还在")
}

impl Fake {
    /// 记下群 `group` 在上一层 `upper` 里（施工 I-309：假的 Discord 频道表）。
    pub fn set_within(&self, group: Id, upper: Id) {
        self.uppers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(group, upper);
    }

    /// 放进队，等答。
    fn ask(&self, did: Did) -> Reply<'_, ()> {
        Box::pin(async move {
            let (answer, answered) = oneshot::channel();
            self.asked
                .send(Asked { did, answer })
                .await
                .map_err(|_| CallError::Closed)?;
            answered.await.map_err(|_| CallError::Closed)?
        })
    }
}

/// 不认的一件：当断了。
fn closed<'a, T: 'a>() -> Reply<'a, T> {
    Box::pin(async { Err(CallError::Closed) })
}

impl Link for Fake {
    fn begin<'a>(&'a self, to: To, outgoing: Outgoing<'a>) -> Reply<'a, Pending> {
        let Outgoing::Text { text, .. } = outgoing else {
            return closed();
        };
        let did = Did::Send {
            to,
            text: text.to_string(),
        };
        // 放进队就算交出去了（同真的写队列）；测试答了，等的那一段才有结局。
        Box::pin(async move {
            let (answer, answered) = oneshot::channel();
            self.asked
                .send(Asked { did, answer })
                .await
                .map_err(|_| CallError::Closed)?;
            let pending: Pending = Box::pin(async move {
                answered
                    .await
                    .map_err(|_| CallError::Closed)?
                    .map(|()| None)
            });
            Ok(pending)
        })
    }
    fn recall<'a>(&'a self, _: &'a To, message: &'a str) -> Reply<'a, ()> {
        self.ask(Did::Recall(message.to_string()))
    }
    fn mute<'a>(&'a self, _: &'a Id, _: &'a Id, _: u64) -> Reply<'a, ()> {
        closed()
    }
    fn kick<'a>(&'a self, _: &'a Id, _: &'a Id, _: bool) -> Reply<'a, ()> {
        closed()
    }
    fn poke<'a>(&'a self, _: To, _: &'a Id) -> Reply<'a, ()> {
        closed()
    }
    fn react<'a>(&'a self, _: &'a To, message: &'a str, emoji: &'a str, on: bool) -> Reply<'a, ()> {
        self.ask(Did::React {
            message: message.to_string(),
            emoji: emoji.to_string(),
            on,
        })
    }
    fn befriend<'a>(&'a self, _: &'a str) -> Reply<'a, ()> {
        closed()
    }
    fn join_request<'a>(&'a self, _: &'a str, _: bool, _: &'a str) -> Reply<'a, ()> {
        closed()
    }
    fn group_files<'a>(&'a self, _: &'a Id, _: Option<&'a str>) -> Reply<'a, GroupFiles> {
        closed()
    }
    fn group_file_url<'a>(&'a self, _: &'a Id, _: &'a str) -> Reply<'a, String> {
        closed()
    }
    fn message<'a>(&'a self, _: &'a To, _: &'a str) -> Reply<'a, Fetched> {
        closed()
    }
    fn fetch<'a>(&'a self, _: Fetch, _: &'a str, _: Duration) -> Reply<'a, Located> {
        closed()
    }
    fn forwarded<'a>(&'a self, _: &'a str) -> Reply<'a, Option<Vec<Node>>> {
        closed()
    }
    fn members<'a>(&'a self, _: &'a Id) -> Reply<'a, Vec<Member>> {
        closed()
    }
    fn member<'a>(&'a self, _: &'a Id, _: &'a Id) -> Reply<'a, Member> {
        closed()
    }
    fn groups(&self) -> Reply<'_, Vec<Group>> {
        closed()
    }
    fn friends(&self) -> Reply<'_, Vec<Friend>> {
        closed()
    }
    fn group_name<'a>(&'a self, _: &'a Id, _: bool) -> Reply<'a, Option<String>> {
        closed()
    }
    fn raw<'a>(&'a self, _: &'a str, _: Value) -> Reply<'a, Value> {
        closed()
    }
    fn nickname(&self) -> Reply<'_, Option<String>> {
        closed()
    }
    fn within(&self, group: &Id) -> Option<Id> {
        self.uppers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(group)
            .cloned()
    }
    fn implementation(&self) -> Option<Implementation> {
        None
    }
    fn close(&self) {}
}

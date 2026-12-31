//! 一个机器人号的一条连接（施工 I-2 上，设计 01 第三节）：宿主只经它碰平台。要做的事是宿主的说法（发一段字、撤回、禁言、
//! 群成员……），驱动照自己的平台拼调用、读回应，交回宿主认的样子；平台的动作名、回应原文不进宿主。
//!
//! 异步的方法交回装箱的 future（[`Reply`]）：接口是 trait 对象（`Arc<dyn Link>`），施工单「施工时定的」第 1 条。
//!
//! 除了发（[`Link::begin`]）、对端是谁、关掉，别的都有默认：答 [`CallError::Unsupported`]（施工 I-82）。接一个新平台只写它做得到的
//! 那几样，做不到的不用写；宿主照驱动报的能力表（`Driver::caps`）先查再调。
//!
//! 消息编号是字（施工 I-82）：平台回的、她给的、引用里的都照原样；撤回、贴表情、取一条都带上是哪个聊天（Telegram 的消息编号只在一个
//! 聊天里不重复）。

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use serde_json::Value;

use super::{CallError, Fetch, Id, Lead, Node, Rank, Segments, Source, To};

/// 一次调用的结局。
pub type Reply<'a, T> = Pin<Box<dyn Future<Output = Result<T, CallError>> + Send + 'a>>;

/// 放进了写队列、在等回应的一次发送（[`Link::begin`]）：等到的是发出去那一条的平台编号（字），平台没回编号的是空的。传文件
/// （[`Outgoing::Upload`]）回得出文件编号的平台交文件编号（QQ 的 `file_id`，施工 I-268）。
pub type Pending = Pin<Box<dyn Future<Output = Result<Option<String>, CallError>> + Send>>;

/// 这个平台做不到：[`Link`] 的默认（施工 I-82）。
pub fn unsupported<'a, T: 'a>() -> Reply<'a, T> {
    Box::pin(async { Err(CallError::Unsupported) })
}

/// 要谁的头像（[`Link::avatar`]，施工 I-82）。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Face {
    /// 号是它的人（机器人自己也是）。
    User(Id),
    /// 号是它的群。
    Group(Id),
}

/// 发出去的一样。
#[derive(Debug, Clone, Copy)]
pub enum Outgoing<'a> {
    /// 一句字，前面带 `lead` 要带的引用和 @。
    Text {
        /// 字。
        text: &'a str,
        /// 带的引用和 @。
        lead: &'a Lead,
    },
    /// 一张图（`file` 写成 `base64://…`）；`sticker` 的当表情包发（施工 O-51）。她先指定了引用、@ 的（施工 I-315）带在 `lead` 里，
    /// 和图同一条消息；没指定的是空的。
    Image {
        /// 图。
        file: &'a str,
        /// 当表情包发。
        sticker: bool,
        /// 带的引用和 @。
        lead: &'a Lead,
    },
    /// 长文画成的一页（施工 O-59 上）：先是 `lead` 要带的引用和 @，再是图，同一条消息。
    Picture {
        /// 图。
        file: &'a str,
        /// 带的引用和 @。
        lead: &'a Lead,
    },
    /// 一条合并转发（施工 O-59 下）：每一段 `nodes` 一个节点，发的人照机器人号 `bot`、名字 `nickname`。
    Forward {
        /// 机器人号。
        bot: &'a Id,
        /// 节点上写的名字。
        nickname: &'a str,
        /// 每个节点的字。
        nodes: &'a [String],
    },
    /// 一份文件（`file` 写成 `base64://…`，文件名 `name`，施工 O-46）。
    Upload {
        /// 文件。
        file: &'a str,
        /// 文件名。
        name: &'a str,
    },
    /// 一段视频（施工 I-356，12-18 项目主人：视频照视频发，别当文件）：`file` 是本机文件的路径（她用 `qq_send` 传的，钉在
    /// `outbox/` 里那一份），文件名 `name`。QQ 照视频段发，群里点开就能播；没有视频消息的平台照文件发。
    Video {
        /// 视频。
        file: &'a str,
        /// 文件名。
        name: &'a str,
    },
    /// 一段她说的话合成的语音（施工 I-250，核心 SD-1：工具结果 `sent` 里 `voice: true` 的那一段）：平台照自己的语音消息发（QQ 的
    /// 语音段、Telegram 的 `sendVoice`），不是文件。`file` 写成 `base64://…`，`media_type` 是音频的格式（`audio/mpeg`……），
    /// 文件名 `name`（照文件发的平台用）。她先指定了引用、@ 的（施工 I-315）带在 `lead` 里：语音自己带得了的平台（Telegram）带在
    /// 语音那一条上，带不了的（QQ 的语音只能单独发）语音发成了以后紧跟着补一条只有引用和 @ 的。
    Voice {
        /// 音频。
        file: &'a str,
        /// 格式。
        media_type: &'a str,
        /// 文件名。
        name: &'a str,
        /// 带的引用和 @。
        lead: &'a Lead,
    },
}

/// 取回来的一条消息（[`Link::message`]）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fetched {
    /// 是私聊里的。
    pub private: bool,
    /// 群里的：群号；读不出的是空的。
    pub group: Option<Id>,
    /// 发的人的号；读不出的是空的。
    pub user: Option<Id>,
    /// 发的人当时叫什么（群名片、昵称，施工 I-238：引用的那一条要写名字）；照原样，没洗，没有的是空的。
    pub name: Option<String>,
    /// 认出来的段。
    pub segments: Segments,
}

/// 平台说要取的那一样在哪（[`Link::fetch`]）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Located {
    /// 在哪，照先后试。
    pub sources: Vec<Source>,
    /// 平台说的文件名，去掉首尾空白不空的才有。
    pub name: Option<String>,
}

/// 一个群成员（[`Link::member`]、[`Link::members`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// 号。
    pub user: Id,
    /// 在群里叫什么：群名片，空白的取昵称；都没有的是空的。照原样，没洗。
    pub name: Option<String>,
    /// 群里的身份；没带、认不出的是空的。
    pub rank: Option<Rank>,
    /// 群头衔（施工 I-17，查群成员的工具带上），照原样；没有的、空白的是空的。
    pub title: Option<String>,
}

/// 机器人在的一个群（[`Link::groups`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// 群号。
    pub id: Id,
    /// 群名，照原样；没有的是空的。
    pub name: Option<String>,
    /// 多少人；没有的是空的。
    pub members: Option<u64>,
    /// 它的上一层的号（施工 I-308，同 [`Link::within`]：Discord 的频道在哪个服务器里）；没有上一层的是空的。
    pub within: Option<Id>,
    /// 它在上一层里归在哪一组（施工 I-321：Discord 的频道在哪个分类下面），照原样；没有的是空的。驱动照平台上的先后交。
    pub section: Option<String>,
}

/// 机器人的一个好友（[`Link::friends`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Friend {
    /// 号。
    pub id: Id,
    /// 昵称，照原样；没有的是空的。
    pub name: Option<String>,
}

/// 群文件的一层（施工 I-12，[`Link::group_files`]）：文件夹和文件，照平台给的先后。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroupFiles {
    /// 文件夹：（编号，名字，里面几个文件）。
    pub folders: Vec<(String, String, u64)>,
    /// 文件。
    pub files: Vec<GroupFile>,
}

/// 群里的一个文件（施工 I-12）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupFile {
    /// 平台给的编号：取的时候原样交回。
    pub id: String,
    /// 文件名，照原样。
    pub name: String,
    /// 多大（字节）；没有的是 0。
    pub size: u64,
    /// 谁传的；没有的是空的。
    pub uploader: Option<String>,
    /// 什么时候传的（Unix 秒，施工 I-328：她照它挑哪些该清）；平台没给的是空的。
    pub uploaded: Option<u64>,
}

/// 斜杠命令菜单的一项（施工 I-183 下上，[`Link::menu`]）：核心的 `command.catalog` 交的名字（不带 `/`）、照连接的语言写的一句说明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    /// 命令的名字，不带 `/`。
    pub name: String,
    /// 一句说明。
    pub summary: String,
}

/// 对端是哪个实现（施工 O-28：后台页的 `status`、状态文件说它）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Implementation {
    /// 实现的名字，例如 `NapCat.Onebot`。
    pub name: String,
    /// 实现的版本。
    pub version: String,
}

/// 一个机器人号的一条连接。
pub trait Link: Send + Sync + fmt::Debug {
    /// 把要发的放进写队列（照调的先后，出站队列要它），交回等回应的那一段。
    ///
    /// # Errors
    ///
    /// 连接已经断了：[`CallError::Closed`]。
    fn begin<'a>(&'a self, to: To, outgoing: Outgoing<'a>) -> Reply<'a, Pending>;

    /// 发出去，等到回应：发出去那一条的平台编号，没回编号的是空的。
    ///
    /// # Errors
    ///
    /// 同 [`Link::begin`]；等的时候断了、过了时、平台回了没成。
    fn send<'a>(&'a self, to: To, outgoing: Outgoing<'a>) -> Reply<'a, Option<String>> {
        Box::pin(async move { self.begin(to, outgoing).await?.await })
    }

    /// 撤回 `to` 那里编号是 `message` 的那一条（施工 O-25 上、O-31；I-82 带上聊天）。
    fn recall<'a>(&'a self, to: &'a To, message: &'a str) -> Reply<'a, ()> {
        let _ = (to, message);
        unsupported()
    }

    /// 在 `to` 那里显示一会儿「正在输入」（施工 I-313，设计 14 第 3.8 节）：她在回编号是 `message` 的那一条（平台照它找到是哪个
    /// 子区）。一次只管一小会儿（Discord 是 10 秒），宿主隔一阵续一次。平台没有这回事的不用写。
    fn typing<'a>(&'a self, to: &'a To, message: &'a str) -> Reply<'a, ()> {
        let _ = (to, message);
        unsupported()
    }

    /// 撤回 `to` 那里的几条 `messages`（施工 I-312）：交回每一条的结局，照给的先后。默认一条一条撤（[`Link::recall`]）；平台有
    /// 「一次删几条」的（Discord 的批量删）自己写，办不成的照旧一条一条来。
    fn recall_many<'a>(
        &'a self,
        to: &'a To,
        messages: &'a [String],
    ) -> Reply<'a, Vec<Result<(), CallError>>> {
        Box::pin(async move {
            let mut done = Vec::with_capacity(messages.len());
            for message in messages {
                done.push(self.recall(to, message).await);
            }
            Ok(done)
        })
    }

    /// 在群 `group` 里禁言号是 `user` 的人 `seconds` 秒，0 是解禁（施工 O-31）。
    fn mute<'a>(&'a self, group: &'a Id, user: &'a Id, seconds: u64) -> Reply<'a, ()> {
        let _ = (group, user, seconds);
        unsupported()
    }

    /// 把号是 `user` 的人移出群 `group`，`block` 的以后不收他的加群申请（施工 Q-2，群管理的踢人）。
    fn kick<'a>(&'a self, group: &'a Id, user: &'a Id, block: bool) -> Reply<'a, ()> {
        let _ = (group, user, block);
        unsupported()
    }

    /// 在 `to` 那里戳一戳号是 `user` 的人（施工 O-31）。
    fn poke<'a>(&'a self, to: To, user: &'a Id) -> Reply<'a, ()> {
        let _ = (to, user);
        unsupported()
    }

    /// 在 `to` 那里平台编号是 `message` 的那一条上贴（`on`）、摘表情 `emoji`（施工 O-25 下；I-82 带上聊天）。
    fn react<'a>(
        &'a self,
        to: &'a To,
        message: &'a str,
        emoji: &'a str,
        on: bool,
    ) -> Reply<'a, ()> {
        let _ = (to, message, emoji, on);
        unsupported()
    }

    /// 同意标记是 `flag` 的那次好友请求（施工 O-27）。
    fn befriend<'a>(&'a self, flag: &'a str) -> Reply<'a, ()> {
        let _ = flag;
        unsupported()
    }

    /// 处理标记是 `flag` 的那次加群申请（施工 Q-7，入群审批）：`approve` 的同意，不然拒绝，拒绝的理由 `reason` 给申请人看。
    fn join_request<'a>(&'a self, flag: &'a str, approve: bool, reason: &'a str) -> Reply<'a, ()> {
        let _ = (flag, approve, reason);
        unsupported()
    }

    /// 群 `group` 的群文件：`folder` 是哪个文件夹，空的是最外一层（施工 I-12）。
    fn group_files<'a>(&'a self, group: &'a Id, folder: Option<&'a str>) -> Reply<'a, GroupFiles> {
        let _ = (group, folder);
        unsupported()
    }

    /// 删掉群 `group` 里编号是 `file` 的群文件（施工 I-204）：她得是群主、管理员，或者文件是她传的。
    fn delete_group_file<'a>(&'a self, group: &'a Id, file: &'a str) -> Reply<'a, ()> {
        let _ = (group, file);
        unsupported()
    }

    /// 群 `group` 里编号是 `file` 的群文件的下载地址（施工 I-12）。
    fn group_file_url<'a>(&'a self, group: &'a Id, file: &'a str) -> Reply<'a, String> {
        let _ = (group, file);
        unsupported()
    }

    /// 和 `user` 的私聊里编号是 `file` 的文件的下载地址（施工 I-203：私聊里发来的文件原来取不下来）。
    fn private_file_url<'a>(&'a self, user: &'a Id, file: &'a str) -> Reply<'a, String> {
        let _ = (user, file);
        unsupported()
    }

    /// 取 `to` 那里平台编号是 `id` 的那一条消息（施工 O-33；I-82 带上聊天）。
    fn message<'a>(&'a self, to: &'a To, id: &'a str) -> Reply<'a, Fetched> {
        let _ = (to, id);
        unsupported()
    }

    /// 问平台照 `fetch` 取编号是 `id` 的那一样在哪，最多等 `wait`（施工 O-33：平台要先把东西下下来，等得比别的久）。
    fn fetch<'a>(&'a self, fetch: Fetch, id: &'a str, wait: Duration) -> Reply<'a, Located> {
        let _ = (fetch, id, wait);
        unsupported()
    }

    /// 取编号是 `id` 的合并转发里的消息（施工 O-34）：回了但读不出的是空的。
    fn forwarded<'a>(&'a self, id: &'a str) -> Reply<'a, Option<Vec<Node>>> {
        let _ = id;
        unsupported()
    }

    /// 群 `group` 的成员（施工 O-54）。
    fn members<'a>(&'a self, group: &'a Id) -> Reply<'a, Vec<Member>> {
        let _ = group;
        unsupported()
    }

    /// 群 `group` 里号是 `user` 的那个人（施工 O-22）。
    fn member<'a>(&'a self, group: &'a Id, user: &'a Id) -> Reply<'a, Member> {
        let _ = (group, user);
        unsupported()
    }

    /// 机器人在的群（施工 O-58 上），群名是平台上现在的；现取不到的照平台那头记着的答（施工 I-361）。
    fn groups(&self) -> Reply<'_, Vec<Group>> {
        unsupported()
    }

    /// 机器人的好友（施工 O-58 上）。
    fn friends(&self) -> Reply<'_, Vec<Friend>> {
        unsupported()
    }

    /// 群 `group` 的群名，照原样；回了没有的是空的（施工 O-32）。`fresh` 的要平台上现在的，取不到就是没成；不是的照平台那头记着的
    /// 答，可能是改名以前的（施工 I-361）。自己跟着平台的事件记群名的驱动不分这两样。
    fn group_name<'a>(&'a self, group: &'a Id, fresh: bool) -> Reply<'a, Option<String>> {
        let _ = (group, fresh);
        unsupported()
    }

    /// 机器人自己在平台上叫什么，照原样；回了没有的是空的（施工 I-6 中：页面的连接卡）。
    fn nickname(&self) -> Reply<'_, Option<String>> {
        unsupported()
    }

    /// `face` 的头像在哪（施工 I-82：平台各有各的取法，QQ 照地址模板）；回了没有的是空的。
    fn avatar<'a>(&'a self, face: &'a Face) -> Reply<'a, Option<Source>> {
        let _ = face;
        unsupported()
    }

    /// 把 Miyu 的斜杠命令登记成平台的命令菜单（施工 I-183 下上，项目主人 11-09：Telegram 私聊里打 `/` 列出命令）：只给主人们
    /// （`owners`，这个平台上的号）看，别人看不到。号连上时宿主交一次。平台没有命令菜单的不用写。
    fn menu<'a>(&'a self, owners: &'a [Id], items: &'a [MenuItem]) -> Reply<'a, ()> {
        let _ = (owners, items);
        unsupported()
    }

    /// 原样的一次调用（`chat.action`，施工 O-29）：平台回了的不管成没成都原样交回。
    ///
    /// # Errors
    ///
    /// 等不到、断了；不会是 [`CallError::Failed`]。
    fn raw<'a>(&'a self, action: &'a str, params: Value) -> Reply<'a, Value> {
        let _ = (action, params);
        unsupported()
    }

    /// 群 `group` 里收不收得全消息（施工 I-183 下中，设计 07 第八节：会话浮窗「概况」标题旁的小标签）：`{partial, topics}`，`partial` 是
    /// 收不全（Telegram：隐私模式开着、又不是管理员），`topics` 是话题群。驱动收消息时记下的，没记的、平台没有这回事的是空的。同步答，
    /// 不现去问平台。
    fn hearing(&self, group: &Id) -> Option<Value> {
        let _ = group;
        None
    }

    /// 群 `group` 在哪个上一层里（施工 I-309，设计 14 第 3.2 节：Discord 的频道在哪个服务器里，子区照它所属的频道）：宿主照它让
    /// 上一层的卡片管这个群（写着这个群自己的卡片盖过它）。同步答，照驱动自己记着的频道表，不现去问平台；没记的、平台没有上一层的
    /// 是空的（QQ、Telegram）。
    ///
    /// 驱动要保证：交给宿主的消息、通知，它所在的群的上一层在交出去以前已经记下（消息自己带着的，例如 Discord 的 `guild_id`，先记
    /// 再交），宿主判这一条时问得到；断线重连不清表。
    fn within(&self, group: &Id) -> Option<Id> {
        let _ = group;
        None
    }

    /// 对端是哪个实现：还没问到的是空的。
    fn implementation(&self) -> Option<Implementation>;

    /// 从驱动开的哪个端口连进来的（施工 I-81 下：一个连接一个端口，后台页照它认号是哪个连接的）。不开端口的驱动是空的。
    fn listen(&self) -> Option<u16> {
        None
    }

    /// 对端读得到本机的文件（施工 I-130）：传文件交本机路径给它读，不用把内容读进来。对端在别的机器上、不开端口的驱动是假。
    fn local_files(&self) -> bool {
        false
    }

    /// 关掉这条连接（同一个号连进来了新的，旧的被顶掉）：在等的都算失败。
    fn close(&self);
}

#[cfg(test)]
mod tests;

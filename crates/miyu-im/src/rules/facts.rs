//! 给她看的事实的模板（施工 O-25 下，`onebot.md` 第一条「退信」第 3 条、「场所规则和出厂数据」第 1、2 条；O-36 多「另一条线正在
//! 回」，「群里怎么叫她」第 7 条；O-46 多「文件没发出去」，「展示」第 4 条；O-49 多群会话 system 尾部的群名、群号，「群名」；O-50 多禁言、解禁，「禁言」；O-53 多冒充提醒，「冒充提醒」；O-56 多她先找人，「主动发消息」；O-58 上多附加提示词，「场所卡片」）：包文件夹的 `data/facts/` 里的两份（给模型看的字，登记在 `26-提示词.md` 第十节），桥起来
//! 时和别的出厂数据一起读，交内核的 [`Template::parse`] 查。没有系统那一份：给模型看的字随包走。
//!
//! 字段只认各自的那几个：多要了别的，填的时候换不出来，起来时就当打包的错（「施工时定的」第 129 条）。少要几个照收。

use std::path::Path;

use miyu_chat::{Problem, Source};
use miyu_client::protocol::Template;
use miyu_client::settings::problem::Code;

use super::{files, required};

/// 退信的模板在出厂目录里的位置；问题里的文件名也照它写。
const UNDELIVERED: &str = "facts/undelivered.txt";

/// 退信的模板认的字段：为什么、NapCat 说的原因、她那一段的开头（「退信」第 3 条）。
const UNDELIVERED_FIELDS: &[&str] = &["why", "detail", "text"];

/// 「另一条线正在回」的模板在出厂目录里的位置（施工 O-36）。
const ANOTHER_LINE: &str = "facts/another-line.txt";

/// 「另一条线正在回」认的字段：别的线在回的那一条、这条线回的那一条的平台编号（「群里怎么叫她」第 7 条「事实」）。
const ANOTHER_LINE_FIELDS: &[&str] = &["msgs"];

/// 违规预检的结论（施工 I-16，照旧版 `<qq-moderation-precheck>`）在出厂目录里的位置。
const PRECHECK: &str = "facts/precheck.txt";

/// 概率触发抽中、没过判官直接开的那一轮带的一句（设计 12，施工 I-197）在出厂目录里的位置。
const SAMPLED: &str = "facts/sampled.txt";

/// 会话的定时任务到点开的那一轮带的一块（设计 12，施工 I-198）：字段 `text` 是人写的要做什么。
const SCHEDULED_TASK: &str = "facts/scheduled-task.txt";

/// 别的会话里的她请这个群里的她办一件事开的那一轮带的一块（设计 15，施工 I-334）：字段 `from` 是从哪个会话来的，`request` 是请办的
/// 事，`text` 是同时写了的要说的话、`files` 是同时传到这里的文件（没有的写 `none`）。
const DELEGATED: &str = "facts/delegated.txt";

/// [`DELEGATED`] 认的字段。
const DELEGATED_FIELDS: &[&str] = &["from", "request", "text", "files"];

/// 时不时看一眼那一轮带的一句（设计 05，施工 I-89）在出厂目录里的位置：施工 I-243 起只有私聊那一轮还带（群里的换成 [`GLANCE_TAIL`]）。
const GLANCE: &str = "facts/glance.txt";

/// 看一眼时的额外提示词（施工 I-196，设计 12 第 2 条）的外壳：卡片上写了的，看一眼那一轮带；字段 `text` 是写的那段。
const GLANCE_NOTE: &str = "facts/glance-note.txt";

/// 会话的说话方式（施工 I-139、I-140）：卡片上写了的，群里每开一轮都带；字段 `text` 是卡片上写的那段。
const STYLE_NOTE: &str = "facts/style-note.txt";

/// 群里每开一轮接在这一轮请求最末尾的一句（施工 I-172，项目主人 11-07：她回放历史里自己的长回复会让她越说越长）：经核心
/// `session.respond` 的 `tail`（核心 RT-1），不进历史。没有字段。
const CONTEXT_STYLE: &str = "tail/context-style.txt";

/// 群里看一眼那一轮接在请求最末尾、说话方式那一句后面的一句（施工 I-243，项目主人 11-14 定：主群 135 次看一眼回放，比原来放在新消息
/// 前面的那一块少开口十几个点，会引用没人回的提问）：经核心 `session.respond` 的 `tail`，不进历史。没有字段。
const GLANCE_TAIL: &str = "tail/glance.txt";

/// [`STYLE_NOTE`] 认的字段。
const STYLE_NOTE_FIELDS: &[&str] = &["text"];

/// 违规预检认的字段：严重程度、判官的理由。
const PRECHECK_FIELDS: &[&str] = &["severity", "reason"];

/// 「文件没发出去」的模板在出厂目录里的位置（施工 O-46）。
const UNSHOWN: &str = "facts/unshown.txt";

/// 「文件没发出去」认的字段：为什么、NapCat 说的原因、文件名（「展示」第 4 条）。
const UNSHOWN_FIELDS: &[&str] = &["why", "detail", "name"];

/// 插件记的一句（施工 I-8 上，设计 01 第四节第 6 条）在出厂目录里的位置：插件经 `chat.note` 交种类和字，桥套上这个外壳。
const PLUGIN_NOTE: &str = "facts/plugin-note.txt";

/// 插件记的一句认的字段：种类（当标签名，桥查过写法）、字。
const PLUGIN_NOTE_FIELDS: &[&str] = &["kind", "text"];

/// 她被禁言了的事实（施工 O-50，「禁言」第 1 条）在出厂目录里的位置。
const MUTED: &str = "facts/muted.txt";

/// 禁言的事实认的字段：谁禁的、禁多久。
const MUTED_FIELDS: &[&str] = &["by", "duration"];

/// 她被解禁了的事实（施工 O-50，「禁言」第 1 条）在出厂目录里的位置。
const UNMUTED: &str = "facts/unmuted.txt";

/// 解禁的事实认的字段：怎么解的（`lifted`、`expired`）、谁解的。
const UNMUTED_FIELDS: &[&str] = &["why", "by"];

/// 她先找人的事实（施工 O-56，「主动发消息」）在出厂目录里的位置。
const REACHED: &str = "facts/reached.txt";

/// 她先找人的事实认的字段：她那句话的开头。
const REACHED_FIELDS: &[&str] = &["text"];

/// 冒充提醒的事实（施工 O-53，「冒充提醒」）在出厂目录里的位置。
const IMPOSTOR: &str = "facts/impostor.txt";

/// 冒充提醒认的字段：哪一条（平台编号）、借的是谁的名字。
const IMPOSTOR_FIELDS: &[&str] = &["msg", "name"];

/// 撤回提醒的事实（施工 I-353）在出厂目录里的位置。
const RECALLED: &str = "facts/recalled.txt";

/// 撤回提醒认的字段：谁发的、正文的开头。
const RECALLED_FIELDS: &[&str] = &["who", "text"];

/// 群名、群号那一段（施工 O-49，放在群会话的 system 尾部）在出厂目录里的位置。
const GROUP: &str = "system/group.txt";

/// 群名、群号那一段认的字段（「群名」第 2 条）；哪个平台（施工 I-188，驱动给的叫法）。
const GROUP_FIELDS: &[&str] = &["platform", "name", "id"];

/// 私聊的对方那一段（施工 I-246，放在私聊会话的 system 尾部，同 [`GROUP`]）在出厂目录里的位置。
const PRIVATE: &str = "system/private.txt";

/// 场所会话 system 尾部的附加提示词（施工 O-58 上，「场所卡片」）。
const NOTE: &str = "system/note.txt";

/// 附加提示词认的字段：卡片里写的原文。
const NOTE_FIELDS: &[&str] = &["text"];

/// 查过的几份模板。
#[derive(Debug)]
pub(super) struct Facts {
    /// 退信（施工 O-25 下）。
    pub(super) undelivered: Template,
    /// 另一条线正在回（施工 O-36）。
    pub(super) another_line: Template,
    /// 她给人看的文件没发出去（施工 O-46）。
    pub(super) unshown: Template,
    /// 群名、群号（施工 O-49）。
    pub(super) group: Template,
    /// 私聊的对方（施工 I-246）。
    pub(super) private: Template,
    /// 附加提示词（施工 O-58 上）。
    pub(super) note: Template,
    /// 她被禁言了（施工 O-50）。
    pub(super) muted: Template,
    /// 她被解禁了（施工 O-50）。
    pub(super) unmuted: Template,
    /// 有人借了名字（施工 O-53）。
    pub(super) impostor: Template,
    /// 撤回提醒（施工 I-353）。
    pub(super) recalled: Template,
    /// 插件记的一句（施工 I-8 上）。
    pub(super) plugin_note: Template,
    /// 她先找了这个场所的人（施工 O-56）。
    pub(super) reached: Template,
    /// 违规预检（施工 I-16）。
    pub(super) precheck: Template,
    /// 概率触发（施工 I-197）。
    pub(super) sampled: Template,
    /// 会话的定时任务（施工 I-198）。
    pub(super) scheduled_task: Template,
    /// 别的会话里的她请办的事（施工 I-334）。
    pub(super) delegated: Template,
    /// 时不时看一眼（施工 I-89）。
    pub(super) glance: Template,
    /// 看一眼时的额外提示词（施工 I-196）。
    pub(super) glance_note: Template,
    /// 会话的说话方式（施工 I-140）。
    pub(super) style_note: Template,
    /// 接在每一轮最末尾的一句（施工 I-172）。
    pub(super) context_style: Template,
    /// 群里看一眼那一轮接在最末尾的一句（施工 I-243）。
    pub(super) glance_tail: Template,
}

/// 读出厂目录 `dir`（包文件夹的 `data/`）里的几份模板，查过交回。问题照退信、另一条线的先后记；有问题的交回空的。
pub(super) fn load(dir: &Path, problems: &mut Vec<Problem>) -> Option<Facts> {
    let undelivered = template(dir, UNDELIVERED, UNDELIVERED_FIELDS, problems);
    let another_line = template(dir, ANOTHER_LINE, ANOTHER_LINE_FIELDS, problems);
    let unshown = template(dir, UNSHOWN, UNSHOWN_FIELDS, problems);
    let group = template(dir, GROUP, GROUP_FIELDS, problems);
    let private = template(dir, PRIVATE, GROUP_FIELDS, problems);
    let note = template(dir, NOTE, NOTE_FIELDS, problems);
    let muted = template(dir, MUTED, MUTED_FIELDS, problems);
    let unmuted = template(dir, UNMUTED, UNMUTED_FIELDS, problems);
    let impostor = template(dir, IMPOSTOR, IMPOSTOR_FIELDS, problems);
    let recalled = template(dir, RECALLED, RECALLED_FIELDS, problems);
    let plugin_note = template(dir, PLUGIN_NOTE, PLUGIN_NOTE_FIELDS, problems);
    let reached = template(dir, REACHED, REACHED_FIELDS, problems);
    let precheck = template(dir, PRECHECK, PRECHECK_FIELDS, problems);
    let sampled = template(dir, SAMPLED, &[], problems);
    let scheduled_task = template(dir, SCHEDULED_TASK, STYLE_NOTE_FIELDS, problems);
    let delegated = template(dir, DELEGATED, DELEGATED_FIELDS, problems);
    let glance = template(dir, GLANCE, &[], problems);
    let glance_note = template(dir, GLANCE_NOTE, STYLE_NOTE_FIELDS, problems);
    let style_note = template(dir, STYLE_NOTE, STYLE_NOTE_FIELDS, problems);
    let context_style = template(dir, CONTEXT_STYLE, &[], problems);
    let glance_tail = template(dir, GLANCE_TAIL, &[], problems);
    Some(Facts {
        undelivered: undelivered?,
        another_line: another_line?,
        unshown: unshown?,
        group: group?,
        private: private?,
        note: note?,
        muted: muted?,
        unmuted: unmuted?,
        impostor: impostor?,
        recalled: recalled?,
        plugin_note: plugin_note?,
        reached: reached?,
        precheck: precheck?,
        sampled: sampled?,
        scheduled_task: scheduled_task?,
        delegated: delegated?,
        glance: glance?,
        glance_note: glance_note?,
        style_note: style_note?,
        context_style: context_style?,
        glance_tail: glance_tail?,
    })
}

/// 读出厂目录 `dir` 里的模板 `name`，查过交回。不在、读不成的记一条问题；写坏了、要了 `fields` 以外的字段的记一条 `bad_format`，
/// 原话说错在哪。有问题的交回空的。
fn template(
    dir: &Path,
    name: &str,
    fields: &[&str],
    problems: &mut Vec<Problem>,
) -> Option<Template> {
    let text = required(&dir.join(name), name, problems)?;
    let checked = Template::parse(&text)
        .map_err(|error| error.to_string())
        .and_then(|template| {
            match template
                .fields()
                .iter()
                .find(|field| !fields.contains(field))
            {
                Some(field) => Err(format!("unknown field {{{field}}}: only {fields:?}")),
                None => Ok(template),
            }
        });
    match checked {
        Ok(template) => Some(template),
        Err(why) => {
            problems.push(files::whole(
                Code::BadFormat,
                Source::Factory,
                name,
                Some(why),
            ));
            None
        }
    }
}

/// 给她看的事实的几份模板：出厂的，跑着不再读（从 `rules.rs` 挪过来，施工 I-7 中一：那一份到了行数的上限）。
impl super::Venues {
    /// 退信的模板（施工 O-25 下）：出厂的，跑着不再读。
    pub fn undelivered(&self) -> &Template {
        &self.factory.facts.undelivered
    }

    /// 「另一条线正在回」的模板（施工 O-36）：出厂的，跑着不再读。
    pub fn another_line(&self) -> &Template {
        &self.factory.facts.another_line
    }

    /// 违规预检的结论（施工 I-16）：出厂的，跑着不再读。
    pub fn precheck(&self) -> &Template {
        &self.factory.facts.precheck
    }

    /// 概率触发抽中直接开的那一轮带的一句（施工 I-197）：出厂的，跑着不再读。
    pub fn sampled(&self) -> &Template {
        &self.factory.facts.sampled
    }

    /// 别的会话里的她请办的事开的那一轮带的一块（施工 I-334）：出厂的，跑着不再读。
    pub fn delegated(&self) -> &Template {
        &self.factory.facts.delegated
    }

    /// 会话的定时任务到点开的那一轮带的一块（施工 I-198）：出厂的，跑着不再读。
    pub fn scheduled_task(&self) -> &Template {
        &self.factory.facts.scheduled_task
    }

    /// 时不时看一眼那一轮带的一句（施工 I-89）：出厂的，跑着不再读。
    pub fn glance(&self) -> &Template {
        &self.factory.facts.glance
    }

    /// 看一眼时的额外提示词的外壳（施工 I-196）：出厂的，跑着不再读。
    pub fn glance_note(&self) -> &Template {
        &self.factory.facts.glance_note
    }

    /// 会话的说话方式的外壳（施工 I-140）：出厂的，跑着不再读。
    pub fn style_note(&self) -> &Template {
        &self.factory.facts.style_note
    }

    /// 群里每开一轮接在最末尾的一句（施工 I-172）：出厂的，跑着不再读。
    pub fn context_style(&self) -> &Template {
        &self.factory.facts.context_style
    }

    /// 群里看一眼那一轮接在最末尾的一句（施工 I-243）：出厂的，跑着不再读。
    pub fn glance_tail(&self) -> &Template {
        &self.factory.facts.glance_tail
    }

    /// 「文件没发出去」的模板（施工 O-46）：出厂的，跑着不再读。
    pub fn unshown(&self) -> &Template {
        &self.factory.facts.unshown
    }

    /// 她被禁言了的事实的模板（施工 O-50）：出厂的，跑着不再读。
    pub fn muted_fact(&self) -> &Template {
        &self.factory.facts.muted
    }

    /// 她被解禁了的事实的模板（施工 O-50）：出厂的，跑着不再读。
    pub fn unmuted_fact(&self) -> &Template {
        &self.factory.facts.unmuted
    }

    /// 她先找人的事实的模板（施工 O-56）：出厂的，跑着不再读。
    pub fn reached_fact(&self) -> &Template {
        &self.factory.facts.reached
    }

    /// 插件记的一句的外壳（施工 I-8 上）：出厂的，跑着不再读。
    pub fn plugin_note(&self) -> &Template {
        &self.factory.facts.plugin_note
    }

    /// 冒充提醒的事实的模板（施工 O-53）：出厂的，跑着不再读。
    pub fn impostor_fact(&self) -> &Template {
        &self.factory.facts.impostor
    }

    /// 撤回提醒的模板（施工 I-353）：出厂的，跑着不再读。
    pub fn recalled_fact(&self) -> &Template {
        &self.factory.facts.recalled
    }

    /// 附加提示词那一段的模板（施工 O-58 上）：出厂的，跑着不再读。
    pub fn note(&self) -> &Template {
        &self.factory.facts.note
    }

    /// 群名、群号那一段的模板（施工 O-49）：出厂的，跑着不再读。
    pub fn group_title(&self) -> &Template {
        &self.factory.facts.group
    }

    /// 私聊的对方那一段的模板（施工 I-246）：出厂的，跑着不再读。
    pub fn private_title(&self) -> &Template {
        &self.factory.facts.private
    }
}

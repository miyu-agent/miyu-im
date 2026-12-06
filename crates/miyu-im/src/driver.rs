//! 宿主和驱动之间（施工 I-2 下，设计 01 第三节）：驱动是一个平台的接法（OneBot 的反向 WebSocket……）。宿主照驱动报的名字把
//! 它的配置项挑出来交给它（施工 I-3），叫它起来（[`Driver::start`]）；它从 [`Gate`] 拿宿主给的几样：它的配置、连着的号登记在哪、
//! 认出来的事交给谁、桥自己的数、说给人听的、状态报给谁、平台事件交给挂接点。宿主不依赖驱动，驱动只经这里碰宿主。

mod proxy;

pub use proxy::Proxy;

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Map, Value};
use tokio::sync::{mpsc, watch};

use crate::changed::Changed;
use crate::chat::{Bots, Cap, Event, Id, Platform, Replier, To};
use crate::core::hooks::Hooks;
use crate::current::Current;
use crate::plugins::Builtin;
use crate::serve::{Failure, Notice};
use crate::toolset::Answers;
use crate::tuning::Tuning;

/// 驱动起来以后跑着的那一段：接连接、配置变了自己换，桥停下时随宿主的任务组一起放下。
pub type Running = Pin<Box<dyn Future<Output = ()> + Send>>;

/// 起来的结局（[`Driver::start`]）。
pub type Started = Pin<Box<dyn Future<Output = Result<Running, Failure>> + Send>>;

/// 查一个令牌的结局（[`Driver::probe`]）：查到的机器人（`bot`、`name`，有的带 `username`、`privacy`），或者原因码。
pub type Probing = Pin<Box<dyn Future<Output = Result<Value, String>> + Send>>;

/// 令牌表（施工 I-183 下中，设计 07 第八节）：一个连接一个令牌（密钥），连接照令牌查出的机器人号认、不开端口（Telegram）。没有令牌表的
/// 驱动照端口表（OneBot：`hosts`、`ports`、`tokens`，`site/connections.rs`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenTable {
    /// 令牌那一列的配置项名字（一列密钥的引用）。
    pub tokens: &'static str,
    /// 另外几列：（配置项名字，页面交的参数名，没交时写的值），例如（`proxies`，`proxy`，`env`）。值是字；核心的一列字不收空字，没交的写
    /// 第三格。
    pub columns: &'static [(&'static str, &'static str, &'static str)],
}

/// 能贴的一个表情（施工 I-7 中三下二：会话浮窗「确认主动回复后贴表情」旁边选哪个，列表由驱动给）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reaction {
    /// 编号：贴的时候交给平台的，规则 `reaction` 也写它。
    pub id: &'static str,
    /// 平台自己的叫法。
    pub name: &'static str,
    /// 画得出来的那个字（Unicode 表情）；平台自带的图标没有。
    pub glyph: Option<&'static str>,
}

/// 一个平台的接法。
pub trait Driver: Send + Sync {
    /// 平台：场所、平台上的人、命令编号照它的名字拼。
    fn platform(&self) -> Platform;

    /// 这个平台做得到的几样（施工 I-8 上）：宿主照它算插件在这个平台上能不能用。
    fn caps(&self) -> &'static [Cap];

    /// 驱动自己的配置项：清单 `[settings]` 里的名字（施工 I-3）。宿主照它挑出这几键交给驱动（[`Gate::config`]），别的键不给。
    fn settings(&self) -> &'static [&'static str];

    /// [`Driver::settings`] 里哪几项是密钥（施工 I-6 中）：页面存它们时先存成核心的密钥（`im-<平台>-<名字>`），配置里写引用。
    fn secrets(&self) -> &'static [&'static str] {
        &[]
    }

    /// 能贴的表情（施工 I-7 中三下二）：空的是这个平台不支持贴表情，页面上不出那一格。
    fn reactions(&self) -> &'static [Reaction] {
        &[]
    }

    /// 出厂贴的那一个（施工 I-185 下上：判过要回的那一条上贴的）：空的照 `bridge.json` 的 `reaction_emoji`（QQ 的表情编号）。
    /// 编号的写法各平台不一样，别的平台要自己给。
    fn reaction(&self) -> Option<&'static str> {
        None
    }

    /// 驱动给 AI 的工具（施工 T-1，[`crate::toolset::ToolSet`]；2026-10-20 项目主人定：平台的工具在驱动里，im 不提供工具）：照
    /// `bridge.json` 的参数 `tuning` 造一套；没有的是空的。
    fn toolset(&self, tuning: &Tuning) -> Option<Arc<dyn crate::toolset::ToolSet>> {
        let _ = tuning;
        None
    }

    /// 驱动自己带的 im 插件（施工 I-10 上，[`Builtin`]）：照样是插件（声明、场所开关、插件页），卸不掉；OneBot 带识人术。
    fn builtins(&self) -> Vec<Arc<dyn Builtin>> {
        Vec::new()
    }

    /// 令牌表（施工 I-183 下中）：有的照它新建、改、删连接；没有的（默认）照端口表。
    fn token_table(&self) -> Option<TokenTable> {
        None
    }

    /// 查一个令牌（施工 I-183 下中：新建连接、连接设置里「重新检查」）：`params` 是页面交的（新的令牌和另外几列，照
    /// [`TokenTable::columns`] 的参数名），或者连接表里第几个（`index`，照驱动最新的配置 `config` 取那一个的令牌）。没有令牌表的不用写。
    fn probe(&self, params: Value, config: Map<String, Value>) -> Probing {
        let _ = (params, config);
        Box::pin(async { Err("unsupported".to_string()) })
    }

    /// 照 [`Gate::config`] 起来（OneBot：开好端口、说听上了），交回跑着的那一段。起不来的（端口被占、听不了、配置里缺必须的
    /// 那一项）交回 [`Failure`]。
    fn start(&self, gate: Arc<Gate>) -> Started;
}

/// 驱动报的状态（施工 I-3）：后台页的 `status`、状态文件照原样并进去（OneBot 的 `listen`、`token`）。
#[derive(Debug, Default)]
pub(crate) struct Reported(Mutex<Map<String, Value>>);

impl Reported {
    /// 最新报的。
    pub(crate) fn get(&self) -> Map<String, Value> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// 换成 `fields`。
    fn set(&self, fields: Map<String, Value>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = fields;
    }
}

/// 宿主给一个驱动的，它的各个连接共用（施工 I-70 中上：一个驱动一个，平台、连着的号、报的状态、状态目录、模板各是各的；交给
/// 跟核心的那一头的通道、说给人听的、叫状态文件再写的几个共用一份）。
pub struct Gate {
    /// 桥手里最新的配置：驱动的那几项在这里（和后台页的方法共用，核心推来新的就换上，施工 O-20、I-3）。
    current: Arc<Current>,
    /// 驱动报的状态。
    reported: Arc<Reported>,
    /// 认哪几个路径、调用等多久、写队列多长（`bridge.json`）。
    tuning: Tuning,
    /// 这个驱动的平台（施工 I-70 上）：交来的事、平台事件盖上它，宿主照它认是哪个平台的。
    platform: Platform,
    /// 连着的号。
    bots: Arc<Bots>,
    /// 认出来的事带上平台交给跟核心的那一头（`core/route.rs`）。
    inbound: mpsc::Sender<(Platform, Event)>,
    /// 连上、断开各说一行（「样子」）。
    tell: Arc<dyn Fn(Notice) + Send + Sync>,
    /// 连上、断开、认出号、问到是哪个实现时叫一声：状态文件照这一刻再写（施工 O-18）。
    changed: Arc<Changed>,
    /// 挂接点（施工 O-43 上）：平台的通知、请求原样交给挂在 `chat.hook.event` 的包。
    hooks: Arc<Hooks>,
    /// 驱动自己的状态目录（施工 Q-3，同 `toolset::Call::store`）。
    store: PathBuf,
    /// 驱动给场所会话记事实的模板（施工 Q-3，`ToolSet::facts`）、问模型的提示词模板（施工 Q-7，`ToolSet::prompts`）；没有工具套的
    /// 是空的。
    texts: Option<Texts>,
}

/// 驱动报的事实模板、提示词模板（[`Gate`]）。
type Texts = (Arc<Answers>, Arc<Answers>);

impl Gate {
    /// 拼一份：几样都是 `serve` 起来时备好的。
    pub(crate) fn new(
        (current, reported, tuning): (Arc<Current>, Arc<Reported>, Tuning),
        (platform, bots): (Platform, Arc<Bots>),
        inbound: mpsc::Sender<(Platform, Event)>,
        tell: Arc<dyn Fn(Notice) + Send + Sync>,
        changed: Arc<Changed>,
        (hooks, store, texts): (Arc<Hooks>, PathBuf, Option<Texts>),
    ) -> Gate {
        Gate {
            current,
            reported,
            tuning,
            platform,
            bots,
            inbound,
            tell,
            changed,
            hooks,
            store,
            texts,
        }
    }

    /// 桥自己的数。
    pub fn tuning(&self) -> &Tuning {
        &self.tuning
    }

    /// 连着的号。
    pub fn bots(&self) -> &Bots {
        &self.bots
    }

    /// 驱动的配置项（[`Driver::settings`]，在这个驱动的平台名那一组）最新的值，照名字：没交的、`null` 的已经照清单的默认值补上，
    /// 默认值也没有的不放。拿着的随时读到最新的，核心推来这个平台的新的才收到通知（施工 I-70 中上：别的驱动的变了不通知）。
    pub fn config(&self) -> watch::Receiver<Map<String, Value>> {
        self.current.driver(self.platform)
    }

    /// 驱动的配置项 `name` 清单里的默认值（这个驱动的平台名那一组）：推来的值读不懂时照它（施工 I-3）。没写默认值的是空的。
    pub fn default(&self, name: &str) -> Option<Value> {
        self.current.driver_default(self.platform, name)
    }

    /// 报状态：后台页的 `status`、状态文件里驱动的那几格换成 `fields`，状态文件照这一刻再写。
    pub fn report(&self, fields: Map<String, Value>) {
        self.reported.set(fields);
        self.changed();
    }

    /// 认出来的一件事盖上这个驱动的平台（施工 I-70 上）交给跟核心的那一头；那一头不收了（桥在停）交回假。
    pub async fn inbound(&self, event: Event) -> bool {
        self.inbound.send((self.platform, event)).await.is_ok()
    }

    /// 说给人听的一句。
    pub fn tell(&self, notice: Notice) {
        (self.tell)(notice);
    }

    /// 状态变了：状态文件照这一刻再写。
    pub fn changed(&self) {
        self.changed.notify();
    }

    /// 机器人号 `bot` 收到的一件平台事件 `event` 原样交给挂在 `chat.hook.event` 的包，不等；`to` 是驱动认出的场所（施工 I-8 上：
    /// 只问在那个场所开着的插件），认不出的是空的。带上这个驱动的平台（施工 I-70 上）。
    pub fn event(&self, bot: Id, to: Option<To>, event: &Value) {
        self.hooks.event(self.platform, bot, to, event);
    }

    /// 驱动自己的状态目录（施工 Q-3）：im 的状态目录下照平台的名字。
    pub fn store(&self) -> &Path {
        &self.store
    }

    /// 驱动带的插件 `id` 在机器人号 `bot` 收发的场所 `to` 开着没有（施工 Q-3：总开关、场所开关，同 `toolset::Call::plugins`；施工
    /// I-81 中：场所开关照那个号的卡片）。
    pub fn active(&self, id: &str, bot: &Id, to: To) -> bool {
        self.hooks
            .active(self.platform, Some(bot), to)
            .contains(&id)
    }

    /// 驱动带的插件给场所 `to` 记一句（施工 Q-3）：模板 `name`（`ToolSet::facts` 里的）字段照 `fields` 换、去掉首尾空白，种类是 `kind`，交给跟
    /// 核心的那一头套上外壳记进那个场所的主会话（机器人号 `bot` 收进的）。那一头不收了（桥在停）交回假。
    ///
    /// # Panics
    ///
    /// `name` 不是 `ToolSet::facts` 里的、少了它要的字段：是 bug。
    pub async fn note(
        &self,
        (bot, to): (Id, To),
        kind: &'static str,
        name: &str,
        fields: &[(&str, &str)],
    ) -> bool {
        let (facts, _) = self.texts.as_ref().expect("驱动报了事实的模板");
        let text = facts.text(name, fields).trim().to_string();
        self.inbound(Event::Noted {
            bot,
            to,
            kind,
            text,
        })
        .await
    }

    /// 驱动带的插件的提示词模板 `name`（`ToolSet::prompts` 里的）字段照 `fields` 换（施工 Q-7）。
    ///
    /// # Panics
    ///
    /// `name` 不是 `ToolSet::prompts` 里的、少了它要的字段：是 bug。
    pub fn prompt(&self, name: &str, fields: &[(&str, &str)]) -> String {
        let (_, prompts) = self.texts.as_ref().expect("驱动报了提示词模板");
        prompts.text(name, fields)
    }

    /// 请 im 替驱动带的插件问一次模型（施工 Q-7）：场所 `to`，`model.call` 的参数 `request`（`model` 由 im 照那个场所的判断模型
    /// 填）。交回模型回的字。
    ///
    /// # Errors
    ///
    /// 核心拒了的交回它的原因（`no_model` 这类），桥在停的是 `stopping`。
    pub async fn ask(&self, to: To, request: Value) -> Result<String, String> {
        let (reply, answered) = Replier::pair();
        if !self.inbound(Event::Asked { to, request, reply }).await {
            return Err("stopping".to_string());
        }
        answered
            .await
            .unwrap_or_else(|_| Err("stopping".to_string()))
    }
}

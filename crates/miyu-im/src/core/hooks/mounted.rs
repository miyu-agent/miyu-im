//! 一个驱动交给挂接点的（施工 I-70 中上，从 `hooks.rs` 挪出来，施工 I-309）。

use std::sync::Arc;

use serde_json::{Map, Value};
use tokio::sync::watch;

use crate::chat::{Bots, Cap, Id, Platform, To};
use crate::plugins::Builtin;

/// 一个驱动交给挂接点的（[`super::Hooks::new`]）：插件在它的平台上的场所里能不能用照它的能力表算（施工 I-8 上），它带的
/// 插件（施工 I-10 上，`builtins`）的开关、设置照它这一刻的配置。
pub(crate) struct Mounted {
    /// 驱动的平台。
    pub(crate) platform: Platform,
    /// 驱动的能力表。
    pub(crate) caps: &'static [Cap],
    /// 驱动带的插件。
    pub(crate) builtins: Vec<Arc<dyn Builtin>>,
    /// 驱动这一刻的配置（`Current::driver`）。
    pub(crate) config: watch::Receiver<Map<String, Value>>,
    /// 驱动连着的号（施工 I-309：和驱动的 `Gate`、跟核心的那一头是同一份），群的上一层照它问（[`Mounted::upper`]）。
    pub(crate) bots: Arc<Bots>,
}

impl Mounted {
    /// 号 `bot` 收发的群 `to` 在哪个上一层里（施工 I-309，`Link::within`）：场所开关照上一层的卡片。私聊、不知道是哪个号的、号没
    /// 连着的、驱动答没有的是空的。
    pub(crate) fn upper(&self, bot: Option<&Id>, to: Option<&To>) -> Option<Id> {
        let (Some(bot), Some(To::Group(group))) = (bot, to) else {
            return None;
        };
        self.bots.get(bot)?.within(group)
    }
}

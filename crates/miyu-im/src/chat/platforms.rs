//! 挂着的几个平台和各自连着的号（施工 I-70 上，设计 07 第 4.3 节，`onebot.md` 第一条「在哪」）：一个 im 要同时挂几个驱动，
//! 宿主拼场所、认命令编号、找号都先认是哪个平台。有先后：第一个是第一个驱动的平台（[`Platforms::first`]，I-70 中下认旧数据用）。
//!
//! 找号不跨平台：指定的号不在时只退回同一个平台连着的号（[`Platforms::sender`]）。给别的包调的方法、工具只给一个号的，平台照
//! [`Platforms::ours`] 认（`extending.md`「调接入通讯平台的方法」）。

use std::sync::Arc;

use miyu_chat::{Venue, VenueKind};
use serde_json::Value;

use super::{Bots, Cap, Id, Link, Platform};

/// 挂着的几个平台，照先后；每个带它连着的号、驱动报的能力表（施工 I-82：宿主调以前照它先查）。
#[derive(Debug, Clone, Default)]
pub struct Platforms(Vec<(Platform, Arc<Bots>, &'static [Cap])>);

/// [`Platforms::ours`] 不收的为什么。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unclaimed {
    /// 写了别的平台（不是挂着的）。
    Other,
    /// 没写 `platform`、用着的又不止一个平台：调的一方答 `bad_params`，说缺 `platform`。
    Missing,
}

impl Unclaimed {
    /// 运行日志里写的为什么：写了别的平台的是 `another_platform`，挂了几个平台又没写的是 `platform_missing`。
    pub fn name(self) -> &'static str {
        match self {
            Unclaimed::Other => "another_platform",
            Unclaimed::Missing => "platform_missing",
        }
    }
}

impl Platforms {
    /// 照先后的几个平台、各自连着的号和能力表。
    pub fn new(platforms: Vec<(Platform, Arc<Bots>, &'static [Cap])>) -> Platforms {
        Platforms(platforms)
    }

    /// 挂着的平台，照先后。
    pub fn iter(&self) -> impl Iterator<Item = Platform> + '_ {
        self.0.iter().map(|(platform, _, _)| *platform)
    }

    /// 名字是 `name` 的平台；没挂的是空的。
    pub fn named(&self, name: &str) -> Option<Platform> {
        self.iter().find(|platform| platform.name() == name)
    }

    /// 场所 `venue` 是哪个平台的：照编号的第一段；没挂的是空的。
    pub fn of_venue(&self, venue: &Venue) -> Option<Platform> {
        self.named(venue.platform())
    }

    /// 用着的平台（[`Platforms::ours`]）：这一回起来以后连上过号的（连着的、断开了的都算），照先后。
    pub fn used(&self) -> Vec<Platform> {
        self.0
            .iter()
            .filter(|(_, bots, _)| !bots.all().is_empty() || !bots.gone().is_empty())
            .map(|(platform, _, _)| *platform)
            .collect()
    }

    /// 第一个驱动的平台：一个都没挂的是空的。
    pub fn first(&self) -> Option<Platform> {
        self.iter().next()
    }

    /// 平台 `platform` 连着的号。没挂的平台交一份空的（一个号都没连着）：找号的照「没连着」办，不会拿到别的平台的号。
    pub fn bots(&self, platform: Platform) -> Arc<Bots> {
        self.0
            .iter()
            .find(|(one, _, _)| *one == platform)
            .map_or_else(Arc::default, |(_, bots, _)| Arc::clone(bots))
    }

    /// 平台 `platform` 做不做得到 `cap`（施工 I-82）：没挂的平台什么都做不到。
    pub fn can(&self, platform: Platform, cap: Cap) -> bool {
        self.0
            .iter()
            .any(|(one, _, caps)| *one == platform && caps.contains(&cap))
    }

    /// 平台 `platform` 上号 `bot` 现在的连接。
    pub fn link(&self, platform: Platform, bot: &Id) -> Option<Arc<dyn Link>> {
        self.bots(platform).get(bot)
    }

    /// 场所 `venue` 带上它的上一层（施工 I-309，设计 14 第 3.2 节：Discord 的频道在哪个服务器里），套规则、看名单以前用：照收发它的
    /// 那个号的连接问（[`Link::within`]，驱动同步答自己记着的）。私聊、没带机器人号的、没挂的平台、号没连着的、驱动答没有的照原样。
    pub fn placed(&self, venue: &Venue) -> Venue {
        let upper = (venue.kind() == VenueKind::Group)
            .then(|| {
                let platform = self.named(venue.platform())?;
                let link = self.link(platform, &Id::new(venue.bot()?)?)?;
                link.within(&Id::new(venue.number())?)
            })
            .flatten();
        upper
            .and_then(|upper| venue.clone().within(upper.as_str()).ok())
            .unwrap_or_else(|| venue.clone())
    }

    /// 在平台 `platform` 上经哪个号发：`bot` 写了、连着的照它；不然退回这个平台连着的号里最小的那一个，不跨平台（施工 I-70 上）。
    /// 这个平台一个号都没连着的是空的。
    pub fn sender(&self, platform: Platform, bot: Option<Id>) -> Option<Id> {
        self.bots(platform).pick(bot)
    }

    /// 给别的包调的方法、工具的参数 `args` 是冲哪个平台来的（施工 I-1、I-70 上「定了的」第 1 条）：写了 `platform` 的照写的，不是
    /// 挂着的不收；没写、写 `null` 的，只用着一个平台时算它，用着几个时不收。
    ///
    /// 「用着」是这一回起来以后连上过号的平台（连着的、断开了还在重连的，[`Platforms::used`]；施工 I-183 中上）：程序里编着
    /// Telegram 的驱动，只用 QQ 的人没写 `platform` 的老插件照旧算 QQ。一个号都还没连上过的照第一个驱动的平台，同只挂一个平台时。
    ///
    /// # Errors
    ///
    /// 写了别的平台的交 [`Unclaimed::Other`]；没写、用着的又不止一个平台的交 [`Unclaimed::Missing`]。
    pub fn ours(&self, args: &Value) -> Result<Platform, Unclaimed> {
        match args.get("platform") {
            None | Some(Value::Null) => match self.used().as_slice() {
                [only] => Ok(*only),
                [] => self.first().ok_or(Unclaimed::Missing),
                _ => Err(Unclaimed::Missing),
            },
            Some(name) => name
                .as_str()
                .and_then(|name| self.named(name))
                .ok_or(Unclaimed::Other),
        }
    }
}

#[cfg(test)]
mod tests;

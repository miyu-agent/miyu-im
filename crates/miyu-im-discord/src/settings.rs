//! Discord 驱动自己的配置项（施工 I-306，设计 14 第 3.1 节、第四节）：宿主照 [`NAMES`] 挑出 `im.dc.` 那一组交过来。
//!
//! - 连接表：同 Telegram 的两个藏起来的列表 `tokens`（密钥的引用，核心交配置时换成真值）、`proxies`（字，[`Proxy::parse`]），第几项是
//!   第几个连接；照 `tokens` 算几个连接。令牌是空的、不是字的那一项照旧算一个连接（报「没有令牌」），不连。同一个令牌写了两次的只认
//!   第一个（一个令牌两处报到，会话互相顶）。
//! - `api`：REST 的地址，藏起来，出厂 [`OFFICIAL`]；测试指本机的假服务器。
//! - `gateway`：Gateway 的地址，藏起来，出厂是空的（照 `GET /gateway/bot` 问）；测试指本机的假服务器。

use serde_json::{Map, Value};

use miyu_client::settings::Secret;
use miyu_im::driver::Proxy;

/// 连接表的令牌那一列。
const TOKENS: &str = "tokens";

/// 连接表的代理那一列。
const PROXIES: &str = "proxies";

/// REST 的地址。
const API: &str = "api";

/// Gateway 的地址。
const GATEWAY: &str = "gateway";

/// 出厂的 REST 地址（API v10）：清单里没写默认值、读不出的照它。
pub const OFFICIAL: &str = "https://discord.com/api/v10";

/// 驱动的配置项：清单里的名字（`Driver::settings`）。
pub const NAMES: &[&str] = &[TOKENS, PROXIES, API, GATEWAY];

/// 其中是密钥的（`Driver::secrets`）。
pub const SECRETS: &[&str] = &[TOKENS];

/// 一个连接。`Debug` 只印 `Secret(…)`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// 第几个（从 0 数）：页面照它认是连接表里的哪一项。
    pub index: usize,
    /// 机器人的令牌；没写、取不到的是空的。
    pub token: Option<Secret>,
    /// 代理。
    pub proxy: Proxy,
}

/// 连到哪：REST 的地址、写死的 Gateway 地址（空的照 REST 问）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoints {
    /// REST 的地址，不带末尾的 `/`。
    pub api: String,
    /// Gateway 的地址（`ws://`、`wss://`）；没写的是空的。
    pub gateway: Option<String>,
}

/// 读宿主交来的 `config`：连接表和连到哪（`default` 照名字给清单的默认值）。
pub fn read(
    config: &Map<String, Value>,
    default: impl Fn(&str) -> Option<Value>,
) -> (Vec<Connection>, Endpoints) {
    let written = |name: &str, schemes: [&str; 2]| {
        config
            .get(name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|address| schemes.iter().any(|scheme| address.starts_with(scheme)))
            .map(|address| address.trim_end_matches('/').to_string())
    };
    let api = written(API, ["http://", "https://"])
        .or_else(|| default(API).and_then(|api| api.as_str().map(str::to_string)))
        .unwrap_or_else(|| OFFICIAL.to_string());
    let gateway = written(GATEWAY, ["ws://", "wss://"]);
    let column = |name| {
        config
            .get(name)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let (tokens, proxies) = (column(TOKENS), column(PROXIES));
    let mut all: Vec<Connection> = Vec::new();
    for (index, written) in tokens.iter().enumerate() {
        let token = written
            .as_str()
            .and_then(|token| Secret::new(token.trim()).ok());
        if token.is_some() && all.iter().any(|one| one.token == token) {
            continue;
        }
        let proxy = proxies
            .get(index)
            .and_then(Value::as_str)
            .map_or(Proxy::Environment, Proxy::parse);
        all.push(Connection {
            index,
            token,
            proxy,
        });
    }
    (all, Endpoints { api, gateway })
}

#[cfg(test)]
mod tests;

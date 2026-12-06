//! 一个连接的代理（设计 07 第 3.5 节：每个连接能单独设；施工 I-306 从 Telegram 驱动挪来，往外连的驱动同用）：跟随联网设置、直连、
//! 照写的地址。配置里存的是字。

/// 一个连接的代理。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proxy {
    /// 跟随 Miyu 的联网设置：照环境变量（`HTTPS_PROXY`、`ALL_PROXY`、`NO_PROXY` 这些，同核心发请求）。
    Environment,
    /// 直连。
    Direct,
    /// 照这个地址（`http://`、`https://`、`socks5://`）。
    Address(String),
}

impl Proxy {
    /// 配置里存的写法：`env` 是跟随联网设置（空的也认：核心的一列字不收空字，存的是 `env`），`direct` 是直连，别的是地址（去掉首尾空白）。
    pub fn parse(written: &str) -> Proxy {
        match written.trim() {
            "" | "env" => Proxy::Environment,
            "direct" => Proxy::Direct,
            address => Proxy::Address(address.to_string()),
        }
    }

    /// 存回配置的写法（[`Proxy::parse`] 反过来）。
    pub fn written(&self) -> &str {
        match self {
            Proxy::Environment => "env",
            Proxy::Direct => "direct",
            Proxy::Address(address) => address,
        }
    }
}

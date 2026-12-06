//! 查一个令牌（施工 I-306，`Driver::probe`，设计 14 第 3.1 节）：新建连接时页面交来的令牌和代理，或者连接表里第几个（连接设置里
//! 「重新检查」）。照 `GET /users/@me` 查令牌、连不连得上，照 `GET /applications/@me` 查后台开没开读消息内容、在几个服务器里：交回
//! 机器人的号、名字、用户名、`content`、`guilds`。原因码：`bad_params`（没交令牌、第几个对不上）、`bad_proxy`（代理地址读不懂）、
//! `bad_token`（401）、`unreachable`（连不上、等不到、回的读不懂）、别的照 Discord 说的（`failed`）。

use std::time::Duration;

use serde_json::{Map, Value, json};

use miyu_client::settings::Secret;
use miyu_im::driver::Proxy;

use crate::bot::{content_on, me_of};
use crate::rest::{Failure, Rest};
use crate::settings;

/// 查一次最多等多久：页面上等着。
const WAIT: Duration = Duration::from_secs(20);

/// 照 `params`、驱动最新的配置 `config` 查。
pub async fn probe(params: Value, config: Map<String, Value>) -> Result<Value, String> {
    let (connections, endpoints) = settings::read(&config, |_| None);
    let (token, proxy) = match params["index"].as_u64() {
        Some(index) => {
            let found = connections
                .iter()
                .find(|one| u64::try_from(one.index).ok() == Some(index))
                .ok_or("bad_params")?;
            (
                found.token.clone().ok_or("bad_params")?,
                found.proxy.clone(),
            )
        }
        None => {
            let token = params["token"]
                .as_str()
                .and_then(|token| Secret::new(token.trim()).ok())
                .ok_or("bad_params")?;
            (
                token,
                Proxy::parse(params["proxy"].as_str().unwrap_or_default()),
            )
        }
    };
    let rest = Rest::new(&endpoints.api, &token, &proxy).map_err(|_| "bad_proxy".to_string())?;
    let me = rest.get("/users/@me", WAIT).await.map_err(reason)?;
    let (bot, name, username) = me_of(&me).ok_or("unreachable")?;
    let application = rest.get("/applications/@me", WAIT).await.map_err(reason)?;
    Ok(json!({
        "bot": bot.as_str(),
        "name": name,
        "username": username,
        "content": content_on(&application),
        "guilds": application["approximate_guild_count"].as_u64().unwrap_or_default(),
    }))
}

/// 没成的原因码。
fn reason(failure: Failure) -> String {
    match failure {
        Failure::Unauthorized => "bad_token",
        Failure::Network(_) | Failure::Retry(_) => "unreachable",
        Failure::Failed { .. } => "failed",
    }
    .to_string()
}

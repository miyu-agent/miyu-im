//! REST 的一次调用（施工 I-306，设计 14 第二节，照官方文档 API v10）：`<方法> <地址><路径>`，头里 `Authorization: Bot <令牌>`，
//! 参数和回应是 JSON；没成的回 `{"code", "message"}`。
//!
//! - **限流**（文档 Rate Limits）：每条路线一个桶，照回应头认：`X-RateLimit-Remaining` 到 0 的，这条路线等过 `X-RateLimit-Reset-After`
//!   秒再发；超了回 429 带 `retry_after`（秒，带小数），`global` 为真的整个连接都等。这里照路线记着等到什么时候（[`route`]），发以前
//!   先等；429 的等完再试，试到 [`TRIES`] 次、或者等不起了（超过这次调用给的时限）交回 [`Failure::Retry`]。
//! - **401 以后不再发**（文档：401、403、429 十分钟满一万次封 IP）：令牌不对的记下，后面的调用当场答 [`Failure::Unauthorized`]，
//!   换了令牌是新的一个 [`Rest`]。
//! - 令牌只在头里，不进网址；出错时照样先去掉网址再记。
//! - 代理一个连接一份（`miyu_im::driver::Proxy`），同 Telegram 驱动。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use miyu_client::settings::Secret;
use miyu_im::driver::Proxy;
use serde_json::Value;
use tokio::time::Instant;

/// 连上 Discord 最多等多久。
const CONNECT: Duration = Duration::from_secs(15);

/// 一次调用碰上 429 最多发几次。
const TRIES: usize = 3;

/// 整个连接都等的那一格（429 带 `global`）。
const GLOBAL: &str = "*";

/// 一次调用没成。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// 401：令牌不对、被重置了。
    Unauthorized,
    /// 429：照它说的等这么久再来（这次调用等不起、试够了次数）。
    Retry(Duration),
    /// 连不上、等不到、回的读不懂：原因（不带网址）。
    Network(String),
    /// Discord 回了没成：HTTP 状态、它的错误码、它说的原话。
    Failed {
        /// HTTP 状态（403 没权限、404 没有这个……）。
        status: u16,
        /// `code`；没给的是 0。
        code: i64,
        /// `message`。
        message: String,
    },
}

/// 各条路线等到什么时候、令牌作废了没有：一个连接的几个 [`Rest`]（克隆出来的）共用。
#[derive(Debug, Default)]
struct Limits {
    until: Mutex<HashMap<String, Instant>>,
    dead: AtomicBool,
}

/// 一个机器人令牌的调用口。`Debug` 不印令牌。
#[derive(Clone)]
pub struct Rest {
    client: reqwest::Client,
    /// REST 的地址，不带末尾的 `/`。
    base: String,
    /// `Bot <令牌>`。
    authorization: String,
    limits: Arc<Limits>,
}

impl std::fmt::Debug for Rest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Rest(…)")
    }
}

impl Rest {
    /// 照 REST 的地址 `api`、令牌、代理造一个。
    ///
    /// # Errors
    ///
    /// 代理的地址读不懂、客户端造不出来：原因。
    pub fn new(api: &str, token: &Secret, proxy: &Proxy) -> Result<Rest, String> {
        let mut builder = reqwest::Client::builder()
            // 整个进程共用一份 TLS 配置（同核心的客户端）：证书只读一次。
            .use_preconfigured_tls(miyu_client::http::tls())
            // 文档要的写法：`DiscordBot (<网址>, <版本>)`。
            .user_agent(concat!(
                "DiscordBot (https://github.com/miyu-agent/miyu-im, ",
                env!("CARGO_PKG_VERSION"),
                ")"
            ))
            .connect_timeout(CONNECT);
        builder = match proxy {
            // reqwest 自己照环境变量走代理（`HTTPS_PROXY`、`ALL_PROXY`、`NO_PROXY`，大小写都认）。
            Proxy::Environment => builder,
            Proxy::Direct => builder.no_proxy(),
            Proxy::Address(address) => builder.proxy(
                reqwest::Proxy::all(address.as_str())
                    .map_err(|error| format!("bad proxy: {}", error.without_url()))?,
            ),
        };
        let client = builder
            .build()
            .map_err(|error| format!("no client: {}", error.without_url()))?;
        Ok(Rest {
            client,
            base: api.trim_end_matches('/').to_string(),
            authorization: format!("Bot {}", token.expose()),
            limits: Arc::default(),
        })
    }

    /// `GET path`，最多等 `wait`。
    ///
    /// # Errors
    ///
    /// 见 [`Failure`]。
    pub async fn get(&self, path: &str, wait: Duration) -> Result<Value, Failure> {
        self.call("GET", path, None, wait).await
    }

    /// 照方法 `method` 调 `path`（`/` 开头），参数 `body`，连等带发最多 `wait`：交回回应的 JSON（没有正文的是 `null`）。
    ///
    /// # Errors
    ///
    /// 见 [`Failure`]。
    pub async fn call(
        &self,
        method: &'static str,
        path: &str,
        body: Option<&Value>,
        wait: Duration,
    ) -> Result<Value, Failure> {
        let deadline = Instant::now() + wait;
        let route = route(method, path);
        let payload = match body {
            Some(body) => Some(
                serde_json::to_vec(body).map_err(|error| Failure::Network(error.to_string()))?,
            ),
            None => None,
        };
        let mut limited = Duration::from_secs(1);
        for _ in 0..TRIES {
            if self.limits.dead.load(Ordering::Relaxed) {
                return Err(Failure::Unauthorized);
            }
            if let Some(until) = self.waits(&route) {
                if until > deadline {
                    return Err(Failure::Retry(until - Instant::now()));
                }
                tokio::time::sleep_until(until).await;
            }
            let method = reqwest::Method::from_bytes(method.as_bytes())
                .map_err(|error| Failure::Network(error.to_string()))?;
            let mut request = self
                .client
                .request(method, format!("{}{path}", self.base))
                .header(reqwest::header::AUTHORIZATION, &self.authorization)
                .timeout(deadline.saturating_duration_since(Instant::now()));
            if let Some(payload) = &payload {
                request = request
                    .header(reqwest::header::CONTENT_TYPE, "application/json")
                    .body(payload.clone());
            }
            let response = request.send().await.map_err(network)?;
            let status = response.status().as_u16();
            let header = |name: &str| {
                response
                    .headers()
                    .get(name)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_string)
            };
            let spent = spent(
                header("x-ratelimit-remaining").as_deref(),
                header("x-ratelimit-reset-after").as_deref(),
            );
            let bytes = response.bytes().await.map_err(network)?;
            if let Some(after) = spent {
                self.hold(&route, after);
            }
            match read(status, &bytes) {
                Read::Done(done) => {
                    if done == Err(Failure::Unauthorized) {
                        self.limits.dead.store(true, Ordering::Relaxed);
                    }
                    return done;
                }
                Read::Limited { after, global } => {
                    limited = after;
                    self.hold(if global { GLOBAL } else { &route }, after);
                }
            }
        }
        Err(Failure::Retry(limited))
    }

    /// 路线 `route` 要等到什么时候（它自己的、整个连接的，取晚的）；不用等的是空的。
    fn waits(&self, route: &str) -> Option<Instant> {
        let now = Instant::now();
        let mut until = self
            .limits
            .until
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        until.retain(|_, at| *at > now);
        [route, GLOBAL]
            .iter()
            .filter_map(|key| until.get(*key).copied())
            .max()
    }

    /// 路线 `route` 再等 `after`。
    fn hold(&self, route: &str, after: Duration) {
        self.limits
            .until
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(route.to_string(), Instant::now() + after);
    }
}

/// 照方法、路径认路线（文档：桶照最上面那个号分，频道号、服务器号、webhook 号；下面的号不分）：最上面那一段的号留着，别的数字段、
/// 贴的表情换成 `_`。
pub fn route(method: &str, path: &str) -> String {
    let path = path.split('?').next().unwrap_or(path);
    let mut out = String::from(method);
    let mut previous = "";
    let mut after_reactions = false;
    for (at, segment) in path.split('/').filter(|part| !part.is_empty()).enumerate() {
        out.push('/');
        let major = at == 1 && matches!(previous, "channels" | "guilds" | "webhooks");
        let number = !segment.is_empty() && segment.bytes().all(|byte| byte.is_ascii_digit());
        if after_reactions || (number && !major) {
            out.push('_');
        } else {
            out.push_str(segment);
        }
        after_reactions |= segment == "reactions";
        previous = segment;
    }
    out
}

/// 这条路线的桶用完了（`X-RateLimit-Remaining` 是 0）：等多久（`X-RateLimit-Reset-After`，秒，带小数）。没用完、读不懂的是空的。
pub fn spent(remaining: Option<&str>, reset_after: Option<&str>) -> Option<Duration> {
    if remaining?.trim() != "0" {
        return None;
    }
    seconds(reset_after?.trim().parse().ok()?)
}

/// 秒（带小数）；负的、不是数的是空的。
fn seconds(seconds: f64) -> Option<Duration> {
    (seconds.is_finite() && seconds >= 0.0).then(|| Duration::from_secs_f64(seconds))
}

/// 读出来的一次回应。
#[derive(Debug, PartialEq)]
pub enum Read {
    /// 有结局了。
    Done(Result<Value, Failure>),
    /// 429：等 `after` 再发；`global` 的整个连接都等。
    Limited {
        /// 等多久。
        after: Duration,
        /// 整个连接都等。
        global: bool,
    },
}

/// 读回应：HTTP 状态 `status`、正文 `bytes`。
pub fn read(status: u16, bytes: &[u8]) -> Read {
    let body: Option<Value> = serde_json::from_slice(bytes).ok();
    match status {
        200..=299 => Read::Done(match body {
            Some(body) => Ok(body),
            None if bytes.is_empty() => Ok(Value::Null),
            None => Err(Failure::Network(format!("http {status}, not json"))),
        }),
        401 => Read::Done(Err(Failure::Unauthorized)),
        429 => {
            let body = body.unwrap_or_default();
            Read::Limited {
                after: body["retry_after"]
                    .as_f64()
                    .and_then(seconds)
                    .unwrap_or(Duration::from_secs(1)),
                global: body["global"] == true,
            }
        }
        _ => Read::Done(Err(match body {
            Some(body) if body.is_object() => Failure::Failed {
                status,
                code: body["code"].as_i64().unwrap_or_default(),
                message: body["message"]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
            },
            _ => Failure::Network(format!("http {status}, not json")),
        })),
    }
}

/// reqwest 的错：去掉网址再说。
fn network(error: reqwest::Error) -> Failure {
    let error = error.without_url();
    let kind = if error.is_timeout() {
        "timeout"
    } else if error.is_connect() {
        "connect"
    } else {
        "request"
    };
    Failure::Network(format!("{kind}: {error}"))
}

#[cfg(test)]
mod tests;

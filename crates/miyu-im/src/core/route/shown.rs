//! 她给人看的文件发进 QQ（施工 O-46，`onebot.md` 第一条「展示」；核心的 `show`，设计 35、`tools/show.md`）：场所会话里一次
//! 工具结果的效果有 `file.shown` 的，照媒体类型发：常见的四种图片发成图片段，别的（PDF、文本、svg……）传成文件。
//!
//! - 内容照核心的 `session.shown` 一段段读（会话加那一步的调用编号 `call_id`，一段最多 512 KiB；施工 I-233：核心 SW-1 起展示
//!   不再拷成 blob、不限大小，只记真实路径、大小、修改时间）。文件改过、没了的核心拒（`file_changed`、`file_gone`），照读不出记。
//! - 大于 [`LIMIT`] 的不读：照原来核心替展示设的上限（20 MiB），读进内存、写成 base64 的这一条路不收更大的，记 `too_large`。
//! - 交 NapCat 写成 `base64://…`（`image_to`、`upload_to`）。各起一个任务办（`chores`，同平台工具），跟核心的那一头不等。
//! - 发不了的（读不出、她被禁言着、没连着、NapCat 回失败、等不到）经核心的 `session.note` 给那个会话记一块 `unshown` 事实，
//!   她下一步看得到：工具结果已经说了「给人看了」，这一块说其实没到。不改那次工具结果，不另发一句。
//! - 补来的（订阅时从头补的）、这一轮不说话了的（`skip_reply`）不发：调的一方不交进来。
//! - 她用 `qq_send` 的 `files` 传的本机文件（施工 I-130）照路径交 NapCat 传成文件；扩展名是那四种图、不大于 [`LIMIT`] 的读进来
//!   照图片段发（施工 I-354，12-17 项目主人报：图都成了文件）。

use std::collections::BTreeMap;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use miyu_client::protocol::Template;
use serde_json::{Value, json};

use super::{Peer, Route, applied};
use crate::TARGET;
use crate::chat::Bots;
use crate::chat::CallError;
use crate::chat::Outgoing;
use crate::core::{Caller, reason};

/// 发成图片段的媒体类型：QQ 画得出的四种；别的图（svg 这类）传成文件。
const IMAGES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

/// `blob.get`、`session.shown` 一块读多少字节：它们的上限。
const CHUNK: u64 = 512 * 1024;

/// 展示的文件最大多少字节才读进来发（施工 I-233）：照核心 SW-1 以前替展示设的上限，读进内存、写成 base64 交 NapCat 的这条路
/// 不收更大的。
const LIMIT: u64 = 20 * 1024 * 1024;

/// 没发出去那一块事实的 `kind`。
const UNSHOWN: &str = "unshown";

/// 内容从哪来。
#[derive(Debug, Clone, PartialEq, Eq)]
enum Source {
    /// 她用 `show` 展示的（施工 I-233）：照 `session.shown` 用这一步的调用编号 `call` 读出来，写成 `base64://…` 交 NapCat；
    /// `size` 是展示时记的大小。
    Shown { call: String, size: u64 },
    /// 本机的一份文件：路径原样交 NapCat，它自己读（`qq_send_file`，施工 I-130；im 不读进内存，不设大小上限）。是驱动钉在
    /// `outbox/` 里的那一份，传完、没传成都删。
    Path(String),
}

/// 一个 `file.shown` 里桥要的几格（`qq_send_file` 的也照它办）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Shown {
    /// 内容从哪来。
    source: Source,
    /// 文件名。
    name: String,
    /// 媒体类型。
    media_type: String,
}

impl Shown {
    /// 读调用编号 `call` 那一步的一项效果：是 `file.shown`、`path`、`name`、`media_type` 都是字、`size` 是数的才是。
    fn read(effect: &Value, call: &str) -> Option<Shown> {
        if effect["kind"] != "file.shown" || effect["path"].as_str().is_none() {
            return None;
        }
        Some(Shown {
            source: Source::Shown {
                call: call.to_string(),
                size: effect["size"].as_u64()?,
            },
            name: effect["name"].as_str()?.to_string(),
            media_type: effect["media_type"].as_str()?.to_string(),
        })
    }

    /// 发成图片段（不是的传成文件）。
    fn is_image(&self) -> bool {
        IMAGES.contains(&self.media_type.as_str())
    }
}

/// 一次工具结果 `raw`（会话事件原样）里给人看的文件：不是工具结果的、没有的是空的。
pub(super) fn shown_in(raw: &Value) -> Vec<Shown> {
    if raw["kind"] != "tool.result" {
        return Vec::new();
    }
    let Some(call) = raw["body"]["call_id"].as_str() else {
        return Vec::new();
    };
    raw["body"]["effects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|effect| Shown::read(effect, call))
        .collect()
}

/// 交给任务办的一份。
struct Job {
    /// 主线（群会话、私聊会话）：发到哪照它，`unshown` 记进支线失败（封存了）时改记这里。
    session: String,
    /// 工具结果出现在的那条线（主线、支线）：读 blob、记 `unshown` 照它。
    line: String,
    /// 发到哪。
    peer: Peer,
    /// 这一份。
    file: Shown,
    /// 她这时被禁言着：不试，直接记。
    muted: bool,
    /// 她用 `qq_send_file` 交的那一份在传（施工 I-231）：这份活办完、没了时放掉，同一份才能再传。
    uploading: Option<super::uploading::Guard>,
    /// 机器人号的连接。
    bots: Arc<Bots>,
    /// 读 blob、记事实。
    caller: Caller,
    /// 「文件没发出去」的模板。
    template: Template,
    /// 传成了的文件记在这里（施工 I-247：私聊里认下载的回执）。
    sent: super::sent_files::SentFiles,
}

impl Route {
    /// 会话 `session` 那条线 `line`（主线、支线、私聊）推来的一次工具结果 `raw` 里给人看的文件：每一份各起一个任务发（见模块
    /// 开头）。不知道发到哪的记一行、不发。
    pub(super) fn show(&mut self, (session, line): (&str, &str), raw: &Value) {
        let files = shown_in(raw);
        if files.is_empty() {
            return;
        }
        let Some(peer) = self.peers.get(session).cloned() else {
            tracing::warn!(target: TARGET, session, why = "unknown_peer", count = files.len(), "file not shown");
            return;
        };
        for file in files {
            let job = self.job((session, line), &peer, file);
            self.chores.spawn(send(job));
        }
    }

    /// 她用 `qq_send_file` 交的一份本机文件 `path`（文件名 `name`）传进会话 `session` 的场所（施工 I-130）：同 `show` 的文件另起
    /// 任务传，NapCat 照路径自己读；没传成的照样记 `unshown`。调的一方已经查过路径在她的工作区里。
    pub(super) fn upload(
        &mut self,
        (session, line): (&str, &str),
        peer: &Peer,
        (path, name): (String, String),
        guard: super::uploading::Guard,
    ) {
        let media_type = image_type(&name, &path).unwrap_or_default().to_string();
        let file = Shown {
            source: Source::Path(path),
            name,
            media_type,
        };
        let mut job = self.job((session, line), peer, file);
        job.uploading = Some(guard);
        self.chores.spawn(send(job));
    }

    /// 给场所 `peer` 发 `file` 的一份活：她这时被禁言着的不试。
    fn job(&self, (session, line): (&str, &str), peer: &Peer, file: Shown) -> Job {
        let muted = applied::clock().is_some_and(|clock| {
            self.groups
                .get(session)
                .is_some_and(|group| group.muted(clock.now).is_some())
        });
        Job {
            session: session.to_string(),
            line: line.to_string(),
            peer: peer.clone(),
            file,
            muted,
            uploading: None,
            bots: self.platforms.bots(peer.platform),
            caller: self.core.caller(),
            template: self.rules.unshown().clone(),
            sent: self.sent_files.clone(),
        }
    }
}

/// 传的本机文件（名字 `name`、钉住的那一份 `path`）该不该发成图：扩展名是 [`IMAGES`] 那四种、不大于 [`LIMIT`] 的交回媒体类型。
/// 照扩展名认，不读内容：认错了 NapCat 回失败，照没发成记 `unshown`，她看得到。
fn image_type(name: &str, path: &str) -> Option<&'static str> {
    let extension = std::path::Path::new(name)
        .extension()?
        .to_str()?
        .to_ascii_lowercase();
    let media_type = match extension.as_str() {
        "png" => IMAGES[0],
        "jpg" | "jpeg" => IMAGES[1],
        "gif" => IMAGES[2],
        "webp" => IMAGES[3],
        _ => return None,
    };
    let size = std::fs::metadata(path).ok()?.len();
    (size <= LIMIT).then_some(media_type)
}

/// 办一份：发成了记一行；没成的记一行、记一块 `unshown` 事实。
async fn send(job: Job) {
    let venue = job.peer.venue.as_str().to_string();
    let kind = if job.file.is_image() { "image" } else { "file" };
    // 传之前量好字节数（施工 I-247）：传完钉住的那一份就删了。
    let size = match &job.file.source {
        Source::Path(path) => std::fs::metadata(path).ok().map(|meta| meta.len()),
        Source::Shown { size, .. } => Some(*size),
    };
    let delivered = deliver(&job).await;
    // 钉住的那一份（施工 I-130）：NapCat 回了、过了时都不再读它，删掉。
    if let Source::Path(path) = &job.file.source
        && let Err(error) = std::fs::remove_file(path)
    {
        tracing::debug!(target: TARGET, error = %error, "pinned file not removed");
    }
    match delivered {
        Ok(id) => {
            // 先记下、写好盘再记日志（施工 I-268）：日志里有了这一行，回执就认得出。
            if let (false, Some(size)) = (job.file.is_image(), size) {
                let sent = super::sent_files::Sent {
                    name: job.file.name.clone(),
                    size,
                    id,
                    at: crate::recent::now(),
                };
                job.sent.note(&venue, sent);
            }
            tracing::info!(target: TARGET, venue, kind, "file shown");
        }
        Err((why, detail)) => {
            // 平台说的原话也记（施工 I-200：群文件空间满了只有她看得到，运行日志里只有 `failed`）。
            tracing::warn!(target: TARGET, venue, kind, why, detail = %detail, "file not shown");
            note(&job, why, &detail).await;
        }
    }
}

/// 读出内容、交 NapCat。成了的交回平台回的编号（传文件的是文件编号，施工 I-268），没成的交回为什么（`muted`、`unreachable`、
/// `too_large`、`unreadable`、`failed`、`unanswered`）和原话。
async fn deliver(job: &Job) -> Result<Option<String>, (&'static str, String)> {
    if job.muted {
        return Err(("muted", String::new()));
    }
    let Some(link) = job.bots.get(&job.peer.bot) else {
        return Err(("unreachable", String::new()));
    };
    let file = match &job.file.source {
        Source::Path(path) if job.file.is_image() => {
            let bytes = std::fs::read(path).map_err(|error| ("unreadable", error.to_string()))?;
            format!("base64://{}", STANDARD.encode(bytes))
        }
        Source::Path(path) => path.clone(),
        Source::Shown { size, .. } if *size > LIMIT => {
            return Err(("too_large", format!("{size} bytes")));
        }
        Source::Shown { call, .. } => {
            let bytes = read_shown(&job.caller, &job.line, call)
                .await
                .map_err(|why| ("unreadable", why))?;
            format!("base64://{}", STANDARD.encode(bytes))
        }
    };
    // 她给人看的图（`show`）不带引用、@：那是另一条路，她指定的照旧留给她说的字、她发的表情包和语音（施工 I-315）。
    let lead = crate::chat::Lead::default();
    let outgoing = match job.file.is_image() {
        true => Outgoing::Image {
            file: &file,
            sticker: false,
            lead: &lead,
        },
        false => Outgoing::Upload {
            file: &file,
            name: &job.file.name,
        },
    };
    match link.send(job.peer.to.clone(), outgoing).await {
        Ok(id) => Ok(id),
        Err(CallError::Failed { said, .. }) => Err(("failed", said)),
        Err(CallError::Timeout) => Err(("unanswered", String::new())),
        Err(CallError::Closed) => Err(("unreachable", String::new())),
        Err(CallError::Unsupported) => Err(("failed", "unsupported".to_string())),
    }
}

/// 经 `blob.get` 把会话 `session` 里出现过的 blob `blob` 一块块读完。读不成的交回原因（核心的原因码、`gone`、写法不对）。表情包
/// 也照它读（施工 O-51，`stickers`）；长文画成的图（施工 O-59 上，`long`）不写会话：渲染包传的在管理员名下。
pub(super) async fn read(
    caller: &Caller,
    session: Option<&str>,
    blob: &str,
) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    loop {
        let mut params = json!({"blob": blob, "offset": bytes.len(), "length": CHUNK});
        if let Some(session) = session {
            params["session"] = json!(session);
        }
        let reply = caller
            .call("blob.get", params)
            .await
            .map_err(|_| "gone".to_string())?;
        if let Some(why) = reason(&reply) {
            return Err(why.to_string());
        }
        let chunk = reply["result"]["data"]
            .as_str()
            .and_then(|data| STANDARD.decode(data).ok())
            .ok_or_else(|| "bad_reply".to_string())?;
        let size = reply["result"]["size"].as_u64().unwrap_or(0);
        let ended = chunk.is_empty();
        bytes.extend(chunk);
        if ended || bytes.len() as u64 >= size {
            return Ok(bytes);
        }
    }
}

/// 经 `session.shown` 把会话 `session` 里调用编号 `call` 那一步展示的文件一段段读完（施工 I-233）。读不成的交回原因（核心的原因码，
/// 如 `file_changed`、`file_gone`；`gone`、写法不对）。
async fn read_shown(caller: &Caller, session: &str, call: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    loop {
        let params =
            json!({"session": session, "call": call, "offset": bytes.len(), "length": CHUNK});
        let reply = caller
            .call("session.shown", params)
            .await
            .map_err(|_| "gone".to_string())?;
        if let Some(why) = reason(&reply) {
            return Err(why.to_string());
        }
        let chunk = reply["result"]["data"]
            .as_str()
            .and_then(|data| STANDARD.decode(data).ok())
            .ok_or_else(|| "bad_reply".to_string())?;
        let size = reply["result"]["size"].as_u64().unwrap_or(0);
        let ended = chunk.is_empty();
        bytes.extend(chunk);
        if ended || bytes.len() as u64 >= size {
            return Ok(bytes);
        }
    }
}

/// 照模板写一块 `unshown`（为什么 `why`、原话 `detail`、文件名），经核心的 `session.note` 记进工具结果出现在的那条线；那条线是
/// 封存了的支线的（`session_sealed`）改记主线。核心拒了的记一行，不再试。
async fn note(job: &Job, why: &str, detail: &str) {
    let fields = BTreeMap::from([
        ("why", why),
        ("detail", detail),
        ("name", job.file.name.as_str()),
    ]);
    let Ok(text) = job.template.render(&fields) else {
        // 照说不会：起来时查过模板只要这三个字段（`rules/facts.rs`）。
        tracing::warn!(target: TARGET, "unshown not written");
        return;
    };
    let facts = json!([{"kind": UNSHOWN, "text": text}]);
    let mut reply = job
        .caller
        .call("session.note", json!({"session": job.line, "facts": facts}))
        .await;
    if job.line != job.session
        && reply
            .as_ref()
            .is_ok_and(|reply| reason(reply) == Some("session_sealed"))
    {
        reply = job
            .caller
            .call(
                "session.note",
                json!({"session": job.session, "facts": facts}),
            )
            .await;
    }
    match reply.as_ref().map(reason) {
        Ok(None) => tracing::info!(target: TARGET, why, "unshown noted"),
        Ok(Some(reason)) => tracing::warn!(target: TARGET, reason, "note refused"),
        // 核心断开：跟核心的那一头会读到头、桥停下。
        Err(_) => {}
    }
}

#[cfg(test)]
mod tests;

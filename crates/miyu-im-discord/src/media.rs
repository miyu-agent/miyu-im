//! 图和文件（施工 I-311，设计 14 第 3.3、3.4 节）：
//!
//! - **发**：宿主交的图（`Outgoing::Image`、长文画成的 `Picture`）、文件（`Upload`）、她说的话合成的语音（`Voice`）都照附件发：
//!   `POST /channels/{频道}/messages`，`multipart/form-data`，一格 `payload_json`（发字时的那些参数，引用、叫到谁照旧）、一格
//!   `files[0]`。和发字同一条队（先后照调的）。语音照音频文件发（Discord 的语音消息要另报波形、时长，第一版不做）。
//! - 宿主交的是 `base64://…`；不是的照本机的路径读（驱动和 im 在同一台机器上）。
//! - **上限**：一个文件默认 20 MiB（文档 Reference 的 Uploading Files；服务器等级高的更大，第一版照默认的拦）。超了的不发，答为什么。
//! - **取**：收到的图记的编号是「频道/消息/附件」三个号。附件的地址是签过名、会过期的，所以取的时候照编号重新取那一条消息、拿新的
//!   地址再下（照这个连接的代理），交 base64。
//!
//! 请求体自己拼（同 Telegram 驱动，不为它多带依赖）：分隔符照进程号和此刻的纳秒拼。

use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

use miyu_im::chat::{CallError, DETAIL, Face, Located, Source};

use crate::known::Known;
use crate::rest::{Failure, Rest};

/// 一个文件最大多少字节：发、取都照它。
pub const MOST: usize = 20 * 1024 * 1024;

/// 要传的一份：文件名、内容。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upload {
    /// 文件名。
    pub name: String,
    /// 内容。
    pub bytes: Vec<u8>,
}

impl Upload {
    /// 一张图（`file` 照模块的说明读）：文件名照内容认出的种类起（`image.png` 这样的），认不出的叫 `image`。
    ///
    /// # Errors
    ///
    /// 读不出、太大：为什么（英文短句，答宿主的 `failed` 照它）。
    pub fn image(file: &str) -> Result<Upload, String> {
        let bytes = read(file)?;
        let name = match kind(&bytes) {
            Some(extension) => format!("image.{extension}"),
            None => "image".to_string(),
        };
        Ok(Upload { name, bytes })
    }

    /// 一份文件、一段语音（`file` 照模块的说明读），文件名 `name`（空白的叫 `file`）。
    ///
    /// # Errors
    ///
    /// 同 [`Upload::image`]。
    pub fn file(file: &str, name: &str) -> Result<Upload, String> {
        let name = name.trim();
        Ok(Upload {
            name: if name.is_empty() { "file" } else { name }.to_string(),
            bytes: read(file)?,
        })
    }
}

/// 照开头几个字节认图的种类：交回文件名的后缀。
fn kind(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xff, 0xd8, 0xff, ..] => Some("jpg"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some("webp"),
        _ => None,
    }
}

/// 读宿主交的 `file`：`base64://…` 解开，别的照本机的路径读。比 [`MOST`] 大的不要。
fn read(file: &str) -> Result<Vec<u8>, String> {
    let bytes = match file.strip_prefix("base64://") {
        Some(encoded) => STANDARD
            .decode(encoded)
            .map_err(|_| "not valid base64".to_string())?,
        None => std::fs::read(file.strip_prefix("file://").unwrap_or(file))
            .map_err(|error| format!("cannot read the file: {}", error.kind()))?,
    };
    if bytes.len() > MOST {
        return Err(format!("file is larger than {} MB", MOST / 1024 / 1024));
    }
    Ok(bytes)
}

/// 拼请求体：`payload`（发字时的那些参数）写进 `payload_json`，`upload` 放进 `files[0]`。交回 `Content-Type` 和正文。
pub fn form(payload: &Value, upload: &Upload) -> (String, Vec<u8>) {
    let boundary = format!(
        "miyu-im-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos())
    );
    // 文件名里的引号、换行换掉：只当名字看。
    let name: String = upload
        .name
        .chars()
        .map(|ch| match ch {
            '"' | '\r' | '\n' | '\\' => '_',
            ch => ch,
        })
        .collect();
    let mut body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"payload_json\"\r\nContent-Type: application/json\r\n\r\n{payload}\r\n\
         --{boundary}\r\nContent-Disposition: form-data; name=\"files[0]\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(&upload.bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

/// 收到的一个附件的编号：频道 `channel`、消息 `message`、附件 `attachment` 三个号。
pub fn media_id(channel: &str, message: &str, attachment: &str) -> String {
    format!("{channel}/{message}/{attachment}")
}

/// 编号是 `id`（[`media_id`]）的那一样在哪：重新取那一条消息、照新的地址下，最多各等 `wait`。
///
/// # Errors
///
/// 编号读不懂、那一条里没有这个附件、Discord 回了失败、超了上限（[`CallError::Failed`]），等不到（[`CallError::Timeout`]），连不上
/// （[`CallError::Closed`]）。
pub async fn located(rest: &Rest, id: &str, wait: Duration) -> Result<Located, CallError> {
    let mut parts = id.split('/');
    let (Some(channel), Some(message), Some(attachment), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(said("not an attachment id"));
    };
    let numeric = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if ![channel, message, attachment].into_iter().all(numeric) {
        return Err(said("not an attachment id"));
    }
    let found = rest
        .get(&format!("/channels/{channel}/messages/{message}"), wait)
        .await
        .map_err(failed)?;
    let Some(one) = found["attachments"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|one| one["id"] == attachment)
    else {
        return Err(said("the attachment is gone"));
    };
    if one["size"]
        .as_u64()
        .is_some_and(|size| usize::try_from(size).map_or(true, |size| size > MOST))
    {
        return Err(said("file is larger than 20 MB"));
    }
    let Some(url) = one["url"].as_str().filter(|url| url.starts_with("http")) else {
        return Err(said("the attachment has no address"));
    };
    let bytes = rest.download(url, MOST, wait).await.map_err(failed)?;
    Ok(Located {
        sources: vec![Source::Base64(STANDARD.encode(bytes))],
        name: one["filename"]
            .as_str()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string),
    })
}

/// Discord 的图床。
const CDN: &str = "https://cdn.discordapp.com";

/// 头像最大多少字节、最多等多久。
const FACE: (usize, Duration) = (2 * 1024 * 1024, Duration::from_secs(20));

/// `face` 的头像（施工 I-323，文档 Reference 的 Image Formats）：服务器是 `icons/<服务器>/<哈希>.png`，频道照它在的服务器的；人是
/// `avatars/<号>/<哈希>.png`，哈希照 `GET /users/<号>` 问。没设的、不认得的是空的。
///
/// # Errors
///
/// Discord 回了失败、等不到、连不上。
pub async fn avatar(rest: &Rest, known: &Known, face: &Face) -> Result<Option<Source>, CallError> {
    let path = match face {
        Face::Group(id) => known
            .icon(id.as_str())
            .map(|(guild, icon)| format!("icons/{guild}/{icon}.png")),
        Face::User(id) => {
            let user = rest
                .get(&format!("/users/{id}"), FACE.1)
                .await
                .map_err(failed)?;
            user["avatar"]
                .as_str()
                .map(|avatar| format!("avatars/{id}/{avatar}.png"))
        }
    };
    let Some(path) = path else {
        return Ok(None);
    };
    let bytes = rest
        .download(&format!("{CDN}/{path}?size=128"), FACE.0, FACE.1)
        .await
        .map_err(failed)?;
    Ok(Some(Source::Base64(STANDARD.encode(bytes))))
}

/// REST 没成说成宿主认的。
pub fn failed(failure: Failure) -> CallError {
    match failure {
        Failure::Failed {
            status, message, ..
        } => CallError::Failed {
            said: format!("{status} {message}").chars().take(DETAIL).collect(),
            message,
        },
        Failure::Network(reason) if reason.starts_with("timeout") => CallError::Timeout,
        Failure::Retry(_) => CallError::Timeout,
        Failure::Network(reason) => said(&reason),
        Failure::Unauthorized => CallError::Closed,
    }
}

/// 没成：`detail` 是为什么。
fn said(detail: &str) -> CallError {
    CallError::Failed {
        said: detail.to_string(),
        message: detail.to_string(),
    }
}

#[cfg(test)]
mod tests;

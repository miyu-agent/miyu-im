//! 假 NapCat 照 QQ 的样子不收大视频（施工 I-356）：发消息带的视频段，`file` 那个本机文件大于 [`LARGEST`] 字节的回失败，原话同
//! QQ 的大意；小的照常回。

use serde_json::{Value, json};

/// 收得下的视频最多多少字节（真 QQ 是几十 MB 的量级，测试里放小）。
pub const LARGEST: u64 = 1024;

/// 发消息带了大于 [`LARGEST`] 的视频段的回失败；别的是空的。
pub fn too_large(action: &Value) -> Option<Value> {
    let segments = action["params"]["message"].as_array()?;
    let video = segments.iter().find(|segment| segment["type"] == "video")?;
    let size = std::fs::metadata(video["data"]["file"].as_str()?)
        .ok()?
        .len();
    (size > LARGEST).then(|| json!({"status": "failed", "retcode": 1200, "data": null, "message": "video too large", "wording": "", "echo": action["echo"]}))
}

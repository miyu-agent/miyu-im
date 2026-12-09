//! `qq_send` 的计划（施工 I-334，设计 15 第二节）：读参数、判要发的文件，交给 im 办（`Effect::Deliver`）。`request` 只给群：写到私聊
//! 的当场拒，答她私聊用 `text`（私聊那头不开轮，不越权）；文件一个判不过的整次不发，照那一个答（同 `qq_send_file`）。

use std::time::Duration;

use crate::chat::To;
use crate::toolset::{Call, Effect, Planned, asked};

use super::args::bad_args;
use super::send_file::pinned_file;

/// `qq_send` 的一次调用（模块的说明）。
pub fn deliver(call: &Call, upload: Duration) -> Planned {
    let Some(asked) = asked(&call.args) else {
        return bad_args(
            call,
            "write text, request or files (at most 8), and at most one of user and group",
        );
    };
    if asked.request.is_some() && matches!(asked.to, Some(To::Private(_))) {
        return Planned::Now(call.answers.say("request-group-only", &[], true));
    }
    let mut files = Vec::new();
    for path in &asked.files {
        match pinned_file(call, path, upload) {
            Ok(file) => files.push(file),
            Err(answer) => return Planned::Now(answer),
        }
    }
    Planned::Host(Effect::Deliver {
        to: asked.to,
        text: asked.text,
        request: asked.request,
        files,
    })
}

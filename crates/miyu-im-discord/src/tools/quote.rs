//! 引用指定的一条（同 QQ 的 `qq_quote`，施工 I-31）：`dc_quote {msg}`，私聊、群都给。这一步不调 Discord 的接口取消息（设计 14 第 3.5 节），照 im 的聊天
//! 记录核对这一条在不在这个场所里（雪花号当字处理），在的交回「引用这一条」：im 记在这条线这一轮，她的下一句话第一段引用它。
//! 频道里引用别人的话时一起交回发那一条的人（同 QQ，施工 I-258「引用必带 @」；设计 14 第 3.4 节）：发的那一头照回复自带的提醒叫他
//! （`replied_user`，施工 I-307），不在字里再写一遍。引用她自己的、私聊里的不带。

use miyu_im::chat::{Id, To};
use miyu_im::toolset::common::args::bad_args;
use miyu_im::toolset::{Call, Done, Effect, Planned, msg_id};

/// 一次调用（模块的说明）。
pub(super) fn quote(call: Call) -> Planned {
    let Some(msg) = msg_id(&call.args["msg"]) else {
        return bad_args(&call, "msg must be a message id");
    };
    Planned::Later(Box::pin(async move {
        match call.history.sender_of(&call.venue, &msg).await {
            Ok(Some(found)) => Done {
                answer: call.answers.say("quoted", &[], false),
                effect: Some(Effect::Quote {
                    author: author(&found["sender"], &call.to, &call.bot),
                    msg,
                }),
            },
            Ok(None) => Done::from(call.answers.say("not-quoted", &[], true)),
            Err(detail) => Done::from(call.answers.say("failed", &[("detail", &detail)], true)),
        }
    }))
}

/// 跟着引用一起叫的人：频道里发那一条的人（记录里的 `sender` 是 `dc:<号>`）；是她自己、私聊里的、读不出的不带。
fn author(sender: &serde_json::Value, to: &To, bot: &Id) -> Option<Id> {
    match to {
        To::Group(_) => sender
            .as_str()
            .and_then(|sender| sender.rsplit(':').next())
            .and_then(Id::new)
            .filter(|user| user != bot),
        To::Private(_) => None,
    }
}

//! 一个 Discord 机器人的连接（宿主的 `Link`，施工 I-306 起）：经 REST 办宿主要做的事。骨架这一步只答得出自己叫什么；发消息随 I-307，
//! 别的照 `Link` 的默认答「做不到」（宿主照能力表先查）。

use std::sync::atomic::{AtomicBool, Ordering};

use miyu_im::chat::{CallError, Implementation, Link, Outgoing, Pending, Reply, To};

use crate::rest::Rest;

/// 一个机器人的连接。
#[derive(Debug)]
pub struct Bot {
    /// 机器人的名字（全局显示名，没有的照用户名）。
    name: String,
    /// 调用口。
    rest: Rest,
    /// 关掉了（配置换了、桥在停）：再调的都算断了。
    closed: AtomicBool,
}

impl Bot {
    /// 照认出来的名字、调用口造一个。
    pub(crate) fn new(name: String, rest: Rest) -> Bot {
        Bot {
            name,
            rest,
            closed: AtomicBool::new(false),
        }
    }

    /// 调用口；关掉了的是断了。
    ///
    /// # Errors
    ///
    /// 关掉了：[`CallError::Closed`]。
    pub fn rest(&self) -> Result<&Rest, CallError> {
        if self.closed.load(Ordering::Relaxed) {
            Err(CallError::Closed)
        } else {
            Ok(&self.rest)
        }
    }
}

impl Link for Bot {
    fn begin<'a>(&'a self, _to: To, _outgoing: Outgoing<'a>) -> Reply<'a, Pending> {
        // 发消息随 I-307。
        let open = self.rest().map(|_| ());
        Box::pin(async move {
            open?;
            Err(CallError::Unsupported)
        })
    }

    fn nickname(&self) -> Reply<'_, Option<String>> {
        let name = (!self.name.is_empty()).then(|| self.name.clone());
        Box::pin(async move { Ok(name) })
    }

    fn implementation(&self) -> Option<Implementation> {
        // 对端就是 Discord，没有「哪个实现」这回事。
        None
    }

    fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
    }
}

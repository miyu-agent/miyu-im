//! 列名单的几件共用的查找、翻页（施工 I-360；查找原来在群成员、通讯录里各写一份）：照名字、号找人，一页一页列。纯逻辑。

use miyu_im::chat::Id;
use miyu_im::toolset::Call;
use serde_json::Value;

use super::args::{Bad, optional_number};

/// 找谁：去掉首尾空白、换成小写的一段字；没写的、空的是谁都要。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Sought(Option<String>);

impl Sought {
    /// 读 `query`。
    pub(super) fn read(query: Option<&str>) -> Sought {
        let query = query.map(|query| query.trim().to_lowercase());
        Sought(query.filter(|query| !query.is_empty()))
    }

    /// 真的写了要找谁。
    pub(super) fn given(&self) -> bool {
        self.0.is_some()
    }

    /// 号 `id`、名字 `name`（洗过的）的人是不是要找的：名字或者号里含着那段字，不分大小写。
    pub(super) fn hits(&self, id: &Id, name: &str) -> bool {
        self.0.as_deref().is_none_or(|query| {
            name.to_lowercase().contains(query) || id.to_string().contains(query)
        })
    }
}

/// 读参数 `page`：从 1 数，没写的是第一页。
///
/// # Errors
///
/// 写错的说期望什么。
pub(super) fn page(args: &Value) -> Result<usize, Bad> {
    let bad = "page must be 1 or more";
    match optional_number(args, "page", bad)? {
        None => Ok(1),
        Some(page) => usize::try_from(page).map_err(|_| bad),
    }
}

/// 翻到的一页。
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Page<'a, T> {
    /// 这一页的。
    pub items: &'a [T],
    /// 前面几页一共几个。
    pub before: usize,
    /// 还有的话，下一页是第几页。
    pub next: Option<usize>,
}

impl<T> Page<'_, T> {
    /// 列了几个：第一页写个数（`50`），后面几页写第几个到第几个（`51-62`）。
    pub(super) fn shown(&self) -> String {
        match self.before {
            0 => self.items.len().to_string(),
            before => format!("{}-{}", before + 1, before + self.items.len()),
        }
    }

    /// 接在列完以后的那一行：还有的说下一页是第几页，没有的是空的。
    pub(super) fn more(&self, call: &Call) -> String {
        match self.next {
            Some(next) => {
                let next = next.to_string();
                let text = call.answers.text("more", &[("page", &next)]);
                format!("{}\n", text.trim_end())
            }
            None => String::new(),
        }
    }
}

/// 从不空的 `all` 里翻到第 `page` 页，一页 `size` 个。
///
/// # Errors
///
/// 没有这一页的，说有几页（`bad-args` 的 `detail`）。
pub(super) fn turned<T>(all: &[T], page: usize, size: usize) -> Result<Page<'_, T>, String> {
    let before = (page - 1).saturating_mul(size);
    if before >= all.len() {
        return Err(format!("page must be 1 to {}", all.len().div_ceil(size)));
    }
    let end = all.len().min(before + size);
    Ok(Page {
        items: &all[before..end],
        before,
        next: (end < all.len()).then_some(page + 1),
    })
}

#[cfg(test)]
mod tests;

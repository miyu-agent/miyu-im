//! 群文件（施工 I-12，设计 18 第十一节「群文件」「下载文件」）：`qq_group_files {folder?, file?}`，只给群。不写 `file` 的列一层：
//! 最外一层，或者 `folder` 那个文件夹（编号照列出来的）；文件夹写 `[folder] <名字> (id=<编号>, <几个> files)`，文件写
//! `<名字> (id=<编号>, <多大>, <哪天传的>, by <谁传的>)`，`; ` 隔开，最多列 200 样（施工 I-328）。写了 `file` 的（编号照列出来的）问 QQ 要下载地址、
//! 下下来存进这个会话工作区的 `qq-files/`，回路径（同头像、取文件）。
//!
//! 施工 I-204（项目主人 11-10：群文件永久空间满了传不上去，要能让她清）：`delete` 写文件编号的删掉（I-328 起能写几个，逗号隔开，
//! 一次最多 50 个）。只听管理的人：
//! 这一轮是终端管理员、卡片上「允许使用管理员命令的用户」直接叫她开的才删（`Call::commanded`：@、引用她、触发词叫起来的，这一轮
//! 在回的每一条都是管理的人发的；看一眼、概率抽中、定时任务开的，普通群友的话并进来的都不算），别的答 `managers-only`、不动
//! （程序拦，不靠她自觉）。QQ
//! 那头她得是群主、管理员，或者文件是她传的，不然 QQ 拒，照它说的答。

use serde_json::Value;

use miyu_im::chat::{GroupFiles, Id, To};
use miyu_im::toolset::{Call, NAME, Planned, UNLIMITED, clean};

use super::QqTools;
use super::args::{bad_args, group_only, optional_text};
use super::lookup::{Undone, fetched, said, undone};

/// 一个大小，照人的单位（施工 I-185 下下挪进宿主，传文件同用）。
pub(crate) use miyu_im::toolset::common::send_file::size;

/// 一层最多列几样（施工 I-328，2026-12-08 项目主人：让她清群文件，189 个只列得出 30 个）：原来照 `members_shown`（30）。
const SHOWN: usize = 200;

/// 一次最多删几个。
const DELETED: usize = 50;

/// 一层群文件列成一段（纯逻辑）：交回（列的几样、一共几样、那一段）。名字洗过，最多 `shown` 样，文件夹在前。
pub(crate) fn listed(files: &GroupFiles, shown: usize) -> (usize, usize, String) {
    let text = |name: &str| clean(name, NAME).unwrap_or_default();
    let mut all: Vec<String> = files
        .folders
        .iter()
        .map(|(id, name, count)| format!("[folder] {} (id={id}, {count} files)", text(name)))
        .collect();
    all.extend(files.files.iter().map(|file| {
        // 什么时候传的（施工 I-328）：照本机的时区写到那一天。
        let at = file
            .uploaded
            .map(miyu_im::toolset::clock)
            .and_then(|at| at.get(..10).map(|day| format!(", {day}")))
            .unwrap_or_default();
        let by = file
            .uploader
            .as_deref()
            .map(text)
            .filter(|by| !by.is_empty())
            .map(|by| format!(", by {by}"))
            .unwrap_or_default();
        format!(
            "{} (id={}, {}{at}{by})",
            text(&file.name),
            file.id,
            size(file.size)
        )
    }));
    let total = all.len();
    let list: Vec<String> = all.into_iter().take(shown).collect();
    (list.len(), total, list.join("; "))
}

/// 下下来的群文件存成什么名字（纯逻辑）：列表里这个文件的名字 `listed`（施工 I-16：SnowLuma 的下载地址里 `fname=` 写的是文件
/// 编号）；没有的照下载地址里的 `fname=`（先解开 `%XX`；就是编号的不算）；都没有的 `group-file-<编号>`。名字都洗过、去掉路径。
pub(crate) fn saved_name(listed: Option<&str>, url: &str, file: &str) -> String {
    let bare = |id: &str| id.trim_matches('/').to_string();
    let from_url = url
        .split(['?', '&'])
        .find_map(|part| part.strip_prefix("fname="))
        .map(decoded)
        .filter(|name| bare(name) != bare(file));
    let named = listed
        .map(str::to_string)
        .into_iter()
        .chain(from_url)
        .find_map(|name| plain(&name));
    named.unwrap_or_else(|| {
        let id: String = file
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(32)
            .collect();
        format!("group-file-{id}")
    })
}

/// 一个名字去掉路径、洗过；剩下空的、`.`、`..` 的不算。
fn plain(name: &str) -> Option<String> {
    let last = name.rsplit(['/', '\\']).next().unwrap_or(name);
    clean(last, NAME).filter(|name| !name.trim().is_empty() && name != "." && name != "..")
}

/// 解开地址里的 `%XX`（平台给的文件名是这样写的）；不成对的 `%` 照原样，解出来不是 UTF-8 的那几个字节换成替换字符。
fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = bytes
            .get(at + 1..at + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (bytes[at], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `qq_group_files` 的一次调用（模块的说明）。私聊里调到的答只给群（`venues` 不给，照说不会），参数写错的说哪个（施工 I-17）。
pub(super) fn group_files(tools: &QqTools, call: Call) -> Planned {
    let To::Group(group) = call.to.clone() else {
        return group_only(&call);
    };
    // 施工 I-17：写错的说哪个参数。
    for key in ["folder", "file", "delete"] {
        let bad = match key {
            "folder" => "folder must be a folder id",
            "delete" => "delete must be a file id",
            _ => "file must be a file id",
        };
        if let Err(bad) = optional_text(&call.args, key, bad) {
            return bad_args(&call, bad);
        }
    }
    let wait = tools.wait;
    let text = |key: &str| {
        let written = call.args[key].as_str().filter(|text| !text.is_empty());
        written.map(str::to_string)
    };
    let (delete, file) = (text("delete"), text("file"));
    // 删只听管理的人（施工 I-204）：当场挡下，不问 QQ。
    if delete.is_some() && !call.commanded {
        return Planned::Now(call.answers.say("managers-only", &[], true));
    }
    Planned::later(async move {
        let done = match (delete, file) {
            (Some(files), _) => deleting(&call, group, &files).await,
            (None, Some(file)) => download(&call, group, &file, wait).await,
            (None, None) => listing(&call, group, SHOWN).await,
        };
        done.unwrap_or_else(|undone| said(&call, undone))
    })
}

/// 列一层。
async fn listing(call: &Call, group: Id, shown: usize) -> Result<Value, Undone> {
    let Some(link) = &call.link else {
        return Err(("unreachable", None));
    };
    let folder = call.args["folder"]
        .as_str()
        .filter(|folder| !folder.is_empty());
    let files = link.group_files(&group, folder).await.map_err(undone)?;
    let (count, total, list) = listed(&files, shown);
    if count == 0 {
        return Ok(call.answers.say("no-group-files", &[], false));
    }
    let (count, total) = (count.to_string(), total.to_string());
    Ok(call.answers.say(
        "group-files",
        &[("shown", &count), ("total", &total), ("list", &list)],
        false,
    ))
}

/// `delete` 写的几个文件编号（纯逻辑，施工 I-328）：逗号、空白隔开，重了的只算一次，照写的先后。
pub(crate) fn asked(written: &str) -> Vec<&str> {
    let mut ids: Vec<&str> = Vec::new();
    for id in written
        .split(|c: char| c == ',' || c == '，' || c.is_whitespace())
        .filter(|id| !id.is_empty())
    {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// 删文件（施工 I-204；I-328 起一次能删几个，2026-12-08 项目主人：让她清群文件，一次一个要调一百多次）：`written` 里写的几个编号
/// 一个一个删，最多 [`DELETED`] 个。只写了一个的照旧：QQ 说不行的照它说的答。几个的答删成了几个，没删成的列出编号和 QQ 说的。
async fn deleting(call: &Call, group: Id, written: &str) -> Result<Value, Undone> {
    let Some(link) = &call.link else {
        return Err(("unreachable", None));
    };
    let ids = asked(written);
    if let [file] = ids.as_slice() {
        link.delete_group_file(&group, file).await.map_err(undone)?;
        tracing::info!(target: miyu_im::TARGET, venue = %call.venue, file, "group file deleted");
        return Ok(call.answers.say("group-file-deleted", &[], false));
    }
    if ids.len() > DELETED {
        let most = DELETED.to_string();
        return Ok(call.answers.say("too-many-files", &[("most", &most)], true));
    }
    let (mut done, mut failed) = (0usize, Vec::new());
    for file in &ids {
        match link.delete_group_file(&group, file).await {
            Ok(()) => done += 1,
            Err(error) => {
                let why = match undone(error) {
                    (_, Some(detail)) => detail,
                    (code, None) => code.to_string(),
                };
                failed.push(format!("{file} ({why})"));
            }
        }
    }
    tracing::info!(target: miyu_im::TARGET, venue = %call.venue, done, failed = failed.len(), "group files deleted");
    let failed = match failed.is_empty() {
        true => String::new(),
        false => format!(" Not deleted: {}", failed.join("; ")),
    };
    let (done, asked) = (done.to_string(), ids.len().to_string());
    Ok(call.answers.say(
        "group-files-deleted",
        &[("done", &done), ("asked", &asked), ("failed", &failed)],
        false,
    ))
}

/// 下一个文件存进工作区。
async fn download(
    call: &Call,
    group: Id,
    file: &str,
    wait: std::time::Duration,
) -> Result<Value, Undone> {
    let Some(link) = &call.link else {
        return Err(("unreachable", None));
    };
    let url = link.group_file_url(&group, file).await.map_err(undone)?;
    // 名字照列表里的（她多半刚列过这一层；文件夹照她给的）：列不出来的照下载地址。
    let folder = call.args["folder"]
        .as_str()
        .filter(|folder| !folder.is_empty());
    let listed = link
        .group_files(&group, folder)
        .await
        .ok()
        .and_then(|files| {
            files
                .files
                .into_iter()
                .find(|one| one.id == file)
                .map(|one| one.name)
        });
    let name = saved_name(listed.as_deref(), &url, file);
    let path = fetched(
        &url,
        &name,
        (&call.cwd, std::env::home_dir()),
        (wait, UNLIMITED),
    )
    .await?;
    Ok(call.answers.say("saved", &[("path", &path)], false))
}

#[cfg(test)]
mod tests;

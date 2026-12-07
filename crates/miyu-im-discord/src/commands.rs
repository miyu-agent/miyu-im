//! 斜杠命令（施工 I-324，2026-12-08 项目主人真机验收：Discord 里至少要有 `/stop`、`/clear`；文档 Interactions 的 Application
//! Commands）：Miyu 的命令登记成这个应用的全局命令，Discord 里打 `/` 就列得出来；有人用了，平台经 Gateway 推一次互动
//! （`INTERACTION_CREATE`），这里先答掉它（不答的 3 秒后平台说应用没响应），再把它写成那个人在那个频道说的一句 `/名字 参数`，
//! 照普通消息交给宿主：认命令、判谁能用、回执都是宿主和核心原有的那一套（同 QQ、Telegram 里打字发的 `/stop`）。
//!
//! - 登记（[`build`]）：名字照 Discord 的规矩，1 到 32 个字，只留小写字母、数字、`-`、`_` 的；说明 1 到 100 个字（没有的照名字）；
//!   每条带一个可以不填的文字参数 `args`；最多 100 条。`todo` 和别的平台的命令（`qq-…`）不登记。默认只给服务器的管理员看（`default_member_permissions` 是 `0`，服务器的
//!   管理员能在「整合」里放开）；私聊里照平台的规矩都看得到。能不能用还是核心判。
//! - 答（[`ack`]）：只有用的人看得见的一句，写他用的那条命令。回执照宿主的发在频道里。

use serde_json::{Value, json};

use miyu_im::chat::MenuItem;

/// 最多登记几条（文档：全局命令 100 条）。
const MOST: usize = 100;

/// 说明最多几个字。
const SUMMARY: usize = 100;

/// 不登记的（2026-12-08 项目主人定）：`todo` 是给终端看的；名字是别的平台开头的（`qq-friends`、`qq-groups` 这些）开的是那个
/// 平台的页面，在 Discord 里用不上。
const SKIPPED: [&str; 1] = ["todo"];

/// 别的平台的命令的名字开头。
const ELSEWHERE: [&str; 2] = ["qq-", "tg-"];

/// 互动的种类：用了一条命令。
const APPLICATION_COMMAND: u64 = 2;

/// 只有用的人看得见（消息的 `flags`）。
const EPHEMERAL: u64 = 1 << 6;

/// 照 Miyu 的命令 `items` 拼要登记的那几条（`PUT /applications/{应用}/commands` 的正文）。
pub fn build(items: &[MenuItem]) -> Vec<Value> {
    let mut names: Vec<&str> = Vec::new();
    let mut commands = Vec::new();
    for item in items {
        let name = item.name.as_str();
        let fits = (1..=32).contains(&name.len())
            && name.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
            });
        let skipped =
            SKIPPED.contains(&name) || ELSEWHERE.iter().any(|other| name.starts_with(other));
        if !fits || skipped || names.contains(&name) || commands.len() >= MOST {
            continue;
        }
        names.push(name);
        let summary = item.summary.trim();
        let summary = if summary.is_empty() { name } else { summary };
        let description: String = summary.chars().take(SUMMARY).collect();
        commands.push(json!({
            "name": name,
            "type": 1,
            "description": description,
            "default_member_permissions": "0",
            "options": [{"type": 3, "name": "args", "description": "args", "required": false}],
        }));
    }
    commands
}

/// 推来的互动 `interaction` 是用了一条命令的：他打的那一句（`/名字`，填了参数的后面跟一个空格和参数）；别的互动是空的。
pub fn typed(interaction: &Value) -> Option<String> {
    if interaction["type"].as_u64() != Some(APPLICATION_COMMAND) {
        return None;
    }
    let name = interaction["data"]["name"].as_str()?;
    let args = interaction["data"]["options"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|option| option["name"] == "args")
        .and_then(|option| option["value"].as_str())
        .map(str::trim)
        .filter(|args| !args.is_empty());
    Some(match args {
        Some(args) => format!("/{name} {args}"),
        None => format!("/{name}"),
    })
}

/// 答掉这次互动：（路径，正文）。不是命令的、没带编号和令牌的是空的。
pub fn ack(interaction: &Value) -> Option<(String, Value)> {
    let said = typed(interaction)?;
    let (id, token) = (interaction["id"].as_str()?, interaction["token"].as_str()?);
    let body = json!({"type": 4, "data": {"content": said, "flags": EPHEMERAL}});
    Some((format!("/interactions/{id}/{token}/callback"), body))
}

/// 把这次互动写成那个人在那个频道说的一句（`MESSAGE_CREATE` 的样子，交 [`crate::receive::event`] 认）：编号用互动的编号，
/// 人是用它的人（服务器里带成员的那一份）。不是命令的是空的。
pub fn said(interaction: &Value) -> Option<Value> {
    let content = typed(interaction)?;
    let author = match &interaction["member"]["user"] {
        Value::Null => interaction["user"].clone(),
        user => user.clone(),
    };
    let mut message = json!({
        "id": interaction["id"], "type": 0, "channel_id": interaction["channel_id"],
        "content": content, "author": author,
        "mentions": [], "mention_roles": [], "attachments": [],
    });
    if interaction["guild_id"].is_string() {
        message["guild_id"] = interaction["guild_id"].clone();
        message["member"] = interaction["member"].clone();
    }
    Some(message)
}

#[cfg(test)]
mod tests;

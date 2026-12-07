//! 收到的一条消息认成宿主的一件事（施工 I-307，设计 14 第 3.2、3.3 节）：`MESSAGE_CREATE` 的内容。
//!
//! - 服务器频道里的交 `Event::Group`，群号是场所那个频道（子区里的算所属频道，[`Known::venue`]）；私聊的交 `Event::Private`。频道表里
//!   没有的、不是场所的频道（语音、论坛）不收。
//! - 只收平常的消息和回复（`type` 0、19）；进群、置顶提示这些系统消息不收。她自己发的不收，只记下在哪（别人回它时找得到子区）。
//! - 别的机器人、webhook 发的（`author.bot`、带 `webhook_id`）：服务器里的照记进聊天记录、不交给她回（`Event::Backfilled`，免得两个
//!   机器人对着回），私聊里的不收。
//! - 名字照服务器里的昵称（`member.nick`）、全局显示名、用户名里最先有的。
//! - 正文里的记号（[`crate::content`]）：@ 人是 `Piece::At`；频道写成 `#频道名`，身份组写成 `@名字`，服务器的表情写成 `:名字:`，时刻
//!   写成 UTC 的字；Markdown 照原样。
//! - 叫没叫她：@ 她；@ 了她那个机器人身份组（人常常点到同名的身份组）；回复她的消息（QQ 那边引用她不算叫她，所以在这里补一个 @ 她，
//!   同 Telegram）。`@everyone`、`@here` 不算。
//! - 带的东西：图取得到（施工 I-311），视频、文件、贴纸只给占位。

use serde_json::Value;

use miyu_im::chat::{
    Event, Fetch, Fetched, Id, Media, MediaKind, Piece, Posted, Recall, Segments, To,
};

use crate::bot::display_name;
use crate::content::{self, Mark};
use crate::known::{Known, Place};

/// 平常的消息、回复。
const KINDS: [u64; 2] = [0, 19];

/// 消息 `message`（`MESSAGE_CREATE` 的内容）交给宿主的那件事；机器人是 `me`。不收的是空的。
pub fn event(me: &Id, message: &Value, known: &Known) -> Option<Event> {
    let id = message["id"].as_str()?;
    let channel = message["channel_id"].as_str()?;
    let author = &message["author"];
    let user = Id::new(author["id"].as_str()?)?;
    known.placed(
        id,
        Place {
            channel: channel.to_string(),
            author: user.as_str().to_string(),
        },
    );
    if &user == me || !KINDS.contains(&message["type"].as_u64().unwrap_or_default()) {
        return None;
    }
    let name = name_of(author, &message["member"]);
    let mut segments = Segments {
        pieces: pieces(me, message["content"].as_str().unwrap_or_default(), known),
        media: media(message, (channel, id)),
        ..Segments::default()
    };
    let replied = &message["referenced_message"];
    if let Some(reply) = message["message_reference"]["message_id"]
        .as_str()
        .filter(|_| message["type"] == 19)
    {
        segments.reply_to = Some(reply.to_string());
        if let Some(by) = replied["author"]["id"].as_str() {
            // 回的那一条和这一条在同一个频道：记下它在哪、谁发的（她引用它、宿主问它时用）。
            known.placed(
                reply,
                Place {
                    channel: channel.to_string(),
                    author: by.to_string(),
                },
            );
            if by == me.as_str() && !segments.at().contains(me) {
                segments.pieces.push(Piece::At(me.clone()));
            }
        }
    }
    let text = segments
        .pieces
        .iter()
        .filter_map(|piece| match piece {
            Piece::Text(text) => Some(text.as_str()),
            Piece::At(_) => None,
        })
        .collect();
    let posted = Posted {
        bot: me.clone(),
        user: user.clone(),
        message_id: id.parse().ok()?,
        time: content::snowflake_time(id),
        name: (!name.is_empty()).then_some(name),
        rank: None,
        text,
        segments,
        poke: None,
    };
    let automated = author["bot"] == true || message["webhook_id"].is_string();
    // 人说的话：记下见过他、那时叫什么（施工 I-326）。
    if !automated && let Some(name) = &posted.name {
        known.saw(user.as_str(), name);
    }
    if message["guild_id"].is_string() {
        let group = Id::new(&known.venue(channel)?)?;
        return Some(match automated {
            true => Event::Backfilled { group, posted },
            false => Event::Group { group, posted },
        });
    }
    if automated {
        return None;
    }
    known.set_dm(user.as_str(), channel);
    Some(Event::Private(posted))
}

/// 照编号取回来的一条消息 `message`（`GET /channels/{频道}/messages/{编号}`，施工 I-325）写成宿主认的：她引用、别人引用的那一条
/// 宿主照它写谁说的、说了什么，带的图照它取（编号同收到的：频道、消息、附件三个号）。`to` 是在哪问的：私聊的写私聊，频道的
/// 写场所那个频道。取回来的不带成员，名字照全局的。
pub fn fetched(me: &Id, message: &Value, known: &Known, to: &To) -> Fetched {
    let channel = message["channel_id"].as_str().unwrap_or_default();
    let id = message["id"].as_str().unwrap_or_default();
    let author = &message["author"];
    let name = name_of(author, &message["member"]);
    Fetched {
        private: matches!(to, To::Private(_)),
        group: match to {
            To::Group(group) => Some(group.clone()),
            To::Private(_) => None,
        },
        user: author["id"].as_str().and_then(Id::new),
        name: (!name.is_empty()).then_some(name),
        segments: Segments {
            pieces: pieces(me, message["content"].as_str().unwrap_or_default(), known),
            media: media(message, (channel, id)),
            ..Segments::default()
        },
    }
}

/// 删了的消息（`MESSAGE_DELETE` 的 `id`、`MESSAGE_DELETE_BULK` 的 `ids`）交给宿主的撤回（施工 I-312，设计 14 第 3.3 节）：平台不说
/// 谁删的，记成发的人自己撤的。只认记着是谁发的那几条（[`Known::place`]）；频道里的照场所（子区里的算所属频道），私聊里对方发的
/// 照私聊，她自己发的、不是场所的频道里的不交。
pub fn deleted(me: &Id, data: &Value, known: &Known) -> Vec<Event> {
    let Some(channel) = data["channel_id"].as_str() else {
        return Vec::new();
    };
    let group = match data["guild_id"].is_string() {
        true => match known.venue(channel).and_then(|venue| Id::new(&venue)) {
            Some(group) => Some(group),
            None => return Vec::new(),
        },
        false => None,
    };
    let one = data["id"].as_str().into_iter();
    let many = data["ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    one.chain(many)
        .filter_map(|id| {
            let user = Id::new(&known.place(id)?.author)?;
            if group.is_none() && &user == me {
                return None;
            }
            Some(Event::Recalled(Recall {
                bot: me.clone(),
                group: group.clone(),
                by: user.clone(),
                user,
                message_id: id.parse().ok()?,
            }))
        })
        .collect()
}

/// 一个人叫什么：服务器里的昵称（`member.nick`），没有的照全局显示名、用户名。
pub fn name_of(user: &Value, member: &Value) -> String {
    match member["nick"].as_str().map(str::trim) {
        Some(nick) if !nick.is_empty() => nick.to_string(),
        _ => display_name(user),
    }
}

/// 正文 `content` 认成的几块（模块的说明）。
fn pieces(me: &Id, content: &str, known: &Known) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    let say = |pieces: &mut Vec<Piece>, text: String| match pieces.last_mut() {
        Some(Piece::Text(last)) => last.push_str(&text),
        _ => pieces.push(Piece::Text(text)),
    };
    for mark in content::marks(content) {
        match mark {
            Mark::Text(text) => say(&mut pieces, text),
            Mark::User(user) => match Id::new(&user) {
                Some(user) => pieces.push(Piece::At(user)),
                None => say(&mut pieces, format!("<@{user}>")),
            },
            Mark::Role(role) if known.my_role(&role) => pieces.push(Piece::At(me.clone())),
            Mark::Role(role) => {
                let name = known.role_name(&role).unwrap_or(role);
                say(&mut pieces, format!("@{name}"));
            }
            Mark::Channel(channel) => {
                // 名字后面带上它算在哪个场所的号（施工 I-329：她照号去查那个频道的聊天记录，`dc_chat_history` 的 `group`；子区写所属
                // 频道的）；不是场所的（语音频道这些）只写名字，不认得的只有号。
                let shown = match (known.channel_name(&channel), known.venue(&channel)) {
                    (Some(name), Some(venue)) => format!("#{name} ({venue})"),
                    (Some(name), None) => format!("#{name}"),
                    (None, _) => format!("#{channel}"),
                };
                say(&mut pieces, shown);
            }
            Mark::Emoji(name) => say(&mut pieces, format!(":{name}:")),
            Mark::Time(seconds) => say(&mut pieces, content::utc(seconds)),
        }
    }
    pieces
}

/// 带的东西：附件照种类给占位（图、视频、别的当文件），贴纸给占位。图取得到（施工 I-311）：编号写成「频道/消息/附件」
/// （[`crate::media::media_id`]，取的时候照它重新取那一条拿新的地址）；视频、文件、贴纸只给占位。
fn media(message: &Value, (channel, message_id): (&str, &str)) -> Vec<Media> {
    let one = |kind, id: &Value, name: &Value, size: &Value| {
        let id = id.as_str().filter(|id| !id.is_empty())?;
        let image = kind == MediaKind::Image;
        Some(Media {
            kind,
            id: match image {
                true => crate::media::media_id(channel, message_id, id),
                false => id.to_string(),
            },
            name: name
                .as_str()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string),
            size: size.as_u64(),
            fetch: image.then_some(Fetch::Image),
            url: None,
        })
    };
    let attachments = message["attachments"].as_array().into_iter().flatten();
    let attached = attachments.filter_map(|attachment| {
        let kind = match attachment["content_type"].as_str().unwrap_or_default() {
            kind if kind.starts_with("image/") => MediaKind::Image,
            kind if kind.starts_with("video/") => MediaKind::Video,
            _ => MediaKind::File,
        };
        one(
            kind,
            &attachment["id"],
            &attachment["filename"],
            &attachment["size"],
        )
    });
    let stickers = message["sticker_items"].as_array().into_iter().flatten();
    let stuck = stickers.filter_map(|sticker| {
        one(
            MediaKind::Sticker,
            &sticker["id"],
            &sticker["name"],
            &Value::Null,
        )
    });
    attached.chain(stuck).collect()
}

#[cfg(test)]
mod tests;

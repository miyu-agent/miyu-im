//! 正文里的记号（施工 I-307，设计 14 第 3.3 节，照官方文档 Reference 的 Message Formatting）：纯逻辑。
//!
//! Discord 的正文是 Markdown，另有几种尖括号的记号：`<@号>`、`<@!号>` 是 @ 人，`<#号>` 是频道，`<@&号>` 是身份组，`<:名字:号>`、
//! `<a:名字:号>` 是服务器自己的表情，`<t:秒>`、`<t:秒:样式>` 是时刻。这里把它们认出来（[`marks`]），收消息的那一头照驱动记着的
//! 名字换成给模型看的字；Markdown 本身照原样留着。

/// 正文里的一块。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    /// 照原样的字。
    Text(String),
    /// @ 了号是它的人。
    User(String),
    /// 提到号是它的频道。
    Channel(String),
    /// @ 了号是它的身份组。
    Role(String),
    /// 服务器自己的表情：名字。
    Emoji(String),
    /// 一个时刻：Unix 秒。
    Time(i64),
}

/// 把正文 `content` 切成几块：认不出的尖括号照原样留在字里。
pub fn marks(content: &str) -> Vec<Mark> {
    let mut out = Vec::new();
    let mut plain = String::new();
    let mut rest = content;
    while let Some(start) = rest.find('<') {
        let (before, from) = rest.split_at(start);
        plain.push_str(before);
        let found = from[1..]
            .find('>')
            .and_then(|end| Some((mark(&from[1..=end])?, end + 2)));
        match found {
            Some((mark, used)) => {
                if !plain.is_empty() {
                    out.push(Mark::Text(std::mem::take(&mut plain)));
                }
                out.push(mark);
                rest = &from[used..];
            }
            None => {
                plain.push('<');
                rest = &from[1..];
            }
        }
    }
    plain.push_str(rest);
    if !plain.is_empty() {
        out.push(Mark::Text(plain));
    }
    out
}

/// 尖括号里面的 `inner` 是哪种记号；不是记号的是空的。
fn mark(inner: &str) -> Option<Mark> {
    let number = |text: &str| {
        (!text.is_empty() && text.len() <= 20 && text.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| text.to_string())
    };
    if let Some(role) = inner.strip_prefix("@&") {
        return number(role).map(Mark::Role);
    }
    if let Some(user) = inner.strip_prefix('@') {
        return number(user.strip_prefix('!').unwrap_or(user)).map(Mark::User);
    }
    if let Some(channel) = inner.strip_prefix('#') {
        return number(channel).map(Mark::Channel);
    }
    if let Some(time) = inner.strip_prefix("t:") {
        let seconds = time.split(':').next().unwrap_or_default();
        return seconds.parse().ok().map(Mark::Time);
    }
    let emoji = inner
        .strip_prefix("a:")
        .or_else(|| inner.strip_prefix(':'))?;
    let (name, id) = emoji.split_once(':')?;
    let named = !name.is_empty()
        && name
            .chars()
            .all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '~');
    (named && number(id).is_some()).then(|| Mark::Emoji(name.to_string()))
}

/// Unix 秒 `seconds` 写成 `YYYY-MM-DD HH:MM UTC`（正文里的时刻记号给模型看的样子；各人的客户端照自己的时区画，这里只能写 UTC）。
pub fn utc(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let of_day = seconds.rem_euclid(86_400);
    // 公历的日子（Howard Hinnant 的 civil_from_days）：从 0000-03-01 起算，400 年一轮。
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_shifted + 2) / 5 + 1;
    let month = if month_shifted < 10 {
        month_shifted + 3
    } else {
        month_shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        of_day / 3600,
        of_day % 3600 / 60
    )
}

/// 雪花号 `id` 里的时刻（Unix 秒）：高位是从 2015-01-01 起的毫秒（文档 Reference 的 Snowflakes）。读不出的是 0。
pub fn snowflake_time(id: &str) -> i64 {
    const EPOCH: u64 = 1_420_070_400_000;
    id.parse::<u64>()
        .ok()
        .and_then(|id| i64::try_from(((id >> 22) + EPOCH) / 1000).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests;

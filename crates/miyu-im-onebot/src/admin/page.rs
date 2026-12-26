//! 群管理在 im 页面上的两块（施工 Q-6，设计 02 第一节第 5、6 条、第四节第 4、5 条）：会话浮窗的「群管理」页（这个群的刷屏处理、
//! 记录、排行），面板（一个群一项：她的身份、按动作筛的记录、排行榜、清空）。写法照核心的界面块，纯逻辑；字是语言到字的表，宿主
//! 照页面的语言挑。
//!
//! 记录一条一行：做了什么、对谁（标题），谁做的、理由（说明），时刻（右边）；禁言的带状态：还在禁言中（`doing`）、已解禁（到期
//! 以前有对这个人的解禁、踢出，`done`）、已过期（`off`）、被后一次禁言覆盖（字写「已覆盖」，状态照 `off`，施工 I-17：以前同一个人两条都写「禁言中」）。

use miyu_im::chat::Id;
use serde_json::{Value, json};

use miyu_im::toolset::{clean, clock, sanitize_widget_text};

use super::groups::{Group, View};
use super::records::{self, Action, By, MuteState, Record, Verdict};
use super::summary::{self, Period};
use super::sync::spoken;

/// 列几条记录、几个人（施工 I-166 起浮窗也列这么多：页面上能搜、20 条以后「再显示」）。
pub(crate) const SHOWN: usize = 50;
/// 界面块单行字段字数上限（同核心 `miyu-config/src/widget.rs`）。
const SHORT: usize = 200;
/// 界面块多行字段字数上限（同核心 `miyu-config/src/widget.rs`）。
const LONG: usize = 2000;

/// 洗一行界面块文字：去控制与改写方向字符，截到 `SHORT` 字。
fn line(text: &str) -> String {
    sanitize_widget_text(text, SHORT, false)
}

/// 洗多行界面块文字：保留 `\n`，去其余控制与改写方向字符，截到 `LONG` 字。
fn multiline(text: &str) -> String {
    sanitize_widget_text(text, LONG, true)
}

/// 一句话的三种语言（写死的字，超长的由界面块校验当场拦下）。
pub(crate) fn t(zh: &str, en: &str, ja: &str) -> Value {
    json!({"zh": zh, "en": en, "ja": ja})
}

/// 拼进了名字、数的一句三种语言：每一种照单行洗过、截到 [`SHORT`] 字。
fn fitted(zh: &str, en: &str, ja: &str) -> Value {
    json!({"zh": line(zh), "en": line(en), "ja": line(ja)})
}

/// 多久，给人看的三种语言（天、小时、分钟各一段，0 的不写，不到一分钟的照一分钟）：`[中文, 英文, 日文]`。
fn lengths(seconds: u64) -> [String; 3] {
    let minutes = seconds.div_ceil(60).max(1);
    let parts = [minutes / 1440, minutes % 1440 / 60, minutes % 60];
    let say = |units: [&str; 3], join: &str| {
        parts
            .iter()
            .zip(units)
            .filter(|(count, _)| **count > 0)
            .map(|(count, unit)| format!("{count}{unit}"))
            .collect::<Vec<_>>()
            .join(join)
    };
    [
        say([" 天", " 小时", " 分钟"], " "),
        spoken(seconds),
        say(["日", "時間", "分"], ""),
    ]
}

/// 一个人：名字，没有的写号。
fn who(name: Option<&str>, user: Id) -> String {
    name.and_then(|name| clean(name, SHORT))
        .unwrap_or_else(|| line(&user.to_string()))
}

/// 一条记录是禁言的话现在怎样：`(状态, 字)`；别的是空的（`records::mute_state`）。
fn mute_state(records: &[Record], index: usize, now: u64) -> Option<(&'static str, Value)> {
    Some(match records::mute_state(records, index, now)? {
        MuteState::Lifted => ("done", t("已解禁", "Unmuted", "解除済み")),
        MuteState::Muted => ("doing", t("禁言中", "Muted", "ミュート中")),
        MuteState::Expired => ("off", t("已过期", "Expired", "期限切れ")),
        // 核心的界面块只认五种状态：照已过期的样子淡着，字写已覆盖。
        MuteState::Overridden => ("off", t("已覆盖", "Overridden", "上書き済み")),
    })
}

/// 记录 `records`（旧的在前）的第 `index` 条一行。
fn item(records: &[Record], index: usize, now: u64) -> Value {
    let record = &records[index];
    let name = who(record.name.as_deref(), record.user.clone());
    let title = match (record.action, record.seconds) {
        (Action::Mute, Some(seconds)) => {
            let [zh, en, ja] = lengths(seconds);
            fitted(
                &format!("禁言 {name} {zh}"),
                &format!("Muted {name} for {en}"),
                &format!("{name} を {ja} ミュート"),
            )
        }
        (Action::Mute, None) => fitted(
            &format!("禁言 {name}"),
            &format!("Muted {name}"),
            &format!("{name} をミュート"),
        ),
        (Action::Unmute, _) => fitted(
            &format!("解禁 {name}"),
            &format!("Unmuted {name}"),
            &format!("{name} のミュートを解除"),
        ),
        (Action::Kick, _) if record.block => fitted(
            &format!("踢出并拉黑 {name}"),
            &format!("Removed and blocked {name}"),
            &format!("{name} を退出させ再参加を拒否"),
        ),
        (Action::Kick, _) => fitted(
            &format!("踢出 {name}"),
            &format!("Removed {name}"),
            &format!("{name} を退出"),
        ),
        (Action::Unblock, _) => fitted(
            &format!("取消拉黑 {name}"),
            &format!("Unblocked {name}"),
            &format!("{name} の参加拒否を解除"),
        ),
        (Action::Join, _) => fitted(
            &format!("入群申请 {name}"),
            &format!("Join request from {name}"),
            &format!("{name} の参加申請"),
        ),
    };
    let by = match &record.by {
        By::Ai => t("AI", "AI", "AI"),
        By::Admin { user, name } => {
            let name = who(name.as_deref(), user.clone());
            fitted(
                &format!("管理员 {name}"),
                &format!("Admin {name}"),
                &format!("管理者 {name}"),
            )
        }
        By::Spam => t("刷屏处理", "Flood rule", "連投稿の処理"),
    };
    let detail = match &record.reason {
        Some(reason) => {
            let mut detail = by.clone();
            for (_, text) in detail.as_object_mut().into_iter().flatten() {
                *text = json!(line(&format!(
                    "{} · {reason}",
                    text.as_str().unwrap_or_default()
                )));
            }
            detail
        }
        None => by,
    };
    let mut item = json!({"title": title, "detail": detail, "right": line(&clock(record.at))});
    // 入群审批（施工 Q-7）：说明是申请人写的，右边是结论。
    if let Some(verdict) = record.verdict {
        let (said, tone) = match verdict {
            Verdict::Approve => (t("通过", "Approved", "承認"), "good"),
            Verdict::Reject => (t("拒绝", "Rejected", "拒否"), "bad"),
            Verdict::Hold => (t("留待人工", "Left to a person", "保留"), "warn"),
        };
        if let Some(comment) = &record.comment {
            item["detail"] = json!(line(comment));
        }
        item["right"] =
            json!([{"text": said, "tone": tone}, {"text": line(&clock(record.at)), "tone": "dim"}]);
    }
    // 禁言的状态写在时刻前面，带语气（设计 02 第一节第 5 条：还在禁言中、已解禁、已过期）。
    if let Some((state, said)) = mute_state(records, index, now) {
        let tone = match state {
            "doing" => "warn",
            "done" => "good",
            _ => "dim",
        };
        item["state"] = json!(state);
        item["right"] =
            json!([{"text": said, "tone": tone}, {"text": line(&clock(record.at)), "tone": "dim"}]);
    }
    item
}

/// 记录 `records`（旧的在前）里动作是 `action`（`all` 是都要）的，新的在前最多 `most` 条：一段 `list`；没有的一段淡字。
fn events(records: &[Record], action: &str, now: u64, most: usize) -> Value {
    let wanted = |record: &Record| match action {
        "mute" => record.action == Action::Mute,
        "unmute" => record.action == Action::Unmute,
        "kick" => record.action == Action::Kick,
        "join" => record.action == Action::Join,
        _ => true,
    };
    let items: Vec<Value> = (0..records.len())
        .rev()
        .filter(|index| wanted(&records[*index]))
        .take(most)
        .map(|index| item(records, index, now))
        .collect();
    match items.is_empty() {
        true => {
            json!({"type": "text", "text": t("还没有记录。", "No records yet.", "記録はまだありません。"), "tone": "dim"})
        }
        false => json!({"type": "list", "items": items}),
    }
}

/// 排行榜 `period` 的一段 `list`，最多 `most` 个人；没有的一段淡字。
fn ranking(records: &[Record], period: Period, now: u64, most: usize) -> Value {
    let items: Vec<Value> = summary::ranking(records, period, now)
        .iter()
        .take(most)
        .enumerate()
        .map(|(index, tally)| {
            let name = who(tally.name.as_deref(), tally.user.clone());
            // 次数是 0 的那一段不写。
            let [zh, en, ja] = lengths(tally.seconds);
            let mut parts: [Vec<String>; 3] = Default::default();
            if tally.mutes > 0 {
                parts[0].push(format!("禁言 {} 次，共 {zh}", tally.mutes));
                parts[1].push(format!("Muted {} times, {en} in all", tally.mutes));
                parts[2].push(format!("ミュート {} 回、計 {ja}", tally.mutes));
            }
            if tally.kicks > 0 {
                parts[0].push(format!("踢出 {} 次", tally.kicks));
                parts[1].push(format!("removed {} times", tally.kicks));
                parts[2].push(format!("退出 {} 回", tally.kicks));
            }
            let detail = fitted(
                &parts[0].join("；"),
                &parts[1].join("; "),
                &parts[2].join("・"),
            );
            let mut item =
                json!({"title": line(&format!("{}. {name}", index + 1)), "detail": detail});
            if let Some(reason) = &tally.reason {
                item["right"] = json!(line(reason));
            }
            item
        })
        .collect();
    match items.is_empty() {
        true => {
            json!({"type": "text", "text": t("这段时间没有管理记录。", "Nobody was moderated in this period.", "この期間に管理された人はいません。"), "tone": "dim"})
        }
        false => json!({"type": "list", "items": items}),
    }
}

/// 筛哪一种动作的那一格（面板、浮窗共用，存进这个群的 `view.action`）。不写名字（施工 I-192，项目主人 11-10：名字删掉、下拉靠左），
/// 选项自己说清楚了。
fn action_field(view: &View) -> Value {
    let option = |value: &str, label: Value| json!({"value": value, "label": label});
    json!({"key": "action", "label": "", "control": "select", "value": view.action, "options": [
        option("all", t("全部", "All", "すべて")), option("mute", t("禁言", "Mutes", "ミュート")),
        option("unmute", t("解禁", "Unmutes", "解除")), option("kick", t("踢人", "Removals", "退出")),
        option("join", t("入群审批", "Join requests", "参加審査"))
    ]})
}

/// 排行榜看多久的那一格（存进这个群的 `view.period`）。同上不写名字（施工 I-192）。
fn period_field(period: Period) -> Value {
    let option = |value: &str, label: Value| json!({"value": value, "label": label});
    json!({"key": "period", "label": "", "control": "select", "value": period.name(), "options": [
        option("week", t("一周", "Week", "一週間")), option("month", t("一个月", "Month", "一か月")), option("all", t("全部", "All", "すべて"))
    ]})
}

/// 存怎么看的一张表（编号 `id`，几格 `fields`）：存了照新的重画。
fn view_form(id: String, fields: Vec<Value>, group: Id) -> Value {
    json!({"type": "form", "id": id, "fields": fields,
        "submit": {"label": t("查看", "Show", "表示"), "call": "admin.view", "params": {"group": group}}})
}

/// 会话浮窗的「群管理」页（群 `group`，设置 `settings`，记录 `records`，成员汇总开没开 `summary`，此刻 `now`）。一个 heading 一张
/// 卡片（施工 I-166）：记录、排行的卡片里各带一格怎么看（和面板上这个群的是同一份），记录照它筛，排行照它看多久。
pub(crate) fn panel(
    group: Id,
    settings: &Group,
    records: &[Record],
    summary: bool,
    now: u64,
) -> Value {
    let spam = settings.spam;
    let view = &settings.view;
    let period = Period::read(&view.period).unwrap_or(Period::Week);
    let mut blocks = vec![
        json!({"type": "heading", "text": t("刷屏处理", "Flood handling", "連投稿の処理")}),
        json!({"type": "form", "id": format!("spam-{group}"), "fields": [
            {"key": "on", "label": t("开启刷屏处理", "Handle floods", "連投稿を処理する"), "hint": t("同一个人连续发 4 条相同的消息，或者连续 5 条平均 2 秒一条或更快时，撤回第一条以外的消息并禁言。一次发多张照片不算。", "When someone sends the same words 4 times in a row, or 5 messages in a row at one every 2 seconds or faster, recall all but the first and mute them. Sending several photos at once doesn't count.", "同じ人が同じ言葉を 4 回続けるか、2 秒に 1 件以上の速さで 5 件続けて送ったら、最初の 1 件以外を取り消してミュートします。写真をまとめて送った場合は数えません。"), "control": "toggle", "value": spam.on},
            {"key": "window", "label": t("相同消息在几秒以内才算", "Same words within seconds", "同じ言葉を何秒以内で数えるか"), "control": "number", "value": spam.window, "min": 10, "max": 3600, "integer": true},
            {"key": "mute", "label": t("禁言几分钟", "Mute minutes", "ミュートする分"), "control": "number", "value": spam.mute / 60, "min": 1, "max": 43200, "integer": true}
        ], "submit": {"label": t("保存", "Save", "保存"), "call": "admin.spam", "params": {"group": group}}}),
        json!({"type": "heading", "text": t("入群审批", "Join requests", "参加審査")}),
        json!({"type": "form", "id": format!("approval-{group}"), "fields": [
            {"key": "rule", "label": t("通过条件", "Rule to pass", "承認の条件"), "hint": t("填写可以接受的答案，原样交给 AI 审核；如果群设置了入群问题，问题也会一起交给 AI。不填写时不审核，留给人工处理。", "Write the answers you accept; the AI reviews requests against it as written, with the group's join question. Leave it empty to review by hand.", "受け入れる答えを書きます。AI がそのまま照らし合わせて審査します（グループの参加質問も一緒に）。空なら手動で審査します。"), "control": "textarea", "value": multiline(&settings.approval.rule)}
        ], "submit": {"label": t("保存", "Save", "保存"), "call": "admin.approval", "params": {"group": group}}}),
        json!({"type": "heading", "text": t("最近的管理记录", "Recent moderation", "最近の管理記録")}),
        view_form(
            format!("records-{group}"),
            vec![action_field(view)],
            group.clone(),
        ),
        events(records, &view.action, now, SHOWN),
    ];
    if summary {
        blocks.push(json!({"type": "heading", "text": t("排行榜", "Ranking", "ランキング")}));
        blocks.push(view_form(
            format!("ranking-{group}"),
            vec![period_field(period)],
            group,
        ));
        blocks.push(ranking(records, period, now, SHOWN));
    }
    Value::Array(blocks)
}

/// 面板上一个群（号 `group`、名字 `name`，她在这个群是不是管理员 `admin`，问不到的是空的）的那一项。
pub(crate) fn section(
    (group, name): (Id, Option<&str>),
    admin: Option<bool>,
    (settings, records): (&Group, &[Record]),
    (summary, now): (bool, u64),
) -> Value {
    let (badge, state) = match admin {
        Some(true) => (
            json!({"text": t("管理员", "Admin", "管理者"), "tone": "good"}),
            "good",
        ),
        Some(false) => (
            json!({"text": t("不是管理员", "Not an admin", "管理者ではない"), "tone": "warn"}),
            "warn",
        ),
        None => (
            json!({"text": t("无法获取身份", "Role unknown", "役割不明"), "tone": "dim"}),
            "off",
        ),
    };
    let view = &settings.view;
    let period = Period::read(&view.period).unwrap_or(Period::Week);
    let mut blocks = vec![
        view_form(
            format!("view-{group}"),
            vec![action_field(view), period_field(period)],
            group.clone(),
        ),
        json!({"type": "heading", "text": t("管理记录", "Moderation records", "管理記録")}),
        events(records, &view.action, now, SHOWN),
    ];
    if summary {
        blocks.push(json!({"type": "heading", "text": t("排行榜", "Ranking", "ランキング")}));
        blocks.push(ranking(records, period, now, SHOWN));
    }
    let asked = settings
        .clearing
        .is_some_and(|at| now < at.saturating_add(60));
    let clear = match asked {
        true => t(
            "确认清空（一分钟内再点一次）",
            "Confirm clearing (click again within a minute)",
            "消去を確定（一分以内にもう一度）",
        ),
        false => t(
            "清空这个群的记录",
            "Clear this group's records",
            "このグループの記録を消去",
        ),
    };
    // 清空在最底下单独一张「危险操作」卡片里（施工 I-166，同会话浮窗的「移出」）。
    blocks.push(json!({"type": "heading", "text": t("危险操作", "Danger zone", "危険な操作")}));
    blocks.push(json!({"type": "buttons", "items": [{"label": clear, "action": {"call": "admin.clear", "params": {"group": group}}}]}));
    json!({
        "id": group.to_string(),
        "title": name.and_then(|name| clean(name, SHORT)).unwrap_or_else(|| line(&group.to_string())),
        "subtitle": line(&group.to_string()),
        "badge": badge,
        "state": state,
        "blocks": blocks,
    })
}

#[cfg(test)]
mod tests;

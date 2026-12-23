//! Discord 的工具（施工 I-310，设计 14 第 3.5 节）：真核心拉起真程序，连本机的假 Discord，模型照剧本调 `dc_*`。`dc_skip_reply` 这一轮
//! 不发；`dc_quote` 照 im 的聊天记录认频道里有的那一条，发出去的带 `message_reference`；`dc_mention` 认在这个频道里说过话的人，
//! 字里写 `<@号>`、`allowed_mentions.users` 只放那个号；`dc_chat_history` 照 im 的记录答。

use serde_json::json;

use miyu_session::testkit::{Play, Script};

use crate::support::discord::{ALICE, CHANNEL, WHEN_CALLED, guild, said, started_ruled, until_dc};
use crate::support::discord_api::{BOT_ID, FakeDiscord};
use crate::support::events::{of_kind, until_events};
use crate::support::*;

/// Discord 的「其他群」打开、每一步都发（同 `discord_chat`）。
const CARDS: &str = r#"{"others": {"dc": {"groups": {"on": true, "final_only": false}}}}"#;

/// Alice 先说的一条（只记下）。
const FIRST: &str = "1300000000000000050";

/// 频道的场所编号。
fn venue() -> String {
    format!("dc:{BOT_ID}:group:{CHANNEL}")
}

/// 叫她的一句：@ 她。
fn calling(text: &str) -> String {
    format!("<@{BOT_ID}> {text}")
}

/// 起：Alice 先说一句「今晚吃火锅」（只记下），等它进了记录。
async fn started_after_alice(fake: &FakeDiscord, script: Script) -> Home {
    let (home, mut open) = started_ruled(fake, script, Some(CARDS), WHEN_CALLED).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    fake.dispatch("MESSAGE_CREATE", said(FIRST, CHANNEL, "今晚吃火锅"));
    until_events(&home.root, &venue(), |events| {
        !of_kind(events, "message.user").is_empty()
    })
    .await;
    home
}

/// 等这个频道的第 `turn` 轮完：交回这时的全部工具结果的字，照先后。
async fn results(home: &Home, turn: usize) -> Vec<String> {
    let events = until_events(&home.root, &venue(), |events| {
        of_kind(events, "turn.ended").len() >= turn
    })
    .await;
    of_kind(&events, "tool.result")
        .iter()
        .map(|result| {
            result["body"]["blocks"][0]["text"]
                .as_str()
                .unwrap_or_default()
                .trim_end()
                .to_string()
        })
        .collect()
}

/// Discord 的那一句 `discord/tool-results/<name>.txt`，去掉行尾。
fn dc_sentence(name: &str) -> String {
    let path = resources().join(format!("packages/im/data/discord/tool-results/{name}.txt"));
    std::fs::read_to_string(path)
        .expect("读得出")
        .trim_end()
        .to_string()
}

#[tokio::test]
async fn she_skips_the_turn_with_dc_skip_reply_and_sends_nothing() {
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([
        Play::calls(&[("dc_skip_reply", "{}")]),
        Play::Says("不该发"),
    ]);
    let home = started_after_alice(&fake, script.clone()).await;
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000051", CHANNEL, &calling("在吗")),
    );
    until_events(&home.root, &venue(), |events| {
        !of_kind(events, "turn.ended").is_empty()
    })
    .await;
    assert_eq!(results(&home, 1).await, [dc_sentence("skipped")]);
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert!(fake.messages().is_empty(), "{:?}", fake.messages());
    // 频道里的工具面：Discord 的那一套，加上别的平台本机也能用的几件（施工 I-322，核心 IM-7：QQ 的发消息、查聊天记录这些，
    // 照预设开关）；别的平台只在群、私聊里用的（引用、@、不回复）没有。
    let (_, request) = script.requests().into_iter().last().expect("请求过模型");
    let names: Vec<String> = request.tools.iter().map(|tool| tool.name.clone()).collect();
    for wanted in [
        "dc_skip_reply",
        "dc_send",
        "dc_quote",
        "dc_mention",
        "dc_chat_history",
        "dc_activity_ranking",
        "dc_token_usage",
    ] {
        assert!(
            names.iter().any(|name| name == wanted),
            "{wanted}：{names:?}"
        );
    }
    for wanted in ["qq_send", "qq_chat_history"] {
        assert!(
            names.iter().any(|name| name == wanted),
            "{wanted}：{names:?}"
        );
    }
    assert!(
        !names.iter().any(|name| {
            [
                "qq_quote",
                "qq_mention",
                "qq_skip_reply",
                "qq_recall",
                "tg_quote",
            ]
            .contains(&name.as_str())
        }),
        "{names:?}"
    );
    home.stop_extensions().await;
}

#[tokio::test]
async fn dc_quote_makes_the_next_message_reference_that_one() {
    let fake = FakeDiscord::start(true).await;
    let args: &'static str = format!(r#"{{"msg":"{FIRST}"}}"#).leak();
    let script = Script::new([Play::calls(&[("dc_quote", args)]), Play::Says("看这条")]);
    let home = started_after_alice(&fake, script).await;
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000051", CHANNEL, &calling("引用一下")),
    );
    let (channel, sent) = fake.until_message(1).await;
    assert_eq!(channel, CHANNEL, "{sent}");
    assert_eq!(sent["message_reference"]["message_id"], FIRST, "{sent}");
    // 引用别人的话一起叫发那一条的人（同 QQ「引用必带 @」）：照回复自带的提醒，不在字里再写一遍。
    assert_eq!(sent["allowed_mentions"]["replied_user"], true, "{sent}");
    assert_eq!(sent["content"], "看这条", "{sent}");
    assert_eq!(results(&home, 1).await, [dc_sentence("quoted")]);
    home.stop_extensions().await;
}

#[tokio::test]
async fn dc_mention_pings_only_the_named_person_who_has_spoken() {
    let fake = FakeDiscord::start(true).await;
    let args: &'static str = format!(r#"{{"users":["{ALICE}"]}}"#).leak();
    let script = Script::new([Play::calls(&[("dc_mention", args)]), Play::Says("看这里")]);
    let home = started_after_alice(&fake, script).await;
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000051", CHANNEL, &calling("叫一下她")),
    );
    let (_, sent) = fake.until_message(1).await;
    let content = sent["content"].as_str().unwrap_or_default();
    assert!(content.contains(&format!("<@{ALICE}>")), "{sent}");
    assert_eq!(sent["allowed_mentions"]["users"], json!([ALICE]), "{sent}");
    assert_eq!(sent["allowed_mentions"]["parse"], json!([]), "{sent}");
    let found = results(&home, 1).await;
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("Your next message will @"),
        "{found:?}"
    );
    home.stop_extensions().await;
}

#[tokio::test]
async fn what_was_said_while_cut_off_is_answered_after_resuming() {
    // 续接时 Discord 补发断着的时候的事（施工 I-358）。慢机器上心跳赶不及也会断一下，上面几条测试靠的就是这样不丢。
    let fake = FakeDiscord::start(true).await;
    let home = started_after_alice(&fake, Script::new([Play::Says("在的")])).await;
    fake.cut();
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000051", CHANNEL, &calling("在吗")),
    );
    let (channel, sent) = fake.until_message(1).await;
    assert_eq!(channel, CHANNEL, "{sent}");
    assert_eq!(sent["content"], "在的", "{sent}");
    home.stop_extensions().await;
}

#[tokio::test]
async fn dc_chat_history_finds_what_was_said_in_this_channel() {
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([
        Play::calls(&[("dc_chat_history", r#"{"query":"火锅"}"#)]),
        Play::Says("查到了"),
    ]);
    let home = started_after_alice(&fake, script).await;
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000051", CHANNEL, &calling("查查")),
    );
    fake.until_message(1).await;
    let found = results(&home, 1).await;
    let history = found.last().expect("查了记录");
    assert!(
        history.contains(&format!("msg={FIRST}: 今晚吃火锅")),
        "{history}"
    );
    home.stop_extensions().await;
}

#[tokio::test]
async fn a_qq_tool_called_from_a_discord_channel_is_done_like_from_the_terminal() {
    // 施工 I-322（核心 IM-7，2026-12-08 项目主人定）：别的平台登记了 `local` 的工具在场所会话里也给。Discord 的频道里调
    // `qq_chat_history`：核心收这一次调用（原来工具面里没有它，调不了），im 照本机的会话调它办（原来当成对不上的平台、不叫驱动
    // 做）。这里 QQ 没连着，本机的会话里调也是答够不着（`outreach.rs`）；连着的照 `outreach.rs`、`elsewhere.rs` 那几个测试的办。
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([
        Play::calls(&[("qq_chat_history", r#"{"query":"火锅"}"#)]),
        Play::Says("查到了"),
    ]);
    let home = started_after_alice(&fake, script).await;
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000055", CHANNEL, &calling("查查 QQ 那边")),
    );
    fake.until_message(1).await;
    let found = results(&home, 1).await;
    let answered = found.last().expect("调了");
    assert!(answered.contains("QQ is not reachable"), "{answered}");
    let log = std::fs::read_to_string(miyu_im::dirs::log_file(&home.root)).unwrap_or_default();
    assert!(
        log.contains("platform tool called from another platform"),
        "照本机的会话办的：{log}"
    );
    home.stop_extensions().await;
}

#[tokio::test]
async fn a_channel_written_by_name_is_found_and_an_unknown_name_lists_the_channels() {
    // 施工 I-339（12-09 项目主人报：终端里她五次都把频道写成「主频道」，Discord 的工具一律要号，全报错）：写成名字的照频道表找号。
    // 「#闲聊」认成这个频道（发到正在回的这个频道，答直接回）；没有的名字当场答、列出认得的频道和号，不去问 Discord。
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([
        Play::calls(&[
            ("dc_send", r##"{"group":"#闲聊","text":"测试"}"##),
            ("dc_send", r#"{"group":"主频道","text":"测试"}"#),
        ]),
        Play::Says("好"),
    ]);
    let home = started_after_alice(&fake, script).await;
    fake.dispatch(
        "MESSAGE_CREATE",
        said("1300000000000000056", CHANNEL, &calling("往主频道发一条")),
    );
    fake.until_message(1).await;
    let found = results(&home, 1).await;
    assert_eq!(
        found[found.len() - 2],
        dc_sentence("send-here"),
        "{found:?}"
    );
    let unknown = found.last().expect("调了");
    assert!(
        unknown.starts_with("Not done: nothing here is named 主频道.")
            && unknown.contains(&format!("Miyu 测试服 #闲聊 ({CHANNEL})")),
        "{unknown}"
    );
    let posted: Vec<String> = fake
        .calls()
        .into_iter()
        .filter(|(method, path, _)| method == "POST" && path.ends_with("/messages"))
        .map(|(_, path, _)| path)
        .collect();
    assert!(
        posted
            .iter()
            .all(|path| *path == format!("/channels/{CHANNEL}/messages")),
        "名字没当成号去问 Discord：{posted:?}"
    );
    home.stop_extensions().await;
}

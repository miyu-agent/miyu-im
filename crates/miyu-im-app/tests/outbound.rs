//! 出站链（施工 O-25 上，`onebot.md` 第一条「群里怎么叫她」第 9 条、「怎么走」第 10 条）：真核心拉起真桥、假 NapCat、她照台词
//! 说（`support/speaking.rs`）。漏进正文的工具调用清掉；只有空白的、整条括号旁白的、整条是工具调用的不发；同一轮说两遍一样的
//! 只发一次（她连着说的后一句引用）；隔了 4 条别人的话以后回，第一段带引用、后面几段不带；隔够了两条、隔够了时候，第一段引用连着 @（施工 I-137：@ 跟着引用走）；刚说完紧接着回，
//! 两样都不带；她自己用 `qq_quote` 挑了的（施工 I-31）引用她挑的、不 @；她自己用 `qq_mention` @ 了人的（施工 I-45）只 @ 她挑的，
//! 不自动引用、不自动 @；她挑了引用再用 `qq_send` 发到本群的不发、叫她直接回（施工 I-293，撤掉 I-283 照回复带上的那一手）。私聊（进程里的桥）不带，同一轮说两遍一样的也只发一次。

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::support::group::*;
use crate::support::speaking::{Line, Lines};
use crate::support::*;

/// 出厂参数的群：清理、去重。
const PLAIN: i64 = 777;

/// 一段最多 4 个字、@ 要隔一个小时的群：引用。
const QUOTED: i64 = 778;

/// @ 隔一秒就够的群。
const PROMPT: i64 = 779;

/// 群里的两个别人。
const LIN: i64 = 20002;
const JIE: i64 = 20003;

/// 系统的场所规则：别人的话只记下；[`QUOTED`]、[`PROMPT`] 照上面改出站的参数。
const RULES: &str = "[[rule]]\nmatch = { kind = \"group\" }\n\n\
    [[rule]]\nmatch = { kind = \"group\", group = [778] }\noutbound = { split_chars = 4, mention_after = \"1h\" }\n\n\
    [[rule]]\nmatch = { kind = \"group\", group = [779] }\noutbound = { mention_after = \"1s\" }\n";

/// 假 NapCat 认得的群成员：她自己，她 `qq_mention` 的小林（施工 I-45）。
const MEMBERS: &[Member] = &[(BOT, "米尤", "miyu"), (LIN, "小林", "lin")];

/// 她 @ 小林（施工 I-296）。
const LIN_MENTION: &str = r#"{"users":[20002]}"#;

/// 群号是 `group` 的场所编号。
fn venue(group: i64) -> String {
    format!("qq:30003:group:{group}")
}

/// 终端管理员在群 `group` 里 @ 她：第 `message` 条。
fn admin_calls(napcat: &Answering, group: i64, message: i64) {
    let words = json!([at(BOT), plain(" 在吗")]);
    napcat.send(group_frame(
        group,
        ADMIN,
        message,
        words,
        ("终端管理员", "o"),
    ));
}

/// 别人 `user` 在群 `group` 里说一句没冲她来的：第 `message` 条。
fn other_says(napcat: &Answering, group: i64, user: i64, message: i64) {
    let words = json!([plain("随便聊聊")]);
    napcat.send(group_frame(group, user, message, words, ("路人", "p")));
}

/// 等到群 `group` 里有 `n` 条 `kind` 的事件：交回那时的全部事件。
async fn until_count(home: &Home, group: i64, kind: &str, n: usize) -> Vec<Value> {
    until_events(&home.root, &venue(group), |events| {
        of_kind(events, kind).len() == n
    })
    .await
}

/// 一段字。
fn words(text: &str) -> Value {
    json!({"type": "text", "data": {"text": text}})
}

#[tokio::test]
async fn leaks_are_cleaned_and_blanks_asides_and_bare_calls_are_not_sent() {
    let lines = Lines::new([
        Line::says("<tool_call>{\"name\": \"x\"}</tool_call>看到了"),
        Line::says("（眨眨眼）"),
        Line::says(" \n\u{200b} "),
        Line::says("<function=x>{}</function>"),
        Line::says("好"),
    ]);
    let (home, mut napcat, _) = started_by(Arc::new(lines), RULES, MEMBERS).await;
    for message in 1..=5 {
        admin_calls(&napcat, PLAIN, message);
        until_count(&home, PLAIN, "turn.ended", message as usize).await;
    }
    assert_eq!(napcat.group_message(PLAIN).await, [words("看到了")]);
    assert_eq!(napcat.group_message(PLAIN).await, [words("好")]);
    assert!(napcat.pending().is_none(), "别的都没发");
    let log = run_log(&home.root);
    for why in ["aside", "blank", "leaked"] {
        assert!(
            log.contains(&format!("why={why}")),
            "丢了的记一行：{why}\n{log}"
        );
    }
    assert!(!log.contains("眨眨眼"), "原文不进运行日志");
    stopped(home).await;
}

#[tokio::test]
async fn saying_the_same_twice_in_a_turn_sends_it_once() {
    let (release, released) = oneshot::channel();
    let lines = Lines::new([
        Line::calls("我在看这个问题"),
        Line::calls("我在看这个问题！").released_by(released),
        Line::says("看完了"),
    ]);
    let (home, mut napcat, _) = started_by(Arc::new(lines), RULES, MEMBERS).await;
    admin_calls(&napcat, PLAIN, 1);
    assert_eq!(napcat.group_message(PLAIN).await, [words("我在看这个问题")]);
    // 前一句发出去了再说下一句（O-25 上照 `venue.delivered` 去重时要等；O-25 中照入队算，等着也不碍事）：真跑时两句之间
    // 隔一次请求模型。
    until_count(&home, PLAIN, "venue.delivered", 1).await;
    release.send(()).expect("她在等");
    let quote = json!({"type": "reply", "data": {"id": "1"}});
    assert_eq!(
        napcat.group_message(PLAIN).await,
        [quote, at(ADMIN.to_string()), words(" "), words("看完了")],
        "她连着说，群里最后一条是她自己的：引用分清在回谁，引用了就一起 @（施工 I-216）"
    );
    let events = until_count(&home, PLAIN, "venue.delivered", 2).await;
    let texts: Vec<Value> = of_kind(&events, "venue.delivered")
        .iter()
        .map(|one| one["body"]["text"].clone())
        .collect();
    assert_eq!(
        texts,
        ["我在看这个问题", "看完了"],
        "重复的那一句不发、不记"
    );
    assert!(run_log(&home.root).contains("why=repeated"));
    stopped(home).await;
}

#[tokio::test]
async fn four_others_later_only_the_first_piece_quotes() {
    let (release, released) = oneshot::channel();
    let lines = Lines::new([Line::says("看到大家了").released_by(released)]);
    let (home, mut napcat, _) = started_by(Arc::new(lines), RULES, MEMBERS).await;
    admin_calls(&napcat, QUOTED, 21);
    // 她还没开口，别人说了四句。
    for (n, user) in [LIN, JIE, LIN, JIE].into_iter().enumerate() {
        other_says(&napcat, QUOTED, user, 22 + n as i64);
    }
    until_count(&home, QUOTED, "message.user", 5).await;
    release.send(()).expect("她在等");
    let quote = json!({"type": "reply", "data": {"id": "21"}});
    assert_eq!(
        napcat.group_message(QUOTED).await,
        [quote, at(ADMIN.to_string()), words(" "), words("看到大家")],
        "第一段引用终端管理员那一条，引用了就一起 @，不看 `mention_after`（施工 I-216）"
    );
    assert_eq!(
        napcat.group_message(QUOTED).await,
        [words("了")],
        "后面几段不带"
    );
    stopped(home).await;
}

#[tokio::test]
async fn a_while_later_with_others_talking_she_quotes_and_mentions_but_not_right_away() {
    let (release, released) = oneshot::channel();
    let lines = Lines::new([
        Line::says("在"),
        Line::says("嗯，刚才在忙").released_by(released),
    ]);
    let (home, mut napcat, _) = started_by(Arc::new(lines), RULES, MEMBERS).await;
    // 刚说完紧接着回：两样都不带。
    admin_calls(&napcat, PROMPT, 31);
    assert_eq!(napcat.group_message(PROMPT).await, [words("在")]);
    until_count(&home, PROMPT, "turn.ended", 1).await;
    // 再叫她，她还没开口，别人说了两句，过了一秒多。
    admin_calls(&napcat, PROMPT, 32);
    until_count(&home, PROMPT, "turn.started", 2).await;
    other_says(&napcat, PROMPT, LIN, 33);
    other_says(&napcat, PROMPT, LIN, 34);
    until_count(&home, PROMPT, "message.user", 4).await;
    tokio::time::sleep(Duration::from_millis(1100)).await;
    release.send(()).expect("她在等");
    let quote = json!({"type": "reply", "data": {"id": "32"}});
    let mention = json!({"type": "at", "data": {"qq": ADMIN.to_string()}});
    assert_eq!(
        napcat.group_message(PROMPT).await,
        [quote, mention, words(" "), words("嗯，刚才在忙")],
        "隔了两条引用，@ 跟着引用一起带（施工 I-137）"
    );
    stopped(home).await;
}

#[tokio::test]
async fn private_replies_carry_neither_and_are_not_repeated() {
    let lines = Lines::new([
        Line::calls("我在看这个问题"),
        Line::calls("我在看这个问题！"),
        Line::says("看完了"),
    ]);
    let home = Home::speaking(Arc::new(lines));
    let bridge = bridge(&home).await;
    let mut napcat = admin_napcat(bridge.port).await;
    napcat.admin_says(41, "在吗").await;
    // 私聊的回话只有一个文字段（`reply` 验）：不带引用、@。
    assert_eq!(napcat.reply().await, "我在看这个问题");
    assert_eq!(napcat.reply().await, "看完了", "同一轮重复的那一句不发");
    bridge.stop().await.expect("停得下");
}

#[tokio::test]
async fn a_quote_she_picks_replaces_the_automatic_quote_and_mentions_its_author() {
    // 同上一条的情形（该自动 @ 叫她的人了），她先 `qq_quote` 挑了一条（施工 I-31）：引用她挑的、@ 发那一条的小林（施工 I-258，
    // 同 QQ 客户端），不再 @ 叫她的人。
    let (release, released) = oneshot::channel();
    let lines = Lines::new([
        Line::says("在"),
        Line::uses("", "qq_quote", r#"{"msg":"555"}"#),
        Line::says("说的是这条").released_by(released),
    ]);
    let (home, mut napcat, _) = started_by(Arc::new(lines), RULES, MEMBERS).await;
    napcat.stock_message(
        555,
        json!({"message_type": "group", "group_id": PROMPT, "user_id": LIN, "message": []}),
    );
    admin_calls(&napcat, PROMPT, 31);
    assert_eq!(napcat.group_message(PROMPT).await, [words("在")]);
    until_count(&home, PROMPT, "turn.ended", 1).await;
    admin_calls(&napcat, PROMPT, 32);
    until_count(&home, PROMPT, "turn.started", 2).await;
    other_says(&napcat, PROMPT, LIN, 33);
    until_count(&home, PROMPT, "message.user", 3).await;
    tokio::time::sleep(Duration::from_millis(1100)).await;
    release.send(()).expect("她在等");
    let quote = json!({"type": "reply", "data": {"id": "555"}});
    let mention = json!({"type": "at", "data": {"qq": LIN.to_string()}});
    assert_eq!(
        napcat.group_message(PROMPT).await,
        [quote, mention, words(" "), words("说的是这条")],
        "引用她挑的那一条，@ 发它的小林"
    );
    stopped(home).await;
}

#[tokio::test]
async fn sending_to_this_group_with_the_send_tool_is_refused_and_she_replies() {
    // 施工 I-293（12-04 主群真机，撤掉 I-283 照回复办的那一手）：她先 `qq_quote` 挑了一条，再用主动发消息 `qq_send` 发到本群：
    // 不发，答一句叫她直接回；她接着照常回，回话带她挑的引用、@ 发它的小林。本群只收到这一条，不记 `reached`。
    let lines = Lines::new([
        Line::uses("", "qq_quote", r#"{"msg":"555"}"#),
        Line::uses("", "qq_send", r#"{"group":779,"text":"说的是这条"}"#),
        Line::says("说的是这条"),
    ]);
    let (home, mut napcat, _) = started_by(Arc::new(lines), RULES, MEMBERS).await;
    napcat.stock_message(
        555,
        json!({"message_type": "group", "group_id": PROMPT, "user_id": LIN, "message": []}),
    );
    admin_calls(&napcat, PROMPT, 41);
    let quote = json!({"type": "reply", "data": {"id": "555"}});
    let mention = json!({"type": "at", "data": {"qq": LIN.to_string()}});
    assert_eq!(
        napcat.group_message(PROMPT).await,
        [quote, mention, words(" "), words("说的是这条")],
        "她直接回的那一条带她挑的引用"
    );
    let events = until_count(&home, PROMPT, "turn.ended", 1).await;
    let refused = of_kind(&events, "tool.result")
        .into_iter()
        .filter(|one| {
            one["body"]["blocks"][0]["text"]
                .as_str()
                .is_some_and(|text| text.starts_with("Not sent: this is the chat you are in."))
        })
        .count();
    assert_eq!(refused, 1, "主动发到本群的答了一句不发：{events:#?}");
    let reached = of_kind(&events, "context.injected")
        .into_iter()
        .filter(|one| one["body"]["kind"] == "reached")
        .count();
    assert_eq!(reached, 0, "没发过，不记她先找的人：{events:#?}");
    assert!(
        tokio::time::timeout(Duration::from_millis(300), napcat.group_message(PROMPT))
            .await
            .is_err(),
        "本群只收到她回的那一条"
    );
    stopped(home).await;
}

#[tokio::test]
async fn a_quote_with_her_own_mention_does_not_also_mention_its_author() {
    // 施工 I-296（12-04 主群：Black Cat 叫她 @ Shorin，她引用 Black Cat 那一条、@ 了 Shorin，发出去成了「@Black Cat @Shorin」）：
    // 她自己 @ 了人的，引用只引用，只 @ 她挑的人。
    let lines = Lines::new([
        Line::uses("", "qq_quote", r#"{"msg":"555"}"#),
        Line::uses("", "qq_mention", LIN_MENTION),
        Line::says("说的是这条"),
    ]);
    let (home, mut napcat, _) = started_by(Arc::new(lines), RULES, MEMBERS).await;
    napcat.stock_message(
        555,
        json!({"message_type": "group", "group_id": PROMPT, "user_id": ADMIN, "message": []}),
    );
    admin_calls(&napcat, PROMPT, 41);
    let quote = json!({"type": "reply", "data": {"id": "555"}});
    let mention = json!({"type": "at", "data": {"qq": LIN.to_string()}});
    assert_eq!(
        napcat.group_message(PROMPT).await,
        [quote, mention, words(" "), words("说的是这条")],
        "引用终端管理员那一条，只 @ 她挑的小林"
    );
    stopped(home).await;
}

#[tokio::test]
async fn a_mention_she_picks_replaces_the_automatic_quote() {
    // 同「隔了 4 条别人的话」那一条的情形（该自动引用叫她的那一条了），她先 `qq_mention` 了小林（施工 I-45，项目主人 10-27
    // 报的）：只 @ 她挑的人，不自动引用（引用的那一条和 @ 的人对不上）、不自动 @。
    let (release, released) = oneshot::channel();
    let lines = Lines::new([
        Line::uses("", "qq_mention", r#"{"users":[20002]}"#),
        Line::says("看到了").released_by(released),
    ]);
    let (home, mut napcat, _) = started_by(Arc::new(lines), RULES, MEMBERS).await;
    admin_calls(&napcat, QUOTED, 61);
    for (n, user) in [LIN, JIE, LIN, JIE].into_iter().enumerate() {
        other_says(&napcat, QUOTED, user, 62 + n as i64);
    }
    until_count(&home, QUOTED, "message.user", 5).await;
    release.send(()).expect("她在等");
    let mention = json!({"type": "at", "data": {"qq": LIN.to_string()}});
    assert_eq!(
        napcat.group_message(QUOTED).await,
        [mention, words(" "), words("看到了")],
        "只 @ 她挑的小林，不引用终端管理员那一条"
    );
    stopped(home).await;
}

use serde_json::json;
use tokio::sync::oneshot;

use miyu_im::chat::Lead;

use super::{Job, LIMIT, Target, body, prepared, split};
use crate::known::{Known, Place};

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

#[test]
fn short_text_is_one_part_and_long_text_breaks_at_lines() {
    assert_eq!(split("你好", LIMIT), ["你好"]);
    assert_eq!(split("", LIMIT), [""]);
    let line = "一行字。".repeat(50);
    let long = format!(
        "{line}\n{line}\n{line}\n{line}\n{line}\n{line}\n{line}\n{line}\n{line}\n{line}\n{line}"
    );
    let parts = split(&long, LIMIT);
    assert!(parts.len() > 1);
    for part in &parts {
        assert!(units(part) <= LIMIT, "{}", units(part));
        // 断在行尾：每一段都是整行。
        assert!(part.ends_with('。'), "{part}");
    }
    assert_eq!(parts.join("\n"), long);
}

#[test]
fn text_without_breaks_is_cut_hard_without_splitting_a_character() {
    let long = "😀".repeat(1500);
    let parts = split(&long, LIMIT);
    assert!(parts.len() >= 2);
    for part in &parts {
        assert!(units(part) <= LIMIT);
    }
    assert_eq!(parts.concat(), long);
}

#[test]
fn a_code_block_cut_in_the_middle_is_closed_and_reopened_with_its_language() {
    let code: String = (0..400)
        .map(|line| format!("let x{line} = {line};\n"))
        .collect();
    let long = format!("先看代码：\n```rust\n{code}```\n完了。");
    let parts = split(&long, LIMIT);
    assert!(parts.len() >= 2, "{}", parts.len());
    for (index, part) in parts.iter().enumerate() {
        assert!(units(part) <= LIMIT, "第 {index} 段 {}", units(part));
        // 每一段里围栏都成对：各自画得对。
        let fences = part
            .lines()
            .filter(|line| line.trim_start().starts_with("```"))
            .count();
        assert_eq!(fences % 2, 0, "第 {index} 段围栏不成对：{part}");
    }
    assert!(parts[0].ends_with("\n```"));
    assert!(parts[1].starts_with("```rust\n"), "{}", &parts[1][..20]);
    // 代码一行都没丢。
    let joined = parts.join("\n");
    for line in [0, 199, 399] {
        assert!(joined.contains(&format!("let x{line} = {line};")), "{line}");
    }
    assert!(parts.last().expect("有").ends_with("完了。"));
}

fn lead(reply: Option<&str>, at: Option<&str>, more: &[&str]) -> Lead {
    Lead {
        reply: reply.map(str::to_string),
        at: at.map(str::to_string),
        more: more.iter().map(|user| (*user).to_string()).collect(),
        answers: None,
    }
}

#[test]
fn mentions_are_written_in_front_and_listed_as_allowed() {
    let known = Known::default();
    let (parts, users, replied) =
        prepared("来看", &lead(None, Some("300"), &["301", "300"]), &known);
    assert_eq!(parts, ["<@300> <@301> 来看"]);
    assert_eq!(users, ["300", "301"]);
    assert!(!replied);
    let (parts, users, replied) = prepared("好", &lead(None, None, &[]), &known);
    assert_eq!(
        (parts, users.len(), replied),
        (vec!["好".to_string()], 0, false)
    );
}

#[test]
fn quoting_the_person_to_mention_pings_through_the_reply_instead() {
    let known = Known::default();
    known.placed(
        "7",
        Place {
            channel: "10".to_string(),
            author: "300".to_string(),
        },
    );
    // 引用的那一条是 300 发的、又要 @ 300：字里不写，照回复自带的提醒。
    let (parts, users, replied) = prepared("对", &lead(Some("7"), Some("300"), &["301"]), &known);
    assert_eq!(parts, ["<@301> 对"]);
    assert_eq!(users, ["301"]);
    assert!(replied);
    // 引用的那一条是别人发的、不认得的：照字里写。
    let (parts, _, replied) = prepared("对", &lead(Some("8"), Some("300"), &[]), &known);
    assert_eq!(parts, ["<@300> 对"]);
    assert!(!replied);
}

#[test]
fn only_listed_people_are_ever_pinged() {
    let (answer, _answered) = oneshot::channel();
    let job = Job {
        target: Target::Channel("10".to_string()),
        parts: vec![],
        file: None,
        reply: Some("7".to_string()),
        users: vec!["301".to_string()],
        replied: true,
        answer,
    };
    assert_eq!(
        body("@everyone <@301> 对", Some(&job)),
        json!({
            "content": "@everyone <@301> 对",
            "message_reference": {"message_id": "7", "fail_if_not_exists": false},
            "allowed_mentions": {"parse": [], "users": ["301"], "replied_user": true},
        })
    );
    // 后面几条不带引用、谁都不叫。
    assert_eq!(
        body("下一段", None),
        json!({"content": "下一段", "allowed_mentions": {"parse": []}})
    );
}

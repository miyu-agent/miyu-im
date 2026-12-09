//! Discord 的图和文件（施工 I-311，设计 14 第 3.3、3.4 节）：真核心拉起真程序，连本机的假 Discord。频道里叫她的那一条带的图取回来
//! 交给她看（照编号重新取那一条、拿新的地址再下）；私聊里她调 `dc_send` 的 `files`（施工 I-336 起，原来是 `dc_send_file`），工作区里的文件照附件传、带文件名，工作区外面的不传。

use std::path::PathBuf;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;

use miyu_session::testkit::{Play, Script};

use crate::support::discord::{
    ALICE, CHANNEL, WHEN_CALLED, guild, said, started_chatting, started_ruled, until_dc,
};
use crate::support::discord_api::{BOT_ID, FakeDiscord};
use crate::support::events::run_log;
use crate::support::media::{has_blob, pictures, png};
use crate::support::*;

#[tokio::test]
async fn the_picture_of_the_message_calling_her_reaches_her() {
    let fake = FakeDiscord::start(true).await;
    let picture = png(4, 3);
    let url = fake.file("cat.png", picture.clone());
    let script = Script::new([Play::Says("看到了")]);
    let cards = r#"{"others": {"dc": {"groups": {"on": true, "final_only": false}}}}"#;
    let (home, mut open) = started_ruled(&fake, script.clone(), Some(cards), WHEN_CALLED).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    let mut message = said("1300000000000000070", CHANNEL, &format!("<@{BOT_ID}> 看看"));
    message["attachments"] = json!([{
        "id": "8800000000000000001", "filename": "cat.png", "size": picture.len(),
        "content_type": "image/png", "url": url,
    }]);
    // 取的时候照编号重新取这一条（地址会过期）：假的照放着的答。
    fake.stock(CHANNEL, &message);
    fake.dispatch("MESSAGE_CREATE", message);
    fake.until_message(1).await;
    let (_, request) = script.requests().into_iter().next().expect("请求过模型");
    let seen = pictures(&request);
    let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["msg-1300000000000000070-1"], "{request:?}");
    assert!(has_blob(&home, &picture), "存成了 blob");
    let asked: Vec<String> = fake
        .calls()
        .into_iter()
        .map(|(method, path, _)| format!("{method} {path}"))
        // 只看取的那两次：判过要回的那一条上宿主还会贴、摘一个表情（施工 I-312 起 Discord 贴得了）。
        .filter(|call| call.starts_with("GET "))
        .filter(|call| call.contains("1300000000000000070") || call.contains("/attachments/"))
        .collect();
    assert_eq!(
        asked,
        [
            format!("GET /channels/{CHANNEL}/messages/1300000000000000070"),
            "GET /attachments/cat.png".to_string(),
        ],
        "重新取那一条、再下附件"
    );
    let log = run_log(&home.root);
    assert!(!log.contains("picture not fetched"), "{log}");
    home.stop_extensions().await;
}

#[tokio::test]
async fn the_picture_of_the_message_she_is_asked_about_reaches_her() {
    // 施工 I-325（2026-12-08 项目主人真机报：引用别人带图的那一条问她，她说看不了图）：冲她来的那一条引用了别人的一条，
    // 那一条带的图也取给她（驱动照编号取回被引用的那一条，`Link::message`）。
    let fake = FakeDiscord::start(true).await;
    let picture = png(5, 4);
    let url = fake.file("table.png", picture.clone());
    let script = Script::new([Play::Says("看到了")]);
    let cards = r#"{"others": {"dc": {"groups": {"on": true, "final_only": false}}}}"#;
    let (home, mut open) = started_ruled(&fake, script.clone(), Some(cards), WHEN_CALLED).await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    fake.dispatch("GUILD_CREATE", guild(BOT_ID));
    // 别人先发了一条带图的（没叫她）。
    let mut quoted = said("1300000000000000071", CHANNEL, "看这张表");
    quoted["attachments"] = json!([{
        "id": "8800000000000000002", "filename": "table.png", "size": picture.len(),
        "content_type": "image/png", "url": url,
    }]);
    fake.stock(CHANNEL, &quoted);
    fake.dispatch("MESSAGE_CREATE", quoted.clone());
    // 主人引用那一条叫她。
    let mut asking = said(
        "1300000000000000072",
        CHANNEL,
        &format!("<@{BOT_ID}> 你怎么看"),
    );
    asking["type"] = json!(19);
    asking["message_reference"] =
        json!({"message_id": "1300000000000000071", "channel_id": CHANNEL});
    asking["referenced_message"] = quoted;
    fake.stock(CHANNEL, &asking);
    fake.dispatch("MESSAGE_CREATE", asking);
    fake.until_message(1).await;
    let (_, request) = script.requests().into_iter().last().expect("请求过模型");
    let seen = pictures(&request);
    let names: Vec<&str> = seen.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        ["msg-1300000000000000071-1"],
        "引用的那一条的图：{request:?}"
    );
    assert!(has_blob(&home, &picture), "存成了 blob");
    let log = run_log(&home.root);
    assert!(!log.contains("picture not fetched"), "{log}");
    home.stop_extensions().await;
}

/// 等到有了会话：交回它的工作目录（`session.created` 的 `cwd`）。
async fn until_cwd(home: &Home) -> PathBuf {
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let cwd = home.sessions().iter().find_map(|session| {
            home.events(session)
                .first()
                .and_then(|created| created["body"]["cwd"].as_str().map(PathBuf::from))
        });
        if let Some(cwd) = cwd {
            return cwd;
        }
        assert!(tokio::time::Instant::now() < deadline, "等不到会话");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn a_file_in_her_workspace_goes_to_discord_as_an_attachment() {
    let fake = FakeDiscord::start(true).await;
    let script = Script::new([
        Play::Says("先等等"),
        Play::calls(&[
            ("dc_send", r#"{"files":["out/report.pdf"]}"#),
            ("dc_send", r#"{"files":["../outside.txt"]}"#),
        ]),
        Play::Says("好了"),
    ]);
    let cards = r#"{"others": {"dc": {"privates": {"on": true}}}}"#;
    let (home, mut open) = started_chatting(&fake, script, Some(cards), "").await;
    until_dc(&mut open, |one| one["connected"] == true).await;
    const DM: &str = "7700000000000000009";
    let private = |id: &str, text: &str| {
        let mut message = said(id, DM, text);
        let fields = message.as_object_mut().expect("是对象");
        fields.remove("guild_id");
        fields.remove("member");
        message
    };
    fake.dispatch("MESSAGE_CREATE", private("1300000000000000080", "在吗"));
    let cwd = until_cwd(&home).await;
    std::fs::create_dir_all(cwd.join("out")).expect("建得了目录");
    std::fs::write(cwd.join("out/report.pdf"), b"%PDF-1.7").expect("写得进");
    std::fs::write(cwd.parent().expect("有上一级").join("outside.txt"), b"key").expect("写得进");
    fake.until_message(1).await;
    fake.dispatch(
        "MESSAGE_CREATE",
        private("1300000000000000081", "把报告发我"),
    );
    // 第二条消息是那份文件（第三条是「好了」）：照附件传、带文件名，发在这个私聊里。
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
    let (channel, sent) = loop {
        if let Some(found) = fake
            .messages()
            .into_iter()
            .find(|(_, body)| body["file"].is_object())
        {
            break found;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "等不到那份文件：{:?}",
            fake.messages()
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    };
    assert_eq!(channel, DM, "{sent}");
    assert_eq!(sent["file"]["filename"], "report.pdf", "{sent}");
    assert_eq!(
        sent["file"]["base64"],
        STANDARD.encode(b"%PDF-1.7"),
        "{sent}"
    );
    assert_eq!(sent["allowed_mentions"]["parse"], json!([]), "{sent}");
    // 工作区外面的不传：只有一份附件。
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    let files = fake
        .messages()
        .iter()
        .filter(|(_, body)| body["file"].is_object())
        .count();
    assert_eq!(files, 1, "{:?} {ALICE}", fake.messages());
    home.stop_extensions().await;
}

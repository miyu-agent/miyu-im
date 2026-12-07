//! Discord 页面走查用的环境（施工 I-308）：真核心拉起真程序，Discord 的连接表空着、REST 和 Gateway 指本机的假服务器，起来以后打印
//! 网页的地址和假令牌，等人用浏览器走一遍（新建连接、连接卡、连接设置、会话页的服务器和频道）。机器人每报到一次，假服务器把测试
//! 服务器推过去（带分类的几个文字频道）。手动跑：
//!
//! ```text
//! MIYU_IM_WALK_SECONDS=900 cargo test -p miyu-im-app --test all discord_walk -- --ignored --nocapture
//! ```
//!
//! `MIYU_IM_WALK_CONTENT=off` 时假服务器答后台没开读消息内容；`MIYU_IM_WALK_CONNECTED=1` 时连接表里先写好令牌、起来就连着；`MIYU_IM_WALK_STOP` 写一个路径，那个文件出现了就提前收。

use std::time::Duration;

use serde_json::json;

use miyu_session::testkit::{Play, Script};

use crate::support::DC_TOKEN;
use crate::support::discord::guild;
use crate::support::discord_api::{BOT_ID, FakeDiscord};
use crate::support::head::Head;
use crate::support::telegram::started_configured;

#[tokio::test]
#[ignore = "页面走查：起一个连假 Discord 的环境等人看，手动跑"]
async fn discord_walk() {
    let seconds: u64 = std::env::var("MIYU_IM_WALK_SECONDS")
        .ok()
        .and_then(|seconds| seconds.parse().ok())
        .unwrap_or(900);
    let content = std::env::var("MIYU_IM_WALK_CONTENT").as_deref() != Ok("off");
    let stop = std::env::var("MIYU_IM_WALK_STOP").ok();
    let fake = FakeDiscord::start(content).await;
    // `MIYU_IM_WALK_CONNECTED=1` 的连接表里先写好一个令牌：起来就连着，直接看会话页。
    let connected = std::env::var("MIYU_IM_WALK_CONNECTED").as_deref() == Ok("1");
    let mut extra = format!("dc.api = \"{}\"", fake.api);
    if connected {
        extra.push_str("\ndc.tokens = [{ secret = \"dc\" }]");
    }
    let script = Script::new([Play::Says("在")]);
    // 起来就连着的那一种，服务器的卡也先写好（最常见的样子：服务器在名单里，再给频道另设）。
    let cards = format!(
        r#"{{"groups": [{{"platform": "dc", "id": "{}", "set": {{"on": true}}}}]}}"#,
        crate::support::discord::GUILD
    );
    let cards = connected.then_some(cards.as_str());
    let (home, _open) = started_configured(&extra, script, (cards, ""), ("", None)).await;
    let mut head = Head::connect(&home.root).await;
    let status = head.until("status", |result| result["web"].is_u64()).await;
    eprintln!(
        "WALK 网页 http://127.0.0.1:{}/  令牌 {DC_TOKEN}",
        status["web"]
    );
    let mut server = guild(BOT_ID);
    // 照真的服务器的样子：不在分类里的两个，两个分类各几个，位置和号的先后不一样。
    server["channels"] = json!([
        {"id": "3300000000000000020", "type": 4, "name": "技术", "position": 1},
        {"id": "3300000000000000021", "type": 4, "name": "闲聊区", "position": 0},
        {"id": "3300000000000000001", "type": 0, "name": "闲聊", "position": 2, "parent_id": "3300000000000000021"},
        {"id": "3300000000000000005", "type": 0, "name": "提问", "position": 5, "parent_id": "3300000000000000020"},
        {"id": "3300000000000000006", "type": 0, "name": "linux", "position": 4, "parent_id": "3300000000000000020"},
        {"id": "3300000000000000007", "type": 5, "name": "公告", "position": 1},
        {"id": "3300000000000000008", "type": 0, "name": "欢迎-welcome", "position": 0},
        {"id": "3300000000000000009", "type": 2, "name": "语音", "position": 0, "parent_id": "3300000000000000021"},
        {"id": "3300000000000000010", "type": 0, "name": "灌水", "position": 3, "parent_id": "3300000000000000021"},
    ]);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(seconds);
    let mut reported = 0;
    while tokio::time::Instant::now() < deadline {
        if stop
            .as_ref()
            .is_some_and(|path| std::path::Path::new(path).exists())
        {
            break;
        }
        // 机器人每报到一次（`op` 2），把测试服务器推过去。
        let identified = fake.heard().iter().filter(|frame| frame["op"] == 2).count();
        if identified > reported {
            reported = identified;
            tokio::time::sleep(Duration::from_millis(300)).await;
            fake.dispatch("GUILD_CREATE", server.clone());
            eprintln!("WALK 机器人报到了第 {reported} 次，测试服务器推过去了");
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    home.stop_extensions().await;
}

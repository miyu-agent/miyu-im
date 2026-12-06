//! 令牌没设（施工 O-16 补、补二，O-28 下改；`onebot.md` 第一条「怎么走」第 1、2 条、「施工时定的」第 3 条；`18-通讯平台.md`
//! 第三节「还没配好就 `start`」）：桥照样起来，端口开着，说一句怎么办；NapCat 连进来 401。核心推来令牌（施工 O-20：后台页写进
//! 令牌，核心换上新配置就推），不重启，NapCat 下一次连就通；再换一个，新的进得来、旧的不收，照旧令牌连着的那一条断开（施工 AUD-2，审计 #104）。真的程序
//! `miyu-im serve` 照常起来（施工 O-18 起测试当核心，经它的标准输入输出握手、推送；标准错误、运行日志各一句），推来令牌，
//! 后台页的 `status` 的 `token` 跟着变、NapCat 不用重启就连上，`connection.token` 交出值、运行日志里没有它。

use serde_json::{Value, json};

use miyu_im::serve::Notice;
use miyu_im::texts::Texts;
use miyu_session::testkit::{Play, Script};
use miyu_store::resources::ResourceRoot;

use crate::support::fake_core::fake_core;
use crate::support::ports::on_free_port;
use crate::support::spawning::{Served, served_up};
use crate::support::*;

/// 换上的新令牌。
const NEW: &str = "napcat-new-token";

/// 照核心转来后台页调 `method` 的样子，往真的程序的标准输入发一条 `method.call`（编号 `id`），交回它回的 `result`。
async fn ask(served: &mut Served, id: &str, method: &str) -> Value {
    served
        .send(&json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "method.call",
            "params": {"method": method, "params": {}},
        }))
        .await;
    served.answer(id).await["result"].clone()
}

/// 照中文说的那一句。
fn zh(notice: &Notice) -> String {
    Texts::load(ResourceRoot::at(resources()), package_in(resources()), "zh")
        .expect("读得出来")
        .notice(notice)
}

#[tokio::test]
async fn without_a_token_the_port_listens_and_napcat_is_refused() {
    let (dir, root) = temp_root();
    let _core = fake_core(&root);
    let (serve, push) = serve_pushing(root, with_token(None));
    let bridge = start(serve).await;
    let notices = within("说怎么设令牌", async {
        loop {
            let notices = bridge.notices.lock().expect("没 panic").clone();
            if notices.len() >= 2 {
                return notices;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    })
    .await;
    assert!(
        matches!(
            &notices[..2],
            [Notice::Listening { port, .. }, Notice::NoToken] if *port == bridge.port
        ),
        "先说在哪等 NapCat，再说怎么设令牌：{notices:?}"
    );
    for auth in [Auth::Bearer(TOKEN), Auth::Nothing] {
        let refused = napcat(bridge.port, "/ws", auth, Some(BOT)).await;
        assert_eq!(refused.err(), Some(401), "{auth:?}：端口开着，没令牌一律拒");
    }
    let web = crate::support::browser::page_port(&bridge, 1).await;
    assert_eq!(
        page_status(&push, "core-1").await,
        json!({"napcat": {"connected": false}, "host": "127.0.0.1", "listen": bridge.port, "path": "/ws", "token": "none", "platform": "qq", "platforms": ["qq"], "web": web, "connections": [{"host": "127.0.0.1", "listen": bridge.port, "token": "none"}]})
    );
    bridge.stop().await.expect("停得下");
    if std::fs::remove_dir_all(&dir).is_err() {
        // 删不掉就留在临时目录里，不影响测试。
    }
}

#[tokio::test]
async fn a_pushed_token_lets_napcat_in_without_a_restart() {
    let home = Home::new(&Script::new([]));
    let (serve, push) = serve_pushing(home.root.clone(), with_token(None));
    let bridge = start(serve).await;
    let refused = napcat(bridge.port, "/ws", Auth::Bearer(TOKEN), Some(BOT)).await;
    assert_eq!(refused.err(), Some(401), "还没有令牌");
    push.config(json!({"im.qq.token": TOKEN}));
    admitted(bridge.port, "/ws", Auth::Bearer(TOKEN), Some(BOT))
        .await
        .close()
        .await;
    bridge.stop().await.expect("停得下");
}

#[tokio::test]
async fn a_new_token_takes_over_and_closes_the_open_connection() {
    let home = Home::new(&Script::new([Play::Says("在")]));
    let (serve, push) = serve_pushing(home.root.clone(), settings());
    let bridge = start(serve).await;
    let mut open = admin_napcat(bridge.port).await;
    push.config(json!({"im.qq.token": NEW}));
    // 不报号：不顶掉连着的那一条。
    let fresh = admitted(bridge.port, "/ws", Auth::Bearer(NEW), None).await;
    let old = napcat(
        bridge.port,
        "/onebot/v11/ws",
        Auth::Bearer(TOKEN),
        Some(BOT),
    )
    .await;
    assert_eq!(old.err(), Some(401), "旧的不收");
    within("照旧令牌连着的断开了", async {
        while open.alive().await {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await;
    fresh.close().await;
    bridge.stop().await.expect("停得下");
}

#[tokio::test]
async fn the_program_runs_without_a_token_and_takes_one_without_a_restart() {
    let (dir, root) = temp_root();
    // 挑的空端口被别人先占了的换一个再来（`support/ports.rs`）；回来的时候端口听上了。握手交端口、没有令牌。
    let (mut serve, listen) =
        on_free_port(async |listen| Ok((served_up(&root, listen).await?, listen))).await;
    let mut status = ask(&mut serve, "core-1", "status").await;
    // 页面服务的端口（施工 I-5 上）：让系统挑的那一个。
    let web = status
        .as_object_mut()
        .and_then(|status| status.remove("web"));
    assert!(web.as_ref().is_some_and(Value::is_u64), "{web:?}");
    assert_eq!(
        status,
        json!({"napcat": {"connected": false}, "host": "127.0.0.1", "listen": listen, "path": "/ws", "token": "none", "platform": "qq", "platforms": ["qq", "tg", "dc"], "connections": [{"host": "127.0.0.1", "listen": listen, "token": "none"}]})
    );
    let refused = napcat(listen, "/ws", Auth::Bearer(TOKEN), Some(BOT)).await;
    assert_eq!(refused.err(), Some(401), "NapCat 的端口开着，没令牌一律拒");
    // 照核心的样子推来令牌（后台页写进令牌，核心换上新配置就推，施工 O-20）。
    serve.config(json!({"im.qq.token": TOKEN})).await;
    let connected = admitted(listen, "/ws", Auth::Bearer(TOKEN), Some(BOT)).await;
    // 驱动照新令牌收连接、把「有令牌」报进状态是两步（报的那一步在接连接的任务里），等它报上（I-6 补二：CI 上偶发先问到 none）。
    within("状态里令牌设了", async {
        let mut asked = 2;
        while ask(&mut serve, &format!("core-{asked}"), "status").await["token"] != "set" {
            asked += 1;
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await;
    assert_eq!(
        ask(&mut serve, "core-token", "connection.token").await,
        json!({"token": TOKEN})
    );
    connected.close().await;
    // 核心请它退出：关它的标准输入（施工 O-18）。
    drop(serve.stdin.take());
    let served = within("桥退出", serve.child.wait_with_output())
        .await
        .expect("等得到");
    assert_eq!(served.status.code(), Some(0), "读到头好好停下");
    let said = String::from_utf8_lossy(&served.stderr).to_string();
    let listening = zh(&Notice::Listening {
        host: "127.0.0.1".to_string(),
        port: listen,
    });
    let first = format!("{listening}\n{}\n", zh(&no_token()));
    assert!(
        said.starts_with(&first),
        "标准错误上先说在哪等 NapCat，再说怎么设令牌：{said}"
    );
    let log = std::fs::read_to_string(miyu_im::dirs::log_file(&root)).expect("写了运行日志");
    assert!(log.contains("no token yet"), "{log}");
    assert!(log.contains("page token read"), "取过令牌记一行：{log}");
    assert!(!log.contains(TOKEN), "运行日志里没有令牌的值：{log}");
    if std::fs::remove_dir_all(&dir).is_err() {
        // 删不掉就留在临时目录里，不影响测试。
    }
}

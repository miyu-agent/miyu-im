//! 真核心照开关拉起真的桥（施工 O-18，`onebot.md` 第一条「对外的样子」「怎么走」第 1、11 条，`extensions.md`）：测试程序里的
//! 核心照出厂的清单拉起硬链接在测试程序旁边的 `miyu-im`，`start`、`stop`、`restart`、`status` 是真的程序。`start` 以后
//! NapCat 连得进来、终端管理员的私聊照旧来回，`status` 说在跑、NapCat 连着；`stop` 以后桥自己退出、端口关了；桥被杀掉，核心拉起新的
//! 一个，NapCat 重连得上；`stop` 只停进程、包照样开着，再 `start` 起得来（施工 I-289）；端口被占，核心停下，`status` 说是配置错、带出「端口被占」那一句；关着的不能 `restart`。核心改了桥的
//! 配置（施工 O-20）：令牌、NapCat 的端口不重启当场换，令牌删了一律 401。`status` 在跑时说 NapCat 那边的地址（施工 O-28 下）；
//! `start`、`status` 末尾一律接一句设置和状态在网页里、用 `miyu im web` 打开（施工 O-28 补），`restart` 不说。陌生人的
//! 私聊（「施工时定的」第 49 条）：桥问 `venue.binding` 认出不是终端管理员，不问 `venue.session`、不接，主人名下没有它的会话；
//! 终端管理员的照常来回。不靠墙钟睡，等状态。挑的空端口在桥起来以前被别人占了的，换一个从头再来（`support/ports.rs`）。

use std::time::Duration;

use serde_json::{Value, json};

use miyu_im::control::{Halt, Report};
use miyu_im::status_file;
use miyu_im::texts::Texts;
use miyu_session::testkit::{Play, Script};
use miyu_store::resources::ResourceRoot;
use miyu_store::root::DataRoot;

use crate::support::ports::{TRIES, on_free_port};
use crate::support::spawning::*;
use crate::support::*;

/// 只换了值的令牌（`secret.set`）。
const NEW: &str = "napcat-new-token";

/// 换了引用的令牌（`config.set` 引用别的密钥）。
const OTHER: &str = "napcat-other-token";

/// 正向的等待最多多久：真的程序、真的核心，负载高时慢。
const WAIT: Duration = Duration::from_secs(60);

/// 照中文说的那一句。
fn zh(report: &Report) -> String {
    Texts::load(ResourceRoot::at(resources()), package_in(resources()), "zh")
        .expect("读得出来")
        .report(report)
}

/// 一个照开关拉起扩展的核心，NapCat 的端口照 `listen`，令牌是 [`TOKEN`]，说中文。
fn home(script: &Script, listen: u16) -> Home {
    Home::spawning(script, &ports_config(listen))
}

/// 经核心调一次 `method`（`secret.set`、`config.set`），照页面、命令行的样子：核心收了才回。
async fn core_call(root: &DataRoot, method: &str, params: Value) {
    let mut core = miyu_client::open::Core::connect_running(root, "test")
        .await
        .expect("连得上核心");
    core.call("o20", method, params)
        .await
        .unwrap_or_else(|refused| panic!("{method} 被拒：{refused}"));
}

/// 拿 `token` 连 `port`（不报号：不顶掉连着的那一条），直到进得去。
async fn until_admitted(port: u16, token: &str) -> NapCat {
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        match napcat(port, "/ws", Auth::Bearer(token), None).await {
            Ok(napcat) => return napcat,
            Err(401) => {}
            Err(status) => panic!("回的不是 401：{status}"),
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "{port} 上一直不认 {token}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 拿 `token` 连 `port`，直到被拒（401）。
async fn until_refused(port: u16, token: &str) {
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        match napcat(port, "/ws", Auth::Bearer(token), None).await {
            Err(401) => return,
            Ok(napcat) => napcat.close().await,
            Err(status) => panic!("回的不是 401：{status}"),
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "{port} 上一直收 {token}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 经核心把 `im.qq.listen` 改成挑的一个空端口，等桥当场换上：状态文件里的 `listen` 是它。桥说它被占了（运行日志
/// `apply port in use port=<它>`：挑来放掉以后被别人先拿走了，`support/ports.rs`）的换一个再来，最多 [`TRIES`] 次。交回换上的
/// 端口。
async fn moved(root: &DataRoot) -> u16 {
    let log = miyu_im::dirs::log_file(root);
    for _ in 0..TRIES {
        let new = free_port();
        let change = json!({"layer": "system", "changes": [{"key": "im.qq.listen", "value": new}]});
        core_call(root, "config.set", change).await;
        let in_use = format!("apply port in use port={new}");
        let deadline = tokio::time::Instant::now() + WAIT;
        loop {
            if status_file::read(root).is_some_and(|file| file["listen"] == new) {
                return new;
            }
            if std::fs::read_to_string(&log).is_ok_and(|log| log.contains(&in_use)) {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "桥一直没换端口：{:?}",
                status_file::read(root)
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
    panic!("试了 {TRIES} 个端口，桥都说被占了");
}

/// 跑 `miyu-im <args>`：退出码是 0，交回标准输出。
async fn ok(root: &DataRoot, args: &[&str]) -> String {
    let ran = cli(root, args).await;
    assert_eq!(
        ran.status.code(),
        Some(0),
        "{args:?}：{}{}",
        text(&ran.stdout),
        text(&ran.stderr)
    );
    text(&ran.stdout)
}

#[tokio::test]
async fn start_lets_the_core_run_the_bridge_and_stop_closes_it() {
    let script = Script::new([Play::Says("在")]);
    let (home, listen, pid) = on_free_port(async |listen| {
        let home = home(&script, listen);
        assert_eq!(
            ok(&home.root, &["status"]).await,
            format!("{}\n{}\n", zh(&Report::Off), zh(&Report::Page)),
            "关着的也说设置在哪"
        );
        let started = ok(&home.root, &["start"]).await;
        assert!(
            started.starts_with(&format!("{}\n", zh(&Report::Started))),
            "{started}"
        );
        assert!(
            started.ends_with(&format!("\n{}\n", zh(&Report::Page))),
            "起好了说设置在哪：{started}"
        );
        let pid = bridge_up(&home.root, listen).await?;
        Ok((home, listen, pid))
    })
    .await;
    let mut napcat = admin_napcat(listen).await;
    napcat.admin_says(1, "在吗").await;
    assert_eq!(napcat.reply().await, "在", "终端管理员的私聊照旧来回");
    let status = until_status(&home.root, |out| out.contains("NapCat.Onebot")).await;
    let expected = [
        zh(&Report::Running(pid)),
        zh(&Report::Napcat {
            implementation: "NapCat.Onebot".to_string(),
            version: "4.8.0".to_string(),
            bot: BOT.to_string(),
        }),
        zh(&Report::Listen(u64::from(listen))),
        zh(&Report::Page),
    ];
    assert_eq!(status, format!("{}\n", expected.join("\n")));
    assert_eq!(
        ok(&home.root, &["stop"]).await,
        format!("{}\n", zh(&Report::Stopped))
    );
    // `stop` 等桥退出才回：这时端口已经关了。
    assert!(
        tokio::net::TcpStream::connect(("127.0.0.1", listen))
            .await
            .is_err(),
        "桥退出了，端口关了"
    );
    assert_eq!(
        ok(&home.root, &["status"]).await,
        format!("{}\n{}\n", zh(&Report::Off), zh(&Report::Page))
    );
    let log = std::fs::read_to_string(miyu_im::dirs::log_file(&home.root)).expect("桥写了运行日志");
    assert!(
        log.contains("core closed, stopping"),
        "标准输入读到头，桥自己停下，不是被杀的：{log}"
    );
    // 停进程不是停用包（施工 I-289，核心 EX-9）：开关照旧开着（`miyu im` 这个命令还在），记成人叫停的。
    let stopped = extension(&home.root).await;
    assert_eq!(stopped["on"], true, "{stopped}");
    assert_eq!(stopped["state"], "stopped", "{stopped}");
    assert_eq!(stopped["reason"], "requested", "{stopped}");
    napcat.close().await;
    // 再 `start`：叫停的记号抹掉，拉起一个新桥。旧桥是连着 NapCat 停的，状态文件停在「连着」：直接删掉，认新桥靠它重写。
    std::fs::remove_file(status_file::path(&home.root)).expect("旧桥写过状态文件");
    let again = ok(&home.root, &["start"]).await;
    assert!(
        again.starts_with(&format!("{}\n", zh(&Report::Started))),
        "{again}"
    );
    bridge_up(&home.root, listen)
        .await
        .expect("同一个端口再绑得上");
    ok(&home.root, &["stop"]).await;
    home.stop_extensions().await;
}

#[tokio::test]
async fn a_killed_bridge_is_started_again_and_napcat_comes_back() {
    let script = Script::new([Play::Says("回来了")]);
    // 核心拉起的新桥照样绑这个端口：杀掉以后到它绑上之间被别人占了的，也换一个从头再来。
    let (home, listen) = on_free_port(async |listen| {
        let home = home(&script, listen);
        ok(&home.root, &["start"]).await;
        let first = bridge_up(&home.root, listen).await?;
        forget_status(&home.root).await;
        kill(first);
        bridge_up(&home.root, listen).await?;
        Ok((home, listen))
    })
    .await;
    let again = extension(&home.root).await;
    assert_eq!(again["failures"], 1, "被杀掉算一次失败：{again}");
    let mut napcat = admin_napcat(listen).await;
    napcat.admin_says(2, "还在吗").await;
    assert_eq!(napcat.reply().await, "回来了", "NapCat 重连得上");
    napcat.close().await;
    ok(&home.root, &["stop"]).await;
    home.stop_extensions().await;
}

#[tokio::test]
async fn a_port_in_use_stops_it_and_status_says_why() {
    // 占着的端口由测试自己从系统挑来、一直拿着，没有放掉再绑的空当；桥绑不上就停。
    let taken = std::net::TcpListener::bind("127.0.0.1:0").expect("挑得到");
    let listen = taken.local_addr().expect("有地址").port();
    let home = home(&Script::new([]), listen);
    ok(&home.root, &["start"]).await;
    let stopped = until_extension(&home.root, |one| one["state"] == "stopped").await;
    assert_eq!(stopped["reason"], "config_error", "{stopped}");
    let status = ok(&home.root, &["status"]).await;
    let mut lines = status.lines();
    // 停下的那一句后面跟两行提示（施工 I-87）。
    let halted = zh(&Report::Halted(Halt::ConfigError));
    let mut expected = halted.lines();
    assert_eq!(lines.next(), expected.next());
    assert_eq!(lines.next(), expected.next());
    assert_eq!(lines.next(), expected.next());
    assert_eq!(lines.next(), Some(zh(&Report::Stderr).as_str()));
    let port_in_use = Texts::load(ResourceRoot::at(resources()), package_in(resources()), "zh")
        .expect("读得出来")
        .failure(&miyu_im::serve::Failure::PortInUse(listen));
    assert!(
        port_in_use
            .lines()
            .all(|line| status.contains(&format!("  {line}\n"))),
        "带出标准错误里「端口被占」那一句和提示：{status}"
    );
    assert!(
        status.ends_with(&format!("\n{}\n", zh(&Report::Page))),
        "停下了也说设置在哪：{status}"
    );
    drop(taken);
    home.stop_extensions().await;
}

#[tokio::test]
async fn restarting_an_extension_that_is_off_is_refused_in_the_cores_words() {
    let script = Script::new([]);
    let home = on_free_port(async |listen| {
        let home = home(&script, listen);
        let refused = cli(&home.root, &["restart"]).await;
        assert_eq!(refused.status.code(), Some(1));
        assert_eq!(text(&refused.stdout), "");
        assert_eq!(
            text(&refused.stderr),
            "扩展已停用。\n",
            "照核心的原话（握手说中文）"
        );
        // 开了再重启：换一个新进程。
        ok(&home.root, &["start"]).await;
        bridge_up(&home.root, listen).await?;
        // 新桥可能拿到同一个进程号：认它靠旧的状态文件先清掉（`forget_status`）。
        forget_status(&home.root).await;
        let restarted = ok(&home.root, &["restart"]).await;
        assert!(
            restarted.starts_with(&format!("{}\n", zh(&Report::Restarted))),
            "{restarted}"
        );
        assert!(
            !restarted.contains(&zh(&Report::Page)),
            "重启不说设置在哪：{restarted}"
        );
        bridge_up(&home.root, listen).await?;
        Ok(home)
    })
    .await;
    ok(&home.root, &["stop"]).await;
    tokio::time::timeout(Duration::from_secs(10), home.stop_extensions())
        .await
        .expect("停得下");
}

/// 照换下来的令牌连着的那一条断开了（施工 AUD-2）。
async fn until_closed(open: &mut NapCat) {
    within("照换下来的令牌连着的断开了", async {
        while open.alive().await {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
}

/// 终端管理员的 NapCat 用令牌 `token` 连回端口 `listen`。
async fn reconnected(listen: u16, token: &str) -> NapCat {
    napcat(listen, "/onebot/v11/ws", Auth::Bearer(token), Some(BOT))
        .await
        .expect("用新令牌连得回来")
}

#[tokio::test]
async fn the_running_bridge_takes_changes_from_the_core_without_a_restart() {
    let script = Script::new([Play::Says("在"), Play::Says("还在")]);
    let (home, listen) = on_free_port(async |listen| {
        let home = home(&script, listen);
        ok(&home.root, &["start"]).await;
        bridge_up(&home.root, listen).await?;
        Ok((home, listen))
    })
    .await;
    // 照握手交的：配置里写的端口、密钥文件里的令牌。
    let mut open = admin_napcat(listen).await;
    // 只换密钥的值（`secret.set`，引用不变）：新的收、旧的拒；照旧令牌连着的那一条断开（施工 AUD-2，审计 #104），用新的连回来照样收发。
    core_call(
        &home.root,
        "secret.set",
        json!({"name": "im", "value": NEW}),
    )
    .await;
    until_admitted(listen, NEW).await.close().await;
    let old = napcat(listen, "/ws", Auth::Bearer(TOKEN), None).await;
    assert_eq!(old.err(), Some(401), "旧的不收");
    until_closed(&mut open).await;
    let mut open = reconnected(listen, NEW).await;
    open.admin_says(1, "在吗").await;
    assert_eq!(open.reply().await, "在", "用新令牌连回来的照样收发");
    // 引用换成别的密钥（`config.set`）。
    core_call(
        &home.root,
        "secret.set",
        json!({"name": "other", "value": OTHER}),
    )
    .await;
    let other = json!({"layer": "system", "changes": [{"key": "im.qq.token", "value": {"secret": "other"}}]});
    core_call(&home.root, "config.set", other).await;
    until_admitted(listen, OTHER).await.close().await;
    let old = napcat(listen, "/ws", Auth::Bearer(NEW), None).await;
    assert_eq!(old.err(), Some(401), "换下来的不收");
    until_closed(&mut open).await;
    let mut open = reconnected(listen, OTHER).await;
    // NapCat 的端口：当场换，旧的关了，连着的那一条照样收发。
    let new_listen = moved(&home.root).await;
    until_port(listen, false).await;
    until_admitted(new_listen, OTHER).await.close().await;
    open.admin_says(2, "还在吗").await;
    assert_eq!(open.reply().await, "还在", "换端口不断连着的");
    let address = zh(&Report::Listen(u64::from(new_listen)));
    until_status(&home.root, |out| out.contains(&address)).await;
    // 删了令牌：以后连进来的一律 401。
    let unset = json!({"layer": "system", "changes": [{"key": "im.qq.token", "unset": true}]});
    core_call(&home.root, "config.set", unset).await;
    until_refused(new_listen, OTHER).await;
    open.close().await;
    ok(&home.root, &["stop"]).await;
    home.stop_extensions().await;
}

#[tokio::test]
async fn a_strangers_private_chat_is_still_not_taken_when_the_core_runs_the_bridge() {
    let script = Script::new([Play::Says("在")]);
    let (home, listen) = on_free_port(async |listen| {
        let home = home(&script, listen);
        ok(&home.root, &["start"]).await;
        bridge_up(&home.root, listen).await?;
        Ok((home, listen))
    })
    .await;
    let mut napcat = admin_napcat(listen).await;
    napcat.private(STRANGER, 1, json!("你好")).await;
    napcat.private(STRANGER, 2, json!("还在吗")).await;
    // 一条条照先后办：终端管理员这一句的回话先到，前面陌生人的两句就是办完了、没回（回了的话 `reply` 先收到发给陌生人的，红）。
    napcat.admin_says(3, "在吗").await;
    assert_eq!(napcat.reply().await, "在", "终端管理员的私聊照常来回");
    assert_eq!(home.said_texts(), ["在吗"]);
    // 核心拉起的桥 `venue.binding` 答得了：认不出的陌生人不问 `venue.session`（施工 I-65），核心不造会话（施工 I-71：场所会话都
    // 在主人名下，照场所找）。
    let theirs = crate::support::events::venue_session(&home.root, "qq:30003:private:20002");
    assert!(theirs.is_none(), "陌生人的私聊不造会话：{theirs:?}");
    // 运行日志写文件不攒着：陌生人那两条办完时已经在文件里了。
    let log = std::fs::read_to_string(miyu_im::dirs::log_file(&home.root)).expect("桥写了运行日志");
    let refused: Vec<&str> = log
        .lines()
        .filter(|line| line.contains("not admin or whitelisted, not taken"))
        .collect();
    assert_eq!(refused.len(), 1, "同一个人只记一行：{log}");
    assert!(refused[0].contains("venue=qq:30003:private:20002"), "{log}");
    napcat.close().await;
    ok(&home.root, &["stop"]).await;
    home.stop_extensions().await;
}

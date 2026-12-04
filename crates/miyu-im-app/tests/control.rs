//! `miyu im status` 说什么（施工 O-18，`onebot.md` 第一条「对外的样子」、「状态文件」）：照 `extension.status` 的那一项
//! 说开没开、在不在跑、停下的原因和标准错误；在跑的、状态文件的进程号对得上的，再说 NapCat、NapCat 那边的地址（施工 O-28
//! 下：原来说两个地址），对不上、读不懂的不说。设置在哪那一句不归这里：`start`、`status` 说完一律跟上（施工 O-28 补，
//! `spawned.rs` 守着）。怎么换成字由 `texts.rs` 守着。

use serde_json::{Value, json};

use miyu_im::control::{Control, Halt, Line, Report, describe, fallback};

/// 在跑的那一项：进程号 `pid`。
fn running(pid: u64) -> Value {
    json!({"package": "im", "name": "接入通讯平台", "start": "manual", "on": true, "state": "running", "pid": pid, "failures": 0})
}

/// 状态文件：进程号 `pid`，NapCat 照 `napcat`。
fn board(pid: u64, napcat: Value) -> Value {
    json!({"pid": pid, "listen": 8301, "napcat": napcat})
}

fn said(reports: &[Report]) -> Vec<Line> {
    reports.iter().cloned().map(Line::Say).collect()
}

#[test]
fn off_and_starting_say_one_line() {
    let off =
        json!({"package": "im", "start": "manual", "on": false, "state": "off", "failures": 0});
    assert_eq!(describe(&off, None), said(&[Report::Off]));
    // 人叫停的（施工 I-289，核心 EX-9）：包开着，同没在跑。
    let requested = json!({"package": "im", "on": true, "state": "stopped", "reason": "requested", "failures": 0, "stderr": ""});
    assert_eq!(describe(&requested, None), said(&[Report::Off]));
    let starting =
        json!({"package": "im", "on": true, "state": "starting", "pid": 7, "failures": 0});
    assert_eq!(
        describe(&starting, Some(&board(7, json!({"connected": false})))),
        said(&[Report::Starting]),
        "还没握手的不说 NapCat"
    );
}

#[test]
fn running_says_napcat_and_the_address_only_from_its_own_status_file() {
    let connected = json!({"connected": true, "self_id": "30003", "implementation": "NapCat.Onebot", "version": "4.8.0"});
    assert_eq!(
        describe(&running(7), Some(&board(7, connected.clone()))),
        said(&[
            Report::Running(7),
            Report::Napcat {
                implementation: "NapCat.Onebot".to_string(),
                version: "4.8.0".to_string(),
                bot: "30003".to_string(),
            },
            Report::Listen(8301),
        ])
    );
    assert_eq!(
        describe(
            &running(7),
            Some(&board(7, json!({"connected": true, "self_id": "30003"})))
        ),
        said(&[
            Report::Running(7),
            Report::NapcatBot("30003".to_string()),
            Report::Listen(8301),
        ]),
        "还没问到是哪个实现"
    );
    assert_eq!(
        describe(&running(7), Some(&board(7, json!({"connected": false})))),
        said(&[Report::Running(7), Report::NoNapcat, Report::Listen(8301),])
    );
    assert_eq!(
        describe(&running(7), Some(&board(8, connected.clone()))),
        said(&[Report::Running(7)]),
        "上一个进程留下的不用"
    );
    assert_eq!(describe(&running(7), None), said(&[Report::Running(7)]));
    assert_eq!(
        describe(&running(7), Some(&json!({"pid": 7}))),
        said(&[Report::Running(7)]),
        "读不懂的不用"
    );
    assert_eq!(
        describe(
            &running(7),
            Some(&json!({"pid": 7, "web": 8302, "napcat": {"connected": false}}))
        ),
        said(&[Report::Running(7)]),
        "没有 NapCat 的端口的不用（只有网页的那种旧文件也是）"
    );
    assert_eq!(
        describe(&running(7), Some(&json!({"pid": "7", "napcat": connected}))),
        said(&[Report::Running(7)]),
        "进程号写成字的不算对得上"
    );
}

#[test]
fn waiting_rounds_up_to_whole_seconds() {
    for (millis, seconds) in [(1500, 2), (1000, 1), (1, 1), (0, 0), (60_000, 60)] {
        let waiting = json!({"package": "im", "on": true, "state": "waiting", "retry_in": millis, "failures": 3});
        assert_eq!(
            describe(&waiting, None),
            said(&[Report::Waiting {
                seconds,
                failures: 3
            }]),
            "{millis}"
        );
    }
}

#[test]
fn stopped_says_why_and_the_end_of_its_stderr() {
    for (reason, halt) in [
        ("config_error", Halt::ConfigError),
        ("failed_repeatedly", Halt::FailedRepeatedly(5)),
        ("not_installed", Halt::NotInstalled),
        ("cannot_start", Halt::CannotStart),
        ("protocol_mismatch", Halt::ProtocolMismatch),
        ("new_reason", Halt::Other("new_reason".to_string())),
    ] {
        let stopped = json!({"package": "im", "on": true, "state": "stopped", "reason": reason, "failures": 5, "stderr": ""});
        assert_eq!(
            describe(&stopped, None),
            said(&[Report::Halted(halt.clone())]),
            "{reason}：标准错误是空的不说"
        );
        let with_stderr = json!({"package": "im", "on": true, "state": "stopped", "reason": reason, "failures": 5, "stderr": "端口 8301 被占了。\nsecond line\n"});
        assert_eq!(
            describe(&with_stderr, None),
            vec![
                Line::Say(Report::Halted(halt)),
                Line::Say(Report::Stderr),
                Line::Tail("端口 8301 被占了。".to_string()),
                Line::Tail("second line".to_string()),
            ],
            "{reason}"
        );
    }
}

#[test]
fn an_unknown_state_is_said_as_it_is() {
    let odd = json!({"package": "im", "on": true, "state": "dreaming", "failures": 0});
    assert_eq!(
        describe(&odd, None),
        said(&[Report::Other("dreaming".to_string())])
    );
}

#[test]
fn start_and_stop_fall_back_to_the_switch_on_an_older_core() {
    // 施工 I-291：rc.10 和更早的核心不认 `extension.start`、`stop`，照原来的开关办；还没开过的 `start` 打开它。
    assert_eq!(
        fallback(Control::Start, "unknown_method"),
        Some("extension.enable")
    );
    assert_eq!(
        fallback(Control::Stop, "unknown_method"),
        Some("extension.disable")
    );
    assert_eq!(
        fallback(Control::Start, "extension_off"),
        Some("extension.enable")
    );
    assert_eq!(fallback(Control::Stop, "extension_off"), None);
    assert_eq!(fallback(Control::Restart, "unknown_method"), None);
    assert_eq!(fallback(Control::Start, "needs_approval"), None);
}

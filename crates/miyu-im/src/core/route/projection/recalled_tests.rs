//! 群里撤回了一条，各条线怎么办（施工 I-353，`recalled.rs`）：只在回它的线打断，听过它的线记事实；12-15 主人报的两种（支线在回、
//! 并进了别人那一轮）原来什么都不做。夹具在 `tests.rs`。

use super::Projection;
use super::tests::{LINE, ended, joined, said_at, started, take_all};

/// 支线的子会话编号。
const LANE: &str = "01a0d78c-ffff-7d19-8b64-0e3f5a7c2d91";

/// 撤回的那一条：序号、要打断的线、要记事实的线。
type Lines = (u64, Vec<String>, Vec<String>);

/// 序号是 `seq`、打断 `stop`、记在 `note` 的样子。
fn recalled(seq: u64, stop: &[&str], note: &[&str]) -> Option<Lines> {
    let lines = |lines: &[&str]| lines.iter().map(|line| (*line).to_string()).collect();
    Some((seq, lines(stop), lines(note)))
}

/// `projection` 里平台编号是 `msg` 的那一条撤回了：只看序号和几条线。
fn lines(projection: &Projection, msg: &str) -> Option<Lines> {
    projection
        .recalled(msg)
        .map(|recalled| (recalled.seq, recalled.stop, recalled.note))
}

/// 主线：A（20002）说第 1 条、第 2 条开一轮回他。
fn answering_one() -> Projection {
    let mut projection = Projection::new(LINE, 0);
    take_all(
        &mut projection,
        vec![said_at(1, 0, 20002), started(2, 0, &[1])],
    );
    projection
}

#[test]
fn the_only_message_of_the_main_turn_stops_it_and_is_noted() {
    assert_eq!(lines(&answering_one(), "1"), recalled(1, &[LINE], &[LINE]));
}

#[test]
fn a_message_joined_into_a_running_turn_is_noted_without_stopping_it() {
    // 16:08 那一次：她在回 A，B 的第 3 条并进这一轮，B 撤回了。原来「只在回它」是假，什么都不做，她照样回了 B。
    let mut projection = answering_one();
    take_all(
        &mut projection,
        vec![said_at(3, 0, 20003), joined(4, 2, &[3])],
    );
    assert_eq!(lines(&projection, "3"), recalled(3, &[], &[LINE]));
}

#[test]
fn it_says_who_sent_it_and_how_it_began() {
    let recalled = answering_one().recalled("1").expect("认得");
    assert_eq!(
        (recalled.who.as_str(), recalled.text.as_str()),
        ("qq:20002", "嗨")
    );
}

#[test]
fn a_message_she_answered_before_is_noted_and_one_she_has_not_seen_is_not() {
    let mut projection = answering_one();
    take_all(&mut projection, vec![ended(3, 2), said_at(4, 0, 20003)]);
    assert_eq!(
        lines(&projection, "1"),
        recalled(1, &[], &[LINE]),
        "答过的还在历史里"
    );
    assert_eq!(
        lines(&projection, "4"),
        recalled(4, &[], &[]),
        "还没给她看过"
    );
    assert_eq!(lines(&projection, "9"), None, "不认得的");
}

/// 主线在回第 1 条；B（20003）的第 3 条分给支线、抄进去了，支线第 4 条开一轮回它。
fn forked() -> Projection {
    let mut projection = answering_one();
    take_all(&mut projection, vec![said_at(3, 0, 20003)]);
    projection.forked(LANE, 1, &[3]);
    projection.copied(LANE, 3, 3);
    projection.lane_take(LANE, &started(4, 0, &[3]));
    projection
}

#[test]
fn the_only_message_of_a_lane_stops_the_lane_and_the_main_line_is_left_alone() {
    // 21:02 那一次：支线在回的那一条撤回了。原来只看主线，支线照样回完。
    assert_eq!(lines(&forked(), "3"), recalled(3, &[LANE], &[]));
}

#[test]
fn a_message_joined_into_a_lane_is_noted_on_the_lane() {
    let mut projection = forked();
    take_all(&mut projection, vec![said_at(5, 0, 20004)]);
    projection.copied(LANE, 5, 5);
    projection.lane_take(LANE, &joined(6, 4, &[5]));
    assert_eq!(lines(&projection, "5"), recalled(5, &[], &[LANE]));
}

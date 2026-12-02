//! 线路规程（施工 O-23 下，`onebot.md` 第一条「群里怎么叫她」第 10 条）：四种的写法读得回来，没设的、认不出的照 `chatty`；
//! 各留下哪些条件、看不看顶替、走哪条路。

use miyu_chat::{Conditions, Hit, Kind, Route, Said, Standing};
use miyu_client::ids::ExternalId;

use super::Discipline;
use crate::core::route::decide::tests::params;

/// `discipline` 照出厂的参数、`standing` 的人发的走哪条路（被叫时也过判断、跳过判断的人照出厂：开着、没有人）。
fn way(
    discipline: Discipline,
    conditions: &Conditions,
    standing: Standing,
    media_only: bool,
) -> Route {
    let said = Said {
        sender: ExternalId::parse("qq:20002").expect("合写法"),
        standing,
        addressed: false,
    };
    discipline.route(conditions, (&said, &params().chatty), media_only)
}

/// 四种条件都成立的一份（照插槽的先后）。
fn all() -> Conditions {
    let hit = |kind, bonus| Hit { kind, bonus };
    Conditions {
        hits: vec![
            hit(Kind::Direct, 0.3),
            hit(Kind::Continuation, 0.1),
            hit(Kind::AfterSpeaking, 0.1),
            hit(Kind::Moderation, 0.0),
            hit(Kind::Poked, 0.0),
        ],
    }
}

/// 留下的种类。
fn kinds(conditions: &Conditions) -> Vec<Kind> {
    conditions.hits.iter().map(|hit| hit.kind).collect()
}

/// 只有这几种的一份。
fn only(kinds: &[Kind]) -> Conditions {
    Conditions {
        hits: kinds
            .iter()
            .map(|kind| Hit {
                kind: *kind,
                bonus: 0.0,
            })
            .collect(),
    }
}

#[test]
fn the_four_are_read_by_name_and_anything_else_is_chatty() {
    for discipline in [
        Discipline::Chatty,
        Discipline::WhenCalled,
        Discipline::Wake,
        Discipline::EveryMessage,
    ] {
        assert_eq!(Discipline::read(Some(discipline.name())), discipline);
    }
    assert_eq!(
        [
            Discipline::Chatty.name(),
            Discipline::WhenCalled.name(),
            Discipline::Wake.name(),
            Discipline::EveryMessage.name(),
        ],
        ["chatty", "when-called", "wake", "every-message"]
    );
    assert_eq!(
        Discipline::read(None),
        Discipline::Chatty,
        "没设的照 chatty"
    );
    assert_eq!(Discipline::read(Some("Chatty")), Discipline::Chatty);
    assert_eq!(Discipline::read(Some("")), Discipline::Chatty);
}

#[test]
fn each_keeps_its_own_conditions() {
    use Kind::{AfterSpeaking, Continuation, Direct, Moderation, Poked};
    assert_eq!(
        kinds(&Discipline::Chatty.keep(all())),
        [Direct, Continuation, AfterSpeaking, Moderation, Poked]
    );
    // 关了主动回复判断：只有被叫才回，续聊不算（施工 I-16，照旧版）；唤醒的回复以后一小段时间照续聊算。
    assert_eq!(
        kinds(&Discipline::WhenCalled.keep(all())),
        [Direct, Moderation, Poked]
    );
    assert_eq!(
        kinds(&Discipline::Wake.keep(all())),
        [Direct, Continuation, Moderation, Poked]
    );
    assert_eq!(
        kinds(&Discipline::EveryMessage.keep(all())),
        [Direct, Continuation, AfterSpeaking, Moderation, Poked]
    );
    assert_eq!(
        Discipline::Chatty.keep(all()).hits[0].bonus,
        0.3,
        "加分照原样"
    );
}

#[test]
fn only_chatty_and_when_called_look_for_a_follow_up() {
    assert!(Discipline::Chatty.supersedes());
    assert!(Discipline::WhenCalled.supersedes());
    assert!(!Discipline::Wake.supersedes());
    assert!(!Discipline::EveryMessage.supersedes());
}

#[test]
fn each_goes_its_own_way() {
    let none = only(&[]);
    let direct = only(&[Kind::Direct]);
    let flagged = only(&[Kind::Moderation]);
    // chatty 照群聊内核：没条件只记下，终端管理员冲她来开一轮，只有违规旗只查违规，别的问判官。
    let chatty = Discipline::Chatty;
    assert_eq!(way(chatty, &none, Standing::Member, false), Route::Record);
    assert_eq!(way(chatty, &direct, Standing::Admin, false), Route::Commit);
    assert_eq!(
        way(chatty, &direct, Standing::Whitelisted, false),
        Route::Commit,
        "白名单成员冲她来的也开一轮（施工 O-27）"
    );
    assert_eq!(
        way(chatty, &flagged, Standing::Member, false),
        Route::ModerationOnly
    );
    // when-called、wake：只有违规旗的判官只查违规；和别的条件一起的、别的有条件的开一轮；没有的只记下。不打分。
    let both = only(&[Kind::Direct, Kind::Moderation]);
    let continued = only(&[Kind::Continuation]);
    for discipline in [Discipline::WhenCalled, Discipline::Wake] {
        assert_eq!(
            way(discipline, &none, Standing::Member, false),
            Route::Record
        );
        assert_eq!(
            way(discipline, &flagged, Standing::Member, false),
            Route::ModerationOnly,
            "{discipline:?}"
        );
        for conditions in [&direct, &both, &continued] {
            assert_eq!(
                way(discipline, conditions, Standing::Member, false),
                Route::Commit,
                "{discipline:?}"
            );
        }
    }
    // every-message：有字的都开一轮，没条件也是；只有带的东西的只记下。
    let every = Discipline::EveryMessage;
    assert_eq!(way(every, &none, Standing::Member, false), Route::Commit);
    assert_eq!(
        way(every, &flagged, Standing::Member, false),
        Route::Commit,
        "违规旗不改它：有字的本来就回"
    );
    assert_eq!(way(every, &direct, Standing::Member, true), Route::Record);
}

#[test]
fn a_poke_goes_to_the_judge_when_judging_and_straight_to_her_when_not() {
    // 施工 I-278 下（项目主人 12-02 定）：戳了她是次要触发，同概率触发。开着主动回复判断的谁戳都交判官（终端管理员也是），
    // 关着的直接开一轮。
    let poked = only(&[Kind::Poked]);
    for standing in [Standing::Member, Standing::Admin, Standing::Whitelisted] {
        assert_eq!(
            way(Discipline::Chatty, &poked, standing, false),
            Route::Judge,
            "{standing:?}"
        );
        assert_eq!(
            way(
                Discipline::WhenCalled,
                &Discipline::WhenCalled.keep(poked.clone()),
                standing,
                false
            ),
            Route::Commit,
            "{standing:?}"
        );
    }
}

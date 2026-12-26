//! 认刷屏（施工 Q-5、I-359）。

use miyu_im::chat::{Media, Segments};

use super::*;

const WINDOW: Duration = Duration::from_secs(60);

/// 一个群里的几个人说话，照收到的先后。
struct Room {
    talkers: Talkers,
    start: Instant,
    message: i64,
}

impl Room {
    fn new() -> Room {
        Room {
            talkers: Talkers::default(),
            start: Instant::now(),
            message: 0,
        }
    }

    /// 群 31 里 `user` 在第 `at` 毫秒说 `text`，平台没带时刻；编号从 1 接着排。
    fn says(&mut self, user: i64, text: &str, at: u64) -> Option<Flood> {
        self.sends(user, (text, 0, true), at)
    }

    /// 同上，`(字, 平台给的时刻, 算不算进快慢)`。
    fn sends(
        &mut self,
        user: i64,
        (text, time, paced): (&str, i64, bool),
        at: u64,
    ) -> Option<Flood> {
        self.message += 1;
        let said = Said {
            text,
            message: self.message,
            time,
            paced,
        };
        let now = self.start + Duration::from_millis(at);
        self.talkers
            .seen((Id::from(31), Id::from(user)), said, now, WINDOW)
    }
}

fn flood(recall: &[i64], fresh: bool) -> Option<Flood> {
    Some(Flood {
        recall: recall.to_vec(),
        fresh,
    })
}

#[test]
fn four_of_the_same_from_one_person_in_the_window_is_a_flood() {
    let mut room = Room::new();
    assert_eq!(room.says(7, "早安", 0), None);
    assert_eq!(room.says(8, "你好", 3_000), None, "别人插话不打断");
    assert_eq!(room.says(7, " 早安 ", 6_000), None, "照去掉空白比");
    assert_eq!(room.says(7, "早安", 9_000), None, "三条还不算");
    assert_eq!(
        room.says(7, "早安", 12_000),
        flood(&[3, 4, 5], true),
        "头一条留着"
    );
    assert_eq!(
        room.says(7, "早安", 15_000),
        flood(&[6], false),
        "再往后的只撤回"
    );
    // 另一个群各算各的。
    let other = Said {
        text: "早安",
        message: 7,
        time: 0,
        paced: true,
    };
    let now = room.start + Duration::from_secs(16);
    assert_eq!(
        room.talkers
            .seen((Id::from(32), Id::from(7)), other, now, WINDOW),
        None
    );
}

#[test]
fn other_words_wordless_messages_and_the_window_break_a_streak() {
    let mut room = Room::new();
    for at in [0, 3_000, 6_000] {
        assert_eq!(room.says(7, "a", at), None);
    }
    assert_eq!(room.says(7, "b", 9_000), None, "换了话从头数");
    room.says(7, "b", 12_000);
    room.says(7, "b", 15_000);
    assert_eq!(room.says(7, "", 18_000), None, "没有字的打断");
    assert_eq!(room.says(7, "b", 21_000), None);
    room.says(7, "b", 24_000);
    room.says(7, "b", 27_000);
    assert_eq!(
        room.says(7, "b", 82_000),
        None,
        "头一条到这一条超了时间窗：从这一条重新数"
    );
    room.says(7, "b", 85_000);
    room.says(7, "b", 88_000);
    assert_eq!(room.says(7, "b", 91_000), flood(&[12, 13, 14], true));
}

#[test]
fn five_in_a_row_at_one_every_two_seconds_is_a_flood_whatever_they_say() {
    let mut room = Room::new();
    let mut each = |text: &str, at: u64| room.says(7, text, at);
    assert_eq!(each("一", 0), None);
    assert_eq!(each("二", 2_000), None);
    assert_eq!(each("", 4_000), None, "表情、语音没有字，也算");
    assert_eq!(each("四", 6_000), None, "四条还不算");
    assert_eq!(each("五", 8_000), flood(&[2, 3, 4, 5], true), "头一条留着");
    assert_eq!(each("六", 9_000), flood(&[6], false), "接着刷的只撤回");
    // 停下来以后重新数，再刷一次再禁一次。
    assert_eq!(each("七", 60_000), None);
    for at in [61_000, 62_000, 63_000] {
        assert_eq!(each(&at.to_string(), at), None);
    }
    assert_eq!(each("末", 64_000), flood(&[8, 9, 10, 11], true));
}

#[test]
fn the_pace_is_an_average_and_slower_talk_is_left_alone() {
    let mut room = Room::new();
    // 有一条晚到了，平均下来还是 2 秒一条以内。
    for (text, at) in [("一", 0), ("二", 500), ("三", 3_500), ("四", 4_000)] {
        assert_eq!(room.says(7, text, at), None);
    }
    assert!(room.says(7, "五", 7_900).is_some());
    // 比 2 秒一条慢一点的，说多久都不算；两个人轮着说，各算各的。
    for n in 0..40_u64 {
        assert_eq!(room.says(9, &n.to_string(), n * 2_001), None, "{n}");
        assert_eq!(
            room.says(
                10 + i64::try_from(n % 2).unwrap(),
                &n.to_string(),
                n * 1_001
            ),
            None
        );
    }
}

#[test]
fn photos_sent_together_do_not_count_towards_the_pace() {
    let mut room = Room::new();
    for at in 0..9 {
        assert_eq!(room.sends(7, ("", 0, false), at * 100), None);
    }
    // 照片夹在中间：不算，也不打断。
    for at in 0..4 {
        assert_eq!(room.says(7, &at.to_string(), 1_000 + at * 1_000), None);
        assert_eq!(room.sends(7, ("", 0, false), 1_500 + at * 1_000), None);
    }
    assert_eq!(room.says(7, "五", 5_000), flood(&[12, 14, 16, 18], true));
    // 正刷着夹一张照片：接着刷的还是同一次，不再禁一次。
    assert_eq!(room.sends(7, ("", 0, false), 5_200), None);
    assert_eq!(room.says(7, "六", 5_400), flood(&[20], false));
}

#[test]
fn the_platform_s_clock_wins_over_when_it_arrived() {
    let mut room = Room::new();
    // 断线重连，几分钟里的话一起到：不算。
    for n in 0..8 {
        assert_eq!(
            room.sends(7, (&n.to_string(), 1_760_000_000 + n * 30, true), 5),
            None
        );
    }
    // 发得快、到得慢：算。
    for n in 0..4_i64 {
        let at = 10_000 + 5_000 * u64::try_from(n).unwrap();
        assert_eq!(
            room.sends(8, (&n.to_string(), 1_760_000_500 + n, true), at),
            None
        );
    }
    assert!(room.sends(8, ("末", 1_760_000_504, true), 60_000).is_some());
}

#[test]
fn both_rules_at_once_mute_once() {
    let mut room = Room::new();
    for at in 0..3 {
        assert_eq!(room.says(7, "哈", at * 100), None);
    }
    assert_eq!(room.says(7, "哈", 300), flood(&[2, 3, 4], true));
    assert_eq!(
        room.says(7, "哈", 400),
        flood(&[5], false),
        "快慢这时才够数"
    );
    // 换了话接着快：还是同一次。
    assert_eq!(room.says(7, "嘿", 500), flood(&[6], false));
}

#[test]
fn only_photos_and_pokes_stay_out_of_the_pace() {
    let media = |kinds: &[MediaKind]| Segments {
        media: kinds
            .iter()
            .map(|kind| Media {
                kind: *kind,
                id: "1".to_string(),
                name: None,
                size: None,
                fetch: None,
                url: None,
            })
            .collect(),
        ..Segments::default()
    };
    let posted = |text: &str, mut segments: Segments, poke: bool| {
        if !text.is_empty() {
            segments
                .pieces
                .push(miyu_im::chat::Piece::Text(text.to_string()));
        }
        Posted {
            bot: Id::from(1),
            user: Id::from(7),
            message_id: 1,
            time: 0,
            name: None,
            rank: None,
            text: text.to_string(),
            segments,
            poke: poke.then(miyu_im::chat::Poke::default),
        }
    };
    let paced = |posted: Posted| Said::of(&posted).paced;
    assert!(paced(posted("你好", Segments::default(), false)));
    assert!(paced(posted("", media(&[MediaKind::Sticker]), false)));
    assert!(paced(posted("", media(&[MediaKind::Voice]), false)));
    assert!(
        paced(posted("看这个", media(&[MediaKind::Image]), false)),
        "带字的图是一条一条写的"
    );
    assert!(!paced(posted("", media(&[MediaKind::Image]), false)));
    assert!(!paced(posted(
        "",
        media(&[MediaKind::Image, MediaKind::Image]),
        false
    )));
    assert!(!paced(posted("", Segments::default(), true)));
}

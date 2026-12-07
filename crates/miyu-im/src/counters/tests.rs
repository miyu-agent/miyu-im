use std::sync::Arc;

use super::{Count, Counters, Daily, Day, connection_of, today};
use crate::changed::Changed;

fn counters(dir: &std::path::Path) -> Counters {
    Counters::load(dir.to_path_buf(), Arc::new(Changed::new()))
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("miyu-im-counters-{name}-{}", std::process::id()));
    if std::fs::remove_dir_all(&dir).is_err() {
        // 没有就是没有。
    }
    dir
}

#[test]
fn each_count_goes_to_its_own_number_and_a_new_day_starts_at_zero() {
    let dir = temp("days");
    let counters = counters(&dir);
    for count in [
        Count::Received,
        Count::Received,
        Count::Replied,
        Count::Recorded,
        Count::Undelivered,
    ] {
        counters.bump_on(count, "qq:group:1", "2026-10-19");
    }
    assert_eq!(
        counters.on("2026-10-19"),
        Day {
            received: 2,
            replied: 1,
            recorded: 1,
            undelivered: 1
        }
    );
    assert_eq!(counters.on("2026-10-20"), Day::default(), "别的一天当零");
    counters.bump_on(Count::Received, "qq:group:1", "2026-10-20");
    assert_eq!(
        counters.on("2026-10-20"),
        Day {
            received: 1,
            ..Day::default()
        }
    );
    assert_eq!(counters.on("2026-10-19"), Day::default(), "跨了天的从零数");
}

#[test]
fn each_venue_has_its_own_numbers_and_some_add_up() {
    let dir = temp("venues");
    let counters = counters(&dir);
    let day = "2026-10-20";
    counters.bump_on(Count::Received, "qq:group:1", day);
    counters.bump_on(Count::Received, "qq:group:1", day);
    counters.bump_on(Count::Replied, "qq:group:1", day);
    counters.bump_on(Count::Received, "qq:group:2", day);
    counters.bump_on(Count::Recorded, "qq:group:2", day);
    counters.bump_on(Count::Received, "qq:private:3", day);
    let one = counters.of_on(|venue| venue == "qq:group:1", day);
    assert_eq!(
        one,
        Day {
            received: 2,
            replied: 1,
            ..Day::default()
        }
    );
    let groups = counters.of_on(|venue| venue.starts_with("qq:group:"), day);
    assert_eq!(
        groups,
        Day {
            received: 3,
            replied: 1,
            recorded: 1,
            undelivered: 0
        }
    );
    assert_eq!(counters.on(day).received, 4, "合计照数");
    assert_eq!(
        counters.of_on(|_| true, "2026-10-21"),
        Day::default(),
        "别的一天当零"
    );
    counters.bump_on(Count::Received, "qq:group:2", "2026-10-21");
    assert_eq!(
        counters.of_on(|venue| venue == "qq:group:1", "2026-10-21"),
        Day::default(),
        "跨了天的从零数"
    );
}

#[test]
fn todays_file_is_read_back() {
    let dir = temp("file");
    std::fs::create_dir_all(&dir).expect("建得了目录");
    let written = Day {
        received: 7,
        replied: 3,
        recorded: 4,
        undelivered: 1,
    };
    std::fs::write(
        dir.join(format!("{}.json", today())),
        serde_json::to_vec(&written).expect("写得成"),
    )
    .expect("写得进");
    std::fs::write(dir.join("2000-01-01.json"), b"{\"received\": 99}").expect("写得进");
    assert_eq!(counters(&dir).today(), written, "照今天那一份接着数");
    std::fs::write(dir.join(format!("{}.json", today())), b"not json").expect("写得进");
    assert_eq!(counters(&dir).today(), Day::default(), "读不懂的从零数");
    // 带场所的那一份（施工 I-7 上补）：合计、场所的都读回来。
    let with = r#"{"received": 2, "venues": {"qq:group:1": {"received": 2}}}"#;
    std::fs::write(dir.join(format!("{}.json", today())), with).expect("写得进");
    let again = counters(&dir);
    assert_eq!(again.today().received, 2);
    assert_eq!(again.today_of(|venue| venue == "qq:group:1").received, 2);
    if std::fs::remove_dir_all(&dir).is_err() {
        // 删不掉就留在临时目录里。
    }
}

#[test]
fn the_ranking_adds_up_days_for_one_group() {
    // 施工 I-20：几天加起来，多的在前，一样多的照编号；别的群的不算。
    let day = |pairs: &[(&str, &str, u64)]| {
        let mut daily = Daily::default();
        for (venue, person, count) in pairs {
            daily
                .speakers
                .entry((*venue).to_string())
                .or_default()
                .insert((*person).to_string(), *count);
        }
        daily
    };
    let days = [
        (
            "2026-10-20".to_string(),
            day(&[("g", "qq:1", 3), ("g", "qq:2", 5), ("h", "qq:9", 99)]),
        ),
        (
            "2026-10-21".to_string(),
            day(&[("g", "qq:1", 2), ("g", "qq:3", 5)]),
        ),
    ];
    assert_eq!(
        super::ranking(&days, "g"),
        [
            ("qq:1".to_string(), 5),
            ("qq:2".to_string(), 5),
            ("qq:3".to_string(), 5)
        ]
    );
    assert!(super::ranking(&days, "none").is_empty());
    // 施工 I-301：每天的照日期早的在前，别的群的不算，没人说的那天是 0。
    let backwards = [days[1].clone(), days[0].clone()];
    assert_eq!(
        super::daily(&backwards, "g"),
        [("2026-10-20".to_string(), 8), ("2026-10-21".to_string(), 7)]
    );
    assert_eq!(
        super::daily(&days, "none"),
        [("2026-10-20".to_string(), 0), ("2026-10-21".to_string(), 0)]
    );
}

#[test]
fn received_hours_are_also_kept_per_connection() {
    // 施工 I-85 下：首页统计选了连接，按小时照按连接记的算。
    let dir = temp("connection-hours");
    let counters = counters(&dir);
    let day = "2026-10-20";
    counters.bump_on(Count::Received, "qq:group:1", day);
    counters.bump_on(Count::Received, "tg:group:-100", day);
    counters.bump_on(Count::Received, "tg:7890:private:5", day);
    counters.bump_on(Count::Replied, "tg:group:-100", day);
    let held = counters.days(&[day.to_string()]);
    let by = &held[0].1.connection_hours;
    let count = |key: &str| by.get(key).map_or(0, |hours| hours.iter().sum::<u64>());
    assert_eq!(
        (count("qq"), count("tg"), count("tg:7890")),
        (1, 1, 1),
        "{by:?}"
    );
    assert_eq!(held[0].1.hours.iter().sum::<u64>(), 3, "合计照旧");
}

#[test]
fn a_venue_names_its_connection_before_the_kind() {
    assert_eq!(connection_of("qq:group:777"), "qq");
    assert_eq!(connection_of("qq:10001:group:777"), "qq:10001");
    assert_eq!(connection_of("odd"), "odd");
}

#[test]
fn a_turn_split_into_pieces_counts_as_one_reply() {
    // 施工 I-169：一轮拆成几条发出去只数一次回复（原来每一段都数，回复率能过 100%）；别的轮、别的线另数。
    let dir = temp("turns");
    let counters = counters(&dir);
    for _ in 0..3 {
        counters.replied("qq:group:1", ("line-a", 7));
    }
    counters.replied("qq:group:1", ("line-a", 8));
    counters.replied("qq:group:1", ("line-b", 7));
    let today = counters.today();
    assert_eq!(today.replied, 3, "三轮各一次");
}

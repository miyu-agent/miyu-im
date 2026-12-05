//! 聊天记录的库（施工 C-1 上）：建表、记消息（同一条只记一次）、撤回标记、事件、全文搜索中文子串。

use serde_json::json;

use super::*;

/// 临时目录里的一个库：`name` 是测试自己的名字（并着跑的测试各用各的目录）。
fn fresh(name: &str) -> (PathBuf, Connection) {
    let dir = std::env::temp_dir().join(format!("im-records-{}-{name}", std::process::id()));
    let path = dir.join(FILE);
    let connection = prepared(&path).expect("开得了");
    (dir, connection)
}

fn said(msg: &str, text: &str) -> Write {
    Write::Said(Box::new(Said {
        venue: "qq:30003:group:31".to_string(),
        msg: msg.to_string(),
        sender: "qq:40001".to_string(),
        name: Some("小明".to_string()),
        at: 1_000,
        text: text.to_string(),
        reply_to: None,
        mentions: vec!["qq:40002".to_string()],
        media: vec![json!({"kind": "image", "id": "abc.jpg"})],
        mine: false,
    }))
}

#[test]
fn a_message_is_kept_once_and_found_by_a_chinese_substring() {
    let (dir, connection) = fresh("substring");
    written(&connection, &said("101", "今天晚上一起打团本吗")).expect("记得上");
    written(&connection, &said("101", "重发的同一条")).expect("重发的不报错");
    written(&connection, &said("102", "不去了")).expect("记得上");
    let count: i64 = connection
        .query_row("SELECT count(*) FROM messages", [], |row| row.get(0))
        .expect("数得出");
    assert_eq!(count, 2, "同一个编号只记一次");
    let found: String = connection
        .query_row(
            "SELECT m.msg FROM messages_text t JOIN messages m ON m.id = t.rowid WHERE messages_text MATCH ?1",
            ["打团本"],
            |row| row.get(0),
        )
        .expect("搜得到");
    assert_eq!(found, "101");
    let media: String = connection
        .query_row("SELECT media FROM messages WHERE msg = '101'", [], |row| {
            row.get(0)
        })
        .expect("读得出");
    assert_eq!(
        media, r#"[{"id":"abc.jpg","kind":"image"}]"#,
        "只记占位和编号"
    );
    // 先关掉连接（Windows 上开着的文件删不掉）。
    drop(connection);
    std::fs::remove_dir_all(dir).expect("删得掉临时目录");
}

#[test]
fn a_recall_marks_the_message_and_is_an_event() {
    let (dir, connection) = fresh("recall");
    written(&connection, &said("101", "发错了")).expect("记得上");
    let recalled = Happening {
        venue: "qq:30003:group:31".to_string(),
        at: 2_000,
        kind: RECALLED,
        target: Some("qq:40001".to_string()),
        actor: Some("qq:40001".to_string()),
        seconds: None,
        msg: Some("101".to_string()),
    };
    written(&connection, &Write::Happened(recalled)).expect("记得上");
    let (at, by, text): (i64, String, String) = connection
        .query_row(
            "SELECT recalled_at, recalled_by, text FROM messages WHERE msg = '101'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("读得出");
    assert_eq!(
        (at, by.as_str(), text.as_str()),
        (2_000, "qq:40001", "发错了"),
        "撤回不删，标上"
    );
    let kinds: i64 = connection
        .query_row(
            "SELECT count(*) FROM happenings WHERE kind = 'recalled'",
            [],
            |row| row.get(0),
        )
        .expect("数得出");
    assert_eq!(kinds, 1);
    // 先关掉连接（Windows 上开着的文件删不掉）。
    drop(connection);
    std::fs::remove_dir_all(dir).expect("删得掉临时目录");
}

#[test]
fn the_platform_time_is_seconds_and_missing_means_now() {
    assert_eq!(at(1_700_000_000), 1_700_000_000_000);
    assert!(at(0) > 1_700_000_000_000);
}

/// 场所 31 里号是 `sender` 的人第 `seconds` 秒说的第 `msg` 条。
fn said_at(msg: &str, sender: &str, name: &str, seconds: i64, text: &str) -> Write {
    Write::Said(Box::new(Said {
        venue: "qq:30003:group:31".to_string(),
        msg: msg.to_string(),
        sender: sender.to_string(),
        name: Some(name.to_string()),
        at: seconds * 1000,
        text: text.to_string(),
        reply_to: None,
        mentions: Vec::new(),
        media: Vec::new(),
        mine: false,
    }))
}

#[test]
fn a_page_goes_back_with_judgements_and_events_in_time_order() {
    let (dir, connection) = fresh("page");
    for n in 1..=5 {
        written(
            &connection,
            &said_at(&n.to_string(), "qq:1", "小明", n * 10, &format!("第{n}句")),
        )
        .expect("记得上");
    }
    let judged = Write::Judged {
        venue: "qq:30003:group:31".to_string(),
        msg: "5".to_string(),
        outcome: "record".to_string(),
        why: json!({"reason": "quiet"}),
    };
    written(&connection, &judged).expect("记得上");
    let muted = Happening {
        venue: "qq:30003:group:31".to_string(),
        at: 45_000,
        kind: "muted",
        target: Some("qq:1".to_string()),
        actor: Some("qq:2".to_string()),
        seconds: Some(60),
        msg: None,
    };
    written(&connection, &Write::Happened(muted)).expect("记得上");
    let first = read::page(&connection, "qq:30003:group:31", None, 2).expect("读得出");
    let kinds: Vec<String> = first["items"]
        .as_array()
        .expect("有")
        .iter()
        .map(|item| {
            format!(
                "{}:{}",
                item["type"].as_str().unwrap_or_default(),
                item["text"]
                    .as_str()
                    .or(item["kind"].as_str())
                    .unwrap_or_default()
            )
        })
        .collect();
    assert_eq!(
        kinds,
        ["message:第4句", "event:muted", "message:第5句"],
        "从旧到新，事件夹在中间"
    );
    assert_eq!(first["more"], true);
    assert_eq!(
        first["items"][2]["judged"],
        json!({"outcome": "record", "why": {"reason": "quiet"}})
    );
    let second = read::page(
        &connection,
        "qq:30003:group:31",
        first["before"].as_i64(),
        10,
    )
    .expect("读得出");
    let texts: Vec<&str> = second["items"]
        .as_array()
        .expect("有")
        .iter()
        .filter_map(|item| item["text"].as_str())
        .collect();
    assert_eq!(texts, ["第1句", "第2句", "第3句"]);
    assert_eq!(second["more"], false);
    drop(connection);
    std::fs::remove_dir_all(dir).expect("删得掉临时目录");
}

#[test]
fn search_finds_words_people_and_times_across_venues() {
    let (dir, connection) = fresh("search");
    written(
        &connection,
        &said_at("1", "qq:10001", "小明", 10, "今晚打团本吗"),
    )
    .expect("记得上");
    written(&connection, &said_at("2", "qq:10002", "小林", 20, "打")).expect("记得上");
    written(
        &connection,
        &said_at("3", "qq:10002", "小林", 30, "不去团本了"),
    )
    .expect("记得上");
    let found = |query: read::Query| -> Vec<String> {
        read::search(&connection, &query).expect("搜得出")["items"]
            .as_array()
            .expect("有")
            .iter()
            .map(|item| item["msg"].as_str().unwrap_or_default().to_string())
            .collect()
    };
    let text = |text: &str| read::Query {
        text: text.to_string(),
        limit: 50,
        ..read::Query::default()
    };
    assert_eq!(found(text("团本")), ["3", "1"], "两个字照子串，新的在前");
    assert_eq!(found(text("打团本")), ["1"], "三个字照全文索引");
    assert_eq!(
        found(read::Query {
            sender: Some("10002".to_string()),
            ..text("")
        }),
        ["3", "2"],
        "按号"
    );
    assert_eq!(
        found(read::Query {
            sender: Some("小明".to_string()),
            ..text("")
        }),
        ["1"],
        "按名字"
    );
    assert_eq!(
        found(read::Query {
            from: Some(15_000),
            to: Some(25_000),
            ..text("")
        }),
        ["2"],
        "按时间段"
    );
    assert_eq!(found(text("100%")), Vec::<String>::new(), "百分号照字面");
    // 施工 I-299：翻页的游标，只要那一条以前的；同一时刻的照库里的先后；别的场所的、没有的那一条一条都没有。
    written(&connection, &said_at("4", "qq:10001", "小明", 30, "同一秒")).expect("记得上");
    let before = |msg: &str, venue: Option<&str>| read::Query {
        before: Some(msg.to_string()),
        venue: venue.map(str::to_string),
        ..text("")
    };
    assert_eq!(
        found(before("4", Some("qq:30003:group:31"))),
        ["3", "2", "1"]
    );
    assert_eq!(found(before("2", None)), ["1"], "没写场所的照编号找");
    assert_eq!(
        found(before("3", Some("qq:30003:group:32"))),
        Vec::<String>::new(),
        "别的场所的那一条不算"
    );
    assert_eq!(found(before("404", None)), Vec::<String>::new());
    drop(connection);
    std::fs::remove_dir_all(dir).expect("删得掉临时目录");
}

#[test]
fn delete_takes_a_venue_a_span_or_a_person_and_never_everything_by_accident() {
    let (dir, mut connection) = fresh("delete");
    for (msg, sender, seconds) in [("1", "qq:1", 10), ("2", "qq:2", 20), ("3", "qq:1", 30)] {
        written(&connection, &said_at(msg, sender, "x", seconds, "话")).expect("记得上");
    }
    let count = |connection: &Connection| -> i64 {
        connection
            .query_row("SELECT count(*) FROM messages", [], |row| row.get(0))
            .expect("数得出")
    };
    assert_eq!(
        delete::delete(&mut connection, &delete::Scope::default()).expect("删得了"),
        0,
        "没写条件不删"
    );
    let person = delete::Scope {
        sender: Some("qq:1".to_string()),
        ..delete::Scope::default()
    };
    assert_eq!(delete::delete(&mut connection, &person).expect("删得了"), 2);
    let span = delete::Scope {
        from: Some(15_000),
        to: Some(25_000),
        ..delete::Scope::default()
    };
    assert_eq!(delete::delete(&mut connection, &span).expect("删得了"), 1);
    assert_eq!(count(&connection), 0);
    written(&connection, &said_at("4", "qq:3", "x", 40, "话")).expect("记得上");
    let all = delete::Scope {
        all: true,
        ..delete::Scope::default()
    };
    assert_eq!(delete::delete(&mut connection, &all).expect("删得了"), 1);
    drop(connection);
    std::fs::remove_dir_all(dir).expect("删得掉临时目录");
}

#[test]
fn venues_are_listed_newest_first_and_several_go_in_one_delete() {
    let (dir, mut connection) = fresh("venues");
    let in_venue = |venue: &str, msg: &str, seconds: i64| {
        let Write::Said(mut said) = said_at(msg, "qq:1", "x", seconds, "话") else {
            unreachable!()
        };
        said.venue = venue.to_string();
        Write::Said(said)
    };
    for (venue, msg, seconds) in [
        ("qq:30003:group:31", "1", 10),
        ("qq:30003:group:31", "2", 50),
        ("qq:30003:group:32", "3", 30),
        ("qq:30003:private:7", "4", 40),
    ] {
        written(&connection, &in_venue(venue, msg, seconds)).expect("记得上");
    }
    let listed = read::venues(&connection).expect("读得出");
    let rows: Vec<(String, i64, i64)> = listed["venues"]
        .as_array()
        .expect("是一串")
        .iter()
        .map(|one| {
            let venue = one["venue"].as_str().expect("有场所").to_string();
            (
                venue,
                one["last"].as_i64().expect("有时刻"),
                one["count"].as_i64().expect("有条数"),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("qq:30003:group:31".to_string(), 50_000, 2),
            ("qq:30003:private:7".to_string(), 40_000, 1),
            ("qq:30003:group:32".to_string(), 30_000, 1),
        ]
    );
    let two = delete::Scope {
        venues: vec![
            "qq:30003:group:31".to_string(),
            "qq:30003:private:7".to_string(),
        ],
        ..delete::Scope::default()
    };
    assert_eq!(delete::delete(&mut connection, &two).expect("删得了"), 3);
    let left = read::venues(&connection).expect("读得出");
    assert_eq!(left["venues"][0]["venue"], "qq:30003:group:32");
    assert_eq!(left["venues"].as_array().map(Vec::len), Some(1));
    drop(connection);
    std::fs::remove_dir_all(dir).expect("删得掉临时目录");
}

#[test]
fn the_writer_waits_for_a_cleaning_instead_of_dropping_the_message() {
    // 施工 I-230：页面上清理一大批时库锁着（主人那份库删 30 天以前的约 15 万条锁了 3.8 秒），写的线程原来照 rusqlite 默认只等
    // 5 秒，再久就当场写不进、那几秒里进来的消息丢了。这里锁 6 秒，过了默认的那一截。
    let (dir, _) = fresh("writer-waits");
    let path = dir.join(FILE);
    let writer = writing(&path).expect("开得了");
    let cleaning = connection(&path).expect("开得了");
    cleaning.execute_batch("BEGIN IMMEDIATE;").expect("锁得上");
    let holder = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(6));
        cleaning.execute_batch("COMMIT;").expect("放得开");
    });
    written(&writer, &said("201", "清理的时候进来的一条")).expect("等锁放开再写，不丢");
    holder.join().expect("没 panic");
    let count: i64 = writer
        .query_row(
            "SELECT count(*) FROM messages WHERE msg = '201'",
            [],
            |row| row.get(0),
        )
        .expect("数得出");
    assert_eq!(count, 1);
    // 先关连接再删：Windows 上开着的库文件删不掉。
    drop(writer);
    std::fs::remove_dir_all(dir).expect("删得掉临时目录");
}

/// 只读地数 `path` 的库里有几条消息，数到 `expected` 条为止，最多等 [`SETTLE_WAIT`]；交回最后数到的。
///
/// [`Records::shrink`] 最多等写的线程 [`SHRINK_WAIT`]，等不到就先回来（施工 LW-IM-3），那时排着的不一定写完了，要数的测试在这里
/// 等写的线程写完（施工 LW-IM-10）。只读地开：别的连接锁着库时照样数得出（WAL），也不去抢写的锁。
fn settled(path: &Path, expected: i64) -> i64 {
    let reading = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("开得了");
    let deadline = std::time::Instant::now() + SETTLE_WAIT;
    loop {
        let count: i64 = reading
            .query_row("SELECT count(*) FROM messages", [], |row| row.get(0))
            .expect("数得出");
        if count >= expected || std::time::Instant::now() >= deadline {
            return count;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// [`settled`] 最多等多久：给慢机器留足，正常几十毫秒就写完了。
const SETTLE_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

/// 临时目录里给 [`Records`] 用的一个库：上一次留下的先删掉；这一次的不在末尾删：写的线程关库在放下以后，Windows 上那时删可能
/// 删不掉。
fn fresh_records(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("im-records-{}-{name}", std::process::id()));
    if std::fs::remove_dir_all(&dir).is_err() {
        // 没有就是没有。
    }
    dir.join(FILE)
}

/// 放页缓存（施工 LW-IM-3）：排在前面的照样写进去；放完了接着写照常。`shrink()` 最多等 [`SHRINK_WAIT`]，慢机器上它回来时 300 条
/// 不一定写完，数之前先等写的线程写完（施工 LW-IM-10：CI 的 Windows 上回来时只写了 134 条）。
#[test]
fn shrinking_the_cache_keeps_every_write() {
    let path = fresh_records("shrink");
    let records = Records::open(path.clone());
    for n in 0..300 {
        records.write(said_at(
            &n.to_string(),
            "qq:1",
            "x",
            n,
            "放掉页缓存以前写的话",
        ));
    }
    records.shrink();
    assert_eq!(settled(&path, 300), 300, "放以前排着的都写了");
    records.write(said_at("after", "qq:1", "x", 1000, "放完以后写的话"));
    records.shrink();
    assert_eq!(settled(&path, 301), 301, "放完以后照常写");
}

/// 写的线程排着等库锁时放页缓存（施工 LW-IM-10）：`shrink()` 等满它的上限自己回来，不跟着等锁；那时排着的一条都还没写，锁放开
/// 以后一条不少、照先后写进去。
#[test]
fn shrinking_returns_while_the_writes_wait_for_a_lock() {
    let path = fresh_records("shrink-locked");
    let records = Records::open(path.clone());
    let cleaning = connection(&path).expect("开得了");
    cleaning.execute_batch("BEGIN IMMEDIATE;").expect("锁得上");
    for n in 0..300 {
        records.write(said_at(&n.to_string(), "qq:1", "x", n, "锁着的时候排的话"));
    }
    records.shrink();
    // 等到 0 条就是只数一次。
    assert_eq!(settled(&path, 0), 0, "回来时排着的还没写");
    cleaning.execute_batch("COMMIT;").expect("放得开");
    assert_eq!(settled(&path, 300), 300, "锁放开以后都写了");
    let mut order = cleaning
        .prepare("SELECT msg FROM messages ORDER BY id")
        .expect("查得了");
    let msgs: Vec<String> = order
        .query_map([], |row| row.get(0))
        .expect("查得出")
        .collect::<rusqlite::Result<_>>()
        .expect("读得出");
    let expected: Vec<String> = (0..300).map(|n: i64| n.to_string()).collect();
    assert_eq!(msgs, expected, "照排的先后写");
}

/// 自带的 SQLite 是照「不给连接预留小块内存池」编的（施工 LW-IM-3，同核心 LW-23；仓库 `.cargo/config.toml` 的
/// `LIBSQLITE3_FLAGS`）：这一项不是代码里设的，配置被改掉、被外面的环境变量盖掉时，没有别的地方看得出来。
#[test]
fn the_bundled_sqlite_keeps_no_lookaside_pool() {
    let db = Connection::open_in_memory().expect("开得了");
    let mut options = Vec::new();
    db.pragma_query(None, "compile_options", |row| {
        options.push(row.get::<_, String>(0)?);
        Ok(())
    })
    .expect("问得到");
    // MSVC 编出来的这一项末尾多一个逗号（`DEFAULT_LOOKASIDE=0,0,`）：只认开头，别的数（比如默认的 `1200,100`）对不上。
    let off = |o: &String| {
        o.strip_prefix("DEFAULT_LOOKASIDE=0,0")
            .is_some_and(|rest| rest.trim_end_matches(',').is_empty())
    };
    assert!(options.iter().any(off), "{options:?}");
}

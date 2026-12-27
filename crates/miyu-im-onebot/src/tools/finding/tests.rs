//! 查找、翻页（施工 I-360）。

use serde_json::json;

use super::*;

#[test]
fn a_person_is_found_by_part_of_the_name_or_the_number() {
    let someone = Id::from(40101);
    for query in ["阿广", "广", " ALICE ", "40101", "0101"] {
        let sought = Sought::read(Some(query));
        assert!(
            sought.given() && sought.hits(&someone, "阿广 Alice"),
            "{query}"
        );
    }
    assert!(!Sought::read(Some("阿明")).hits(&someone, "阿广"));
    assert!(!Sought::read(Some("40102")).hits(&someone, ""));
    for query in [None, Some(""), Some("  ")] {
        let sought = Sought::read(query);
        assert!(!sought.given() && sought.hits(&someone, ""), "{query:?}");
    }
}

#[test]
fn the_page_counts_from_one() {
    assert_eq!(page(&json!({})), Ok(1));
    assert_eq!(page(&json!({"page": 2})), Ok(2));
    assert_eq!(page(&json!({"page": "3"})), Ok(3), "写成字的也认");
    for bad in [json!(0), json!(-1), json!(1.5), json!("x"), json!([1])] {
        assert_eq!(page(&json!({"page": bad})), Err("page must be 1 or more"));
    }
}

#[test]
fn pages_cover_everything_once_and_say_what_is_next() {
    let all: Vec<usize> = (1..=62).collect();
    let first = turned(&all, 1, 50).expect("有第一页");
    assert_eq!((first.shown().as_str(), first.next), ("50", Some(2)));
    let last = turned(&all, 2, 50).expect("有第二页");
    assert_eq!((last.shown().as_str(), last.next), ("51-62", None));
    assert_eq!([first.items, last.items].concat(), all);
    // 正好放满的没有下一页。
    assert_eq!(turned(&all, 1, 62).expect("有").next, None);
    assert_eq!(turned(&all, 2, 31).expect("有").next, None);
    for page in [3, usize::MAX] {
        assert_eq!(turned(&all, page, 50), Err("page must be 1 to 2".into()));
    }
}

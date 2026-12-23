//! 群黑名单的一页怎么读（施工 I-357）。

use miyu_im::chat::Id;
use serde_json::{Value, json};

use super::{numbers, person, read};

#[test]
fn a_page_gives_people_and_where_the_next_one_starts() {
    let page = json!({"members": [
        {"user_id": 40001, "nickname": "小明\n😀"},
        {"user_id": 40002, "nickname": ""},
        {"user_id": 0, "nickname": "没号"},
        {"nickname": "没号"},
    ], "next_start": 4});
    let (members, next) = read(&page);
    assert_eq!(next, 4);
    let users: Vec<Id> = members.iter().map(|(user, _)| user.clone()).collect();
    assert_eq!(users, [Id::from(40001), Id::from(40002)], "号读不出的不要");
    assert!(!members[0].1.contains('\n'), "昵称洗过：{:?}", members[0].1);
    assert_eq!(person(&members[1].0, &members[1].1), "40002", "没昵称写号");
    assert_eq!(person(&Id::from(40001), "小明"), "小明 (40001)");
}

#[test]
fn an_odd_page_is_empty() {
    for page in [Value::Null, json!({}), json!({"members": "x"}), json!([])] {
        assert_eq!(read(&page), (Vec::new(), 0), "{page}");
    }
    assert_eq!(numbers(&Value::Null), Vec::<Id>::new());
    assert_eq!(numbers(&json!([1, "x"])), [Id::from(1)]);
}

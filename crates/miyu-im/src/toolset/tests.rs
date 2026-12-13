//! 主动发消息的参数（施工 I-79：号写成字、负数的也认，0 和不合写法的不认）。

use serde_json::{Value, json};

use super::{Asked, asked, send_request};
use crate::chat::{Id, To};

#[test]
fn a_send_names_one_target_by_number_or_text() {
    let to = |args| send_request(&args).map(|(to, _)| to);
    assert_eq!(
        to(json!({"user": 10001, "text": "hi"})),
        Some(To::Private(Id::from(10001)))
    );
    assert_eq!(
        to(json!({"group": " -1001987654321 ", "text": "hi"})),
        Some(To::Group(Id::from(-1_001_987_654_321)))
    );
    assert_eq!(
        to(json!({"user": "wxid_abc", "text": "hi"})),
        Some(To::Private(Id::new("wxid_abc").expect("合写法")))
    );
    for wrong in [
        json!({"user": 0, "text": "hi"}),
        json!({"user": "0", "text": "hi"}),
        json!({"user": "a b", "text": "hi"}),
        json!({"user": 1.5, "text": "hi"}),
        json!({"user": 1, "group": 2, "text": "hi"}),
        json!({"text": "hi"}),
        json!({"user": 1, "text": "  "}),
    ] {
        assert_eq!(to(wrong.clone()), None, "{wrong}");
    }
}

#[test]
fn a_send_reads_text_request_and_files_to_one_chat_or_this_one() {
    // 施工 I-334（设计 15 第二节）：目标至多一个，不写是当前会话；三样至少一样；空字当没写；文件写成一个字的当一个，至多 8 个。
    let read = |args: Value| asked(&args);
    assert_eq!(
        read(json!({"group": 31, "request": " 引用小明那条 ", "text": "驱动装好了"})),
        Some(Asked {
            to: Some(To::Group(Id::from(31))),
            text: Some("驱动装好了".to_string()),
            request: Some("引用小明那条".to_string()),
            files: Vec::new(),
        })
    );
    assert_eq!(
        read(json!({"files": "out.png", "text": ""})),
        Some(Asked {
            to: None,
            text: None,
            request: None,
            files: vec!["out.png".to_string()],
        })
    );
    assert_eq!(
        read(json!({"user": "20002", "files": ["a.pdf", " b.pdf "]}))
            .map(|asked| (asked.to, asked.files)),
        Some((
            Some(To::Private(Id::from(20002))),
            vec!["a.pdf".to_string(), "b.pdf".to_string()]
        ))
    );
    for bad in [
        json!({"group": 31}),
        json!({"group": 31, "text": "  "}),
        json!({"group": 31, "user": 7, "text": "hi"}),
        json!({"group": 31, "files": [1]}),
        json!({"group": 31, "files": vec!["a"; 9]}),
        json!({"group": 31, "files": {"a": 1}}),
        json!({"group": 0, "text": "hi"}),
    ] {
        assert_eq!(read(bad.clone()), None, "{bad}");
    }
}

#[test]
fn clean_strips_control_and_bidi_characters() {
    assert_eq!(
        super::clean("xiaopi\u{2067} 666\u{2066}", 64),
        Some("xiaopi 666".to_string())
    );
    assert_eq!(
        super::clean("a\u{202A}b\u{202E}c\u{2068}d\u{2069}\x00\n\t", 64),
        Some("abcd".to_string())
    );
    assert_eq!(super::clean("\u{2067}\u{2066} \x07", 64), None);
}

//! 尾巴接上「你只回这几条」（施工 I-290）。

use serde_json::json;

use super::with_own_line;

const STYLE: &str = "<context-style-note>style</context-style-note>";

#[test]
fn the_own_line_goes_last_in_the_tail_as_written() {
    let own = json!({"kind": "another-line", "text": "<another-line>You are replying to msg=1 only.</another-line>\n"});
    let other = json!({"kind": "style-note", "text": "<style-note>x</style-note>"});
    assert_eq!(
        with_own_line(Some(STYLE.to_string()), &[&other, &own]).as_deref(),
        Some(
            "<context-style-note>style</context-style-note><another-line>You are replying to msg=1 only.</another-line>"
        ),
        "照原字、去掉行尾换行、接在最后"
    );
}

#[test]
fn without_the_own_line_the_tail_is_unchanged() {
    let other = json!({"kind": "primer", "text": "<why>x</why>"});
    assert_eq!(
        with_own_line(Some(STYLE.to_string()), &[&other]).as_deref(),
        Some(STYLE)
    );
    assert_eq!(with_own_line(None, &[&other]), None);
}

#[test]
fn without_a_tail_only_the_own_line_is_sent() {
    let own = json!({"kind": "another-line", "text": "<another-line>a</another-line>\n"});
    assert_eq!(
        with_own_line(None, &[&own]).as_deref(),
        Some("<another-line>a</another-line>")
    );
}

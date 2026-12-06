use super::{Mark, marks, snowflake_time, utc};

fn text(text: &str) -> Mark {
    Mark::Text(text.to_string())
}

#[test]
fn marks_are_cut_out_of_the_text() {
    assert_eq!(
        marks("<@123> 看 <#456>，<@&789> 也来 <:blob_wave:1011> <a:spin:12> <t:1700000000:R> 见"),
        [
            Mark::User("123".to_string()),
            text(" 看 "),
            Mark::Channel("456".to_string()),
            text("，"),
            Mark::Role("789".to_string()),
            text(" 也来 "),
            Mark::Emoji("blob_wave".to_string()),
            text(" "),
            Mark::Emoji("spin".to_string()),
            text(" "),
            Mark::Time(1_700_000_000),
            text(" 见"),
        ]
    );
    // 老写法的 `<@!号>` 也是 @ 人。
    assert_eq!(marks("<@!42>"), [Mark::User("42".to_string())]);
}

#[test]
fn things_that_only_look_like_marks_stay_as_text() {
    for plain in [
        "a < b and c > d",
        "<@abc>",
        "<@>",
        "<#12x>",
        "<:no id:>",
        "<:name:>",
        "<https://example.invalid>",
        "```rust\nVec<u8>\n```",
        "<@123",
        "<t:soon>",
        "",
    ] {
        let wanted: Vec<Mark> = if plain.is_empty() {
            vec![]
        } else {
            vec![text(plain)]
        };
        assert_eq!(marks(plain), wanted, "{plain}");
    }
    // 认不出的尖括号后面的记号照认。
    assert_eq!(
        marks("1 < 2 <@7>"),
        [text("1 < 2 "), Mark::User("7".to_string())]
    );
}

#[test]
fn times_are_written_in_utc() {
    assert_eq!(utc(0), "1970-01-01 00:00 UTC");
    assert_eq!(utc(1_700_000_000), "2023-11-14 22:13 UTC");
    assert_eq!(utc(1_709_251_199), "2024-02-29 23:59 UTC");
    assert_eq!(utc(-1), "1969-12-31 23:59 UTC");
}

#[test]
fn a_snowflake_carries_its_time() {
    // 文档的例子：175928847299117063 是 2016-04-30 11:18:25 UTC。
    assert_eq!(snowflake_time("175928847299117063"), 1_462_015_105);
    assert_eq!(snowflake_time("not a number"), 0);
}

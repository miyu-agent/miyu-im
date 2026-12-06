use serde_json::json;

use miyu_im::chat::Id;

use super::{State, content_on, display_name, me_of};

#[test]
fn the_bot_is_known_by_id_with_its_display_name() {
    let me = json!({"id": "1234567890123456789", "username": "miyu", "global_name": " Miyu "});
    let (bot, name, username) = me_of(&me).expect("认得出");
    assert_eq!(bot.as_str(), "1234567890123456789");
    assert_eq!(name, "Miyu");
    assert_eq!(username, "miyu");
    // 没有全局显示名的照用户名；没有号的认不出。
    assert_eq!(
        display_name(&json!({"username": "miyu", "global_name": null})),
        "miyu"
    );
    assert_eq!(
        display_name(&json!({"username": "miyu", "global_name": "  "})),
        "miyu"
    );
    assert!(me_of(&json!({"username": "miyu"})).is_none());
}

#[test]
fn the_content_switch_is_read_from_the_application_flags() {
    // 百个服务器以下的开关是 1 << 19，以上的（审过的）是 1 << 18。
    assert!(content_on(&json!({"flags": 1 << 19})));
    assert!(content_on(&json!({"flags": (1 << 18) | (1 << 15)})));
    assert!(!content_on(&json!({"flags": (1 << 15) | (1 << 13)})));
    assert!(!content_on(&json!({})));
}

#[test]
fn the_state_reports_only_what_is_known() {
    let mut state = State {
        index: 2,
        proxy: "env".to_string(),
        ..State::default()
    };
    assert_eq!(
        state.fields(),
        json!({"index": 2, "token": "none", "proxy": "env", "connected": false})
    );
    state.token = true;
    state.bot = Id::new("42").map(|bot| (bot, "miyu".to_string(), "Miyu".to_string()));
    state.content = Some(false);
    state.guilds = Some(3);
    state.trouble = Some("network");
    assert_eq!(
        state.fields(),
        json!({
            "index": 2, "token": "set", "proxy": "env", "connected": false,
            "bot": "42", "username": "miyu", "name": "Miyu",
            "content": false, "guilds": 3, "trouble": "network",
        })
    );
}

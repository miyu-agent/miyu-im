use serde_json::{Value, json};

use super::Wanted;
use crate::core::route::applied::tests::applied;

fn wanted(model: Option<&str>, persona: Option<&str>, preset: Option<&str>) -> Wanted {
    Wanted {
        model: model.map(str::to_string),
        vision: None,
        persona: persona.map(str::to_string),
        preset: preset.map(str::to_string),
        context: None,
        sandbox: None,
    }
}

/// 套了规则的场所会话：沙盒照出厂开着。
fn ruled(model: Option<&str>, persona: Option<&str>, preset: Option<&str>) -> Wanted {
    Wanted {
        sandbox: Some(true),
        ..wanted(model, persona, preset)
    }
}

fn sent(fields: Option<serde_json::Map<String, Value>>) -> Value {
    fields.map_or(Value::Null, Value::Object)
}

#[test]
fn the_first_time_sends_what_is_set() {
    assert_eq!(
        sent(wanted(None, None, None).first()),
        Value::Null,
        "都没设的不发"
    );
    assert_eq!(
        sent(wanted(Some("a/m"), Some("mio"), None).first()),
        json!({"model": "a/m", "persona": "mio"})
    );
    assert_eq!(
        sent(wanted(None, None, Some("chat")).first()),
        json!({"preset": "chat"})
    );
}

#[test]
fn a_change_sends_what_changed_and_a_cleared_model_goes_back() {
    let before = wanted(Some("a/m"), Some("mio"), Some("chat"));
    assert_eq!(sent(before.since(&before)), Value::Null, "没变的不发");
    assert_eq!(
        sent(wanted(None, Some("mio"), Some("chat")).since(&before)),
        json!({"model": null}),
        "清掉的模型回到跟着配置"
    );
    assert_eq!(
        sent(wanted(Some("a/m"), Some("rin"), Some("full")).since(&before)),
        json!({"persona": "rin", "preset": "full"})
    );
    assert_eq!(
        sent(wanted(Some("a/m"), None, None).since(&before)),
        Value::Null,
        "清掉的人格、预设不发：核心的 null 是无人格"
    );
    assert_eq!(
        sent(wanted(Some("b/m"), Some("mio"), None).since(&Wanted::default())),
        json!({"model": "b/m", "persona": "mio"}),
        "原来没设的照新的发"
    );
}

#[test]
fn the_rules_give_the_three() {
    let set = applied("model = \"a/m\"\npersona = \"mio\"\npreset = \"chat\"\n");
    assert_eq!(
        Wanted::of(&set),
        ruled(Some("a/m"), Some("mio"), Some("chat"))
    );
    assert_eq!(
        Wanted::of(&applied("rate = \"0\"\n")),
        ruled(None, None, None),
        "没设的是空的，沙盒照出厂开着"
    );
}

#[test]
fn the_context_limit_goes_on_its_own_and_a_cleared_one_is_null() {
    // 施工 I-189：上下文上限另发（核心一格不收就什么都不换），不在 `first`、`since` 里。
    let with = |context: Option<u64>| Wanted {
        context,
        ..wanted(Some("a/m"), None, None)
    };
    assert_eq!(with(Some(128_000)).context(None), Some(json!(128_000)));
    assert_eq!(with(None).context(None), None, "没设的不发");
    assert_eq!(
        sent(with(Some(128_000)).first()),
        json!({"model": "a/m"}),
        "和模型分开发"
    );
    let before = with(Some(128_000));
    assert_eq!(
        with(Some(64_000)).context(Some(&before)),
        Some(json!(64_000))
    );
    assert_eq!(
        with(None).context(Some(&before)),
        Some(Value::Null),
        "清掉的回到照模型"
    );
    assert_eq!(
        with(Some(128_000)).context(Some(&before)),
        None,
        "没变的不发"
    );
    assert_eq!(sent(with(Some(64_000)).since(&before)), Value::Null);
}

#[test]
fn the_vision_model_goes_like_the_model_and_a_cleared_one_is_null() {
    // 施工 I-224（核心 VM-1）：看图的模型同对话模型：设了的第一次发，换了的发，清掉的交 `null`。
    let set = applied("vision = \"@vision\"\n");
    let now = Wanted::of(&set);
    assert_eq!(
        sent(now.first()),
        json!({"vision": "@vision", "sandbox": true})
    );
    let none = ruled(None, None, None);
    assert_eq!(sent(now.since(&none)), json!({"vision": "@vision"}));
    assert_eq!(sent(none.since(&now)), json!({"vision": null}));
    assert_eq!(sent(now.since(&now)), Value::Null);
}

#[test]
fn the_sandbox_is_always_sent_the_first_time_and_again_when_it_changes() {
    // 施工 I-287（核心 SEC-10）：没写的是开着；第一次找到总发（桥停着时卡片改回去的也对上），变了的发，没变的不发。
    let on = Wanted::of(&applied("rate = \"0\"\n"));
    let off = Wanted::of(&applied("sandbox = false\n"));
    assert_eq!(sent(on.first()), json!({"sandbox": true}));
    assert_eq!(sent(off.first()), json!({"sandbox": false}));
    assert_eq!(sent(off.since(&on)), json!({"sandbox": false}));
    assert_eq!(
        sent(on.since(&off)),
        json!({"sandbox": true}),
        "改回去的照开"
    );
    assert_eq!(sent(off.since(&off)), Value::Null, "没变的不发");
    assert_eq!(
        sent(wanted(None, None, None).first()),
        Value::Null,
        "终端管理员的私聊不套规则，不发"
    );
}

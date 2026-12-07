//! 挂接点记谁挂在哪（施工 O-43 上；I-212 起照总线上的名字）：接进 `chat.hook`、登记了桥认的方法的才算；没登记的（没在跑）、别的
//! 名字的不算；照编号排。

use serde_json::{Value, json};
use tokio::sync::watch;

use super::*;
use crate::chat::Cap;

/// 总线上的一行：包 `package` 接进名字 `name`（哪一种 `kind`），登记了 `methods`。
fn row(name: &str, kind: &str, package: &str, methods: &[&str]) -> Value {
    json!({"name": name, "kind": kind, "package": package, "ready": true, "methods": methods})
}

#[test]
fn only_packages_plugged_into_chat_hook_with_a_known_point_registered_are_hooked() {
    let names = json!([
        row("chat.hook", "plugs", "zeta", &["event", "other"]),
        row("chat.hook", "plugs", "alpha", &["event", "inbound"]),
        // 程序没在跑：没有登记着的方法。
        row("chat.hook", "plugs", "stopped", &[]),
        // 别的名字、im 自己提供的 `chat`：不是挂接。
        row("chat", "provides", "im", &["event", "venue"]),
        row("tts.engine", "plugs", "elsewhere", &["event"]),
        // 写的是全名、不是短名的不认。
        row("chat.hook", "plugs", "long", &["chat.hook.event"]),
        {"name": "chat.hook", "kind": "plugs", "ready": true, "methods": ["event"]},
        // 老核心的行没有 `methods`：不算挂上。
        {"name": "chat.hook", "kind": "plugs", "package": "old", "ready": true},
    ]);
    let hooked = table(&names);
    assert_eq!(hooked_at(&hooked, EVENT), ["alpha", "zeta"]);
    assert_eq!(hooked_at(&hooked, INBOUND), ["alpha"]);
    assert_eq!(hooked_at(&hooked, "chat.action"), Vec::<String>::new());
    assert_eq!(hooked.len(), 2);
    assert_eq!(points(&json!(null)), Vec::<&str>::new());
    assert_eq!(
        points(&json!({"name": "chat.hook", "kind": "plugs", "methods": "event"})),
        Vec::<&str>::new()
    );
}

#[test]
fn a_hook_is_asked_by_its_short_name_under_chat_hook_naming_the_package() {
    // `plugs` 的名字要写挑哪一家；方法写短名，核心拼成 `chat.hook.inbound`。
    assert_eq!(
        asking("memes", INBOUND, json!({"text": "hi"})),
        json!({"name": "chat.hook", "package": "memes", "method": "inbound", "params": {"text": "hi"}})
    );
    for point in POINTS {
        assert_eq!(format!("chat.hook.{}", short(point)), point);
        assert!(!short(point).contains('.'), "{point}");
    }
}

#[test]
fn the_heaviest_opinion_wins_and_names_the_first_package_giving_it() {
    let answers = |pairs: &[(&str, Steer)]| -> Vec<(String, Steer)> {
        pairs
            .iter()
            .map(|(package, steer)| ((*package).to_string(), *steer))
            .collect()
    };
    assert_eq!(heaviest(Vec::new()), Steered::pass());
    assert_eq!(
        heaviest(answers(&[("a", Steer::Pass), ("b", Steer::Pass)])),
        Steered::pass()
    );
    assert_eq!(
        heaviest(answers(&[
            ("a", Steer::Reply),
            ("b", Steer::Record),
            ("c", Steer::Record)
        ])),
        Steered {
            steer: Steer::Record,
            by: Some("b".to_string())
        }
    );
    assert_eq!(
        heaviest(answers(&[
            ("a", Steer::Pass),
            ("b", Steer::Reply),
            ("c", Steer::Pass)
        ])),
        Steered {
            steer: Steer::Reply,
            by: Some("b".to_string())
        }
    );
    for (route, steer) in [
        ("pass", Steer::Pass),
        ("reply", Steer::Reply),
        ("record", Steer::Record),
    ] {
        assert_eq!(Steer::read(&json!(route)), Some(steer));
        assert_eq!(steer.name(), route);
    }
    for wrong in [json!("Record"), json!(""), json!(1), json!(null)] {
        assert_eq!(Steer::read(&wrong), None, "{wrong}");
    }
}

#[test]
fn an_outbound_answer_keeps_changes_drops_or_is_wrong() {
    assert_eq!(Edit::read(&json!({})), Ok(Edit::Keep));
    assert_eq!(Edit::read(&json!(null)), Ok(Edit::Keep));
    assert_eq!(
        Edit::read(&json!({"text": "新的"})),
        Ok(Edit::Change("新的".to_string()))
    );
    assert_eq!(Edit::read(&json!({"drop": true})), Ok(Edit::Drop));
    for wrong in [
        json!({"text": ""}),
        json!({"text": "  "}),
        json!({"text": 1}),
        json!({"drop": false}),
        json!({"drop": "yes"}),
        json!({"drop": true, "text": "x"}),
        json!("x"),
        json!([]),
    ] {
        assert_eq!(Edit::read(&wrong), Err("bad_answer".to_string()), "{wrong}");
    }
}

#[test]
fn bonuses_add_up_and_are_held_within_one() {
    let pairs = |list: &[(&str, f64)]| -> Vec<(String, f64)> {
        list.iter()
            .map(|(package, bonus)| ((*package).to_string(), *bonus))
            .collect()
    };
    assert_eq!(
        summed(Vec::new()),
        Nudge {
            bonus: 0.0,
            by: Vec::new()
        }
    );
    assert_eq!(
        summed(pairs(&[("a", 0.3), ("b", 0.0), ("c", -0.1)])),
        Nudge {
            bonus: 0.3 - 0.1,
            by: vec!["a".to_string(), "c".to_string()]
        }
    );
    assert_eq!(summed(pairs(&[("a", 1.0), ("b", 0.7)])).bonus, 1.0);
    assert_eq!(summed(pairs(&[("a", -1.0), ("b", -0.7)])).bonus, -1.0);
    // 每个先夹：给 5 的只算 1，和 -1 抵掉。
    assert_eq!(summed(pairs(&[("a", 5.0), ("b", -1.0)])).bonus, 0.0);
}

/// 驱动带的一个插件（施工 I-70 中上的测试用）：编号 `id`，设置项的开头 `x_`，声明哪个平台都行。
struct Carried(&'static str);

impl crate::plugins::Builtin for Carried {
    fn id(&self) -> &'static str {
        self.0
    }

    fn declared(&self) -> crate::plugins::Declared {
        crate::plugins::declared::read("[plugin]\nname = { en = \"c\" }\n").expect("读得懂")
    }

    fn settings(&self) -> &'static str {
        "x_"
    }
}

/// 挂 QQ（能力齐全，带插件 `qq-carried`，总开关 `qq_on` 照 `qq`）、tg（什么能力都没有，带插件 `tg-carried`）两个驱动的挂接点；认得
/// 软件包插件 `needs-mute`（要禁言）、`tg-only`（只在 tg 上用）。
fn two_hooks(qq: Value, tg: Value) -> Hooks {
    let (writer, _) = tokio::io::duplex(1024);
    let writer: super::super::caller::Writer = Arc::new(tokio::sync::Mutex::new(Box::new(writer)));
    let caller = Caller::new(writer, super::super::caller::Waiting::new("t-".to_string()));
    let mounted =
        |name: &'static str, caps: &'static [Cap], id: &'static str, config: Value| Mounted {
            platform: Platform::new(name),
            caps,
            builtins: vec![Arc::new(Carried(id)) as Arc<dyn Builtin>],
            config: watch::channel(config.as_object().cloned().unwrap_or_default()).1,
            bots: Arc::default(),
        };
    let hooks = Hooks::new(
        caller,
        Duration::from_millis(1),
        vec![
            mounted("qq", &crate::chat::CAPS, "qq-carried", qq),
            mounted("tg", &[], "tg-carried", tg),
        ],
    );
    hooks.set_plugins(Plugins::new(BTreeMap::from([
        (
            "needs-mute".to_string(),
            crate::plugins::declared::read("[plugin]\nname = { en = \"m\" }\nneeds = [\"mute\"]\n"),
        ),
        (
            "tg-only".to_string(),
            crate::plugins::declared::read(
                "[plugin]\nname = { en = \"t\" }\nplatforms = [\"tg\"]\n",
            ),
        ),
    ])));
    hooks
}

#[tokio::test]
async fn a_plugin_is_usable_by_the_venues_platform() {
    // 施工 I-70 中上：能不能用照场所的平台的驱动的能力表、声明的平台算；没挂的平台都不算。
    let hooks = two_hooks(json!({}), json!({}));
    let (qq, tg, to) = (
        Platform::new("qq"),
        Platform::new("tg"),
        Some(To::Group(Id::from(1))),
    );
    assert!(hooks.allowed("needs-mute", qq, None, to.clone()));
    assert!(
        !hooks.allowed("needs-mute", tg, None, to.clone()),
        "tg 不会禁言"
    );
    assert!(hooks.allowed("tg-only", tg, None, to.clone()));
    assert!(!hooks.allowed("tg-only", qq, None, to.clone()));
    assert!(
        !hooks.allowed("needs-mute", Platform::new("wx"), None, to),
        "没挂的平台"
    );
}

#[tokio::test]
async fn a_venue_switch_is_looked_up_on_the_venues_platform() {
    // 施工 I-80：场所开关照场所的平台找卡：QQ 群 1 的卡关了 `needs-mute`，tg 群 1 不照它（tg 也不会禁言，换一个不要能力的插件看）。
    let hooks = two_hooks(json!({}), json!({}));
    let mut cards = crate::rules::Cards::default();
    cards.groups.push(crate::rules::GroupCard {
        platform: "qq".to_string(),
        bot: None,
        id: Id::from(1),
        set: crate::rules::GroupSet {
            plugins: Some(BTreeMap::from([("tg-only".to_string(), false)])),
            ..Default::default()
        },
    });
    cards.groups.push(crate::rules::GroupCard {
        platform: "tg".to_string(),
        bot: None,
        id: Id::from(2),
        set: crate::rules::GroupSet {
            plugins: Some(BTreeMap::from([("tg-only".to_string(), false)])),
            ..Default::default()
        },
    });
    hooks.set_toggles(crate::plugins::Toggles::from_cards(&cards));
    let tg = Platform::new("tg");
    assert!(
        hooks.allowed("tg-only", tg, None, Some(To::Group(Id::from(1)))),
        "QQ 群 1 的卡不管 tg 群 1"
    );
    assert!(!hooks.allowed("tg-only", tg, None, Some(To::Group(Id::from(2)))));
}

#[tokio::test]
async fn a_carried_plugin_follows_its_own_driver() {
    // 驱动带的插件只在带它的驱动的平台上开着，总开关照那个驱动的配置。
    let hooks = two_hooks(json!({"x_on": false}), json!({"x_on": true, "k": 1}));
    let (qq, tg, to) = (
        Platform::new("qq"),
        Platform::new("tg"),
        To::Private(Id::from(1)),
    );
    assert_eq!(hooks.active(tg, None, to.clone()), ["tg-carried"]);
    assert!(
        hooks.active(qq, None, to.clone()).is_empty(),
        "QQ 的总开关关着"
    );
    assert_eq!(
        hooks.plugins_on(tg, None, to.clone()),
        ["tg-carried", "tg-only"]
    );
    assert_eq!(hooks.plugins_on(qq, None, to.clone()), ["needs-mute"]);
    // 告诉核心的那一份（施工 I-322）：别的平台的驱动带的、总开关开着的也算（Telegram 的开着，QQ 的关着）。
    assert_eq!(
        hooks.plugins_offered(qq, None, to.clone()),
        ["needs-mute", "tg-carried"]
    );
    assert_eq!(
        hooks.plugins_offered(tg, None, to),
        ["tg-carried", "tg-only"]
    );
    assert_eq!(hooks.driver_config(tg)["k"], 1);
    assert!(hooks.driver_config(Platform::new("wx")).is_empty());
    // 没写平台的照第一个驱动（QQ）算能不能用，设置项的键照带它的驱动的平台拼。
    let listed = hooks.listed_on(None);
    let carried = listed
        .iter()
        .find(|one| one["package"] == "tg-carried")
        .expect("认得");
    assert_eq!(carried["settings"], "im.tg.x_");
    let only = listed
        .iter()
        .find(|one| one["package"] == "tg-only")
        .expect("认得");
    assert_eq!(only["unusable"], "other_platforms");
    // 写了平台的照那个平台的驱动算（施工 I-308）：只给 Telegram 的在 Telegram 上用得了；没挂的平台照第一个驱动的。
    let usable = |platform: &str| {
        let listed = hooks.listed_on(Some(platform));
        let only = listed.iter().find(|one| one["package"] == "tg-only");
        only.expect("认得").get("unusable").cloned()
    };
    assert_eq!(usable("tg"), None);
    assert_eq!(usable("wx"), Some(json!("other_platforms")));
}

#[tokio::test]
async fn a_venue_switch_falls_back_to_the_card_of_the_upper_level() {
    // 施工 I-309：频道在哪个服务器里照收发它的号的连接答（`Link::within`），服务器的卡关了的插件在它的频道里也关着。
    let hooks = two_hooks(json!({}), json!({}));
    let (link, _asked) = crate::chat::fake::fake();
    link.set_within(Id::from(1), Id::from(900));
    assert!(hooks.drivers[1].bots.insert(Id::from(5), link).is_none());
    let mut cards = crate::rules::Cards::default();
    cards.groups.push(crate::rules::GroupCard {
        platform: "tg".to_string(),
        bot: None,
        id: Id::from(900),
        set: crate::rules::GroupSet {
            plugins: Some(BTreeMap::from([("tg-only".to_string(), false)])),
            ..Default::default()
        },
    });
    hooks.set_toggles(crate::plugins::Toggles::from_cards(&cards));
    let (tg, bot) = (Platform::new("tg"), Id::from(5));
    let channel = |number: i64| Some(To::Group(Id::from(number)));
    assert!(!hooks.allowed("tg-only", tg, Some(&bot), channel(1)));
    assert!(
        hooks.allowed("tg-only", tg, Some(&bot), channel(2)),
        "连接没说在服务器里的照旧"
    );
    assert!(
        hooks.allowed("tg-only", tg, None, channel(1)),
        "不知道是哪个号的问不到上一层"
    );
}

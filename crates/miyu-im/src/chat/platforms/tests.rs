//! 挂着的几个平台（施工 I-70 上）：照名字、照场所找；参数冲哪个平台来；找号不跨平台。

use std::sync::Arc;

use miyu_chat::Venue;
use miyu_client::ids::VenueId;
use serde_json::json;

use super::{Platforms, Unclaimed};
use crate::chat::fake::fake;
use crate::chat::{Bots, CAPS, Cap, Id, Platform};

const QQ: Platform = Platform::new("qq");
const TG: Platform = Platform::new("tg");

/// 号 `bots` 都连着（假连接）。
fn connected(bots: &[i64]) -> Arc<Bots> {
    let connected = Arc::new(Bots::default());
    for bot in bots {
        let (link, _asked) = fake();
        assert!(connected.insert(Id::from(*bot), link).is_none());
    }
    connected
}

/// QQ 连着号 10、20，Telegram 连着号 5。
fn two() -> Platforms {
    Platforms::new(vec![
        (QQ, connected(&[20, 10]), &CAPS[..]),
        (TG, connected(&[5]), &CAPS[..]),
    ])
}

fn venue(id: &str) -> Venue {
    Venue::parse(&VenueId::parse(id).expect("合写法")).expect("认得出")
}

#[test]
fn platforms_are_found_by_name_and_by_venue() {
    let platforms = two();
    assert_eq!(platforms.named("tg"), Some(TG));
    assert_eq!(platforms.named("qq"), Some(QQ));
    assert_eq!(platforms.named("discord"), None, "没挂的没有");
    assert_eq!(platforms.of_venue(&venue("tg:30003:group:5")), Some(TG));
    assert_eq!(platforms.of_venue(&venue("qq:30003:private:7")), Some(QQ));
    assert_eq!(platforms.of_venue(&venue("discord:group:5")), None);
    assert_eq!(platforms.first(), Some(QQ), "第一个驱动的");
    assert_eq!(Platforms::default().first(), None);
}

#[test]
fn args_name_their_platform_or_fall_to_the_only_one() {
    let two = two();
    let one = Platforms::new(vec![(QQ, connected(&[]), &CAPS[..])]);
    // 写了我们的：照写的。
    assert_eq!(two.ours(&json!({"platform": "tg"})), Ok(TG));
    assert_eq!(one.ours(&json!({"platform": "qq"})), Ok(QQ));
    // 写了别的：不收。
    assert_eq!(one.ours(&json!({"platform": "tg"})), Err(Unclaimed::Other));
    assert_eq!(two.ours(&json!({"platform": 1})), Err(Unclaimed::Other));
    // 没写、写 null：只挂了一个的算它。
    assert_eq!(one.ours(&json!({})), Ok(QQ));
    assert_eq!(one.ours(&json!({"platform": null})), Ok(QQ));
    // 挂了几个的不收，说缺。
    assert_eq!(two.ours(&json!({})), Err(Unclaimed::Missing));
    assert_eq!(
        two.ours(&json!({"platform": null})),
        Err(Unclaimed::Missing)
    );
}

#[test]
fn a_platform_never_connected_does_not_count_for_a_missing_platform() {
    // 施工 I-183 中上：程序里编着 Telegram，只用 QQ 的人没写平台的照旧算 QQ。
    let qq_only = Platforms::new(vec![
        (QQ, connected(&[10]), &CAPS[..]),
        (TG, connected(&[]), &CAPS[..]),
    ]);
    assert_eq!(qq_only.used(), [QQ]);
    assert_eq!(qq_only.ours(&json!({})), Ok(QQ));
    // 只用 Telegram 的算 Telegram。
    let tg_only = Platforms::new(vec![
        (QQ, connected(&[]), &CAPS[..]),
        (TG, connected(&[5]), &CAPS[..]),
    ]);
    assert_eq!(tg_only.ours(&json!({})), Ok(TG));
    // 一个号都还没连上过的照第一个驱动的。
    let none = Platforms::new(vec![
        (QQ, connected(&[]), &CAPS[..]),
        (TG, connected(&[]), &CAPS[..]),
    ]);
    assert_eq!(none.ours(&json!({})), Ok(QQ));
    // 断开了还在重连的照旧算用着。
    let gone = connected(&[5]);
    let link = gone.get(&Id::from(5)).expect("连着");
    gone.remove(&Id::from(5), &link);
    let both = Platforms::new(vec![
        (QQ, connected(&[10]), &CAPS[..]),
        (TG, gone, &CAPS[..]),
    ]);
    assert_eq!(both.ours(&json!({})), Err(Unclaimed::Missing));
}

#[test]
fn a_missing_bot_falls_back_within_its_own_platform() {
    let platforms = two();
    assert_eq!(
        platforms.sender(QQ, Some(Id::from(20))),
        Some(Id::from(20)),
        "连着的照它"
    );
    assert_eq!(
        platforms.sender(QQ, Some(Id::from(5))),
        Some(Id::from(10)),
        "号 5 是 Telegram 的：退回 QQ 连着的最小的"
    );
    assert_eq!(platforms.sender(QQ, None), Some(Id::from(10)));
    assert_eq!(
        platforms.sender(TG, Some(Id::from(10))),
        Some(Id::from(5)),
        "不退到 QQ 的号"
    );
    assert_eq!(platforms.sender(TG, None), Some(Id::from(5)));
    let only_qq = Platforms::new(vec![
        (QQ, connected(&[10]), &CAPS[..]),
        (TG, connected(&[]), &CAPS[..]),
    ]);
    assert_eq!(
        only_qq.sender(TG, Some(Id::from(10))),
        None,
        "这个平台没有连着的号"
    );
    assert_eq!(only_qq.sender(TG, None), None);
    assert!(only_qq.link(TG, &Id::from(10)).is_none());
    assert!(only_qq.link(QQ, &Id::from(10)).is_some());
    assert!(
        only_qq.bots(Platform::new("discord")).first().is_none(),
        "没挂的平台一个号都没有"
    );
}

#[test]
fn each_platform_says_what_it_can_do() {
    // 施工 I-82：照驱动报的能力表查，没挂的平台什么都做不到。
    let platforms = Platforms::new(vec![
        (QQ, connected(&[]), &CAPS[..]),
        (TG, connected(&[]), &[Cap::Recall][..]),
    ]);
    assert!(platforms.can(QQ, Cap::Forward));
    assert!(platforms.can(TG, Cap::Recall));
    assert!(!platforms.can(TG, Cap::Forward));
    assert!(!platforms.can(Platform::new("wx"), Cap::Recall));
}

#[test]
fn a_group_is_placed_within_the_upper_level_its_link_names() {
    // 施工 I-309：Discord 的频道在哪个服务器里照收发它的那个号的连接答（`Link::within`）；私聊、别的号、没答的照原样。
    let bots = Arc::new(Bots::default());
    let (link, _asked) = fake();
    link.set_within(Id::from(1), Id::from(900));
    assert!(bots.insert(Id::from(5), link).is_none());
    let platforms = Platforms::new(vec![(TG, bots, &CAPS[..])]);
    let placed = platforms.placed(&venue("tg:5:group:1"));
    assert_eq!(placed.upper(), Some("900"));
    assert_eq!(placed.id().as_str(), "tg:5:group:1", "编号不变");
    for unplaced in [
        "tg:5:group:2",
        "tg:5:private:1",
        "tg:6:group:1",
        "tg:group:1",
        "qq:5:group:1",
    ] {
        assert_eq!(
            platforms.placed(&venue(unplaced)).upper(),
            None,
            "{unplaced}"
        );
    }
}

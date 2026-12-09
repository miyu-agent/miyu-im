//! 请办的事数次数、发起的会话怎么称呼（施工 I-334，设计 15）。

use super::*;
use crate::chat::{Id, Platform};
use miyu_client::ids::VenueId;

fn peer(to: To) -> Peer {
    let venue = match &to {
        To::Group(group) => format!("qq:1:group:{group}"),
        To::Private(user) => format!("qq:1:private:{user}"),
    };
    Peer {
        platform: Platform::new("qq").labeled("QQ"),
        bot: Id::from(1),
        to,
        venue: VenueId::parse(&venue).expect("合写法"),
    }
}

#[test]
fn one_pair_of_chats_gets_a_few_requests_a_window_and_others_are_counted_apart() {
    let mut delegations = Delegations::default();
    for _ in 0..MOST {
        assert!(delegations.allow("a", "qq:1:group:31"));
    }
    assert!(!delegations.allow("a", "qq:1:group:31"), "满了");
    assert!(delegations.allow("a", "qq:1:group:32"), "别的群另数");
    assert!(delegations.allow("b", "qq:1:group:31"), "别的会话另数");
}

#[test]
fn the_asking_chat_is_named_by_platform_kind_and_number_or_as_the_terminal() {
    assert_eq!(from_of(&peer(To::Group(Id::from(31))), None), "QQ group 31");
    assert_eq!(
        from_of(&peer(To::Private(Id::from(7))), None),
        "QQ private chat 7"
    );
    assert_eq!(
        from_of(&peer(To::Private(Id::from(7))), Some("")),
        "the terminal"
    );
}

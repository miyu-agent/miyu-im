//! `qq_mention` 参数解析（施工 I-350）：`all: true`、`users` 里的 `"all"` 与正整数 QQ 号的组合与边界。

use miyu_im::chat::Id;
use serde_json::json;

use super::{Targets, targets};

#[test]
fn parses_all_flag_and_all_in_users() {
    assert_eq!(
        targets(&json!({"all": true})),
        Ok(Targets {
            all: true,
            users: Vec::new(),
        })
    );
    assert_eq!(
        targets(&json!({"users": ["all"]})),
        Ok(Targets {
            all: true,
            users: Vec::new(),
        })
    );
    assert_eq!(
        targets(&json!({"users": [" ALL ", 40001, "40002", 40001, "all"]})),
        Ok(Targets {
            all: true,
            users: vec![Id::from(40001), Id::from(40002)],
        })
    );
    assert_eq!(
        targets(&json!({"all": true, "users": []})),
        Ok(Targets {
            all: true,
            users: Vec::new(),
        })
    );
    assert_eq!(
        targets(&json!({"users": "[\"all\", 40001]"})),
        Ok(Targets {
            all: true,
            users: vec![Id::from(40001)],
        })
    );
    assert_eq!(
        targets(&json!({"all": false, "users": [40001]})),
        Ok(Targets {
            all: false,
            users: vec![Id::from(40001)],
        })
    );
}

#[test]
fn rejects_empty_or_malformed_targets() {
    assert!(targets(&json!({})).is_err());
    assert!(targets(&json!({"all": false})).is_err());
    assert!(targets(&json!({"all": "yes"})).is_err());
    assert!(targets(&json!({"users": []})).is_err());
    assert!(targets(&json!({"all": false, "users": []})).is_err());
    assert!(targets(&json!({"users": [40001, 0]})).is_err());
    assert!(targets(&json!({"users": ["小明"]})).is_err());
    let too_many: Vec<i64> = (1..=33).collect();
    assert!(targets(&json!({"all": true, "users": too_many})).is_err());
}

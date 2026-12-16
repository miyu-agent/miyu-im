//! 工具结果里给人看的文件怎么认（施工 O-46；I-233 起照核心 SW-1 的样子：没有 `blob`，有 `path`、`size`，照调用编号读）：只认工具
//! 结果里 `kind` 是 `file.shown`、几格齐的；常见四种图片发成图片段。

use serde_json::json;

use super::*;

#[test]
fn files_shown_are_read_from_tool_results_only() {
    let png = json!({"kind": "file.shown", "path": "/w/a.png", "name": "a.png", "media_type": "image/png", "size": 3, "modified": 1, "width": 1, "height": 1});
    let pdf = json!({"kind": "file.shown", "path": "/w/b.pdf", "name": "b.pdf", "media_type": "application/pdf", "size": 9, "modified": 1});
    // 几格齐、可不是 `file.shown` 的不认；缺了路径、大小的不认。
    let other = json!({"kind": "file.attached", "blob": "sha256:d", "name": "d.png", "media_type": "image/png"});
    let sizeless = json!({"kind": "file.shown", "path": "/w/c.png", "name": "c.png", "media_type": "image/png"});
    let pathless =
        json!({"kind": "file.shown", "name": "e.png", "media_type": "image/png", "size": 1});
    let raw = json!({"kind": "tool.result", "body": {"call_id": "call_12_1", "effects": [png, {"kind": "file.read", "path": "/w/x"}, other, pdf, sizeless, pathless]}});
    let files = shown_in(&raw);
    assert_eq!(
        files
            .iter()
            .map(|file| (file.name.as_str(), file.is_image()))
            .collect::<Vec<_>>(),
        [("a.png", true), ("b.pdf", false)]
    );
    assert_eq!(
        files[0].source,
        Source::Shown {
            call: "call_12_1".to_string(),
            size: 3
        }
    );
    // 没有调用编号的读不了（`session.shown` 照它找）：不认。
    let callless = json!({"kind": "tool.result", "body": {"effects": [png.clone()]}});
    assert!(shown_in(&callless).is_empty());
    let message =
        json!({"kind": "message.assistant", "body": {"call_id": "call_12_1", "effects": [png]}});
    assert!(shown_in(&message).is_empty(), "只认工具结果");
    assert!(shown_in(&json!({"kind": "tool.result", "body": {}})).is_empty());
}

#[test]
fn only_the_four_common_images_go_as_pictures() {
    let file = |media_type: &str| Shown {
        source: Source::Shown {
            call: "call_1_1".to_string(),
            size: 1,
        },
        name: "x".to_string(),
        media_type: media_type.to_string(),
    };
    for image in ["image/png", "image/jpeg", "image/gif", "image/webp"] {
        assert!(file(image).is_image(), "{image}");
    }
    for other in [
        "image/svg+xml",
        "application/pdf",
        "text/plain",
        "text/html",
        "application/octet-stream",
    ] {
        assert!(!file(other).is_image(), "{other}");
    }
}

#[test]
fn a_local_file_named_like_a_picture_goes_out_as_one_unless_too_large() {
    // 施工 I-354：照扩展名认（大小写不论），四种图以外的、读不到大小的、大于上限的传成文件。
    let dir = std::env::temp_dir().join(format!("miyu-im-image-type-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("建得了目录");
    let small = dir.join("pinned");
    std::fs::write(&small, b"png").expect("写得进");
    let path = small.to_string_lossy();
    assert_eq!(image_type("a.PNG", &path), Some("image/png"));
    assert_eq!(image_type("a.jpeg", &path), Some("image/jpeg"));
    assert_eq!(image_type("a.webp", &path), Some("image/webp"));
    assert_eq!(image_type("a.svg", &path), None);
    assert_eq!(image_type("png", &path), None, "没有扩展名");
    assert_eq!(
        image_type("a.png", &dir.join("gone").to_string_lossy()),
        None
    );
    let large = dir.join("large");
    std::fs::File::create(&large)
        .and_then(|file| file.set_len(LIMIT + 1))
        .expect("建得了");
    assert_eq!(image_type("a.png", &large.to_string_lossy()), None);
    std::fs::remove_dir_all(&dir).expect("删得掉");
}

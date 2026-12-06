use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;

use miyu_client::settings::Secret;
use miyu_im::chat::CallError;
use miyu_im::driver::Proxy;

use super::{MOST, Upload, form, located, media_id};
use crate::rest::Rest;

fn encoded(bytes: &[u8]) -> String {
    format!("base64://{}", STANDARD.encode(bytes))
}

#[test]
fn an_image_is_named_after_what_it_is() {
    for (bytes, name) in [
        (&b"\x89PNG\r\n\x1a\nrest"[..], "image.png"),
        (&b"\xff\xd8\xff\xe0rest"[..], "image.jpg"),
        (&b"GIF89arest"[..], "image.gif"),
        (&b"RIFF\x00\x00\x00\x00WEBPrest"[..], "image.webp"),
        (&b"what is this"[..], "image"),
    ] {
        let upload = Upload::image(&encoded(bytes)).expect("读得出");
        assert_eq!(upload.name, name);
        assert_eq!(upload.bytes, bytes);
    }
}

#[test]
fn a_file_keeps_its_name_and_what_cannot_be_read_says_why() {
    let upload = Upload::file(&encoded(b"%PDF-1.7"), " 报告.pdf ").expect("读得出");
    assert_eq!(upload.name, "报告.pdf");
    assert_eq!(
        Upload::file(&encoded(b"x"), "  ").expect("读得出").name,
        "file"
    );
    assert_eq!(
        Upload::file("base64://***", "a").expect_err("不是 base64"),
        "not valid base64"
    );
    let missing = Upload::file("/nonexistent/miyu-im-discord-test", "a").expect_err("没有这个文件");
    assert!(missing.starts_with("cannot read the file"), "{missing}");
    // 比上限大的不发。
    let big = format!("base64://{}", STANDARD.encode(vec![0u8; MOST + 1]));
    assert_eq!(
        Upload::image(&big).expect_err("太大"),
        "file is larger than 20 MB"
    );
}

#[test]
fn the_form_carries_the_payload_and_one_file() {
    let upload = Upload {
        name: "a\"b\n.png".to_string(),
        bytes: b"BYTES".to_vec(),
    };
    let payload = json!({"content": "<@1> ", "allowed_mentions": {"parse": [], "users": ["1"]}});
    let (content_type, body) = form(&payload, &upload);
    let boundary = content_type
        .strip_prefix("multipart/form-data; boundary=")
        .expect("带分隔符");
    let body = String::from_utf8(body).expect("这一份都是字");
    assert_eq!(
        body,
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"payload_json\"\r\nContent-Type: application/json\r\n\r\n{payload}\r\n\
             --{boundary}\r\nContent-Disposition: form-data; name=\"files[0]\"; filename=\"a_b_.png\"\r\nContent-Type: application/octet-stream\r\n\r\nBYTES\r\n\
             --{boundary}--\r\n"
        ),
        "文件名里的引号、换行换掉"
    );
}

#[tokio::test]
async fn an_id_that_is_not_three_numbers_is_refused_before_asking() {
    assert_eq!(media_id("10", "20", "30"), "10/20/30");
    // 地址是不存在的：真去问了会是别的错。
    let token = Secret::new("t").expect("是密钥");
    let rest = Rest::new("http://127.0.0.1:1", &token, &Proxy::Direct).expect("造得出");
    for bad in ["", "10/20", "10/20/30/40", "10/../30", "a/b/c", "10/20/"] {
        let refused = located(&rest, bad, Duration::from_secs(1)).await;
        assert_eq!(
            refused,
            Err(CallError::Failed {
                said: "not an attachment id".to_string(),
                message: "not an attachment id".to_string(),
            }),
            "{bad}"
        );
    }
}

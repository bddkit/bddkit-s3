//! What an assertion that has not held shows besides its message. Every
//! function here answers nothing when the host keeps no evidence (the
//! request's `evidence` is false): a polled assertion calls them on every
//! attempt, and a listing is one more round trip nobody would read.

use crate::client::Instance;
use crate::reply::{Ctx, Exchange, http_diagnostic};
use serde_json::Value;

/// Keys listed in one diagnostic. Enough to see a typo or a
/// wrong prefix, and one page, so a large bucket still costs one request.
const LISTED_KEYS: usize = 100;

/// The object is not there: the request that said so, and what the key's own
/// folder holds instead.
pub fn missing(
    instance: &Instance,
    ctx: &Ctx,
    key: &str,
    exchange: impl FnOnce() -> Exchange,
) -> Vec<Value> {
    if !ctx.evidence {
        return Vec::new();
    }
    let mut shown = vec![http_diagnostic(&exchange(), ctx)];
    let prefix = key.rfind('/').map_or("", |slash| &key[..=slash]);
    // A listing that fails is left out: the exchange already shows the
    // failure, and evidence must never change the step's own answer.
    if let Ok((page, _)) =
        instance
            .bucket
            .list_page(prefix.to_string(), None, None, None, Some(LISTED_KEYS))
    {
        let keys: Vec<String> = page.contents.into_iter().map(|o| o.key).collect();
        shown.push(listing(prefix, &keys, page.is_truncated));
    }
    shown
}

/// What the assertion compared, as the server sent it.
pub fn observed(ctx: &Ctx, exchange: impl FnOnce() -> Exchange) -> Vec<Value> {
    if !ctx.evidence {
        return Vec::new();
    }
    vec![http_diagnostic(&exchange(), ctx)]
}

/// The keys a listing assertion counted or searched, capped as `missing` caps
/// its own.
pub fn listed(ctx: &Ctx, prefix: &str, keys: &[String]) -> Vec<Value> {
    if !ctx.evidence {
        return Vec::new();
    }
    let shown = &keys[..keys.len().min(LISTED_KEYS)];
    vec![listing(prefix, shown, keys.len() > LISTED_KEYS)]
}

fn listing(prefix: &str, keys: &[String], truncated: bool) -> Value {
    let mut content = if keys.is_empty() {
        "(no objects)".to_string()
    } else {
        keys.join("\n")
    };
    if truncated {
        content.push_str(&format!("\n… the first {LISTED_KEYS} only"));
    }
    serde_json::json!({
        "title": format!("objects under {prefix:?}"),
        "kind": "text",
        "content": content,
        "path": null
    })
}

#[cfg(test)]
mod tests {
    use crate::client::Instance;
    use crate::config::InstanceConfig;
    use crate::reply::Ctx;
    use crate::steps::{Request, route};
    use std::io::{Read, Write};

    const SECRET: &str = "s3cr3t-that-must-not-leak";

    /// A server that answers like S3 for one bucket holding `reports/other.txt`
    /// only, whose body is `hello`: HEAD and GET of any other key are 404, a
    /// listing names that one key.
    fn a_bucket_with_one_object() -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let endpoint = format!("http://{}", listener.local_addr().expect("addr"));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).unwrap_or(0) == 1 {
                    head.push(byte[0]);
                }
                let head = String::from_utf8_lossy(&head);
                let line = head.lines().next().unwrap_or_default();
                let (status, body) = if line.contains("list-type=2") {
                    (
                        "200 OK",
                        "<ListBucketResult><Name>unit-test</Name><Prefix>reports/</Prefix>\
                         <IsTruncated>false</IsTruncated><Contents><Key>reports/other.txt</Key>\
                         <LastModified>2026-01-01T00:00:00.000Z</LastModified><Size>5</Size>\
                         </Contents></ListBucketResult>",
                    )
                } else if line.contains("/reports/other.txt ") {
                    ("200 OK", "hello")
                } else {
                    ("404 Not Found", "")
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        endpoint
    }

    fn dispatch(step: u32, args: &[&str], evidence: bool) -> serde_json::Value {
        let config = InstanceConfig::parse(&serde_json::json!({
            "endpoint": a_bucket_with_one_object(),
            "bucket": "unit-test",
            "access_key": "k",
            "secret_key": SECRET
        }))
        .expect("valid");
        let instance = Instance::connect(&config).expect("built");
        let request = Request {
            args: args.iter().map(ToString::to_string).collect(),
            docstring: None,
            table: None,
            ctx: Ctx {
                artifacts_dir: std::env::temp_dir().display().to_string(),
                workspace_dir: std::env::temp_dir().display().to_string(),
                debug: false,
                evidence,
            },
        };
        let raw = route(&instance, step, &request);
        assert!(
            !raw.contains(SECRET),
            "the secret key reached a reply: {raw}"
        );
        serde_json::from_str(&raw).expect("JSON")
    }

    fn contents(reply: &serde_json::Value) -> Vec<String> {
        reply["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .iter()
            .map(|d| d["content"].as_str().expect("content").to_string())
            .collect()
    }

    #[test]
    fn a_missing_object_shows_the_request_and_what_is_there_instead() {
        // Step 11 is `object "<key>" should exist`.
        let reply = dispatch(11, &["reports/none.txt"], true);
        assert_eq!(reply["status"], "not_yet");
        let shown = contents(&reply);
        assert_eq!(shown.len(), 2, "{reply}");
        assert!(
            shown[0].contains("/unit-test/reports/none.txt") && shown[0].contains("404"),
            "the request names the bucket, the key and the status: {}",
            shown[0]
        );
        assert_eq!(
            reply["diagnostics"][1]["title"],
            "objects under \"reports/\""
        );
        assert_eq!(shown[1], "reports/other.txt");
    }

    #[test]
    fn a_body_that_does_not_match_is_shown_as_it_was_read() {
        // Step 13 is `object "<key>" should contain "<text>"`.
        let reply = dispatch(13, &["reports/other.txt", "bye"], true);
        assert_eq!(reply["status"], "not_yet");
        let shown = contents(&reply);
        assert_eq!(shown.len(), 1, "{reply}");
        assert!(
            shown[0].contains("200") && shown[0].ends_with("hello"),
            "{}",
            shown[0]
        );
    }

    #[test]
    fn a_listing_that_does_not_match_shows_the_keys_it_counted() {
        // Step 18 is `there should be "<n>" objects under "<prefix>"`. The
        // listing follows the continuation token, so the stand answers its
        // one page.
        let reply = dispatch(18, &["2", "reports/"], true);
        assert_eq!(reply["status"], "not_yet");
        assert_eq!(contents(&reply), ["reports/other.txt"]);
    }

    #[test]
    fn nothing_is_shown_when_the_host_keeps_no_evidence() {
        for (step, args) in [
            (11, &["reports/none.txt"][..]),
            (13, &["reports/other.txt", "bye"][..]),
            (18, &["2", "reports/"][..]),
        ] {
            let reply = dispatch(step, args, false);
            assert_eq!(reply["status"], "not_yet");
            assert_eq!(reply["diagnostics"], serde_json::json!([]), "step {step}");
        }
    }
}

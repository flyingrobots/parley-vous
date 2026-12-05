//! Language-specific hooks are reached through versioned slots; trust and redaction stay in Rust.

use super::{Bridge, COUNT, Value, World, code, emit, json, start, value};
use parley_vous_core::port::Filesystem;

#[test]
fn uncaught_is_a_fixed_writer_error_with_scrubbed_text_and_a_receipt_only_stack() {
    let mut b = Bridge::new();
    let mut w = World::new();
    start(
        &mut b,
        &mut w,
        COUNT,
        r#"{"argv":["count","--token","hunter2"]}"#,
    );
    let refused = value(b.uncaught(
        &mut w.host(),
        1,
        br#"{"contract":"uncaught_v1","code":"writer.forged","problem":"bad"}"#,
    ));
    assert_eq!(code(&refused), "bridge.payload_invalid");
    let fault=value(b.uncaught(&mut w.host(),1,br#"{"contract":"uncaught_v1","problem":"bad hunter2","remedy":"try hunter2","stack":"at hunter2"}"#));
    assert_eq!(code(&fault), "write.written");
    assert_eq!(fault["line"]["code"], "uncaught.exception");
    assert_eq!(fault["line"]["problem"], "bad [redacted]");
    assert_eq!(fault["line"]["remedy"], "try [redacted]");
    assert!(fault["line"].get("detail").is_none());
    assert_eq!(fault["receiptCopy"]["detail"]["stack"], "at [redacted]");
    assert_eq!(
        code(&value(b.end(&mut w.host(), 1, 0))),
        "write.status_contradicts_error"
    );
    assert_eq!(value(b.end(&mut w.host(), 1, 2))["status"], 2);
}

#[test]
fn human_slot_gets_redacted_exact_values_and_rendered_text_is_scrubbed_again() {
    let mut b = Bridge::with_callbacks(|slot, request| {
        assert_eq!(slot, 17);
        let asked: Value = serde_json::from_slice(request).unwrap();
        assert_eq!(asked["contract"], "human_v1");
        if asked["record"]["event"] == "count.result" {
            assert_eq!(asked["record"]["n"].to_string(), "9007199254740993123");
            assert_eq!(asked["record"]["note"], "[redacted]");
            br#"{"contract":"human_v1","action":"render","text":"answer hunter2"}"#.to_vec()
        } else {
            br#"{"contract":"human_v1","action":"default_prose"}"#.to_vec()
        }
    });
    let mut w = World::new();
    let begun = start(
        &mut b,
        &mut w,
        COUNT,
        r#"{"argv":["count","--human","--token","hunter2"],"humanRenderer":{"slot":17}}"#,
    );
    assert_eq!(code(&begun), "run.started", "{begun}");
    let out = emit(
        &mut b,
        &mut w,
        1,
        r#"{"route":"stdout","record":{"event":"count.result","n":9007199254740993123,"note":"hunter2","_schema":{"id":"count.result","version":"1.0.0"}}}"#,
    );
    assert_eq!(code(&out), "write.written");
    assert!(w.stdout().contains("answer [redacted]\n"));
    assert!(!w.files().contains("answer "));
}

#[test]
fn history_slot_is_checked_and_only_changes_the_stream_copy() {
    let mut b = Bridge::with_callbacks(|slot, request| {
        assert_eq!(slot, 13);
        let asked: Value = serde_json::from_slice(request).unwrap();
        assert_eq!(asked["contract"], "history_v1");
        let mut record = asked["record"].clone();
        if record["event"] == "count.result" {
            record["note"] = json!("projected");
        }
        json!({"contract":"history_v1","action":"project","record":record})
            .to_string()
            .into_bytes()
    });
    let mut w = World::new();
    w.env.set_var("PARLEY_VOUS_HISTORY", "/work/history");
    let mut h = super::history::anchored(&mut w);
    let begun=value(b.start(&mut h,COUNT.as_bytes(),br#"{"argv":["count"],"historyProjection":{"kind":"host","slot":13,"name":"project","source":"source"}}"#));
    assert_eq!(code(&begun), "run.started", "{begun}");
    let out=value(b.emit(&mut h,1,br#"{"route":"stdout","record":{"event":"count.result","note":"original","_schema":{"id":"count.result","version":"1.0.0"}}}"#));
    assert_eq!(code(&out), "write.written");
    assert_eq!(out["line"]["note"], "original");
    let file = |name: &str| {
        String::from_utf8(
            h.fs.read(begun["line"]["paths"][name].as_str().unwrap())
                .unwrap(),
        )
        .unwrap()
    };
    assert!(file("receipt").contains("original"));
    let history = file("history");
    assert!(history.contains("projected"));
    assert!(!history.contains("original"));
}

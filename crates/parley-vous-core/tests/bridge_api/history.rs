//! Retention at bridge startup uses the core's real held-directory operations.

use super::{Bridge, COUNT, Value, World, code, json, value};
use parley_vous_core::bridge::Host;
use parley_vous_core::port::{Access, Filesystem, UnixNanos};

pub(super) fn anchored(
    w: &mut World,
) -> Host<
    '_,
    parley_vous_core::memory::MemoryFilesystem,
    parley_vous_core::memory::MemoryEnvironment,
    parley_vous_core::memory::MemoryClock,
    super::bridge_world::PatternRandomness,
    parley_vous_core::memory::MemoryStreams,
> {
    Host {
        fs: &mut w.fs.0,
        env: &w.env,
        clock: &mut w.clock,
        randomness: &mut w.randomness,
        streams: &mut w.streams,
    }
}

fn run_with_count(b: &mut Bridge, w: &mut World, args: &Value, count: u64) -> Value {
    let mut tool: Value = serde_json::from_str(COUNT).unwrap();
    tool["retention"] = json!({"count":count});
    value(b.start(
        &mut anchored(w),
        tool.to_string().as_bytes(),
        json!({"argv":args}).to_string().as_bytes(),
    ))
}

#[test]
fn receipt_retention_runs_after_head_before_handler_and_respects_dry_run() {
    let mut w = World::new();
    let mut b = Bridge::new();
    let first = value(b.start(
        &mut anchored(&mut w),
        COUNT.as_bytes(),
        br#"{"argv":["count"]}"#,
    ));
    let original = first["line"]["paths"]["receipt"].as_str().unwrap();
    assert_eq!(
        code(&value(b.end(&mut anchored(&mut w), 1, 0))),
        "run.ended"
    );
    let dry = run_with_count(&mut b, &mut w, &json!(["count", "--dry-run"]), 1);
    assert_eq!(code(&dry), "run.started", "{dry}");
    let bytes =
        w.fs.0
            .read(dry["line"]["paths"]["receipt"].as_str().unwrap())
            .unwrap();
    let receipt = String::from_utf8(bytes).unwrap();
    assert!(receipt.contains("would delete"), "{receipt}");
    assert!(w.fs.0.metadata(original).is_ok());
    assert_eq!(
        code(&value(b.end(&mut anchored(&mut w), 2, 0))),
        "run.ended"
    );
    let discovered = run_with_count(&mut b, &mut w, &json!(["--schema"]), 1);
    assert_eq!(code(&discovered), "run.discovered", "{discovered}");
    assert!(w.fs.0.metadata(original).is_err());
}

#[test]
fn opted_in_history_declares_the_segment_and_retires_old_days_before_the_handler() {
    let mut w = World::new();
    let mut b = Bridge::new();
    w.env.set_var("PARLEY_VOUS_HISTORY", "/work/history");
    w.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "1");
    w.fs.0
        .create_dir_all("/work/history", Access::OwnerOnly)
        .unwrap();
    let old = "/work/history/2001-01-01.jsonl";
    w.fs.0.create_new(old, b"old\n", Access::OwnerOnly).unwrap();
    w.fs.0.set_time(UnixNanos::new(4 * 86_400_000_000_000));
    let begun = value(b.start(
        &mut anchored(&mut w),
        COUNT.as_bytes(),
        br#"{"argv":["count"]}"#,
    ));
    assert_eq!(code(&begun), "run.started", "{begun}");
    let file = begun["line"]["paths"]["history"].as_str().unwrap();
    let receipt =
        w.fs.0
            .read(begun["line"]["paths"]["receipt"].as_str().unwrap())
            .unwrap();
    let head: Value =
        serde_json::from_slice(receipt.split(|&v| v == b'\n').next().unwrap()).unwrap();
    let effects = head["effects"]["bookkeeping"].as_array().unwrap();
    assert!(effects.contains(&json!({"op":"append","scope":file})));
    assert!(effects.contains(&json!({"op":"delete","scope":"/work/history/"})));
    assert!(w.fs.0.metadata(old).is_err());
    assert!(
        String::from_utf8(receipt)
            .unwrap()
            .contains("history retention: deleted")
    );
}

#[test]
fn retention_refuses_invalid_counts_before_writing_or_deleting() {
    let mut w = World::new();
    let mut b = Bridge::new();
    for count in [
        json!(0),
        json!(-1),
        json!(1.5),
        json!(9_007_199_254_740_992_u64),
        Value::Null,
    ] {
        let mut tool: Value = serde_json::from_str(COUNT).unwrap();
        tool["retention"] = json!({"count":count});
        let refused = value(b.start(
            &mut anchored(&mut w),
            tool.to_string().as_bytes(),
            br#"{"argv":["count"]}"#,
        ));
        assert_eq!(code(&refused), "bridge.payload_invalid");
        assert_eq!(refused["outcome"]["pointers"], json!(["/retention/count"]));
    }
    assert_eq!(w.files(), "");
}

#[test]
fn caller_history_receives_the_exact_receipt_and_closes_once_instead_of_opening_a_directory() {
    use std::sync::{Arc, Mutex};
    let mut w = World::new();
    w.env.set_var("PARLEY_VOUS_HISTORY", "/work/env-history");
    let calls = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&calls);
    let mut b = Bridge::with_callbacks(move |slot, bytes| {
        assert_eq!(slot, 3);
        let request: Value = serde_json::from_slice(bytes).unwrap();
        captured.lock().unwrap().push(request.clone());
        json!({"contract":request["contract"],"action":"accepted"})
            .to_string()
            .into_bytes()
    });
    let begun = value(b.start(&mut anchored(&mut w), COUNT.as_bytes(),
        br#"{"argv":["count"],"historySink":{"kind":"host","slot":3,"dir":"/provided","path":"/provided/stream"}}"#));
    assert_eq!(code(&begun), "run.started", "{begun}");
    assert_eq!(begun["line"]["paths"]["history"], "/provided/stream");
    assert_eq!(
        code(&value(b.end(&mut anchored(&mut w), 1, 0))),
        "run.ended"
    );
    let receipt =
        w.fs.0
            .read(begun["line"]["paths"]["receipt"].as_str().unwrap())
            .unwrap();
    let calls = calls.lock().unwrap();
    let (last, appends) = calls.split_last().unwrap();
    assert_eq!(last["contract"], "history_close_v1");
    let mut bytes = Vec::new();
    for append in appends {
        assert_eq!(append["contract"], "history_append_v1");
        let line = append["record"]["line"].as_str().unwrap();
        assert!(line.ends_with('\n'));
        bytes.extend_from_slice(line.as_bytes());
    }
    assert_eq!(bytes, receipt);
    assert!(w.fs.0.metadata("/work/env-history").is_err());
}

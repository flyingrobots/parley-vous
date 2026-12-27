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
fn receipt_bookkeeping_covers_both_locations_and_the_actual_append() {
    for fallback in [false, true] {
        let mut w = World::new();
        let mut b = Bridge::new();
        let state = parley_vous_core::location::state_receipt_dir(&w.fs.0, &w.env, None)
            .unwrap()
            .unwrap();
        let repo = "/work/.parley-vous/receipts";
        let ignore = "/work/.parley-vous/.gitignore";
        if fallback {
            w.fs.0
                .create_dir_all("/work/.parley-vous", Access::OwnerOnly)
                .unwrap();
            w.fs.0
                .create_new(ignore, b"!receipts/\n", Access::OwnerOnly)
                .unwrap();
        }
        let begun = run_with_count(&mut b, &mut w, &json!(["count", "--help"]), 2);
        let file = begun["line"]["paths"]["receipt"].as_str().unwrap();
        let actual = if fallback { state.as_str() } else { repo };
        assert_eq!(file.rsplit_once('/').unwrap().0, actual);
        let bytes = w.fs.0.read(file).unwrap();
        let head: Value =
            serde_json::from_slice(bytes.split(|&v| v == b'\n').next().unwrap()).unwrap();
        let expected = json!([
            {"op":"create","scope":format!("{repo}/")},
            {"op":"create","scope":ignore},
            {"op":"delete","scope":format!("{repo}/")},
            {"op":"create","scope":format!("{state}/")},
            {"op":"delete","scope":format!("{state}/")},
            {"op":"append","scope":format!("{actual}/")}
        ]);
        assert_eq!(head["effects"]["bookkeeping"], expected);
        let command = w
            .stdout()
            .lines()
            .map(|s| serde_json::from_str::<Value>(s).unwrap())
            .find(|line| line["event"] == "command")
            .unwrap();
        assert_eq!(command["effects"]["bookkeeping"], expected);
    }
}

#[test]
fn phased_fallback_bookkeeping_keeps_env_captured_at_reservation() {
    use parley_vous_core::port::{EnvError, Environment};
    use std::cell::RefCell;

    struct SwitchingEnv {
        cwd: RefCell<String>,
        state: RefCell<String>,
    }

    impl Environment for SwitchingEnv {
        fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
            match name {
                "XDG_STATE_HOME" => Ok(Some(self.state.borrow().clone())),
                _ => Ok(None),
            }
        }
        fn current_dir(&self) -> Result<String, EnvError> {
            Ok(self.cwd.borrow().clone())
        }
        fn home_dir(&self) -> Result<Option<String>, EnvError> {
            Ok(Some("/home/user".into()))
        }
    }

    let mut w = World::new();
    let mut b = Bridge::new();
    let repo = "/work/.parley-vous/receipts";
    let ignore = "/work/.parley-vous/.gitignore";
    w.fs.0
        .create_dir_all("/work/.parley-vous", Access::OwnerOnly)
        .unwrap();
    w.fs.0
        .create_new(ignore, b"!receipts/\n", Access::OwnerOnly)
        .unwrap();
    let env = SwitchingEnv {
        cwd: RefCell::new("/work".into()),
        state: RefCell::new("/state-initial".into()),
    };
    let state_initial = parley_vous_core::location::state_receipt_dir(&w.fs.0, &env, None)
        .unwrap()
        .unwrap();

    let mut tool: Value = serde_json::from_str(COUNT).unwrap();
    tool["retention"] = json!({"count": 2});
    let decl = tool.to_string();
    let config = json!({"argv": ["count", "--help"]}).to_string();

    let identified = {
        let mut host = Host {
            fs: &mut w.fs.0,
            env: &env,
            clock: &mut w.clock,
            randomness: &mut w.randomness,
            streams: &mut w.streams,
        };
        value(b.identify_start(&mut host, decl.as_bytes(), config.as_bytes()))
    };
    assert_eq!(code(&identified), "run.identified");
    let handle = u32::try_from(identified["run"].as_i64().unwrap()).unwrap();

    let reserved = {
        let mut host = Host {
            fs: &mut w.fs.0,
            env: &env,
            clock: &mut w.clock,
            randomness: &mut w.randomness,
            streams: &mut w.streams,
        };
        value(b.reserve_start(&mut host, handle))
    };
    assert_eq!(code(&reserved), "run.reserved");

    // Simulate an async host resolver mutating the environment after reservation.
    *env.cwd.borrow_mut() = "/other-work".into();
    *env.state.borrow_mut() = "/state-changed".into();

    let completed = {
        let mut host = Host {
            fs: &mut w.fs.0,
            env: &env,
            clock: &mut w.clock,
            randomness: &mut w.randomness,
            streams: &mut w.streams,
        };
        value(b.complete_start(&mut host, handle, br#"{}"#))
    };
    assert_eq!(code(&completed), "run.discovered", "{completed}");

    let file = completed["line"]["paths"]["receipt"].as_str().unwrap();
    assert_eq!(file.rsplit_once('/').unwrap().0, state_initial.as_str());
    let bytes = w.fs.0.read(file).unwrap();
    let head: Value = serde_json::from_slice(bytes.split(|&v| v == b'\n').next().unwrap()).unwrap();
    let expected = json!([
        {"op":"create","scope":format!("{repo}/")},
        {"op":"create","scope":ignore},
        {"op":"delete","scope":format!("{repo}/")},
        {"op":"create","scope":format!("{state_initial}/")},
        {"op":"delete","scope":format!("{state_initial}/")},
        {"op":"append","scope":format!("{state_initial}/")}
    ]);
    assert_eq!(head["effects"]["bookkeeping"], expected);
    let command = w
        .stdout()
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .find(|line| line["event"] == "command")
        .unwrap();
    assert_eq!(command["effects"]["bookkeeping"], expected);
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
    assert!(file.starts_with("/work/history/"));
    assert!(effects.contains(&json!({"op":"append","scope":"/work/history/"})));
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

struct TransientProjectionClock {
    calls: u32,
}

impl parley_vous_core::port::Clock for TransientProjectionClock {
    fn wall(&mut self) -> parley_vous_core::port::UnixMillis {
        self.calls += 1;
        // Calls 1..=3: bootstrap, projection announcement, receipt head.
        // Call 4: refuse during write_head's drain of Pending::Projection.
        // Calls 5+: recover so note_projection settles Pending::Projection immediately.
        if self.calls == 4 {
            parley_vous_core::port::UnixMillis::new(-1)
        } else {
            parley_vous_core::port::UnixMillis::new(1_796_181_228_333)
        }
    }

    fn monotonic(&mut self) -> parley_vous_core::port::MonotonicNanos {
        parley_vous_core::port::MonotonicNanos::new(0)
    }
}

fn direct_projection_head_op() -> Value {
    json!({
        "operation": "head",
        "record": {
            "event": "receipt.head",
            "tool": "direct",
            "v": "1.0.0",
            "argv": ["direct", "go"],
            "resolved": {},
            "inputs": [],
            "effects": {
                "reads": [],
                "writes": [],
                "network": false,
                "idempotent": true,
                "bookkeeping": [
                    {"op": "create", "scope": "/work/"},
                    {"op": "append", "scope": "/work/"},
                    {"op": "create", "scope": "/hist/"},
                    {"op": "append", "scope": "/hist/"}
                ]
            },
            "_schema": {"id": "parley-vous.receipt.head", "version": "1.0.0"}
        }
    })
}

#[test]
fn direct_note_projection_settles_a_deferred_projection_step() {
    use parley_vous_core::bridge::Host;

    let receipt_path = "/work/01M81P0Q7R3T5W8Y9Z2B4D6F8H.jsonl";
    let mut w = World::new();
    w.fs.0
        .create_new(receipt_path, b"", parley_vous_core::port::Access::OwnerOnly)
        .unwrap();
    let mut b = Bridge::with_callbacks(|slot, bytes| {
        let request: Value = serde_json::from_slice(bytes).unwrap();
        let action = if slot == 2 { "keep" } else { "accepted" };
        json!({"contract": request["contract"], "action": action})
            .to_string()
            .into_bytes()
    });
    let mut clock = TransientProjectionClock { calls: 0 };
    let direct_req = json!({
        "tool": "direct",
        "version": "1.0.0",
        "runId": "01M81P0Q7R3T5W8Y9Z2B4D6F8H",
        "dryRun": false,
        "cwd": "/work",
        "receiptPath": receipt_path,
        "receiptDir": "/work",
        "command": "go",
        "resolvedJson": "{}",
        "inputs": [],
        "secretValues": [],
        "headRedacted": false,
        "schemas": [],
        "historyProjection": {"kind": "host", "slot": 2, "name": "keep", "source": "keep"},
        "historySink": {"kind": "host", "slot": 3, "dir": "/hist", "path": "/hist/stream.jsonl"}
    });
    let begun = value(b.direct_run(
        &mut Host {
            fs: &mut w.fs.0,
            env: &w.env,
            clock: &mut clock,
            randomness: &mut w.randomness,
            streams: &mut w.streams,
        },
        &serde_json::to_vec(&direct_req).unwrap(),
    ));
    assert_eq!(code(&begun), "run.started", "{begun}");
    let run = u32::try_from(begun["run"].as_u64().unwrap()).unwrap();

    let op = |b: &mut Bridge, w: &mut World, clock: &mut TransientProjectionClock, req: Value| {
        value(b.writer_operation(
            &mut Host {
                fs: &mut w.fs.0,
                env: &w.env,
                clock,
                randomness: &mut w.randomness,
                streams: &mut w.streams,
            },
            run,
            &serde_json::to_vec(&req).unwrap(),
        ))
    };
    for req in [
        json!({"operation": "bootstrap"}),
        json!({"operation": "declare_projection"}),
        direct_projection_head_op(),
    ] {
        assert_eq!(code(&op(&mut b, &mut w, &mut clock, req)), "write.written");
    }
    let before = String::from_utf8(w.fs.0.read(receipt_path).unwrap()).unwrap();
    assert!(!before.contains("receipt.step"), "{before}");

    assert_eq!(
        code(&op(
            &mut b,
            &mut w,
            &mut clock,
            json!({"operation": "note_projection"})
        )),
        "write.written"
    );
    let after = String::from_utf8(w.fs.0.read(receipt_path).unwrap()).unwrap();
    assert!(
        after.contains("\"event\":\"receipt.step\""),
        "note_projection must flush the pending projection step: {after}"
    );
}

#[test]
fn direct_run_preserves_inexact_number_schema_provenance() {
    let mut w = World::new();
    let receipt_path = "/work/receipt.jsonl";
    w.fs.0
        .create_new(receipt_path, b"", Access::OwnerOnly)
        .unwrap();
    let mut b = Bridge::new();
    let direct_req = json!({
        "tool": "t",
        "version": "0.1.0",
        "runId": "01M81NYC9E28S33150VJB8ZP7E",
        "dryRun": false,
        "cwd": "/work",
        "receiptPath": receipt_path,
        "receiptDir": "/work",
        "command": "run",
        "resolvedJson": "{\"command\":\"run\"}",
        "inputs": [],
        "secretValues": ["9007199254740993"],
        "headRedacted": false,
        "schemas": [
            {
                "id": "t.big",
                "version": "1.0.0",
                "document": {
                    "type": "object",
                    "properties": {
                        "count": {"type": "integer", "minimum": 18_446_744_073_709_551_616_u128},
                        "secret": {"type": "string"}
                    }
                },
                "inexactNumbers": ["/properties/count/minimum"]
            }
        ]
    });
    let begun = value(b.direct_run(&mut w.host(), &serde_json::to_vec(&direct_req).unwrap()));
    assert_eq!(code(&begun), "run.started", "{begun}");
    let run = u32::try_from(begun["run"].as_u64().unwrap()).unwrap();
    let boot = value(b.writer_operation(
        &mut w.host(),
        run,
        &serde_json::to_vec(&json!({"operation": "bootstrap"})).unwrap(),
    ));
    assert_eq!(code(&boot), "write.written", "{boot}");

    let emitted = value(
        b.emit(
            &mut w.host(),
            run,
            &serde_json::to_vec(&json!({
                "route": "stdout",
                "record": {
                    "event": "result",
                    "count": 9_007_199_254_740_995_u64,
                    "secret": "9007199254740993",
                    "_schema": {"id": "t.big", "version": "1.0.0"}
                }
            }))
            .unwrap(),
        ),
    );
    assert_eq!(code(&emitted), "redaction.schema_unchecked", "{emitted}");
    let ended = value(b.end(&mut w.host(), run, 0));
    assert_eq!(code(&ended), "run.ended", "{ended}");
    assert_eq!(ended["status"], 4, "{ended}");
}

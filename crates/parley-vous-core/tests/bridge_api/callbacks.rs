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

#[test]
fn configuration_refusals_report_the_callback_fields_before_bootstrap() {
    for (config, expected, pointers) in [
        (
            json!({"humanRenderer":{"slot":1}}),
            "bridge.callback_unavailable",
            vec!["/humanRenderer/slot"],
        ),
        (
            json!({"humanRenderer":{"slot":-1}}),
            "bridge.payload_invalid",
            vec!["/humanRenderer/slot"],
        ),
        (
            json!({"historyProjection":{"kind":"host","values":[]}}),
            "bridge.payload_invalid",
            vec![
                "/historyProjection/name",
                "/historyProjection/slot",
                "/historyProjection/source",
                "/historyProjection/values",
            ],
        ),
    ] {
        let mut b = Bridge::new();
        let mut w = World::new();
        let mut config = config;
        config["argv"] = json!(["count"]);
        let result = start(&mut b, &mut w, COUNT, &config.to_string());
        assert_eq!(code(&result), expected);
        assert_eq!(super::pointers(&result), pointers);
        assert!(w.stdout().is_empty() && w.files().is_empty());
    }
}

#[test]
fn both_builtins_can_be_selected_without_a_host_slot() {
    for (projection, original, expected) in [
        (
            json!({"kind":"declared","values":["local-name"]}),
            "local-name".to_owned(),
            "[redacted]",
        ),
        (
            json!({"kind":"suspected"}),
            format!("AKIA{}", "X".repeat(16)),
            "history.suspected_secret",
        ),
    ] {
        let mut b = Bridge::new();
        let mut w = World::new();
        w.env.set_var("PARLEY_VOUS_HISTORY", "/work/history");
        let mut h = super::history::anchored(&mut w);
        let cfg = json!({"argv":["count"],"historyProjection":projection}).to_string();
        let begun = value(b.start(&mut h, COUNT.as_bytes(), cfg.as_bytes()));
        assert_eq!(code(&begun), "run.started");
        let request = json!({"route":"stdout","record":{"event":"count.result","note":original,"_schema":{"id":"count.result","version":"1.0.0"}}});
        assert_eq!(
            code(&value(b.emit(&mut h, 1, request.to_string().as_bytes()))),
            "write.written"
        );
        let file = |name: &str| {
            String::from_utf8(
                h.fs.read(begun["line"]["paths"][name].as_str().unwrap())
                    .unwrap(),
            )
            .unwrap()
        };
        assert!(file("receipt").contains(&original));
        let segment = file("history");
        assert!(!segment.contains(&original));
        assert!(segment.contains(expected), "{segment}");
    }
}

#[test]
fn outer_writer_failure_and_system_exit_use_closed_identities_and_native_trace_shapes() {
    for (contract, code_expected, label) in [
        ("writer_failure_v1", "uncaught.writer_failure", "traceback"),
        ("writer_failure_v1", "uncaught.writer_failure", "stack"),
        ("uncaught_v1", "uncaught.exception", "traceback"),
        ("exit_v1", "uncaught.exit", ""),
    ] {
        let mut b = Bridge::new();
        let mut w = World::new();
        start(
            &mut b,
            &mut w,
            COUNT,
            r#"{"argv":["count","--token","code"]}"#,
        );
        let mut request = json!({"contract":contract,"problem":"failed code","remedy":"fix code"});
        if !label.is_empty() {
            request[label] = json!("at code");
        }
        let fault = value(b.uncaught(&mut w.host(), 1, request.to_string().as_bytes()));
        assert_eq!(code(&fault), "write.written", "{fault}");
        assert_eq!(fault["line"]["code"], code_expected);
        assert_eq!(fault["line"]["problem"], "failed [redacted]");
        assert!(fault["line"].get("detail").is_none());
        if label.is_empty() {
            assert!(fault.get("receiptCopy").is_none());
        } else {
            assert_eq!(
                fault["receiptCopy"]["detail"],
                json!({(label):"at [redacted]"})
            );
        }
        assert_eq!(value(b.end(&mut w.host(), 1, 2))["status"], 2);
    }
}

#[test]
fn contradictory_trace_labels_are_refused_without_an_error_event() {
    let mut b = Bridge::new();
    let mut w = World::new();
    super::started(&mut b, &mut w);
    let invalid = br#"{"contract":"writer_failure_v1","problem":"private","stack":"left","traceback":"right"}"#;
    let result = value(b.uncaught(&mut w.host(), 1, invalid));
    assert_eq!(code(&result), "bridge.payload_invalid");
    assert_eq!(super::pointers(&result), ["/stack", "/traceback"]);
    assert!(!w.files().contains("private"));
    assert_eq!(value(b.end(&mut w.host(), 1, 0))["status"], 0);
}

#[test]
fn an_unreported_failure_writes_no_diagnostic_and_the_core_owns_the_terminal_status() {
    let mut b = Bridge::new();
    let mut w = World::new();
    super::started(&mut b, &mut w);
    let before = w.files();
    let refused = value(b.uncaught(
        &mut w.host(),
        1,
        br#"{"contract":"unreported_v1","remedy":"do not publish","problem":"discard"}"#,
    ));
    assert_eq!(super::pointers(&refused), ["/problem", "/remedy"]);
    assert_eq!(
        code(&value(b.end(&mut w.host(), 1, 4))),
        "write.reserved_status"
    );
    let marked = value(b.uncaught(&mut w.host(), 1, br#"{"contract":"unreported_v1"}"#));
    assert_eq!(marked, json!({"outcome":{"code":"write.failure_recorded"}}));
    assert_eq!(w.files(), before);
    let ended = value(b.end(&mut w.host(), 1, 0));
    assert_eq!(ended["status"], 4);
    assert_eq!(ended["line"]["status"], 4);
    let after = value(b.uncaught(&mut w.host(), 1, br#"{"contract":"unreported_v1"}"#));
    assert_eq!(code(&after), "write.after_end");
}

#[test]
fn captured_output_is_a_receipt_only_writer_step_even_when_a_secret_names_a_field() {
    for (contract, method, expected) in [
        ("console_v1", Some("warn"), "captured console output"),
        ("stdout_v1", None, "captured stray output"),
        ("stderr_v1", None, "captured stray output"),
    ] {
        let mut w = World::new();
        let mut b = Bridge::new();
        start(
            &mut b,
            &mut w,
            COUNT,
            r#"{"argv":["count","--token","decision"]}"#,
        );
        let before = w.stdout();
        let mut request = json!({"contract":contract,"text":"a decision"});
        if let Some(name) = method {
            request["method"] = json!(name);
        }
        let out = value(b.capture(&mut w.host(), 1, request.to_string().as_bytes()));
        assert_eq!(code(&out), "write.written", "{out}");
        assert_eq!(out["line"]["decision"], expected);
        assert_eq!(out["line"]["detail"]["text"], "a [redacted]");
        assert_eq!(w.stdout(), before);
        assert_eq!(value(b.end(&mut w.host(), 1, 0))["status"], 0);
    }
}

#[test]
fn live_capture_checks_its_source_and_writes_only_to_an_open_run() {
    let mut b = Bridge::new();
    let mut w = World::new();
    super::started(&mut b, &mut w);
    let saved = w.files();
    let bad = value(b.capture(
        &mut w.host(),
        1,
        br#"{"contract":"stdout_v1","method":"log","text":"private"}"#,
    ));
    assert_eq!(super::pointers(&bad), ["/method"]);
    assert_eq!(w.files(), saved);
    assert_eq!(value(b.end(&mut w.host(), 1, 0))["status"], 0);
    let request = br#"{"contract":"stdout_v1","text":"private"}"#;
    assert_eq!(
        code(&value(b.capture(&mut w.host(), 1, request))),
        "write.after_end"
    );
    assert_eq!(
        code(&value(b.capture(&mut w.host(), 17, request))),
        "bridge.unknown_handle"
    );
}

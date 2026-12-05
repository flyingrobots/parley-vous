//! Spec §§2.2, 5 and 5.3 through the real start and end bridge boundaries.

use super::{Bridge, COUNT, PAIR, Value, World, code, json, pointers, start, value};
use parley_vous_core::digest::sha256_hex;
use parley_vous_core::port::{Access, Filesystem};

fn receipt(world: &World, bootstrap: &Value) -> Vec<Value> {
    let bytes = world
        .fs
        .read(bootstrap["paths"]["receipt"].as_str().unwrap())
        .unwrap();
    std::str::from_utf8(&bytes)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn inv(resolved: &Value, inputs: &Value) -> String {
    // These vectors contain ASCII keys, so sorting them gives the canonical preimage.
    let mut preimage =
        json!({"tool":"count","v":"0.1.0","command":"count","inputs":inputs,"resolved":resolved});
    preimage.sort_all_objects();
    sha256_hex(preimage.to_string().as_bytes())
}

#[test]
fn supplied_resolution_is_exact_scrubbed_and_drives_the_bootstrap_and_head_identity() {
    let mut w = World::new();
    let request = r#"{"argv":["count","--token","hunter2"],"resolved":{"secret":"hunter2","id":90071992547409931111,"missing":null}}"#;
    let begun = start(&mut Bridge::new(), &mut w, COUNT, request);
    assert_eq!(code(&begun), "run.started", "{begun}");
    let clean: Value =
        serde_json::from_str(r#"{"id":90071992547409931111,"missing":null,"secret":"[redacted]"}"#)
            .unwrap();
    let expected = inv(&clean, &json!([]));
    assert_eq!(begun["line"]["inv"], expected);
    let lines = receipt(&w, &begun["line"]);
    assert_eq!(lines[0]["resolved"], clean);
    assert_eq!(lines[0]["inv"], expected);
    assert!(!w.files().contains("hunter2"));
}

#[test]
fn inputs_defer_identity_until_settlement_with_the_actual_bytes_and_declared_warning_policy() {
    let mut w = World::new();
    w.fs.create_new("/work/first", b"\x00\xff\n", Access::Default)
        .unwrap();
    w.fs.create_new("/work/second", b"ok", Access::Default)
        .unwrap();
    let mut bridge = Bridge::new();
    let resolved = json!({"target":"first"});
    let request = json!({"argv":["count"],"resolved":resolved,"inputs":[{"path":"first","role":"source"},{"path":"second","digestAtEnd":true}]});
    let begun = start(&mut bridge, &mut w, COUNT, &request.to_string());
    assert_eq!(code(&begun), "run.started", "{begun}");
    assert!(begun["line"].get("inv").is_none());
    let run = u32::try_from(begun["run"].as_u64().unwrap()).unwrap();
    let original = receipt(&w, &begun["line"]);
    assert_eq!(
        original[0]["inputs"],
        json!([{"path":"first","role":"source"},{"path":"second"}])
    );
    assert!(original[0].get("inv").is_none());
    let refused = value(bridge.end(&mut w.host(), run, 3));
    assert_eq!(code(&refused), "write.reserved_status");
    assert_eq!(receipt(&w, &begun["line"]), original);
    assert_eq!(code(&value(bridge.end(&mut w.host(), run, 0))), "run.ended");
    let lines = receipt(&w, &begun["line"]);
    let settled = lines
        .iter()
        .find(|l| l["event"] == "receipt.inputs")
        .unwrap();
    let descriptors = json!([{"path":"first","role":"source","sha256":sha256_hex(b"\x00\xff\n")},{"path":"second","sha256":sha256_hex(b"ok")}]);
    assert_eq!(settled["inputs"], descriptors);
    assert_eq!(settled["inv"], inv(&resolved, &descriptors));
    assert_eq!(
        lines
            .iter()
            .filter(|l| l["code"] == "input.digested_at_end")
            .count(),
        1
    );
    assert_eq!(
        w.stderr()
            .lines()
            .filter(|l| l.contains("input.digested_at_end"))
            .count(),
        1
    );
    assert_eq!(lines.last().unwrap()["event"], "end");
}

#[test]
fn discovery_uses_its_own_resolution_no_inputs_and_only_a_named_commands_identity() {
    for (tool, args, command) in [
        (COUNT, json!(["--help"]), Some("count")),
        (PAIR, json!(["--schema"]), None),
    ] {
        let mut world = World::new();
        let request =
            json!({"argv":args,"resolved":{"unused":"sensitive"},"inputs":[{"path":"unused"}]});
        let started = start(&mut Bridge::new(), &mut world, tool, &request.to_string());
        assert_eq!(code(&started), "run.discovered", "{started}");
        let lines = receipt(&world, &started["line"]);
        assert_eq!(lines[0]["inputs"], json!([]));
        if let Some(command) = command {
            let question = json!({"discovery":"help","command":command});
            assert_eq!(lines[0]["resolved"], question);
            assert_eq!(started["line"]["inv"], inv(&question, &json!([])));
        } else {
            assert_eq!(lines[0]["resolved"], json!({"discovery":"schema"}));
            assert!(started["line"].get("inv").is_none());
        }
        assert!(!world.files().contains("sensitive"));
        assert!(!lines.iter().any(|l| l["event"] == "receipt.inputs"));
    }
}

#[test]
fn wrong_declaration_shapes_refuse_before_start_and_missing_stdin_has_no_inv() {
    let mut w = World::new();
    let mut bridge = Bridge::new();
    let bad = start(
        &mut bridge,
        &mut w,
        COUNT,
        r#"{"argv":[],"inputs":[{"path":"x","exclude":null}]}"#,
    );
    assert_eq!(code(&bad), "bridge.payload_invalid");
    assert_eq!(pointers(&bad), ["/inputs/0/exclude"]);
    assert_eq!(w.stdout(), "");
    let begun = start(
        &mut bridge,
        &mut w,
        COUNT,
        r#"{"argv":[],"inv":"early-hint","inputs":[{"path":"-","role":"stdin"}]}"#,
    );
    assert_eq!(code(&begun), "run.started", "{begun}");
    assert!(begun["line"].get("inv").is_none());
    assert!(!w.files().contains("early-hint"));
    let run = u32::try_from(begun["run"].as_u64().unwrap()).unwrap();
    assert_eq!(code(&value(bridge.end(&mut w.host(), run, 0))), "run.ended");
    let lines = receipt(&w, &begun["line"]);
    let settled = lines
        .iter()
        .find(|l| l["event"] == "receipt.inputs")
        .unwrap();
    assert_eq!(
        settled["inputs"],
        json!([{"path":"-","role":"stdin","error":"input.unread"}])
    );
    assert!(settled.get("inv").is_none());
}

#[test]
fn duplicate_paths_and_unwritable_resolutions_are_startup_failures_before_the_bootstrap() {
    for configuration in [
        r#"{"argv":[],"inputs":[{"path":"x"},{"path":"x","role":"second"}]}"#,
        r#"{"argv":[],"resolved":{"n":1.0000000000000000000000000000000001},"inputs":[{"path":"x"}]}"#,
    ] {
        let mut w = World::new();
        let answer = start(&mut Bridge::new(), &mut w, COUNT, configuration);
        assert_eq!(code(&answer), "startup.arguments_invalid", "{answer}");
        assert_eq!(answer["status"], 3);
        assert_eq!(w.stdout(), "");
        assert_eq!(w.files(), "");
    }
}

#[test]
fn end_retry_resumes_delivery_without_digesting_a_changed_file_again() {
    use parley_vous_core::bridge::Host;
    use parley_vous_core::port::{Clock, IfAbsent, MonotonicNanos, UnixMillis};
    struct Once(bool);
    impl Clock for Once {
        fn wall(&mut self) -> UnixMillis {
            UnixMillis::new(if core::mem::take(&mut self.0) {
                1_796_181_228_333
            } else {
                -1
            })
        }
        fn monotonic(&mut self) -> MonotonicNanos {
            MonotonicNanos::new(0)
        }
    }
    let mut w = World::new();
    w.fs.create_new("/work/data", b"before", Access::Default)
        .unwrap();
    let mut bridge = Bridge::new();
    let begun = start(
        &mut bridge,
        &mut w,
        COUNT,
        r#"{"argv":[],"inputs":[{"path":"data"}]}"#,
    );
    let run = u32::try_from(begun["run"].as_u64().unwrap()).unwrap();
    let mut clock = Once(true);
    let mut host = Host {
        fs: &mut w.fs,
        env: &w.env,
        clock: &mut clock,
        randomness: &mut w.randomness,
        streams: &mut w.streams,
    };
    let failed = value(bridge.end(&mut host, run, 0));
    assert_eq!(code(&failed), "port.clock_refused", "{failed}");
    w.fs.append("/work/data", b"-after", IfAbsent::Fail)
        .unwrap();
    let ended = value(bridge.end(&mut w.host(), run, 0));
    assert_eq!(code(&ended), "run.ended", "{ended}");
    let lines = receipt(&w, &begun["line"]);
    let settled: Vec<_> = lines
        .iter()
        .filter(|l| l["event"] == "receipt.inputs")
        .collect();
    assert_eq!(settled.len(), 1);
    assert_eq!(settled[0]["inputs"][0]["sha256"], sha256_hex(b"before"));
    assert_eq!(
        lines
            .iter()
            .filter(|l| l["code"] == "input.digested_at_end")
            .count(),
        1
    );
}

fn input(b: &mut Bridge, w: &mut World, request: &Value) -> Value {
    value(b.input(&mut w.host(), 1, request.to_string().as_bytes()))
}

#[test]
fn explicit_acquisition_returns_exact_bytes_and_finalises_the_last_observation_once() {
    let mut w = World::new();
    let mut b = Bridge::new();
    let config = json!({"argv":["count","--token","hunter2"],"inputs":[{"path":"file"},{"path":"-","role":"stdin"},{"path":"absent"},{"path":"fallback"}]});
    w.fs.create_new("/work/file", &[0, 255, 128], Access::Default)
        .unwrap();
    w.fs.create_new("/work/fallback", b"x", Access::Default)
        .unwrap();
    let begun = start(&mut b, &mut w, COUNT, &config.to_string());
    assert_eq!(
        input(&mut b, &mut w, &json!({"action":"read","path":"file"}))["hex"],
        "00ff80"
    );
    w.fs.remove_file("/work/file").unwrap();
    assert_eq!(
        code(&input(
            &mut b,
            &mut w,
            &json!({"action":"supply","path":"-","hex":"ff00"})
        )),
        "input.supplied"
    );
    let unread = input(&mut b, &mut w, &json!({"action":"read","path":"absent"}));
    assert_eq!(code(&unread), "input.read_failed");
    assert_eq!(unread["readError"], "not-found");
    assert!(unread.get("hex").is_none());
    assert_eq!(
        code(&input(
            &mut b,
            &mut w,
            &json!({"action":"unreadable","path":"absent","code":"input.hunter2"})
        )),
        "input.marked_unreadable"
    );
    assert_eq!(
        code(&input(
            &mut b,
            &mut w,
            &json!({"action":"digest_at_end","path":"fallback"})
        )),
        "input.marked_at_end"
    );
    let finalised = input(&mut b, &mut w, &json!({"action":"finalise"}));
    assert_eq!(code(&finalised), "input.finalised");
    assert_eq!(
        finalised["inputs"],
        json!([{"path":"file","sha256":sha256_hex(&[0,255,128])},{"path":"-","role":"stdin","sha256":sha256_hex(&[255,0])},{"path":"absent","error":"input.unreadable"},{"path":"fallback","sha256":sha256_hex(b"x")}])
    );
    assert_eq!(
        input(&mut b, &mut w, &json!({"action":"finalise"}))["inputs"],
        json!([])
    );
    assert_eq!(
        code(&input(
            &mut b,
            &mut w,
            &json!({"action":"supply","path":"-","hex":""})
        )),
        "input.settled"
    );
    assert_eq!(code(&value(b.end(&mut w.host(), 1, 0))), "run.ended");
    let lines = receipt(&w, &begun["line"]);
    assert_eq!(
        lines
            .iter()
            .filter(|l| l["event"] == "receipt.inputs")
            .count(),
        1
    );
    assert_eq!(
        lines
            .iter()
            .filter(|l| l["code"] == "input.digested_at_end")
            .count(),
        1
    );
    assert!(!w.stderr().contains("input.digested_at_end"));
    assert!(!w.files().contains("hunter2"));
    assert_eq!(
        code(&input(
            &mut b,
            &mut w,
            &json!({"action":"read","path":"file"})
        )),
        "write.after_end"
    );
}

#[test]
fn malformed_acquisition_is_refused_before_changing_the_ledger() {
    let mut w = World::new();
    let mut b = Bridge::new();
    assert_eq!(
        code(&input(&mut b, &mut w, &json!({}))),
        "bridge.unknown_handle"
    );
    start(
        &mut b,
        &mut w,
        COUNT,
        r#"{"argv":["count"],"inputs":[{"path":"-","role":"stdin"}]}"#,
    );
    for (request, pointer) in [
        (json!({"action":"supply","path":"-","hex":"x0"}), "/hex"),
        (json!({"action":"read"}), "/path"),
        (json!({"action":"finalise","path":"-"}), "/path"),
    ] {
        let refused = input(&mut b, &mut w, &request);
        assert_eq!(code(&refused), "bridge.payload_invalid");
        assert_eq!(refused["outcome"]["pointers"], json!([pointer]));
    }
    assert_eq!(
        code(&input(&mut b, &mut w, &json!({"action":"read","path":"-"}))),
        "input.is_stdin"
    );
    assert_eq!(
        code(&input(
            &mut b,
            &mut w,
            &json!({"action":"supply","path":"other","hex":""})
        )),
        "input.not_declared"
    );
    assert_eq!(
        input(&mut b, &mut w, &json!({"action":"finalise"}))["inputs"][0]["error"],
        "input.unread"
    );
}

#[test]
fn acquisition_uses_the_last_observed_bytes_and_allows_finalise_after_end() {
    let mut w = World::new();
    let mut b = Bridge::new();
    start(
        &mut b,
        &mut w,
        COUNT,
        r#"{"argv":["count"],"inputs":[{"path":"file"},{"path":"next"}]}"#,
    );
    w.fs.create_new("/work/file", b"first", Access::Default)
        .unwrap();
    let read = input(&mut b, &mut w, &json!({"action":"read","path":"file"}));
    assert_eq!(read["hex"], "6669727374");
    w.fs.remove_file("/work/file").unwrap();
    assert_eq!(
        code(&input(
            &mut b,
            &mut w,
            &json!({"action":"unreadable","path":"next"})
        )),
        "input.marked_unreadable"
    );
    assert_eq!(
        code(&input(
            &mut b,
            &mut w,
            &json!({"action":"supply","path":"next","hex":""})
        )),
        "input.supplied"
    );
    let descriptors = input(&mut b, &mut w, &json!({"action":"finalise"}));
    assert_eq!(
        descriptors["inputs"],
        json!([{"path":"file","sha256":sha256_hex(b"first")},{"path":"next","sha256":sha256_hex(b"")}])
    );
    assert_eq!(code(&value(b.end(&mut w.host(), 1, 0))), "run.ended");
    assert_eq!(
        input(&mut b, &mut w, &json!({"action":"finalise"}))["inputs"],
        json!([])
    );
}

#[test]
fn source_resolvers_report_presence_only_for_the_selected_commands_declared_sources() {
    let mut spec: Value = serde_json::from_str(PAIR).unwrap();
    spec["commands"][0]["secrets"] = json!(["--token", "keychain", "vault", "ENV_KEY"]);
    spec["commands"][1]["secrets"] = json!(["other-source"]);
    let mut b = Bridge::new();
    let mut w = World::new();
    // The package may resolve in parallel; the receipt records source names in declaration order.
    let ok = start(
        &mut b,
        &mut w,
        &spec.to_string(),
        r#"{"argv":["plan"],"presentSources":["vault","keychain","vault"]}"#,
    );
    assert_eq!(code(&ok), "run.started", "{ok}");
    let lines = receipt(&w, &ok["line"]);
    let head = lines.iter().find(|v| v["event"] == "receipt.head").unwrap();
    assert_eq!(head["redacted"]["sources"], json!(["keychain", "vault"]));
    let bad = start(
        &mut b,
        &mut w,
        &spec.to_string(),
        r#"{"argv":["plan"],"presentSources":["other-source","ENV_KEY","private-value"]}"#,
    );
    assert_eq!(
        pointers(&bad),
        [
            "/presentSources/0",
            "/presentSources/1",
            "/presentSources/2"
        ]
    );
    assert!(!bad.to_string().contains("private-value"));
}

#[test]
fn pending_captures_follow_the_head_before_discovery_and_malformed_ones_create_nothing() {
    let mut b = Bridge::new();
    let mut w = World::new();
    let bad = start(
        &mut b,
        &mut w,
        COUNT,
        r#"{"argv":["count","--help"],"captured":[{"contract":"console_v1","text":"missing method"},{"contract":"stdout_v1","method":"wrong","text":"must stay private"}]}"#,
    );
    assert_eq!(pointers(&bad), ["/captured/0/method", "/captured/1/method"]);
    assert_eq!(w.files(), "");
    let begun = start(
        &mut b,
        &mut w,
        COUNT,
        r#"{"argv":["count","--help","--token","hunter2"],"captured":[{"contract":"stderr_v1","text":"one hunter2"},{"contract":"console_v1","method":"log","text":"two"}]}"#,
    );
    assert_eq!(code(&begun), "run.discovered", "{begun}");
    let lines = receipt(&w, &begun["line"]);
    let captured: Vec<_> = lines
        .iter()
        .enumerate()
        .filter(|(_, r)| r["event"] == "receipt.step" && r["detail"].get("text").is_some())
        .collect();
    let head = lines
        .iter()
        .position(|r| r["event"] == "receipt.head")
        .unwrap();
    let description = lines.iter().position(|r| r["event"] == "command").unwrap();
    assert_eq!(captured.len(), 2);
    let [(first, one), (second, two)] = captured.as_slice() else {
        panic!("two captures")
    };
    assert!(head < *first && first < second && *second < description);
    assert_eq!(
        one["detail"],
        json!({"stream":"stderr","text":"one [redacted]"})
    );
    assert_eq!(two["detail"], json!({"method":"log","text":"two"}));
    assert!(!w.stdout().contains("one [redacted]") && !w.stderr().contains("one [redacted]"));
}

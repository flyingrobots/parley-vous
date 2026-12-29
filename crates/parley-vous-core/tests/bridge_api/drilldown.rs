//! Spec §9 drill-downs through the raw bridge request and response.

use super::{Bridge, QUERY, Value, World, code, json, pointers, value};
use parley_vous_core::digest::sha256_hex;
use parley_vous_core::port::Access;
use parley_vous_core::port::Filesystem;

const RUN: &str = "01M81NYC9E28S33150VJB00001";
const RECEIPTS: &str = "/work/.parley-vous/receipts";

fn request(records: Value) -> Value {
    let mut request: Value = serde_json::from_str(QUERY).unwrap();
    request["query"]["records"] = records;
    request
}

fn read(world: &mut World, request: &Value) -> Value {
    value(Bridge::read(
        &mut world.host(),
        &serde_json::to_vec(request).unwrap(),
    ))
}

fn seed(world: &mut World, intact: bool) -> (Value, Value) {
    world.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    let held: Value = serde_json::from_str(&format!(
        r#"{{"run":"{RUN}","t":1,"seq":2,"event":"result","n":900719925474099312345,"text":"café","absent_value":null,"_schema":{{"id":"probe.result","version":"1.0.0"}}}}"#
    )).unwrap();
    let stored = serde_json::to_vec(&held).unwrap();
    let sidecar = json!({"run":RUN,"t":2,"seq":3,"event":"sidecar","source":2,
        "path":"held.json","bytes":stored.len(),"sha256":sha256_hex(&stored),
        "_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}});
    let end = json!({"run":RUN,"t":3,"seq":4,"event":"end","status":0,"redacted":false,
        "_schema":{"id":"parley-vous.end","version":"1.0.0"}});
    world
        .fs
        .create_new(
            &format!("{RECEIPTS}/{RUN}.jsonl"),
            format!("{sidecar}\n{end}\n").as_bytes(),
            Access::Default,
        )
        .unwrap();
    if intact {
        world
            .fs
            .create_new(&format!("{RECEIPTS}/held.json"), &stored, Access::Default)
            .unwrap();
    }
    (sidecar, held)
}

#[test]
fn opens_in_order_and_returns_exact_values_sidecar_and_bundle_evidence() {
    let mut world = World::new();
    let (sidecar, held) = seed(&mut world, true);
    let ids = json!([{"run":RUN,"seq":3},{"run":"absent","seq":1},{"run":RUN,"seq":99},{"run":RUN,"seq":2},{"run":RUN,"seq":3}]);
    let mut req = request(ids.clone());
    req["reader"] = json!({"name":"reader-app","version":"2.1.0"});
    req["query"]["session"] = json!("reading");
    let answer = read(&mut world, &req);
    assert_eq!(code(&answer), "read.recorded", "{answer}");
    assert_eq!(answer["status"], 0);
    assert_eq!(answer["recorded"], true);
    assert!(answer.get("answer").is_none());
    let opened = answer["opened"].as_array().unwrap();
    assert_eq!(
        opened.iter().map(|o| &o["id"]).collect::<Vec<_>>(),
        ids.as_array().unwrap().iter().collect::<Vec<_>>()
    );
    assert_eq!(
        opened
            .iter()
            .map(|o| o["outcome"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "opened",
            "run_not_found",
            "seq_not_found",
            "opened",
            "opened"
        ]
    );
    assert_eq!(opened[0]["record"], sidecar);
    assert_eq!(opened[0]["held"], held);
    assert_eq!(opened[3]["record"], held);
    assert_eq!(opened[0], opened[4]);
    assert_eq!(opened[0]["sidecar"]["actualSha256"], sidecar["sha256"]);
    assert_eq!(opened[0]["sidecar"]["actualBytes"], sidecar["bytes"]);
    assert_eq!(opened[0]["sidecar"]["state"], "intact");
    assert_eq!(opened[0]["bundle"]["terminated"], true);
    assert_eq!(opened[0]["bundle"]["status"], 0);
    assert!(opened[1].get("bundle").is_none());
    assert!(opened[2]["remedy"].is_string());
    let lines: Vec<Value> = world
        .stdout()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(lines[0]["tool"], "reader-app");
    assert_eq!(lines[0]["v"], "2.1.0");
    assert_eq!(lines[1]["records"], ids);
    assert_eq!(lines[1]["session"], "reading");
}

#[test]
fn missing_sidecars_return_the_pointer_and_the_reuse_reason() {
    let mut world = World::new();
    let (pointer, _) = seed(&mut world, false);
    let answer = read(&mut world, &request(json!([{"run":RUN,"seq":2}])));
    assert_eq!(code(&answer), "read.recorded", "{answer}");
    let opened = &answer["opened"][0];
    assert_eq!(opened["outcome"], "sidecar_unavailable");
    assert_eq!(opened["record"], pointer);
    assert!(opened.get("held").is_none());
    assert_eq!(opened["bundle"]["reuse"]["unavailable"], true);
    assert!(
        opened["bundle"]["reuse"]["reasons"]
            .as_array()
            .unwrap()
            .contains(&json!("sidecar.missing"))
    );
}

#[test]
fn over_budget_returns_cost_and_keeps_resolving_later_ids() {
    let mut world = World::new();
    let (_, held) = seed(&mut world, true);
    let mut req = request(json!([{"run":RUN,"seq":2},{"run":"gone","seq":0}]));
    req["query"]["budget"] = json!({"bytes":1});
    let answer = read(&mut world, &req);
    assert_eq!(code(&answer), "read.recorded", "{answer}");
    assert_eq!(answer["opened"][0]["outcome"], "over_budget");
    assert_eq!(answer["opened"][0]["bytes"], held.to_string().len());
    assert!(answer["opened"][0].get("record").is_none());
    assert_eq!(answer["opened"][1]["outcome"], "run_not_found");
}

#[test]
fn the_deadline_declines_the_whole_open_without_returning_partial_results() {
    use parley_vous_core::bridge::Host;
    use parley_vous_core::port::{Clock, MonotonicNanos, UnixMillis};

    struct AdvancingClock(u64);
    impl Clock for AdvancingClock {
        fn wall(&mut self) -> UnixMillis {
            UnixMillis::new(1_796_181_228_333)
        }
        fn monotonic(&mut self) -> MonotonicNanos {
            self.0 += 2_000_000;
            MonotonicNanos::new(self.0)
        }
    }

    let mut world = World::new();
    let mut req = request(json!([{"run":RUN,"seq":1}]));
    req["query"]["budget"] = json!({"ms":1});
    let mut clock = AdvancingClock(0);
    let mut host = Host {
        fs: &mut world.fs,
        env: &world.env,
        clock: &mut clock,
        randomness: &mut world.randomness,
        streams: &mut world.streams,
    };
    let answer = value(Bridge::read(&mut host, &serde_json::to_vec(&req).unwrap()));
    assert_eq!(code(&answer), "query.over_budget", "{answer}");
    assert_eq!(answer["status"], 2);
    assert_eq!(answer["recorded"], true);
    assert!(answer.get("opened").is_none());
    assert!(answer.get("answer").is_none());
}

#[test]
fn an_invalid_question_and_an_empty_open_expose_both_core_refusal_fields() {
    let mut world = World::new();
    let mut req = request(json!([]));
    req["query"].as_object_mut().unwrap().remove("view");
    let answer = read(&mut world, &req);
    assert_eq!(code(&answer), "query.view_missing", "{answer}");
    assert_eq!(pointers(&answer), ["/query/records", "/query/view"]);
    assert_eq!(world.stdout(), "");
    assert!(answer.get("opened").is_none());
}

#[test]
fn a_drill_down_derives_its_record_bound_from_the_ids_and_states_no_fold() {
    let mut world = World::new();
    let mut req = request(json!([{"run":RUN,"seq":2}]));
    req["query"]["budget"] = json!({"records":50});
    req["query"]["fold"] = json!(false);
    let answer = read(&mut world, &req);
    assert_eq!(code(&answer), "bridge.payload_invalid");
    assert_eq!(pointers(&answer), ["/query/budget/records", "/query/fold"]);
    assert_eq!(world.stdout(), "");
}

#[test]
fn explicit_empty_or_invalid_ids_are_refused_before_startup() {
    for (records, expected, pointer) in [
        (json!([]), "open.records_missing", "/query/records"),
        (
            json!([{"run":"a","seq":-1}]),
            "open.records_invalid",
            "/query/records",
        ),
        (json!(null), "bridge.payload_invalid", "/query/records"),
        (
            json!([{"run":"a","seq":1,"bad/~":true}]),
            "bridge.payload_invalid",
            "/query/records/0/bad~1~0",
        ),
    ] {
        let mut world = World::new();
        let answer = read(&mut world, &request(records));
        assert_eq!(code(&answer), expected, "{answer}");
        assert_eq!(pointers(&answer), [pointer]);
        assert_eq!(world.stdout(), "");
    }
}

#[test]
fn refused_read_carries_structured_refusals_in_full() {
    let cases = [
        (
            json!({
                "query": {
                    "event": "query",
                    "asker": {"tool": "test"},
                    "view": "no-such-view",
                    "window": {"from": 0, "to": 10},
                    "_schema": {"id": "parley-vous.query", "version": "2.0.0"}
                }
            }),
            vec![("query.view_unknown", "view", "/query/view")],
        ),
        (
            json!({
                "query": {
                    "event": "query",
                    "asker": {"tool": "test"},
                    "view": "everything",
                    "window": {"from": 10, "to": 5},
                    "_schema": {"id": "parley-vous.query", "version": "2.0.0"}
                }
            }),
            vec![("query.window_inverted", "window", "/query/window")],
        ),
        (
            json!({
                "query": {
                    "event": "query",
                    "asker": {"tool": "test"},
                    "view": "everything",
                    "window": {"from": 0, "to": 10},
                    "budget": {"records": "many"},
                    "_schema": {"id": "parley-vous.query", "version": "2.0.0"}
                }
            }),
            vec![("query.budget_invalid", "budget", "/query/budget")],
        ),
        (
            request(json!([])),
            vec![("open.records_missing", "records", "/query/records")],
        ),
        (
            json!({
                "query": {
                    "event": "query",
                    "view": "no-such-view",
                    "window": {"from": 10, "to": 5},
                    "budget": {"records": "many"},
                    "_schema": {"id": "parley-vous.query", "version": "2.0.0"}
                }
            }),
            vec![
                ("query.asker_unnamed", "asker", "/query/asker"),
                ("query.view_unknown", "view", "/query/view"),
                ("query.window_inverted", "window", "/query/window"),
                ("query.budget_invalid", "budget", "/query/budget"),
            ],
        ),
    ];

    for (mut req, expected) in cases {
        if req.get("authority").is_none() {
            req["authority"] = json!({
                "selection": {"kind": "named", "id": "local-user", "version": "1.0.0"},
                "host": {"kind": "established", "allowBuiltinDiscovery": true},
                "sources": {"builtinDiscovery": true}
            });
        }
        let mut world = World::new();
        let answer = read(&mut world, &req);
        assert_eq!(code(&answer), expected[0].0, "{answer}");
        let mut expected_pointers: Vec<&str> = expected.iter().map(|(_, _, p)| *p).collect();
        expected_pointers.sort_unstable();
        assert_eq!(pointers(&answer), expected_pointers, "{answer}");
        let refusals = answer["refusals"]
            .as_array()
            .unwrap_or_else(|| panic!("expected refusals array in {answer}"));
        assert_eq!(refusals.len(), expected.len(), "{answer}");
        for (refusal, (want_code, want_field, _)) in refusals.iter().zip(&expected) {
            assert_eq!(refusal["code"], *want_code, "{refusal}");
            assert_eq!(refusal["field"], *want_field, "{refusal}");
            assert!(
                refusal["problem"].as_str().is_some_and(|s| !s.is_empty()),
                "{refusal}"
            );
            assert!(
                refusal["remedy"].as_str().is_some_and(|s| !s.is_empty()),
                "{refusal}"
            );
            assert!(
                refusal["section"].as_str().is_some_and(|s| !s.is_empty()),
                "{refusal}"
            );
        }
        assert_eq!(world.stdout(), "");
    }
}

//! Tests for the standalone `validate_record` and `open_standalone` bridge operations.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "integration test assertions"
)]

use parley_vous_core::bridge::Bridge;
use parley_vous_core::read::record_bytes;
use serde_json::{Value, json};

fn call_validate(req: &Value) -> Value {
    let bytes = Bridge::validate_record(req.to_string().as_bytes());
    serde_json::from_slice(&bytes).expect("validate_record returns valid JSON")
}

fn call_open(req: &Value) -> Value {
    let bytes = Bridge::open_standalone(req.to_string().as_bytes());
    serde_json::from_slice(&bytes).expect("open_standalone returns valid JSON")
}

fn end_record(run: &str, seq: u64, status: u64) -> Value {
    json!({
        "event": "end",
        "t": 1_700_000_000_000_u64,
        "seq": seq,
        "run": run,
        "producer": {
            "tool": "demo",
            "v": "1.0.0",
            "hostname": "host"
        },
        "status": status,
        "receipt": format!("/work/.parley-vous/receipts/{run}.jsonl"),
        "redacted": false,
        "_schema": { "id": "parley-vous.end", "version": "1.0.0" }
    })
}

#[test]
fn validate_has_reports_shipped_pairs_exactly() {
    let shipped = call_validate(&json!({
        "operation": "has",
        "id": "parley-vous.end",
        "version": "1.0.0"
    }));
    assert_eq!(shipped["outcome"]["code"], "read.validated");
    assert_eq!(shipped["has"], true);

    let wrong_version = call_validate(&json!({
        "operation": "has",
        "id": "parley-vous.end",
        "version": "9.9.9"
    }));
    assert_eq!(wrong_version["outcome"]["code"], "read.validated");
    assert_eq!(wrong_version["has"], false);
}

#[test]
fn validate_distinguishes_validated_invalid_partial_and_unvalidated() {
    let valid = call_validate(&json!({
        "operation": "validate",
        "recordJson": end_record("r1", 1, 0).to_string()
    }));
    assert_eq!(valid["outcome"]["code"], "read.validated");
    assert_eq!(valid["validation"]["state"], "validated");
    assert_eq!(
        valid["validation"]["schema"],
        json!({ "id": "parley-vous.end", "version": "1.0.0" })
    );

    let invalid = call_validate(&json!({
        "operation": "validate",
        "recordJson": json!({
            "event": "end",
            "t": 1,
            "seq": 1,
            "run": "r1",
            "_schema": { "id": "parley-vous.end", "version": "1.0.0" }
        }).to_string()
    }));
    assert_eq!(invalid["validation"]["state"], "invalid");
    assert!(
        invalid["validation"]["errors"]
            .as_array()
            .is_some_and(|e| !e.is_empty())
    );

    let partial = call_validate(&json!({
        "operation": "validate",
        "recordJson": json!({
            "event": "end",
            "t": 1,
            "seq": 1,
            "run": "r1",
            "producer": { "tool": "demo", "v": "1.0.0", "hostname": "host" },
            "_schema": { "id": "parley-vous.end", "version": "9.9.9" }
        }).to_string()
    }));
    assert_eq!(partial["validation"]["state"], "partial");
    assert_eq!(partial["validation"]["missing"], json!([]));

    let tool_owned = call_validate(&json!({
        "operation": "validate",
        "recordJson": json!({
            "event": "custom",
            "t": 1,
            "seq": 1,
            "run": "r1",
            "producer": { "tool": "demo", "v": "1.0.0", "hostname": "host" },
            "_schema": { "id": "demo.custom", "version": "1.0.0" }
        }).to_string()
    }));
    assert_eq!(tool_owned["validation"]["state"], "unvalidated");
    assert_eq!(tool_owned["validation"]["why"], "tool_owned");

    let no_ref = call_validate(&json!({
        "operation": "validate",
        "recordJson": json!({ "event": "raw", "t": 1, "seq": 1, "run": "r1" }).to_string()
    }));
    assert_eq!(no_ref["validation"]["state"], "unvalidated");
    assert_eq!(no_ref["validation"]["why"], "no_schema_ref");
}

#[test]
fn validate_enforces_envelope_bound_above_max_safe_integer() {
    let raw = r#"{"event":"custom","t":9007199254740992,"seq":1,"run":"r1","_schema":{"id":"demo.custom","version":"1.0.0"}}"#;
    let out = call_validate(&json!({
        "operation": "validate",
        "recordJson": raw
    }));
    assert_eq!(out["validation"]["state"], "invalid");
    assert_eq!(
        out["validation"]["errors"],
        json!(["/t must be <= 9007199254740991"])
    );
}

#[test]
fn validate_integer_places_identifies_integer_fields() {
    let rec = end_record("r1", 1, 0);
    let out = call_validate(&json!({
        "operation": "integer-places",
        "recordJson": rec.to_string(),
        "places": ["/seq", "/t", "/status", "/run", "/redacted", "/missing"]
    }));
    assert_eq!(out["outcome"]["code"], "read.validated");
    assert_eq!(out["integerPlaces"], json!(["/seq", "/t", "/status"]));

    let unknown = call_validate(&json!({
        "operation": "integer-places",
        "recordJson": json!({
            "event": "custom",
            "_schema": { "id": "demo.custom", "version": "1.0.0" },
            "seq": 1
        }).to_string(),
        "places": ["/seq"]
    }));
    assert_eq!(unknown["integerPlaces"], json!([]));
}

#[test]
fn validate_integer_places_includes_absent_integer_candidates() {
    let rec = json!({
        "event": "end",
        "t": 1_700_000_000_000_u64,
        "seq": 1,
        "run": "r1",
        "producer": {
            "tool": "demo",
            "v": "1.0.0",
            "hostname": "host"
        },
        "receipt": "/work/.parley-vous/receipts/r1.jsonl",
        "redacted": false,
        "_schema": { "id": "parley-vous.end", "version": "1.0.0" }
    });
    let out = call_validate(&json!({
        "operation": "integer-places",
        "recordJson": rec.to_string(),
        "places": ["/seq", "/t", "/status", "/run", "/redacted", "/missing"]
    }));
    assert_eq!(out["outcome"]["code"], "read.validated");
    assert_eq!(out["integerPlaces"], json!(["/seq", "/t", "/status"]));
}

#[test]
fn validate_integer_places_ignores_excessively_deep_pointer() {
    let rec = end_record("r1", 1, 0);
    let deep = "/a".repeat(parley_vous_core::read::READER_DEPTH_LIMIT + 1);
    let very_deep = "/a".repeat(5_000);
    let out = call_validate(&json!({
        "operation": "integer-places",
        "recordJson": rec.to_string(),
        "places": [deep, very_deep, "/seq", "/t", "/status"]
    }));
    assert_eq!(out["outcome"]["code"], "read.validated");
    assert_eq!(out["integerPlaces"], json!(["/seq", "/t", "/status"]));
}

#[test]
fn validate_refuses_invalid_operations_and_missing_fields() {
    let bad_op = call_validate(&json!({ "operation": "nope" }));
    assert_eq!(bad_op["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(bad_op["outcome"]["pointers"], json!(["/operation"]));

    let no_id = call_validate(&json!({ "operation": "has", "version": "1.0.0" }));
    assert_eq!(no_id["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(no_id["outcome"]["pointers"], json!(["/id"]));

    let dup_key = call_validate(&json!({
        "operation": "validate",
        "recordJson": r#"{"a":1,"a":2}"#
    }));
    assert_eq!(dup_key["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(dup_key["outcome"]["pointers"], json!(["/recordJson"]));

    let no_places = call_validate(&json!({
        "operation": "integer-places",
        "recordJson": end_record("r1", 1, 0).to_string()
    }));
    assert_eq!(no_places["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(no_places["outcome"]["pointers"], json!(["/places"]));
}

#[test]
fn open_one_and_in_order_resolve_records_missing_runs_and_sidecars() {
    let r1 = end_record("r1", 1, 0);
    let r2 = end_record("r1", 2, 0);
    let ptr = json!({
        "event": "sidecar",
        "t": 1_700_000_000_000_u64,
        "seq": 3,
        "run": "r1",
        "source": 4,
        "path": "sidecars/4.json",
        "bytes": 100,
        "sha256": "0".repeat(64),
        "_schema": { "id": "parley-vous.sidecar", "version": "1.0.0" }
    });
    let bundles = json!([{
        "run": "r1",
        "terminated": true,
        "status": 0,
        "redacted": false,
        "reuse": { "unavailable": true, "reasons": ["sidecar.missing"] },
        "records": [
            { "run": "r1", "seq": 1, "event": "end", "t": 1_700_000_000_000_u64, "record": r1 },
            { "run": "r1", "seq": 2, "event": "end", "t": 1_700_000_000_000_u64, "record": r2 },
            { "run": "r1", "seq": 3, "event": "sidecar", "t": 1_700_000_000_000_u64, "record": ptr }
        ],
        "sidecars": [{
            "source": 4,
            "seq": 3,
            "path": "sidecars/4.json",
            "resolved": null,
            "state": "missing",
            "declared": { "bytes": 100, "sha256": "0".repeat(64) },
            "matchesRecord": false,
            "disagrees": false
        }],
        "defects": []
    }]);

    let one = call_open(&json!({
        "operation": "open-one",
        "ids": [{ "run": "r1", "seq": 1 }],
        "bundlesJson": bundles.to_string()
    }));
    assert_eq!(one["outcome"]["code"], "read.opened");
    let one_arr: Value = serde_json::from_str(one["openedJson"].as_str().unwrap()).unwrap();
    assert_eq!(one_arr.as_array().unwrap().len(), 1);
    assert_eq!(one_arr[0]["outcome"], "opened");
    assert_eq!(one_arr[0]["record"], r1);
    assert_eq!(one_arr[0]["bundle"]["reuse"]["unavailable"], true);

    let many = call_open(&json!({
        "operation": "open-in-order",
        "ownRun": "self-run",
        "ids": [
            { "run": "r1", "seq": 1 },
            { "run": "r1", "seq": 4 },
            { "run": "r1", "seq": 99 },
            { "run": "missing-run", "seq": 0 },
            { "run": "self-run", "seq": 0 }
        ],
        "bundlesJson": bundles.to_string()
    }));
    let arr: Value = serde_json::from_str(many["openedJson"].as_str().unwrap()).unwrap();
    assert_eq!(arr[0]["outcome"], "opened");
    assert_eq!(arr[1]["outcome"], "sidecar_unavailable");
    assert_eq!(arr[1]["record"], ptr);
    assert_eq!(arr[2]["outcome"], "seq_not_found");
    assert_eq!(arr[3]["outcome"], "run_not_found");
    assert_eq!(arr[4]["outcome"], "run_not_found");
}

#[test]
fn open_apply_budget_is_inclusive_and_keeps_smaller_later_records() {
    let big = json!({
        "event": "result",
        "t": 1,
        "seq": 1,
        "run": "r1",
        "payload": "x".repeat(200),
        "_schema": { "id": "demo.result", "version": "1.0.0" }
    });
    let small = json!({
        "event": "result",
        "t": 2,
        "seq": 2,
        "run": "r1",
        "ok": true,
        "_schema": { "id": "demo.result", "version": "1.0.0" }
    });
    let small_cost = record_bytes(&parley_vous_core::read::LoadedRecord {
        run: String::from("r1"),
        seq: 2,
        event: Some(String::from("result")),
        t: Some(2),
        file: String::new(),
        line: 0,
        copies: 1,
        from_sidecar: false,
        restored_by: Vec::new(),
        projected: false,
        projected_by: Vec::new(),
        value: small.clone(),
        violations: Vec::new(),
        pair: parley_vous_core::read::PairStatus::NoSchemaRef,
        run_held_back: false,
        opener_only: false,
        validation: parley_vous_core::read::Validation::Unvalidated {
            schema: None,
            why: parley_vous_core::read::UnvalidatedWhy::NoSchemaRef,
        },
        copies_disagree: false,
    });
    let outcomes = json!([
        {
            "id": { "run": "r1", "seq": 1 },
            "outcome": "opened",
            "record": big,
            "bundle": { "terminated": true, "status": 0, "redacted": false, "reuse": { "unavailable": false, "reasons": [] } }
        },
        {
            "id": { "run": "r1", "seq": 2 },
            "outcome": "opened",
            "record": small
        },
        {
            "id": { "run": "r1", "seq": 3 },
            "outcome": "seq_not_found",
            "problem": "missing",
            "remedy": "check"
        }
    ]);

    let out = call_open(&json!({
        "operation": "apply-budget",
        "outcomesJson": outcomes.to_string(),
        "budgetBytes": small_cost
    }));
    assert_eq!(out["outcome"]["code"], "read.opened");
    let arr: Value = serde_json::from_str(out["openedJson"].as_str().unwrap()).unwrap();
    assert_eq!(arr[0]["outcome"], "over_budget");
    assert!(arr[0]["bytes"].as_u64().unwrap() > small_cost);
    assert!(arr[0].get("record").is_none());
    assert_eq!(arr[0]["bundle"]["terminated"], true);
    assert_eq!(arr[1]["outcome"], "opened");
    assert_eq!(arr[1]["record"], small);
    assert_eq!(arr[2]["outcome"], "seq_not_found");
}

#[test]
fn open_apply_budget_validates_outcomes_without_budget() {
    for bad in [
        json!([123]),
        json!([{ "id": { "run": "r1", "seq": 1 } }]),
        json!([{ "id": { "run": "r1", "seq": 1 }, "outcome": "opened", "record": "nope" }]),
        json!([{ "id": { "run": "r1", "seq": 1 }, "outcome": "opened", "held": 42 }]),
    ] {
        let out = call_open(&json!({
            "operation": "apply-budget",
            "outcomesJson": bad.to_string()
        }));
        assert_eq!(out["outcome"]["code"], "bridge.payload_invalid");
        assert_eq!(out["outcome"]["pointers"], json!(["/outcomesJson"]));
    }

    let valid = json!([{
        "id": { "run": "r1", "seq": 1 },
        "outcome": "opened",
        "record": end_record("r1", 1, 0)
    }]);
    let ok = call_open(&json!({
        "operation": "apply-budget",
        "outcomesJson": valid.to_string()
    }));
    assert_eq!(ok["outcome"]["code"], "read.opened");
    let arr: Value = serde_json::from_str(ok["openedJson"].as_str().unwrap()).unwrap();
    assert_eq!(arr, valid);
}

#[test]
fn open_refuses_invalid_operations_and_bad_inputs() {
    let bad_op = call_open(&json!({ "operation": "unknown" }));
    assert_eq!(bad_op["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(bad_op["outcome"]["pointers"], json!(["/operation"]));

    let bad_len = call_open(&json!({
        "operation": "open-one",
        "ids": [{ "run": "r1", "seq": 1 }, { "run": "r1", "seq": 2 }],
        "bundlesJson": "[]"
    }));
    assert_eq!(bad_len["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(bad_len["outcome"]["pointers"], json!(["/ids"]));

    let bad_bundles = call_open(&json!({
        "operation": "open-one",
        "ids": [{ "run": "r1", "seq": 1 }],
        "bundlesJson": "{not json}"
    }));
    assert_eq!(bad_bundles["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(bad_bundles["outcome"]["pointers"], json!(["/bundlesJson"]));

    let bad_outcomes = call_open(&json!({
        "operation": "apply-budget",
        "outcomesJson": "{}"
    }));
    assert_eq!(bad_outcomes["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(
        bad_outcomes["outcome"]["pointers"],
        json!(["/outcomesJson"])
    );
}

//! Tests for the standalone `canonical`, `compute_inv`, and `scrub` bridge operations.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "integration test assertions"
)]

use parley_vous_core::bridge::Bridge;
use parley_vous_core::digest::sha256_hex;
use serde_json::{Value, json};

fn call_canonical(req: &Value) -> Value {
    let bytes = Bridge::canonical(req.to_string().as_bytes());
    serde_json::from_slice(&bytes).expect("canonical returns valid JSON")
}

fn call_compute_inv(req: &Value) -> Value {
    let bytes = Bridge::compute_inv(req.to_string().as_bytes());
    serde_json::from_slice(&bytes).expect("compute_inv returns valid JSON")
}

fn call_scrub(req: &Value) -> Value {
    let bytes = Bridge::scrub(req.to_string().as_bytes());
    serde_json::from_slice(&bytes).expect("scrub returns valid JSON")
}

#[test]
fn canonical_sorts_utf16_keys_and_preserves_large_integers() {
    let raw = r#"{"z":1,"～":2,"𐀀":3,"10":4,"2":5,"":6,"nested":{"b":[9007199254740993,9007199254740992],"a":true}}"#;
    let out = call_canonical(&json!({ "valueJson": raw }));
    assert_eq!(out["outcome"]["code"], "inv.canonicalized");
    assert_eq!(
        out["text"].as_str().unwrap(),
        r#"{"":6,"10":4,"2":5,"nested":{"a":true,"b":[9007199254740993,9007199254740992]},"z":1,"𐀀":3,"～":2}"#
    );
}

#[test]
fn canonical_rejects_duplicate_keys_in_value_json() {
    let out = call_canonical(&json!({ "valueJson": r#"{"a":1,"a":2}"# }));
    assert_eq!(out["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(out["outcome"]["pointers"], json!(["/valueJson"]));
    assert!(out.get("text").is_none());
}

#[test]
fn compute_inv_matches_preimage_and_distinguishes_large_integers() {
    let digest = sha256_hex(b"hello");
    let req_a = format!(
        r#"{{"tool":"demo","v":"1.0.0","command":"run","resolved":{{"id":9007199254740992,"flag":true}},"inputs":[{{"path":"in.txt","role":"file","sha256":"{digest}"}}]}}"#
    );
    let req_b = format!(
        r#"{{"tool":"demo","v":"1.0.0","command":"run","resolved":{{"id":9007199254740993,"flag":true}},"inputs":[{{"path":"in.txt","role":"file","sha256":"{digest}"}}]}}"#
    );

    let out_a: Value = serde_json::from_slice(&Bridge::compute_inv(req_a.as_bytes())).unwrap();
    let out_b: Value = serde_json::from_slice(&Bridge::compute_inv(req_b.as_bytes())).unwrap();

    assert_eq!(out_a["outcome"]["code"], "inv.computed");
    assert_eq!(out_b["outcome"]["code"], "inv.computed");
    assert_ne!(out_a["inv"], out_b["inv"]);

    let expected_preimage = format!(
        r#"{{"command":"run","inputs":[{{"path":"in.txt","role":"file","sha256":"{digest}"}}],"resolved":{{"flag":true,"id":9007199254740992}},"tool":"demo","v":"1.0.0"}}"#
    );
    assert_eq!(out_a["inv"], sha256_hex(expected_preimage.as_bytes()));
    assert_eq!(
        out_a["inv"],
        "b13b38ad3cfe043d2e9fd8a63db4e8e5a0ee3e1eac3cabcf36bc1c60fb7e92e3"
    );
}

#[test]
fn compute_inv_returns_unavailable_when_any_input_lacks_sha256() {
    let out = call_compute_inv(&json!({
        "tool": "demo",
        "v": "1.0.0",
        "command": "run",
        "resolved": {},
        "inputs": [{ "path": "missing.txt", "error": "input.unreadable" }]
    }));
    assert_eq!(out["outcome"]["code"], "inv.unavailable");
    assert!(out.get("inv").is_none());
}

#[test]
fn compute_inv_redacts_secrets_in_resolved_and_inputs() {
    let digest = sha256_hex(b"data");
    let req_1 = json!({
        "tool": "demo",
        "v": "1.0.0",
        "command": "run",
        "resolved": { "token": "secret-one" },
        "inputs": [{ "path": "/tmp/secret-one/file", "sha256": digest }],
        "secretValues": ["secret-one"]
    });
    let req_2 = json!({
        "tool": "demo",
        "v": "1.0.0",
        "command": "run",
        "resolved": { "token": "secret-two" },
        "inputs": [{ "path": "/tmp/secret-two/file", "sha256": digest }],
        "secretValues": ["secret-two"]
    });
    let out_1 = call_compute_inv(&req_1);
    let out_2 = call_compute_inv(&req_2);
    assert_eq!(out_1["outcome"]["code"], "inv.computed");
    assert_eq!(out_1["inv"], out_2["inv"]);
}

#[test]
fn scrub_merges_overlapping_secrets_and_does_not_corrupt_marker() {
    let out = call_scrub(&json!({
        "valueJson": r#"{"msg":"xxfoobarbazyy","safe":"plain"}"#,
        "secretValues": ["foobar", "barbaz", "red"]
    }));
    assert_eq!(out["outcome"]["code"], "value.scrubbed");
    assert_eq!(out["found"], json!(["/msg"]));
    let parsed: Value = serde_json::from_str(out["valueJson"].as_str().unwrap()).unwrap();
    assert_eq!(parsed["msg"], "xx[redacted]yy");
    assert_eq!(parsed["safe"], "plain");
}

#[test]
fn scrub_handles_keys_vs_values_and_large_numeric_secrets() {
    let input =
        r#"{"secretKey":"hello","num":9007199254740993,"keepNum":42,"nested":{"flag":true}}"#;
    let tool_out = call_scrub(&json!({
        "valueJson": input,
        "secretValues": ["secretKey", "9007199254740993", "true"],
        "mode": "tool"
    }));
    assert_eq!(tool_out["outcome"]["code"], "value.scrubbed");
    let tool_val: Value = serde_json::from_str(tool_out["valueJson"].as_str().unwrap()).unwrap();
    assert_eq!(tool_val["[redacted]"], "hello");
    assert_eq!(tool_val["num"], "[redacted]");
    assert_eq!(tool_val["keepNum"], 42);
    assert_eq!(tool_val["nested"]["flag"], "[redacted]");

    let writer_out = call_scrub(&json!({
        "valueJson": input,
        "secretValues": ["secretKey", "9007199254740993", "true"],
        "mode": "writer"
    }));
    assert_eq!(writer_out["outcome"]["code"], "value.scrubbed");
    let writer_val: Value =
        serde_json::from_str(writer_out["valueJson"].as_str().unwrap()).unwrap();
    assert_eq!(writer_val["secretKey"], "hello");
    assert_eq!(writer_val["num"].to_string(), "9007199254740993");
    assert_eq!(writer_val["nested"]["flag"], true);
}

#[test]
fn scrub_preserves_envelope_and_skip_keys_for_declared_projection() {
    let record = json!({
        "event": "secret-event",
        "t": 1234,
        "seq": 5,
        "run": "run-secret-value",
        "tool": "secret-tool",
        "note": "contains secret-value and secret-tool",
        "_schema": { "id": "secret.schema", "version": "1.0.0" }
    });
    let out = call_scrub(&json!({
        "valueJson": record.to_string(),
        "secretValues": ["secret-event", "1234", "secret-value", "secret-tool", "secret.schema"],
        "skipKeys": ["tool", "v", "inv", "sha256", "name", "id", "version", "code"],
        "preserveEnvelope": true
    }));
    assert_eq!(out["outcome"]["code"], "value.scrubbed");
    let val: Value = serde_json::from_str(out["valueJson"].as_str().unwrap()).unwrap();
    assert_eq!(val["event"], "secret-event");
    assert_eq!(val["t"], 1234);
    assert_eq!(val["seq"], 5);
    assert_eq!(val["run"], "run-secret-value");
    assert_eq!(
        val["_schema"],
        json!({ "id": "secret.schema", "version": "1.0.0" })
    );
    assert_eq!(val["tool"], "secret-tool");
    assert_eq!(val["note"], "contains [redacted] and [redacted]");
    assert_eq!(out["found"], json!(["/note"]));
}

#[test]
fn scrub_rejects_invalid_mode_and_key_collisions() {
    let bad_mode = call_scrub(&json!({
        "valueJson": "{}",
        "secretValues": ["a"],
        "mode": "unknown"
    }));
    assert_eq!(bad_mode["outcome"]["code"], "bridge.payload_invalid");
    assert_eq!(bad_mode["outcome"]["pointers"], json!(["/mode"]));

    let collision = call_scrub(&json!({
        "valueJson": r#"{"secret1":1,"secret2":2}"#,
        "secretValues": ["secret1", "secret2"]
    }));
    assert_eq!(collision["outcome"]["code"], "write.invalid");
}

#[test]
fn scrub_refuses_pointers_that_carry_a_declared_secret() {
    let out = call_scrub(&json!({
        "valueJson": r#"{"note":"/note"}"#,
        "secretValues": ["/note"]
    }));
    assert_eq!(out["outcome"]["code"], "write.invalid");
    assert!(out.get("valueJson").is_none() || out["valueJson"].is_null());
    assert!(out.get("found").is_none() || out["found"].is_null());

    let split_secret = call_scrub(&json!({
        "valueJson": r#"{"note":"credential"}"#,
        "secretValues": ["/note", "credential"]
    }));
    assert_eq!(split_secret["outcome"]["code"], "write.invalid");
    assert!(split_secret.get("valueJson").is_none() || split_secret["valueJson"].is_null());
    assert!(split_secret.get("found").is_none() || split_secret["found"].is_null());
}

//! Reader-side legal-combinations checks for `parley-vous.lens` (issue #566, OG-46).

use parley_vous_core::read::{Validation, Validator};
use serde_json::{Value, json};

const OG09_LINES: &str = include_str!("../../../conformance/og/OG-09/validation-lines.jsonl");
const OG46_LINES: &str = include_str!("../../../conformance/og/OG-46/validation-lines.jsonl");

fn check_corpus(name: &str, text: &str) {
    let validator = Validator::shipped();
    let mut failures = Vec::new();
    for raw in text.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        let case: Value = match serde_json::from_str(raw) {
            Ok(v) => v,
            Err(e) => {
                failures.push(format!("{name}: invalid fixture JSON: {e}"));
                continue;
            }
        };
        let Some(id) = case.get("id").and_then(Value::as_str) else {
            failures.push(format!("{name}: missing fixture id"));
            continue;
        };
        let Some(expect) = case.get("expect").and_then(Value::as_str) else {
            failures.push(format!("{name}/{id}: missing fixture expect"));
            continue;
        };
        let Some(line) = case.get("line") else {
            failures.push(format!("{name}/{id}: missing fixture line"));
            continue;
        };
        let verdict = validator.validate(line);
        match (expect, &verdict) {
            ("valid", Validation::Validated { .. })
            | ("invalid" | "invalid_reader_check", Validation::Invalid { .. }) => {}
            _ => failures.push(format!("{name}/{id}: expected {expect}, got {verdict:?}")),
        }
    }
    assert!(
        failures.is_empty(),
        "corpus check failed ({} cases):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn og09_validation_lines_match_reader_verdicts() {
    check_corpus("OG-09", OG09_LINES);
}

#[test]
fn og46_validation_lines_match_reader_verdicts() {
    check_corpus("OG-46", OG46_LINES);
}

fn frozen_lens_1_0_0() -> Value {
    json!({
        "event": "lens",
        "t": 1_767_225_600_000_u64,
        "seq": 2,
        "run": "01M81NYC9E28S33150VJB09002",
        "query": { "run": "01M81NYC9E28S33150VJB09002", "seq": 1 },
        "asker": { "tool": "check", "cwd": "/work" },
        "view": "everything",
        "budget": { "records": 100 },
        "window": { "from": 0, "to": 1_767_312_000_000_u64 },
        "loss": { "bound": "none", "excluded": 0, "folded": 0 },
        "runs": [{
            "run": "01M81NYC9E28S33150VJB09001",
            "tool": "count",
            "v": "0.1.0",
            "argv": ["count", "files"],
            "resolved": { "command": "files" },
            "inv": "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
            "outcome": "succeeded"
        }],
        "records": [{ "run": "01M81NYC9E28S33150VJB09001", "seq": 2 }],
        "_schema": { "id": "parley-vous.lens", "version": "1.0.0" },
        "producer": { "tool": "parley-vous", "v": "0.4.0", "hostname": "localhost" }
    })
}

fn lens_2_0_0_with_runs(runs: &Value) -> Value {
    json!({
        "event": "lens",
        "t": 1_767_225_600_000_u64,
        "seq": 2,
        "run": "01M81NYC9E28S33150VJB09002",
        "query": { "run": "01M81NYC9E28S33150VJB09002", "seq": 1 },
        "asker": { "tool": "check" },
        "authority": {
            "policy": { "id": "local-user", "version": "1.0.0" },
            "disclosure": "authorized_scope",
            "narrowing": "none"
        },
        "evidence": {
            "identity": "unidentified",
            "stable": "unknown",
            "sources": [{ "key": "repository", "kind": "receipts", "location": "repository" }]
        },
        "coverage": {
            "scope": "window",
            "basis": "listing",
            "inventory": "established",
            "examined": "whole"
        },
        "validation": { "unvalidated": 0 },
        "view": "everything",
        "budget": { "records": 100 },
        "window": { "axis": "writer_t", "from": 0, "to": 1_767_312_000_000_u64 },
        "loss": { "bound": "none_in_scope", "by": [], "excluded": 0, "folded": 0 },
        "runs": runs,
        "records": [{ "run": "01M81NYC9E28S33150VJB09001", "seq": 2 }],
        "_schema": { "id": "parley-vous.lens", "version": "2.0.0" },
        "producer": { "tool": "parley-vous", "v": "0.4.0", "hostname": "localhost" }
    })
}

#[test]
#[ignore = "RED: #812 frozen lens@1.0.0 bare inv must validate"]
fn frozen_lens_1_0_0_with_bare_inv_validates() {
    let validator = Validator::shipped();
    let verdict = validator.validate(&frozen_lens_1_0_0());
    assert!(
        matches!(
            &verdict,
            Validation::Validated { schema }
                if schema.id == "parley-vous.lens" && schema.version == "1.0.0"
        ),
        "expected frozen parley-vous.lens@1.0.0 with bare runs[].inv to validate, got {verdict:?}"
    );
}

#[test]
#[ignore = "RED: #812 frozen lens@1.0.0 must skip 2.0.0 check_lens_rules"]
fn frozen_lens_1_0_0_does_not_apply_2_0_0_lens_rules() {
    let validator = Validator::shipped();
    let mut record = frozen_lens_1_0_0();
    if let Some(root) = record.as_object_mut() {
        root.insert(
            String::from("loss"),
            json!({ "bound": "count-only", "excluded": 1, "folded": 0 }),
        );
        root.insert(
            String::from("coverage"),
            json!({ "inventory": "unknown", "examined": "unknown" }),
        );
        root.insert(
            String::from("runs"),
            json!([{
                "run": "01M81NYC9E28S33150VJB09001",
                "inv": "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
                "outcome": "succeeded",
                "reported": { "terminal": "end" },
                "assessment": { "status": "not_assessed", "support": [] }
            }]),
        );
    }
    let verdict = validator.validate(&record);
    assert!(
        matches!(
            &verdict,
            Validation::Validated { schema }
                if schema.id == "parley-vous.lens" && schema.version == "1.0.0"
        ),
        "expected open parley-vous.lens@1.0.0 to skip 2.0.0 check_lens_rules, got {verdict:?}"
    );
}

#[test]
fn lens_2_0_0_still_rejects_unpaired_inv_and_inv_derivation() {
    let validator = Validator::shipped();

    let bare_inv = lens_2_0_0_with_runs(&json!([{
        "run": "01M81NYC9E28S33150VJB09001",
        "inv": "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
        "reported": { "terminal": "end", "code": 0, "source": { "run": "01M81NYC9E28S33150VJB09001", "seq": 2 } },
        "assessment": { "status": "succeeded" }
    }]));
    let verdict = validator.validate(&bare_inv);
    assert!(
        matches!(
            &verdict,
            Validation::Invalid { errors, .. }
                if errors.iter().any(|e| e == "/runs/0/inv_derivation is required when inv is present")
        ),
        "expected lens@2.0.0 bare inv rejection, got {verdict:?}"
    );

    let bare_deriv = lens_2_0_0_with_runs(&json!([{
        "run": "01M81NYC9E28S33150VJB09001",
        "inv_derivation": "core/1",
        "reported": { "terminal": "end", "code": 0, "source": { "run": "01M81NYC9E28S33150VJB09001", "seq": 2 } },
        "assessment": { "status": "succeeded" }
    }]));
    let verdict = validator.validate(&bare_deriv);
    assert!(
        matches!(
            &verdict,
            Validation::Invalid { errors, .. }
                if errors.iter().any(|e| e == "/runs/0/inv_derivation is invalid without inv")
        ),
        "expected lens@2.0.0 bare inv_derivation rejection, got {verdict:?}"
    );

    let paired = lens_2_0_0_with_runs(&json!([{
        "run": "01M81NYC9E28S33150VJB09001",
        "inv": "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
        "inv_derivation": "core/1",
        "reported": { "terminal": "end", "code": 0, "source": { "run": "01M81NYC9E28S33150VJB09001", "seq": 2 } },
        "assessment": { "status": "succeeded" }
    }]));
    let verdict = validator.validate(&paired);
    assert!(
        matches!(
            &verdict,
            Validation::Validated { schema }
                if schema.id == "parley-vous.lens" && schema.version == "2.0.0"
        ),
        "expected lens@2.0.0 paired inv/inv_derivation to validate, got {verdict:?}"
    );
}

#[test]
fn frozen_cache_hit_1_0_0_with_bare_inv_validates() {
    let validator = Validator::shipped();
    let record = json!({
        "event": "cache.hit",
        "t": 1_767_225_600_000_u64,
        "seq": 2,
        "run": "01M81NYC9E28S33150VJB09002",
        "inv": "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
        "served_run": "01M81NYC9E28S33150VJB09001",
        "receipt": "/work/.parley-vous/receipts/01M81NYC9E28S33150VJB09001.jsonl",
        "_schema": { "id": "parley-vous.cache.hit", "version": "1.0.0" },
        "producer": { "tool": "parley-vous", "v": "0.4.0", "hostname": "localhost" }
    });
    let verdict = validator.validate(&record);
    assert!(
        matches!(
            &verdict,
            Validation::Validated { schema }
                if schema.id == "parley-vous.cache.hit" && schema.version == "1.0.0"
        ),
        "expected frozen cache.hit@1.0.0 with bare inv to validate, got {verdict:?}"
    );
}

#[test]
fn table_5_1_0_0_carriers_still_enforce_invocation_pair() {
    let validator = Validator::shipped();
    let carriers = [
        json!({
            "event": "run",
            "t": 1_767_225_600_000_u64,
            "seq": 0,
            "tool": "t",
            "v": "0.1.0",
            "run": "01M81NYC9E28S33150VJB09001",
            "paths": { "receipt": "/work/r.jsonl" },
            "_schema": { "id": "parley-vous.run.bootstrap", "version": "1.0.0" },
            "producer": { "tool": "t", "v": "0.1.0", "hostname": "h" }
        }),
        json!({
            "event": "receipt.head",
            "t": 1_767_225_600_000_u64,
            "seq": 1,
            "run": "01M81NYC9E28S33150VJB09001",
            "tool": "t",
            "v": "0.1.0",
            "argv": ["t"],
            "resolved": {},
            "inputs": [],
            "_schema": { "id": "parley-vous.receipt.head", "version": "1.0.0" },
            "producer": { "tool": "t", "v": "0.1.0", "hostname": "h" }
        }),
        json!({
            "event": "receipt.inputs",
            "t": 1_767_225_600_000_u64,
            "seq": 2,
            "run": "01M81NYC9E28S33150VJB09001",
            "inputs": [],
            "_schema": { "id": "parley-vous.receipt.inputs", "version": "1.0.0" },
            "producer": { "tool": "t", "v": "0.1.0", "hostname": "h" }
        }),
    ];

    for base in carriers {
        let mut bare_inv = base.clone();
        if let Some(obj) = bare_inv.as_object_mut() {
            obj.insert(String::from("inv"), json!("a".repeat(64)));
        }
        assert!(
            matches!(validator.validate(&bare_inv), Validation::Invalid { .. }),
            "expected bare inv rejection for {bare_inv}"
        );

        let mut bare_deriv = base.clone();
        if let Some(obj) = bare_deriv.as_object_mut() {
            obj.insert(String::from("inv_derivation"), json!("core/1"));
        }
        assert!(
            matches!(validator.validate(&bare_deriv), Validation::Invalid { .. }),
            "expected bare inv_derivation rejection for {bare_deriv}"
        );

        let mut paired = base;
        if let Some(obj) = paired.as_object_mut() {
            obj.insert(String::from("inv"), json!("a".repeat(64)));
            obj.insert(String::from("inv_derivation"), json!("core/1"));
        }
        assert!(
            matches!(validator.validate(&paired), Validation::Validated { .. }),
            "expected paired inv/inv_derivation to validate for {paired}"
        );
    }
}

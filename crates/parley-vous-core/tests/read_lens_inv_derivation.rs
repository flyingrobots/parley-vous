//! Regression tests for flyingrobots/parley-vous#813:
//! 1. `RunSection.inv_derivation` is schema-declared and strictly validated on `parley-vous.lens@2.0.0`.
//! 2. `lens.rs::section_of` uses `fold::invocation_pair_state` so bare-`inv` or conflicting-carrier
//!    bundles never emit self-invalidating `parley-vous.lens@2.0.0` lines.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use std::collections::BTreeSet;

use parley_vous_core::messages::DroppedField;
use parley_vous_core::read::{
    DigestSpec, LineEnvelope, LoadedRecord, Outcome, QueryId, Validation, Validator, View,
    digest_for, lens_line, plan_query, rank_records, run_section,
};
use read_query_common::{DAY, T0, World, budgeted, end, head, run_id, step};
use serde_json::{Value, json};

const PAST: (u64, u64) = (0, T0 + DAY);

/// Minimal valid `parley-vous.lens@2.0.0` carrying one `RunSection` with the given `inv` and
/// `inv_derivation` values. Oracle: RFC 0001 Table 5 & `spec/parley-vous.graphql` (`RunSection`).
fn lens_with_run_inv(inv: Option<Value>, inv_derivation: Option<Value>) -> Value {
    let mut section = json!({
        "run": "01M81NYC9E28S33150VJB09001",
        "reported": {
            "terminal": "end",
            "code": 0,
            "source": {"run": "01M81NYC9E28S33150VJB09001", "seq": 2}
        },
        "assessment": {"status": "succeeded"}
    });
    if let Some(v) = inv {
        section["inv"] = v;
    }
    if let Some(v) = inv_derivation {
        section["inv_derivation"] = v;
    }
    json!({
        "event": "lens",
        "t": 1_767_225_600_000_i64,
        "seq": 2,
        "run": "01M81NYC9E28S33150VJB09002",
        "producer": {"tool": "parley-vous", "v": "0.4.0", "hostname": "localhost"},
        "query": {"run": "01M81NYC9E28S33150VJB09002", "seq": 1},
        "asker": {"tool": "check"},
        "authority": {
            "policy": {"id": "local-user", "version": "1.0.0"},
            "disclosure": "authorized_scope",
            "narrowing": "none"
        },
        "evidence": {
            "identity": "unidentified",
            "stable": "unknown",
            "sources": [{"key": "repository", "kind": "receipts", "location": "repository"}]
        },
        "coverage": {
            "scope": "window",
            "basis": "listing",
            "inventory": "established",
            "examined": "whole"
        },
        "validation": {"unvalidated": 0},
        "view": "everything",
        "budget": {"records": 100},
        "window": {"axis": "writer_t", "from": 0, "to": 1_767_312_000_000_i64},
        "loss": {"bound": "none_in_scope", "by": [], "excluded": 0, "folded": 0},
        "runs": [section],
        "records": [],
        "_schema": {"id": "parley-vous.lens", "version": "2.0.0"}
    })
}

fn digest_and_render(w: &World) -> Value {
    let records: Vec<LoadedRecord> = w
        .load()
        .bundles
        .into_iter()
        .flat_map(|b| b.records)
        .collect();
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let ranking = rank_records(View::Everything, &refs);
    let ranked = ranking.records();
    let query = plan_query(&budgeted("everything", PAST, 100, None, None)).unwrap();
    let answers = QueryId {
        run: run_id(99),
        seq: 1,
    };
    let envelope = LineEnvelope {
        run: run_id(99),
        seq: 2,
        t: T0 + DAY,
    };
    let spec = DigestSpec {
        query: &query,
        answers: &answers,
        session: None,
        envelope: &envelope,
        unread: false,
    };
    let digested = digest_for(&spec, &ranked, Some(&ranking.outcomes), &BTreeSet::new()).unwrap();
    serde_json::from_str(lens_line(&digested.lens).unwrap().trim_end()).unwrap()
}

#[test]
fn lens_rejects_malformed_run_section_inv_derivation_values() {
    let validator = Validator::shipped();
    // Valid baseline must pass.
    let valid = lens_with_run_inv(Some(json!("sha256:aa")), Some(json!("core/1")));
    assert!(
        matches!(validator.validate(&valid), Validation::Validated { .. }),
        "valid (inv, inv_derivation) pair must validate, got {:?}",
        validator.validate(&valid)
    );

    // Every malformed inv_derivation value must be rejected by the schema.
    for (label, bad) in [
        ("empty string", json!("")),
        ("null", Value::Null),
        ("integer", json!(42)),
        ("object", json!({})),
    ] {
        let record = lens_with_run_inv(Some(json!("sha256:aa")), Some(bad));
        let verdict = validator.validate(&record);
        assert!(
            matches!(verdict, Validation::Invalid { .. }),
            "lens@2.0.0 with runs[0].inv_derivation = {label} must be Invalid, got {verdict:?}"
        );
    }
}

#[test]
fn section_of_bare_inv_head_does_not_emit_self_invalidating_lens() {
    let mut w = World::new();
    let run = run_id(1);
    let mut bare_head = head(&run, 1, T0);
    bare_head["inv"] = json!("sha256:bare-v040");
    w.receipt(
        &run,
        &[bare_head, step(&run, 2, T0 + 1), end(&run, 3, T0 + 2, 0)],
    );

    let line = digest_and_render(&w);
    let section = &line["runs"][0];
    assert!(
        section.get("inv").is_none(),
        "bare-inv head must not emit RunSection.inv: {section}"
    );
    assert!(
        section.get("inv_derivation").is_none(),
        "bare-inv head must not emit RunSection.inv_derivation: {section}"
    );
    let verdict = Validator::shipped().validate(&line);
    assert!(
        matches!(verdict, Validation::Validated { .. }),
        "emitted lens over bare-inv head must validate, got {verdict:?}"
    );
}

#[test]
fn section_of_conflicting_head_and_inputs_carriers_omits_inv_pair_and_validates() {
    for (label, inputs_inv, inputs_derivation) in [
        ("conflicting inv_derivation", "sha256:aa", "ts/1"),
        ("conflicting inv", "sha256:bb", "core/1"),
    ] {
        let mut w = World::new();
        let run = run_id(2);
        let mut h = head(&run, 1, T0);
        h["inv"] = json!("sha256:aa");
        h["inv_derivation"] = json!("core/1");
        let inputs = json!({
            "event": "receipt.inputs",
            "t": T0 + 1,
            "seq": 2,
            "run": run,
            "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
            "inputs": [],
            "inv": inputs_inv,
            "inv_derivation": inputs_derivation,
            "_schema": {"id": "parley-vous.receipt.inputs", "version": "1.0.0"}
        });
        w.receipt(&run, &[h, inputs, end(&run, 3, T0 + 2, 0)]);

        let line = digest_and_render(&w);
        let section = &line["runs"][0];
        assert!(
            section.get("inv").is_none(),
            "{label}: conflicting carriers must not emit RunSection.inv: {section}"
        );
        assert!(
            section.get("inv_derivation").is_none(),
            "{label}: conflicting carriers must not emit RunSection.inv_derivation: {section}"
        );
        let verdict = Validator::shipped().validate(&line);
        assert!(
            matches!(verdict, Validation::Validated { .. }),
            "{label}: emitted lens over conflicting carriers must validate, got {verdict:?}"
        );
    }
}

#[test]
fn section_of_malformed_inv_derivation_on_head_omits_inv_pair_and_validates() {
    for (label, bad_derivation) in [
        ("empty string", json!("")),
        ("null", Value::Null),
        ("integer", json!(42)),
    ] {
        let mut w = World::new();
        let run = run_id(3);
        let mut h = head(&run, 1, T0);
        h["inv"] = json!("sha256:aa");
        h["inv_derivation"] = bad_derivation;
        w.receipt(&run, &[h, end(&run, 2, T0 + 1, 0)]);

        let line = digest_and_render(&w);
        let section = &line["runs"][0];
        assert!(
            section.get("inv").is_none(),
            "{label}: malformed head inv_derivation must not emit RunSection.inv: {section}"
        );
        assert!(
            section.get("inv_derivation").is_none(),
            "{label}: malformed head inv_derivation must not emit RunSection.inv_derivation: {section}"
        );
        let verdict = Validator::shipped().validate(&line);
        assert!(
            matches!(verdict, Validation::Validated { .. }),
            "{label}: emitted lens must validate, got {verdict:?}"
        );
    }
}

#[test]
fn dropping_inv_for_section_size_drops_inv_derivation_together() {
    let mut w = World::new();
    let run = run_id(4);
    let mut h = head(&run, 1, T0);
    h["inv"] = json!("i".repeat(1000));
    h["inv_derivation"] = json!("core/1");
    w.receipt(&run, &[h, end(&run, 2, T0 + 1, 0)]);

    let load = w.load();
    let own: Vec<&LoadedRecord> = load.bundles[0].records.iter().collect();
    let section = run_section(&run, &own, Some(Outcome::Succeeded), None).unwrap();
    assert!(
        section
            .dropped
            .as_deref()
            .is_some_and(|d| d.contains(&DroppedField::Inv)),
        "oversized inv must be dropped: {section:?}"
    );
    assert_eq!(section.inv, None);
    assert_eq!(section.inv_derivation, None);
    let serialized = serde_json::to_value(&section).unwrap();
    assert!(serialized.get("inv").is_none());
    assert!(serialized.get("inv_derivation").is_none());

    let line = digest_and_render(&w);
    let verdict = Validator::shipped().validate(&line);
    assert!(
        matches!(verdict, Validation::Validated { .. }),
        "emitted lens after dropping inv must validate, got {verdict:?}"
    );
}

#[test]
fn section_of_established_pair_populates_typed_inv_derivation_not_extra() {
    let mut w = World::new();
    let run = run_id(5);
    let mut h = head(&run, 1, T0);
    h["inv"] = json!("sha256:established");
    h["inv_derivation"] = json!("core/1");
    w.receipt(&run, &[h, end(&run, 2, T0 + 1, 0)]);

    let load = w.load();
    let own: Vec<&LoadedRecord> = load.bundles[0].records.iter().collect();
    let section = run_section(&run, &own, Some(Outcome::Succeeded), None).unwrap();
    assert_eq!(section.inv.as_deref(), Some("sha256:established"));
    assert_eq!(section.inv_derivation.as_deref(), Some("core/1"));
    assert!(
        section.extra.is_empty(),
        "inv_derivation must live on typed RunSection.inv_derivation, not extra: {:?}",
        section.extra
    );

    let line = digest_and_render(&w);
    assert_eq!(line["runs"][0]["inv"], json!("sha256:established"));
    assert_eq!(line["runs"][0]["inv_derivation"], json!("core/1"));
    let verdict = Validator::shipped().validate(&line);
    assert!(
        matches!(verdict, Validation::Validated { .. }),
        "emitted lens with established pair must validate, got {verdict:?}"
    );
}

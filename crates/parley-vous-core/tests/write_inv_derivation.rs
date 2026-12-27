//! The core writer names its `inv` derivation, refuses `inv` for an unbound input or an
//! uncommittable secret, and carries input-footprint completeness testimony
//! (`flyingrobots/parley-vous#586`, RFC 0001 task T8d, case OG-04).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::messages::HeadEffects;
use parley_vous_core::port::{
    Access, Filesystem, MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    CompletenessClaim, DeclaredInput, DeclaredSecrets, HeadInput, INV_DERIVATION, InputDecl,
    Inputs, Question, Route, Run, Scrub, SecretSet, StartConfig, build_head, collect_secret_values,
    reserve_run,
};
use serde_json::{Map, Value, json};

const OG04: &str = include_str!("../../../conformance/og/OG-04/scenarios.jsonl");

struct World {
    fs: MemoryFilesystem,
    env: MemoryEnvironment,
    clock: MemoryClock,
    streams: MemoryStreams,
}

fn world() -> World {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    fs.create_new("/work/data.txt", b"hello\n", Access::Default)
        .unwrap();
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    World {
        fs,
        env,
        clock: MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
        streams: MemoryStreams::new(),
    }
}

fn run_with(
    w: &mut World,
    inv: Option<&str>,
    head_claim: Option<CompletenessClaim>,
    inputs_claim: Option<CompletenessClaim>,
    settled: &parley_vous_core::write::Settled,
) -> (Value, Value, Value) {
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv,
        dry_run: false,
        secrets: SecretSet::none(),
        early_failure: None,
    };
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(42),
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    let began = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &cfg)
        .unwrap();
    let bootstrap: Value = serde_json::from_str(
        String::from_utf8(w.streams.written(StreamName::Stdout).to_vec())
            .unwrap()
            .trim(),
    )
    .unwrap();

    let mut run = Run::new(began);
    let argv = vec!["count".to_owned(), "data.txt".to_owned()];
    let declared = DeclaredSecrets::classify(core::iter::empty::<&str>());
    let supplied = collect_secret_values(&argv, &declared, &w.env).unwrap();
    let resolved = json!({"command": "count", "file": "data.txt"})
        .as_object()
        .unwrap()
        .clone();
    let mut head = build_head(
        &HeadInput {
            tool: "count",
            version: "0.1.0",
            inv,
            session: None,
            argv: &argv,
            resolved: &resolved,
            inputs: &[InputDecl {
                path: "data.txt",
                role: Some("file"),
                sha256: None,
            }],
            effects: HeadEffects {
                reads: Some(vec!["<cwd>/**".into()]),
                writes: Some(vec![]),
                network: Some(false),
                idempotent: Some(true),
                extra: Map::new(),
            },
            dry_run: false,
        },
        &declared,
        &supplied,
    )
    .unwrap();
    if let Some(claim) = head_claim {
        head = head.with_inputs_complete(claim);
    }
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();

    let record = settled.record_with_complete(inputs_claim).unwrap();
    run.emit(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Route::Receipt,
        &record,
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();

    let text = String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap();
    let lines: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let head_line = lines
        .iter()
        .find(|v| v["event"] == "receipt.head")
        .unwrap()
        .clone();
    let inputs_line = lines
        .iter()
        .find(|v| v["event"] == "receipt.inputs")
        .unwrap()
        .clone();
    (bootstrap, head_line, inputs_line)
}

fn scenarios() -> Vec<Value> {
    OG04.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn claim_from_json(value: &Value) -> Option<CompletenessClaim> {
    match value.as_str() {
        Some("claimed_complete") => Some(CompletenessClaim::ClaimedComplete),
        Some("known_partial") => Some(CompletenessClaim::KnownPartial),
        Some("unknown") => Some(CompletenessClaim::Unknown),
        None => None,
        Some(other) => panic!("unexpected claim value in OG-04: {other}"),
    }
}

#[test]
fn og04_all_bound_inputs_emit_matching_inv_and_derivation_on_every_carrier() {
    let scenario = scenarios()
        .into_iter()
        .find(|s| s["name"] == "bound-inputs-agree-across-carriers")
        .unwrap();
    let expected_derivation = scenario["expected"]["inv_derivation"].as_str().unwrap();
    assert_eq!(INV_DERIVATION, expected_derivation);

    let mut w = world();
    let resolved = json!({"command": "count", "file": "data.txt"})
        .as_object()
        .unwrap()
        .clone();
    let question = Question {
        tool: "count",
        version: "0.1.0",
        command: "count",
        resolved: &resolved,
    };
    let mut inputs = Inputs::new(
        "/work",
        vec![DeclaredInput {
            path: "data.txt".to_owned(),
            role: Some("file".to_owned()),
            exclude: vec![],
            digest_at_end: false,
        }],
        SecretSet::none(),
    )
    .unwrap();
    let _ = inputs.read_input(&w.fs, "data.txt").unwrap();
    let settled = inputs.settle(&mut w.fs, &question).unwrap().unwrap();
    let inv = settled.inv().expect("bound input must produce inv");

    let (bootstrap, head, receipt_inputs) = run_with(&mut w, Some(inv), None, None, &settled);
    for (label, line) in [
        ("run", &bootstrap),
        ("receipt.head", &head),
        ("receipt.inputs", &receipt_inputs),
    ] {
        assert_eq!(line["inv"].as_str(), Some(inv), "{label} inv must match");
        assert_eq!(
            line["inv_derivation"].as_str(),
            Some(expected_derivation),
            "{label} inv_derivation must match"
        );
    }
}

#[test]
fn og04_unbound_input_refuses_inv_and_derivation() {
    let mut w = world();
    let resolved = json!({"command": "count", "file": "data.txt"})
        .as_object()
        .unwrap()
        .clone();
    let question = Question {
        tool: "count",
        version: "0.1.0",
        command: "count",
        resolved: &resolved,
    };
    let mut inputs = Inputs::new(
        "/work",
        vec![DeclaredInput {
            path: "data.txt".to_owned(),
            role: Some("file".to_owned()),
            exclude: vec![],
            digest_at_end: false,
        }],
        SecretSet::none(),
    )
    .unwrap();
    // Even if bytes were read first, telling the writer the input is unbound clears the digest
    // and refuses inv.
    let _ = inputs.read_input(&w.fs, "data.txt").unwrap();
    inputs.unbound("data.txt").unwrap();
    let settled = inputs.settle(&mut w.fs, &question).unwrap().unwrap();
    assert_eq!(settled.inv(), None);

    let (bootstrap, head, receipt_inputs) = run_with(&mut w, settled.inv(), None, None, &settled);
    for (label, line) in [
        ("run", &bootstrap),
        ("receipt.head", &head),
        ("receipt.inputs", &receipt_inputs),
    ] {
        assert!(line.get("inv").is_none(), "{label} must omit inv");
        assert!(
            line.get("inv_derivation").is_none(),
            "{label} must omit inv_derivation when inv is absent"
        );
    }
    let desc = &receipt_inputs["inputs"][0];
    assert!(
        desc.get("sha256").is_none(),
        "unbound input must have no sha256"
    );
    assert!(
        desc.get("error").is_some(),
        "unbound input must carry an error code"
    );
}

#[test]
fn og04_uncommittable_secret_refuses_inv_and_derivation() {
    let mut w = world();
    let resolved = json!({"command": "count", "file": "data.txt"})
        .as_object()
        .unwrap()
        .clone();
    let question = Question {
        tool: "count",
        version: "0.1.0",
        command: "count",
        resolved: &resolved,
    };
    let mut inputs = Inputs::new(
        "/work",
        vec![DeclaredInput {
            path: "data.txt".to_owned(),
            role: Some("file".to_owned()),
            exclude: vec![],
            digest_at_end: false,
        }],
        SecretSet::none(),
    )
    .unwrap();
    let _ = inputs.read_input(&w.fs, "data.txt").unwrap();
    inputs.uncommittable_secret();
    let settled = inputs.settle(&mut w.fs, &question).unwrap().unwrap();
    assert_eq!(settled.inv(), None);

    let (bootstrap, head, receipt_inputs) = run_with(&mut w, settled.inv(), None, None, &settled);
    for (label, line) in [
        ("run", &bootstrap),
        ("receipt.head", &head),
        ("receipt.inputs", &receipt_inputs),
    ] {
        assert!(line.get("inv").is_none(), "{label} must omit inv");
        assert!(
            line.get("inv_derivation").is_none(),
            "{label} must omit inv_derivation when inv is absent"
        );
    }
}

#[test]
fn og04_input_completeness_claims_follow_scenarios() {
    let claim_scenarios: Vec<Value> = scenarios()
        .into_iter()
        .filter(|s| s.get("claim").is_some())
        .collect();
    assert_eq!(claim_scenarios.len(), 4);

    for scenario in claim_scenarios {
        let name = scenario["name"].as_str().unwrap();
        let claim = claim_from_json(&scenario["claim"]);
        let mut w = world();
        let resolved = json!({"command": "count", "file": "data.txt"})
            .as_object()
            .unwrap()
            .clone();
        let question = Question {
            tool: "count",
            version: "0.1.0",
            command: "count",
            resolved: &resolved,
        };
        let mut inputs = Inputs::new(
            "/work",
            vec![DeclaredInput {
                path: "data.txt".to_owned(),
                role: Some("file".to_owned()),
                exclude: vec![],
                digest_at_end: false,
            }],
            SecretSet::none(),
        )
        .unwrap();
        let _ = inputs.read_input(&w.fs, "data.txt").unwrap();
        let settled = inputs.settle(&mut w.fs, &question).unwrap().unwrap();

        let (_bootstrap, head, receipt_inputs) =
            run_with(&mut w, settled.inv(), claim, claim, &settled);
        let expected_head = scenario["expected"]["head_inputs_complete"].as_str();
        let expected_inputs = scenario["expected"]["inputs_complete"].as_str();

        assert_eq!(
            head.get("inputs_complete").and_then(Value::as_str),
            expected_head,
            "{name}: head inputs_complete"
        );
        if expected_head.is_none() {
            assert!(
                head.get("inputs_complete").is_none(),
                "{name}: head inputs_complete must be omitted, never null"
            );
        }

        assert_eq!(
            receipt_inputs.get("complete").and_then(Value::as_str),
            expected_inputs,
            "{name}: receipt.inputs complete"
        );
        if expected_inputs.is_none() {
            assert!(
                receipt_inputs.get("complete").is_none(),
                "{name}: receipt.inputs complete must be omitted, never null"
            );
        }

        for desc in receipt_inputs["inputs"].as_array().unwrap() {
            assert!(
                desc.get("complete").is_none() && desc.get("inputs_complete").is_none(),
                "{name}: no input descriptor may carry completeness"
            );
        }
    }
}

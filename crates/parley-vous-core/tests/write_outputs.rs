//! The core writer records outputs under run-unique slots (`flyingrobots/parley-vous#571`).
//!
//! Fixtures are the hand-written scenarios under `conformance/og/OG-05`, `OG-18`, `OG-33` and
//! `OG-50`. The 2026-12-10 ruling is the completeness oracle.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::port::{Access, Filesystem, MonotonicNanos, UnixMillis, UnixNanos};
use parley_vous_core::write::{
    CompletenessClaim, DeclaredSecrets, HeadInput, ObservedOutput, OutputEffect, Run, SecretSet,
    StartConfig, build_head, collect_secret_values, reserve_run,
};
use serde_json::{Map, Value, json};

const OG05: &str = include_str!("../../../conformance/og/OG-05/scenarios.jsonl");
const OG18: &str = include_str!("../../../conformance/og/OG-18/scenarios.jsonl");
const OG33: &str = include_str!("../../../conformance/og/OG-33/scenarios.jsonl");
const OG50: &str = include_str!("../../../conformance/og/OG-50/scenarios.jsonl");

struct World {
    fs: MemoryFilesystem,
    env: MemoryEnvironment,
    clock: MemoryClock,
    streams: MemoryStreams,
}

fn world() -> World {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    World {
        fs,
        env,
        clock: MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
        streams: MemoryStreams::new(),
    }
}

fn started(w: &mut World) -> Run {
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::none(),
        early_failure: None,
    };
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(11),
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    let began = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &cfg)
        .unwrap();
    let mut run = Run::new(began);
    let argv = vec!["count".to_owned()];
    let declared = DeclaredSecrets::classify(core::iter::empty::<&str>());
    let supplied = collect_secret_values(&argv, &declared, &w.env).unwrap();
    let resolved = json!({"command": "count"}).as_object().unwrap().clone();
    let head = build_head(
        &HeadInput {
            tool: "count",
            version: "0.1.0",
            inv: None,
            session: None,
            argv: &argv,
            resolved: &resolved,
            inputs: &[],
            effects: parley_vous_core::messages::HeadEffects {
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
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    run
}

fn receipt(w: &World, run: &Run) -> Vec<Value> {
    let text = String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap();
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn outputs_records(lines: &[Value]) -> Vec<&Value> {
    lines
        .iter()
        .filter(|l| l["event"] == "receipt.outputs")
        .collect()
}

fn parse_claim(value: Option<&Value>) -> Option<CompletenessClaim> {
    match value.and_then(Value::as_str) {
        Some("claimed_complete") => Some(CompletenessClaim::ClaimedComplete),
        Some("known_partial") => Some(CompletenessClaim::KnownPartial),
        Some("unknown") => Some(CompletenessClaim::Unknown),
        Some(other) => panic!("unknown complete value in fixture: {other}"),
        None => None,
    }
}

fn observed(step: &Value) -> ObservedOutput {
    let path = step["path"].as_str().unwrap().to_owned();
    let effect = match step["effect"].as_str().unwrap() {
        "produce" => OutputEffect::Produce {
            bytes: step["bytes"].as_str().unwrap().as_bytes().to_vec(),
        },
        "modify" => OutputEffect::Modify {
            bytes: step["bytes"].as_str().unwrap().as_bytes().to_vec(),
        },
        "delete" => OutputEffect::Delete,
        other => panic!("unknown effect {other}"),
    };
    ObservedOutput { path, effect }
}

fn member(records: &[&Value], path: &str) -> Value {
    match path {
        "receipt.outputs.count" => json!(records.len()),
        "stated_no_writes" => json!(records.iter().any(|r| {
            r.get("outputs")
                .and_then(Value::as_array)
                .is_some_and(Vec::is_empty)
                && r.get("complete").is_none()
        })),
        "second_bind_refused" => Value::Null,
        _ => {
            let rest = path.strip_prefix("receipt.outputs.").unwrap();
            let (index, tail) = rest.split_once('.').unwrap_or((rest, ""));
            let Some(record) = records.get(index.parse::<usize>().unwrap()) else {
                return json!({"missing_record": index});
            };
            match tail {
                "" => (*record).clone(),
                "complete" => record.get("complete").cloned().unwrap_or(Value::Null),
                "complete_present" => json!(record.get("complete").is_some()),
                "complete_is_null" => json!(record.get("complete").is_some_and(Value::is_null)),
                "verified_present" => json!(record.get("verified").is_some()),
                "outputs" => record["outputs"].clone(),
                "slots" => json!(
                    record["outputs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|e| e["slot"].as_str().unwrap())
                        .collect::<Vec<_>>()
                ),
                "paths" => json!(
                    record["outputs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|e| e["path"].as_str().unwrap())
                        .collect::<Vec<_>>()
                ),
                "ops" => json!(
                    record["outputs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|e| e["op"].as_str().unwrap())
                        .collect::<Vec<_>>()
                ),
                "sha256s" => json!(
                    record["outputs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|e| e["sha256"].as_str().unwrap())
                        .collect::<Vec<_>>()
                ),
                "outputs.0.slot" => record["outputs"][0]["slot"].clone(),
                "outputs.0.path" => record["outputs"][0]["path"].clone(),
                other => panic!("unknown member {other}"),
            }
        }
    }
}

fn run_scenario(scenario: &Value) {
    let mut w = world();
    let mut run = started(&mut w);
    let mut second_bind_refused = false;
    let mut crash = false;
    for step in scenario["steps"].as_array().unwrap() {
        match step["op"].as_str().unwrap() {
            "record_output" => {
                run.record_output(observed(step)).unwrap();
            }
            "bind_slot" => {
                let result = run.bind_slot(step["slot"].as_str().unwrap(), observed(step));
                if result.is_err() {
                    second_bind_refused = true;
                }
            }
            "emit_outputs" => {
                run.emit_outputs(
                    &mut w.fs,
                    &mut w.clock,
                    &mut w.streams,
                    parse_claim(step.get("complete")),
                )
                .unwrap();
            }
            "handled_failure" => {
                run.uncaught(
                    &mut w.fs,
                    &mut w.clock,
                    &mut w.streams,
                    step["problem"].as_str().unwrap(),
                )
                .unwrap();
                run.end(&mut w.fs, &mut w.clock, &mut w.streams, 2).unwrap();
            }
            "end" => {
                run.end(
                    &mut w.fs,
                    &mut w.clock,
                    &mut w.streams,
                    u8::try_from(step["status"].as_u64().unwrap()).unwrap(),
                )
                .unwrap();
            }
            "crash" => {
                crash = true;
            }
            other => panic!("unknown step {other}"),
        }
    }
    let lines = receipt(&w, &run);
    let records = outputs_records(&lines);
    for expected in scenario["expected"].as_array().unwrap() {
        let name = expected["member"].as_str().unwrap();
        let observed = if name == "second_bind_refused" {
            json!(second_bind_refused)
        } else {
            member(&records, name)
        };
        assert_eq!(
            observed, expected["equals"],
            "{}: {} ({})",
            scenario["name"], name, expected["because"]
        );
    }
    if crash {
        assert!(
            records.is_empty(),
            "{}: a crash emits no receipt.outputs",
            scenario["name"]
        );
    }
}

fn scenarios(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn og05_writer_fixtures() {
    let cases = scenarios(OG05);
    assert_eq!(cases.len(), 2, "OG-05 holds two writer fixtures");
    for case in &cases {
        run_scenario(case);
    }
}

#[test]
fn og18_writer_fixtures() {
    let cases = scenarios(OG18);
    assert_eq!(
        cases.len(),
        1,
        "OG-18 holds the writer's multiple-slot fixture"
    );
    for case in &cases {
        run_scenario(case);
    }
}

#[test]
fn og33_writer_portion_fixtures() {
    let cases = scenarios(OG33);
    assert_eq!(cases.len(), 6, "OG-33 writer's portion holds six fixtures");
    for case in &cases {
        run_scenario(case);
    }
}

#[test]
fn og50_writer_half_fixtures() {
    let cases = scenarios(OG50);
    assert_eq!(cases.len(), 3, "OG-50 writer's half holds three fixtures");
    for case in &cases {
        run_scenario(case);
    }
}

#[test]
fn complete_claimed_complete_is_the_callers_statement() {
    let mut w = world();
    let mut run = started(&mut w);
    run.record_output(ObservedOutput {
        path: "out/claim.txt".into(),
        effect: OutputEffect::Produce {
            bytes: b"claim".to_vec(),
        },
    })
    .unwrap();
    run.emit_outputs(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Some(CompletenessClaim::ClaimedComplete),
    )
    .unwrap();
    run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
    let records = receipt(&w, &run);
    let rec = records
        .iter()
        .find(|l| l["event"] == "receipt.outputs")
        .expect("claimed_complete is written when the caller claims completeness");
    assert_eq!(rec["complete"], "claimed_complete");
}

#[test]
fn complete_known_partial_is_the_callers_statement() {
    let mut w = world();
    let mut run = started(&mut w);
    run.record_output(ObservedOutput {
        path: "out/partial.txt".into(),
        effect: OutputEffect::Produce {
            bytes: b"partial".to_vec(),
        },
    })
    .unwrap();
    run.emit_outputs(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Some(CompletenessClaim::KnownPartial),
    )
    .unwrap();
    run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
    let rec = receipt(&w, &run)
        .into_iter()
        .find(|l| l["event"] == "receipt.outputs")
        .expect("known_partial is written when the caller claims partial completeness");
    assert_eq!(rec["complete"], "known_partial");
}

#[test]
fn complete_unknown_is_the_callers_statement() {
    let mut w = world();
    let mut run = started(&mut w);
    run.record_output(ObservedOutput {
        path: "out/hello.txt".into(),
        effect: OutputEffect::Produce {
            bytes: b"hello".to_vec(),
        },
    })
    .unwrap();
    run.emit_outputs(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Some(CompletenessClaim::Unknown),
    )
    .unwrap();
    run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
    let rec = receipt(&w, &run)
        .into_iter()
        .find(|l| l["event"] == "receipt.outputs")
        .expect("unknown is written when the caller states uncertainty");
    assert_eq!(rec["complete"], "unknown");
}

#[test]
fn complete_is_omitted_when_the_caller_makes_no_claim() {
    let mut w = world();
    let mut run = started(&mut w);
    run.record_output(ObservedOutput {
        path: "out/hello.txt".into(),
        effect: OutputEffect::Produce {
            bytes: b"hello".to_vec(),
        },
    })
    .unwrap();
    run.emit_outputs(&mut w.fs, &mut w.clock, &mut w.streams, None)
        .unwrap();
    run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
    let rec = receipt(&w, &run)
        .into_iter()
        .find(|l| l["event"] == "receipt.outputs")
        .expect("a missing claim still records the output");
    assert!(
        rec.get("complete").is_none(),
        "no claim leaves complete out; got {rec}"
    );
    assert!(!rec.get("complete").is_some_and(Value::is_null));
}

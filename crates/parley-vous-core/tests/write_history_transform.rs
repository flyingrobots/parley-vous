//! The history stream's transform (spec §8, informative), through the in-memory ports: a
//! projection of the stream's copy of a run, configured in code and enforced around. The
//! TypeScript writer's rows PE-23a to 23q, PE-34e and the core half of PE-35e, and the carried
//! case flyingrobots/parley-vous#205 (flyingrobots/parley-vous#284). PE-35f, which hands the
//! writer receipt text no public call can write, is a unit test in `write/history/project.rs`.
//!
//! The oracle of every expected value is spec §8, §1.3, §4.5 and §5.3, and the rows of
//! `docs/topics/parley-emit/test-plan.md`: the receipt is never projected; the envelope is the
//! receipt line's; a projected body is re-validated against the schema for its exact pair, and a
//! line that cannot be is withheld; a declared secret never reaches the stream; and a withheld
//! line is a warning, never a failure and never a change to the exit status.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod history_common;

use std::sync::{Arc, Mutex};

use history_common::{
    DAY_MS, HIST, Host, Proc, SEGMENT, emit, end, host, how, parsed, plant, prepare, proc, proc_in,
    receipt_text, record, result, start, start_with, stream, text, warnings,
};
mod read_local_user;
use parley_vous_core::digest::sha256_hex;
use parley_vous_core::memory::{Fault, MemoryRandomness, Op, Paths};
use parley_vous_core::port::UnixMillis;
use parley_vous_core::port::{Filesystem as _, FsErrorKind, StreamName};
use parley_vous_core::read::{LoadOptions, LocateOptions, Validation, Validator};
use parley_vous_core::schema::subset_gap;
use parley_vous_core::write::{
    CompletenessClaim, DeclaredProjection, DeclaredSecrets, HistoryTransform, MAX_DEPTH,
    NUMBER_UNREPRESENTABLE_CODE, ObservedOutput, OutputEffect, Refusal, Route, Run, Scrub,
    TRANSFORM_FAILED_CODE, TRANSFORM_INVALID_CODE, TRANSFORM_UNCHECKABLE_CODE,
    TRANSFORM_UNREDACTED_CODE, TransformFailed, TransformIdentity, WithholdCause, check_line,
    collect_secret_values,
};
use read_local_user::load_receipts;
use serde_json::{Value, json};

type Outcome = Result<Option<Value>, TransformFailed>;

/// A transform from a closure.
fn tf(f: impl FnMut(Value) -> Outcome + Send + Sync + 'static) -> Box<dyn HistoryTransform> {
    Box::new(f)
}

/// The identity of a transform named `name`, whose source text is `fn <name>`.
fn named(name: &str) -> TransformIdentity {
    TransformIdentity::new(name, &format!("fn {name}"))
}

/// The schema the tests hold for the tool's own `x.result` 1.0.0.
fn x_result_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "required": ["n"],
        "properties": { "n": { "type": "integer", "minimum": 0 } }
    })
}

/// A configuration: the transform `t` named `name`, and the schema for `x.result` held.
fn configured(name: &str, t: Box<dyn HistoryTransform>) -> impl FnOnce(&mut Run) {
    let identity = named(name);
    move |run: &mut Run| {
        run.hold_schema("x.result", "1.0.0", x_result_schema());
        run.project_history(identity, t).unwrap();
    }
}

/// A run with the transform `t` configured and the head written.
fn projected_run(h: &mut Host, p: &mut Proc, name: &str, t: Box<dyn HistoryTransform>) -> Run {
    start_with(h, p, how("count"), configured(name, t))
}

/// A step with a `detail`, the tool's own.
fn detailed_step() -> parley_vous_core::write::Record {
    record(
        r#"{"event":"receipt.step","decision":"read","because":"asked","detail":{"k":1},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}"#,
    )
}

/// A step, a result, a warning and `end`.
fn short_run(h: &mut Host, p: &mut Proc, run: &mut Run) -> u8 {
    emit(h, p, run, Route::Receipt, &detailed_step());
    emit(h, p, run, Route::Stdout, &result(1));
    let warning = record(
        r#"{"event":"warning","code":"input.guessed","problem":"guessed","_schema":{"id":"parley-vous.warning","version":"1.0.0"}}"#,
    );
    emit(h, p, run, Route::Stderr, &warning);
    end(h, p, run)
}

/// The segment's lines.
fn segment(h: &Host) -> Vec<Value> {
    parsed(&text(h, SEGMENT))
}

/// The line with `seq` in `lines`, if any.
fn at_seq(lines: &[Value], seq: u64) -> Option<&Value> {
    lines.iter().find(|l| l["seq"] == seq)
}

/// The `seq` of every line.
fn seqs(lines: &[Value]) -> Vec<u64> {
    lines.iter().map(|l| l["seq"].as_u64().unwrap()).collect()
}

/// Every line passes the writer's §1.5 check and, for a protocol pair, the shipped schema for
/// its exact pair (the doctor's question); the count of lines checked.
fn all_valid(text: &str) -> usize {
    let validator = Validator::shipped();
    let mut count = 0;
    for line in text.lines() {
        assert_eq!(check_line(line), Ok(()), "{line}");
        let value: Value = serde_json::from_str(line).unwrap();
        if value["_schema"]["id"]
            .as_str()
            .is_some_and(|id| id.starts_with("parley-vous."))
        {
            assert!(
                matches!(validator.validate(&value), Validation::Validated { .. }),
                "{line}: {:?}",
                validator.validate(&value)
            );
        }
        count += 1;
    }
    count
}

/// The warnings with any of the transform's codes in `text`.
fn withheld_warnings(text: &str) -> Vec<Value> {
    parsed(text)
        .into_iter()
        .filter(|l| {
            l["event"] == "warning"
                && l["code"].as_str().is_some_and(|c| {
                    [
                        TRANSFORM_FAILED_CODE,
                        TRANSFORM_INVALID_CODE,
                        TRANSFORM_UNCHECKABLE_CODE,
                        TRANSFORM_UNREDACTED_CODE,
                        NUMBER_UNREPRESENTABLE_CODE,
                    ]
                    .contains(&c)
                })
        })
        .collect()
}

/// The step `seq` 4 in [`short_run`]: bootstrap 0, the opening line 1, the head 2, the
/// projection's step 3.
const STEP_SEQ: u64 = 4;
const RESULT_SEQ: u64 = 5;

/// Whether `l` is a `receipt.step` event.
fn is_step(l: &Value) -> bool {
    l["event"] == "receipt.step"
}

// PE-23a

#[test]
fn a_transform_projects_the_stream_copy_and_never_the_receipt() {
    let mut h = host();
    let mut p = proc();
    let drop_detail = tf(|mut r| {
        if r["event"] == "receipt.step" {
            r.as_object_mut().unwrap().remove("detail");
        }
        Ok(Some(r))
    });
    let mut run = projected_run(&mut h, &mut p, "narrow", drop_detail);
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let receipt = parsed(&receipt_text(&h, &run));
    let stream = segment(&h);
    let (kept, narrowed) = (
        at_seq(&receipt, STEP_SEQ).unwrap(),
        at_seq(&stream, STEP_SEQ).unwrap(),
    );
    assert_eq!(kept["detail"], json!({"k": 1}));
    assert_eq!(narrowed.get("detail"), None);
    for key in ["event", "t", "seq", "run", "_schema"] {
        assert_eq!(kept[key], narrowed[key], "{key}");
    }
    assert!(all_valid(&text(&h, SEGMENT)) > 0);
    assert!(all_valid(&receipt_text(&h, &run)) > 0);
    assert_eq!(
        withheld_warnings(&receipt_text(&h, &run)),
        Vec::<Value>::new()
    );
}

// PE-23b

#[test]
fn the_envelope_is_reattached_after_the_transform() {
    // One transform returns a new record with every envelope member changed; the other changes
    // the record it was handed in place and returns it, with one body change of its own.
    let fresh = tf(|r| {
        let mut out = r.as_object().unwrap().clone();
        out.insert("event".into(), json!("forged"));
        out.insert("t".into(), json!(1));
        out.insert("seq".into(), json!(999));
        out.insert("run".into(), json!("01ARZ3NDEKTSV4RRFFQ69G5FAV"));
        out.insert(
            "_schema".into(),
            json!({"id": "y.forged", "version": "9.9.9"}),
        );
        Ok(Some(Value::Object(out)))
    });
    let in_place = tf(|mut r| {
        let m = r.as_object_mut().unwrap();
        m.insert("event".into(), json!("forged"));
        m.insert("seq".into(), json!(0));
        m.insert(
            "_schema".into(),
            json!({"id": "y.forged", "version": "9.9.9"}),
        );
        if m.contains_key("decision") {
            m.insert("because".into(), json!("narrowed"));
        }
        Ok(Some(r))
    });
    for (which, t) in [("fresh", fresh), ("in_place", in_place)] {
        let mut h = host();
        let mut p = proc();
        let mut run = projected_run(&mut h, &mut p, which, t);
        assert_eq!(short_run(&mut h, &mut p, &mut run), 0, "{which}");
        let receipt = parsed(&receipt_text(&h, &run));
        let stream = segment(&h);
        assert_eq!(seqs(&stream)[1..], seqs(&receipt)[..], "{which}");
        for line in &stream[1..] {
            let mine = at_seq(&receipt, line["seq"].as_u64().unwrap()).unwrap();
            for key in ["event", "t", "seq", "run", "_schema"] {
                assert_eq!(line[key], mine[key], "{which} {key}");
            }
        }
        let narrowed = at_seq(&stream, STEP_SEQ).unwrap();
        let expected = if which == "fresh" {
            "asked"
        } else {
            "narrowed"
        };
        assert_eq!(narrowed["because"], expected, "{which}");
        assert_eq!(stream_warnings(&p), 0, "{which}");
    }
}

/// The warnings on stderr.
fn stream_warnings(p: &Proc) -> usize {
    parsed(&stream(p, StreamName::Stderr))
        .iter()
        .filter(|l| l["event"] == "warning" && l["code"] != "input.guessed")
        .count()
}

// PE-23c

#[test]
fn an_invalid_body_is_withheld_and_warned_by_seq() {
    let mut h = host();
    let mut p = proc();
    let drop_because = tf(|mut r| {
        if r["event"] == "receipt.step" && r["decision"] == "read" {
            r.as_object_mut().unwrap().remove("because");
        }
        Ok(Some(r))
    });
    let mut run = projected_run(&mut h, &mut p, "careless", drop_because);
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let receipt_text = receipt_text(&h, &run);
    assert_eq!(at_seq(&segment(&h), STEP_SEQ), None);
    assert!(at_seq(&parsed(&receipt_text), STEP_SEQ).is_some());
    for sink in [receipt_text.clone(), stream(&p, StreamName::Stderr)] {
        let found = withheld_warnings(&sink);
        assert_eq!(found.len(), 1, "{sink}");
        assert_eq!(found[0]["code"], TRANSFORM_INVALID_CODE);
        let problem = found[0]["problem"].as_str().unwrap();
        assert!(problem.contains(&format!("seq {STEP_SEQ}")), "{problem}");
        assert!(problem.contains("careless"), "{problem}");
    }
    assert!(all_valid(&receipt_text) > 0);
    assert!(all_valid(&text(&h, SEGMENT)) > 0);
}

// PE-23d

#[test]
fn a_failing_transform_withholds_the_line_and_leaves_the_status_alone() {
    let fails_on_steps = || {
        tf(|r| {
            if r["event"] == "receipt.step" && r["decision"] == "read" {
                Err(TransformFailed)
            } else {
                Ok(Some(r))
            }
        })
    };
    let mut h = host();
    let mut p = proc();
    let mut run = projected_run(&mut h, &mut p, "brittle", fails_on_steps());
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let found = withheld_warnings(&receipt_text(&h, &run));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["code"], TRANSFORM_FAILED_CODE);
    assert!(
        found[0]["problem"]
            .as_str()
            .unwrap()
            .contains(&format!("seq {STEP_SEQ}"))
    );
    assert_eq!(at_seq(&segment(&h), STEP_SEQ), None);
    assert_eq!(run.withheld_from_history(), 1);

    // A run that reported an error ends with 2, as it would have without the transform.
    let mut h = host();
    let mut p = proc();
    let mut run = projected_run(&mut h, &mut p, "brittle", fails_on_steps());
    emit(&mut h, &mut p, &mut run, Route::Receipt, &detailed_step());
    let error = record(
        r#"{"event":"error","code":"input.missing","problem":"no input","_schema":{"id":"parley-vous.error","version":"1.0.0"}}"#,
    );
    emit(&mut h, &mut p, &mut run, Route::Stderr, &error);
    let ended = run.end(&mut h.fs, &mut h.clock, &mut p.streams, 2).unwrap();
    assert_eq!(ended.status, 2);
    assert_eq!(withheld_warnings(&receipt_text(&h, &run)).len(), 1);
}

// PE-23e

#[test]
fn an_identity_transform_changes_nothing_but_the_opening_line() {
    let mut h = host();
    let mut p = proc();
    let mut run = projected_run(&mut h, &mut p, "identity", tf(|r| Ok(Some(r))));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let segment_text = text(&h, SEGMENT);
    let (opening, rest) = segment_text.split_once('\n').unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(opening).unwrap()["event"],
        "history.transform"
    );
    assert_eq!(rest, receipt_text(&h, &run));
    assert_eq!(stream_warnings(&p), 0);
    assert_eq!(run.withheld_from_history(), 0);
}

// PE-23f

#[test]
fn a_transform_that_withholds_everything_leaves_the_opening_line_alone() {
    let mut h = host();
    let mut p = proc();
    let mut run = projected_run(&mut h, &mut p, "nothing", tf(|_| Ok(None)));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let stream_lines = segment(&h);
    assert_eq!(stream_lines.len(), 1);
    assert_eq!(stream_lines[0]["event"], "history.transform");
    assert_eq!(stream_warnings(&p), 0);
    assert_eq!(withheld_warnings(&receipt_text(&h, &run)).len(), 0);
    let receipt_lines = parsed(&receipt_text(&h, &run)).len();
    assert_eq!(
        run.withheld_from_history(),
        u64::try_from(receipt_lines).unwrap()
    );
}

// PE-23g

#[test]
fn the_stream_copy_opens_with_the_transform_line_and_the_receipt_explains_the_gap() {
    let mut h = host();
    let mut p = proc();
    let mut run = projected_run(&mut h, &mut p, "narrow", tf(|r| Ok(Some(r))));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let stream_lines = segment(&h);
    let opening = &stream_lines[0];
    assert_eq!(
        (
            &opening["event"],
            &opening["seq"],
            &opening["name"],
            &opening["sha256"],
            &opening["run"],
            &opening["_schema"]
        ),
        (
            &json!("history.transform"),
            &json!(1),
            &json!("narrow"),
            &json!(sha256_hex(b"fn narrow")),
            &json!(run.started().writer.id()),
            &json!({"id": "parley-vous.history.transform", "version": "2.0.0"})
        )
    );
    let first = text(&h, SEGMENT).lines().next().unwrap().to_owned();
    assert_eq!(all_valid(&first), 1);
    let receipt = parsed(&receipt_text(&h, &run));
    assert_eq!(
        at_seq(&receipt, 1),
        None,
        "the receipt never carries the opening line"
    );
    assert_eq!(receipt[0]["event"], "receipt.head");
    assert_eq!(receipt[0]["seq"], 2);
    let explained: Vec<&Value> = receipt
        .iter()
        .filter(|l| {
            is_step(l)
                && l["decision"]
                    .as_str()
                    .is_some_and(|d| d.contains("projection by narrow"))
        })
        .collect();
    assert_eq!(explained.len(), 1, "{receipt:?}");
    let because = explained[0]["because"].as_str().unwrap();
    assert!(because.contains("seq 1"), "{because}");
    assert!(because.contains(&sha256_hex(b"fn narrow")), "{because}");
}

// PE-23h

#[test]
fn a_run_with_no_transform_is_the_run_that_existed_before_the_transform_did() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(text(&h, SEGMENT), receipt_text(&h, &run));
    let receipt = parsed(&receipt_text(&h, &run));
    assert_eq!(receipt[0]["seq"], 1);
    assert!(
        !receipt
            .iter()
            .any(|l| is_step(l) && l["decision"].as_str().unwrap().contains("projection"))
    );
}

// PE-23i

#[test]
fn a_transform_with_no_stream_configured_changes_nothing() {
    let plain = {
        let mut h = host();
        let mut p = proc_in("/work");
        let mut run = start(&mut h, &mut p, how("count"));
        assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
        (receipt_text(&h, &run), stream(&p, StreamName::Stderr))
    };
    let mut h = host();
    let mut p = proc_in("/work");
    let mut run = start_with(&mut h, &mut p, how("count"), |run| {
        run.project_history(named("narrow"), tf(|_| Err(TransformFailed)))
            .unwrap();
    });
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(
        (receipt_text(&h, &run), stream(&p, StreamName::Stderr)),
        plain
    );
    assert_eq!(run.withheld_from_history(), 0);
}

// PE-23j

#[test]
fn a_tool_owned_type_is_re_validated_against_the_schema_the_tool_declared() {
    // Still accepted: `n` changed to another integer at or above 0.
    let mut h = host();
    let mut p = proc();
    let seven = tf(|mut r| {
        if r["event"] == "result" {
            r["n"] = json!(7);
        }
        Ok(Some(r))
    });
    let mut run = projected_run(&mut h, &mut p, "seven", seven);
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(at_seq(&segment(&h), RESULT_SEQ).unwrap()["n"], 7);
    assert_eq!(withheld_warnings(&receipt_text(&h, &run)).len(), 0);

    // Rejected: `n` dropped, which the declared schema requires; and `n` below its minimum.
    for (which, t) in [
        (
            "drop",
            tf(|mut r| {
                if r["event"] == "result" {
                    r.as_object_mut().unwrap().remove("n");
                }
                Ok(Some(r))
            }),
        ),
        (
            "negative",
            tf(|mut r| {
                if r["event"] == "result" {
                    r["n"] = json!(-1);
                }
                Ok(Some(r))
            }),
        ),
    ] {
        let mut h = host();
        let mut p = proc();
        let mut run = projected_run(&mut h, &mut p, which, t);
        assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
        assert_eq!(at_seq(&segment(&h), RESULT_SEQ), None, "{which}");
        let found = withheld_warnings(&receipt_text(&h, &run));
        assert_eq!(found.len(), 1, "{which}");
        assert_eq!(found[0]["code"], TRANSFORM_INVALID_CODE, "{which}");
    }
}

// PE-23k

#[test]
fn a_line_the_writer_cannot_re_validate_is_withheld_rather_than_projected() {
    // No document for the pair, and a document that uses a construct the writer cannot evaluate.
    for document in [
        None,
        Some(json!({"type": "object", "properties": {"n": {"pattern": "^[0-9]+$"}}})),
    ] {
        let mut h = host();
        let mut p = proc();
        let held = document.is_some();
        let mut run = start_with(&mut h, &mut p, how("count"), move |run| {
            if let Some(document) = document {
                run.hold_schema("x.result", "1.0.0", document);
            }
            run.project_history(named("identity"), tf(|r| Ok(Some(r))))
                .unwrap();
        });
        assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
        assert_eq!(at_seq(&segment(&h), RESULT_SEQ), None, "held: {held}");
        let found = withheld_warnings(&receipt_text(&h, &run));
        assert_eq!(found.len(), 1, "held: {held}");
        assert_eq!(found[0]["code"], TRANSFORM_UNCHECKABLE_CODE);
        let problem = found[0]["problem"].as_str().unwrap();
        assert!(problem.contains(&format!("seq {RESULT_SEQ}")), "{problem}");
        assert!(problem.contains("x.result@1.0.0"), "{problem}");
        // The rest of the run, every line a protocol pair, reached the stream.
        assert_eq!(segment(&h).len(), parsed(&receipt_text(&h, &run)).len());
    }
}

// PE-23l

#[test]
fn a_transform_that_fails_on_every_line_cannot_warn_about_its_own_warning() {
    let mut h = host();
    let mut p = proc();
    let mut run = projected_run(&mut h, &mut p, "broken", failing_within(200));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let receipt = parsed(&receipt_text(&h, &run));
    let warned = withheld_warnings(&receipt_text(&h, &run));
    // Every line but the warnings about withheld lines is warned about, once, except `end`,
    // after which nothing is written.
    let protocol: Vec<&Value> = receipt
        .iter()
        .filter(|l| {
            !(l["event"] == "warning" && l["code"] == TRANSFORM_FAILED_CODE) && l["event"] != "end"
        })
        .collect();
    assert_eq!(warned.len(), protocol.len());
    let named_seqs: Vec<String> = warned
        .iter()
        .map(|w| w["problem"].as_str().unwrap().to_owned())
        .collect();
    for line in protocol {
        let seq = line["seq"].as_u64().unwrap();
        assert_eq!(
            named_seqs
                .iter()
                .filter(|p| p.contains(&format!("seq {seq};")) || p.contains(&format!("seq {seq} ")))
                .count(),
            1,
            "seq {seq}: {named_seqs:?}"
        );
    }
    assert_eq!(receipt.last().unwrap()["event"], "end");
    assert_eq!(segment(&h).len(), 1, "the opening line alone");
    assert_eq!(
        run.withheld_from_history(),
        u64::try_from(receipt.len()).unwrap()
    );
}

// PE-23m

#[test]
fn the_transforms_identity_is_its_name_and_the_digest_of_its_source() {
    let a = TransformIdentity::new("narrow", "fn narrow(r) { r }");
    assert_eq!(a.name(), "narrow");
    assert_eq!(a.sha256(), sha256_hex(b"fn narrow(r) { r }"));
    assert_eq!(a, TransformIdentity::new("narrow", "fn narrow(r) { r }"));
    let b = TransformIdentity::new("narrow", "fn narrow(r) { None }");
    assert_ne!(a.sha256(), b.sha256());
    assert_eq!(TransformIdentity::new("  wide ", "x").name(), "wide");
    assert_eq!(TransformIdentity::new(" \t", "x").name(), "anonymous");
    assert_eq!(TransformIdentity::new("", "x").name(), "anonymous");
    assert_eq!(
        serde_json::to_value(a.losses()).unwrap(),
        serde_json::json!({ "known": "unknown" })
    );
    assert_eq!(
        serde_json::to_value(parley_vous_core::write::DeclaredProjection::identity().losses())
            .unwrap(),
        serde_json::json!({
            "known": "declared",
            "entries": [{ "pointer": "/*", "effect": "narrowed" }]
        })
    );
    assert_eq!(
        serde_json::to_value(parley_vous_core::write::SuspectedSecrets::identity().losses())
            .unwrap(),
        serde_json::json!({
            "known": "declared",
            "entries": [{ "pointer": "/*", "effect": "removed" }]
        })
    );
}

// PE-23n

#[test]
fn the_reader_reports_a_segments_projection_and_its_withheld_gaps() {
    let mut h = host();
    let mut p = proc();
    let drop_steps = tf(|r| {
        if r["event"] == "receipt.step" && r["decision"] == "read" {
            Ok(None)
        } else {
            Ok(Some(r))
        }
    });
    let mut run = projected_run(&mut h, &mut p, "narrow", drop_steps);
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let id = run.started().writer.id().to_owned();
    let opts = LoadOptions {
        locate: LocateOptions {
            cwd: Some("/work".into()),
            history: vec![SEGMENT.into()],
        },
        ..LoadOptions::default()
    };
    let loaded = load_receipts(&h.fs, &p.env, &opts).unwrap();
    let bundle = loaded.bundles.iter().find(|b| b.run == id).unwrap();
    let [projection] = bundle.projections.as_slice() else {
        panic!("{:?}", bundle.projections)
    };
    assert_eq!(
        (
            projection.name.as_str(),
            projection.sha256.clone(),
            projection.seq,
            projection.withheld.clone(),
            projection.superseded.clone(),
            projection.sole
        ),
        (
            "narrow",
            sha256_hex(b"fn narrow"),
            1,
            vec![STEP_SEQ],
            vec![],
            false
        )
    );
    assert_eq!(bundle.defects, vec![]);

    // A segment written without a transform reports no projection.
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let id = run.started().writer.id().to_owned();
    let loaded = load_receipts(&h.fs, &p.env, &opts).unwrap();
    let bundle = loaded.bundles.iter().find(|b| b.run == id).unwrap();
    assert_eq!(bundle.projections, vec![]);
}

// PE-23o

#[test]
fn a_transform_cannot_see_or_restore_a_declared_secret() {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let mut restorers: Vec<(&str, Box<dyn HistoryTransform>)> = Vec::new();
    let saw = Arc::clone(&seen);
    restorers.push((
        "restore",
        tf(move |mut r| {
            saw.lock().unwrap().push(r.to_string());
            if r["decision"] == "surface" {
                r["because"] = json!("token hunter2");
            }
            Ok(Some(r))
        }),
    ));
    restorers.push((
        "add a member",
        tf(|mut r| {
            if r["decision"] == "surface" {
                r["note"] = json!("hunter2");
            }
            Ok(Some(r))
        }),
    ));
    restorers.push((
        "add a name",
        tf(|mut r| {
            if r["decision"] == "surface" {
                r["detail"] = json!({"hunter2": 1});
            }
            Ok(Some(r))
        }),
    ));
    restorers.push((
        "spell it in a number",
        tf(|mut r| {
            if r["decision"] == "surface" {
                r["detail"] = json!({"pin": 1.5});
            }
            Ok(Some(r))
        }),
    ));
    for (which, t) in restorers {
        let mut h = host();
        let mut p = proc();
        let mut how = how("count");
        how.secrets = &["hunter2", "1.50"];
        let mut run = start_with(&mut h, &mut p, how, configured(which, t));
        let surfacing = record(
            r#"{"event":"receipt.step","decision":"surface","because":"token hunter2","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}"#,
        );
        emit(&mut h, &mut p, &mut run, Route::Receipt, &surfacing);
        assert_eq!(end(&mut h, &mut p, &mut run), 0, "{which}");
        let segment_text = text(&h, SEGMENT);
        assert!(!segment_text.contains("hunter2"), "{which}: {segment_text}");
        assert!(!segment_text.contains("1.5"), "{which}: {segment_text}");
        assert!(
            !stream(&p, StreamName::Stderr).contains("hunter2"),
            "{which}"
        );
        let found = withheld_warnings(&receipt_text(&h, &run));
        assert_eq!(found.len(), 1, "{which}");
        assert_eq!(found[0]["code"], TRANSFORM_UNREDACTED_CODE, "{which}");
        assert!(all_valid(&segment_text) > 0);
    }
    let seen = seen.lock().unwrap();
    assert!(!seen.is_empty());
    assert!(seen.iter().all(|r| !r.contains("hunter2")), "{seen:?}");
    assert!(
        seen.iter().any(|r| r.contains("token [redacted]")),
        "{seen:?}"
    );
}

// flyingrobots/parley-vous#205: a transform that drops an earlier array element is not
// withholding a secret it did not restore.

/// A writer-built step whose `detail.inputs` holds `elements`: its member names stay as they are
/// whatever is declared, and its strings are scrubbed.
fn inputs_step(elements: &Value) -> parley_vous_core::write::Record {
    record(
        &json!({
            "event": "receipt.step",
            "decision": "inputs",
            "because": "listed",
            "detail": {"inputs": elements},
            "_schema": {"id": "parley-vous.receipt.step", "version": "1.0.0"}
        })
        .to_string(),
    )
}

fn run_inputs(elements: &Value, t: Box<dyn HistoryTransform>) -> (Host, Proc, Run) {
    let mut h = host();
    let mut p = proc();
    let mut how = how("count");
    how.secrets = &["role"];
    let mut run = start_with(&mut h, &mut p, how, configured("filter", t));
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Receipt,
        &inputs_step(elements),
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    (h, p, run)
}

/// A transform over the inputs step's array.
fn on_inputs(f: impl Fn(&mut Vec<Value>) + Send + Sync + 'static) -> Box<dyn HistoryTransform> {
    tf(move |mut r| {
        if r["decision"] == "inputs" {
            f(r["detail"]["inputs"].as_array_mut().unwrap());
        }
        Ok(Some(r))
    })
}

#[test]
fn a_transform_that_drops_an_earlier_array_element_is_not_withheld() {
    let elements = json!([{"path": "a.txt"}, {"path": "b.txt", "role": "cfg"}]);
    for (which, index) in [("first", 0), ("last", 1)] {
        let (h, _, run) = run_inputs(
            &elements,
            on_inputs(move |a| {
                a.remove(index);
            }),
        );
        assert_eq!(
            withheld_warnings(&receipt_text(&h, &run)),
            Vec::<Value>::new(),
            "{which}"
        );
        let projected = segment(&h)
            .into_iter()
            .find(|l| l["decision"] == "inputs")
            .unwrap();
        assert_eq!(
            projected["detail"]["inputs"].as_array().unwrap().len(),
            1,
            "{which}"
        );
    }
}

#[test]
fn a_secret_restored_at_a_shifted_index_is_withheld() {
    // The receipt holds the value only redacted (`pin [redacted]`); the transform drops the first
    // element and puts the value back unredacted in the one that moved into its place.
    let elements = json!([{"path": "a.txt"}, {"path": "b.txt", "note": "pin role"}]);
    let (h, p, run) = run_inputs(
        &elements,
        on_inputs(|a| {
            a.remove(0);
            a[0]["note"] = json!("pin role");
        }),
    );
    let receipt = receipt_text(&h, &run);
    assert!(receipt.contains("pin [redacted]"), "{receipt}");
    let found = withheld_warnings(&receipt);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["code"], TRANSFORM_UNREDACTED_CODE);
    assert!(
        segment(&h).iter().all(|l| l["decision"] != "inputs"),
        "the line is withheld"
    );
    assert!(!stream(&p, StreamName::Stderr).contains("pin role"));
}

// PE-23p

#[test]
fn every_shipped_schema_is_inside_the_subset_the_writer_re_validates_with() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../schemas");
    let mut checked = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if !path.to_string_lossy().ends_with(".schema.json") {
            continue;
        }
        let schema: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(subset_gap(&schema), None, "{}", path.display());
        if schema.get("$id").and_then(Value::as_str).is_some() {
            // Non-message payload schemas (`@parley_vous_payload`) carry no `$id` and are not
            // registered in `Validator::shipped()`.
            checked += 1;
        }
    }
    assert_eq!(checked, 21);
}

// PE-23q

#[test]
fn a_record_that_cannot_be_written_is_withheld_not_a_sink_failure() {
    let mut h = host();
    let mut p = proc();
    let deep = tf(|mut r| {
        if r["event"] == "result" {
            let mut nested = json!(1);
            for _ in 0..=MAX_DEPTH {
                nested = json!([nested]);
            }
            r["deep"] = nested;
        }
        Ok(Some(r))
    });
    let mut run = projected_run(&mut h, &mut p, "deep", deep);
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let receipt = receipt_text(&h, &run);
    let found = withheld_warnings(&receipt);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["code"], TRANSFORM_FAILED_CODE);
    assert!(
        found[0]["problem"]
            .as_str()
            .unwrap()
            .contains(&format!("seq {RESULT_SEQ}"))
    );
    assert!(parsed(&receipt).iter().all(|l| l["event"] != "error"));
    assert_eq!(at_seq(&segment(&h), RESULT_SEQ), None);
}

// Configuration

#[test]
fn a_transform_is_configured_before_the_head_and_never_after() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(
        run.project_history(named("late"), tf(|r| Ok(Some(r)))),
        Err(Refusal::OutOfOrder)
    );
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(text(&h, SEGMENT), receipt_text(&h, &run));
}

#[test]
fn a_stream_the_head_does_not_declare_gets_no_opening_line() {
    let mut h = host();
    let mut p = proc();
    let mut how = how("count");
    how.declare = false;
    let mut run = start_with(
        &mut h,
        &mut p,
        how,
        configured("narrow", tf(|r| Ok(Some(r)))),
    );
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert!(h.fs.metadata(SEGMENT).is_err(), "nothing is appended");
    let receipt = parsed(&receipt_text(&h, &run));
    assert!(
        !receipt
            .iter()
            .any(|l| is_step(l) && l["decision"].as_str().unwrap().contains("projection"))
    );
    assert_eq!(warnings(&receipt_text(&h, &run), "history.unavailable"), 1);
}

#[test]
fn a_transform_name_that_carries_a_secret_is_never_printed() {
    let mut h = host();
    let mut p = proc();
    let mut how = how("count");
    how.secrets = &["hunter2"];
    let mut run = start_with(
        &mut h,
        &mut p,
        how,
        configured("by-hunter2", tf(|r| Ok(Some(r)))),
    );
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert!(!text(&h, SEGMENT).contains("hunter2"));
    assert!(!receipt_text(&h, &run).contains("hunter2"));
    assert_eq!(segment(&h)[0]["name"], "by-[redacted]");
}

#[test]
fn a_transform_that_returns_no_object_is_withheld_as_invalid() {
    let mut h = host();
    let mut p = proc();
    let array = tf(|r| {
        if r["event"] == "result" {
            Ok(Some(json!([r])))
        } else {
            Ok(Some(r))
        }
    });
    let mut run = projected_run(&mut h, &mut p, "array", array);
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let found = withheld_warnings(&receipt_text(&h, &run));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["code"], TRANSFORM_INVALID_CODE);
    assert_eq!(at_seq(&segment(&h), RESULT_SEQ), None);
}

// PE-34e

#[test]
fn the_secret_field_names_the_projection_step_and_the_history_retention_step_are_written() {
    for secret in ["decision", "because", "detail", "segments", "zq7kx9control"] {
        let mut h = host();
        plant(
            &mut h,
            &format!("{HIST}/2026-10-01.jsonl"),
            b"{}\n",
            -60 * DAY_MS,
        );
        let mut p = proc();
        let mut how = how("count");
        let secrets = [secret];
        how.secrets = &secrets;
        let mut run = start_with(
            &mut h,
            &mut p,
            how,
            configured("identity", tf(|r| Ok(Some(r)))),
        );
        let retained = run
            .retain_history(
                &mut h.fs,
                &mut h.clock,
                &mut p.streams,
                &mut MemoryRandomness::from_seed(3),
            )
            .unwrap();
        assert!(retained.step.is_some(), "{secret}");
        assert_eq!(end(&mut h, &mut p, &mut run), 0, "{secret}");
        assert!(
            h.fs.metadata(&format!("{HIST}/2026-10-01.jsonl")).is_err(),
            "{secret}"
        );
        assert_eq!(stream(&p, StreamName::Stderr), "", "{secret}");
        let receipt = parsed(&receipt_text(&h, &run));
        let decisions = |lines: &[Value]| -> Vec<String> {
            lines
                .iter()
                .filter(|l| is_step(l))
                .map(|l| l["decision"].as_str().unwrap().to_owned())
                .collect()
        };
        let in_receipt = decisions(&receipt);
        assert!(
            in_receipt
                .iter()
                .any(|d| d.contains("projection by identity")),
            "{secret}: {in_receipt:?}"
        );
        assert!(
            in_receipt
                .iter()
                .any(|d| d == "history retention: deleted 1 segment(s)"),
            "{secret}: {in_receipt:?}"
        );
        assert_eq!(decisions(&segment(&h)), in_receipt, "{secret}");
        assert!(all_valid(&text(&h, SEGMENT)) > 0, "{secret}");
        assert!(all_valid(&receipt_text(&h, &run)) > 0, "{secret}");
        if secret == "zq7kx9control" {
            assert!(!text(&h, SEGMENT).contains(secret));
            assert!(!receipt_text(&h, &run).contains(secret));
        }
    }
}

// PE-35e, the core's half: numbers beyond the safe range through a transform.

/// A run whose one result is `{"value": <value>}` under the schema `schema`, through `t`. The
/// secrets are `secrets`.
fn numeric_run(
    value: &str,
    schema: Value,
    secrets: &'static [&'static str],
    t: Box<dyn HistoryTransform>,
) -> (Host, Proc, Run) {
    let mut h = host();
    let mut p = proc();
    let mut how = how("count");
    how.secrets = secrets;
    let mut run = start_with(&mut h, &mut p, how, move |run| {
        run.hold_schema("x.result", "1.0.0", schema);
        run.project_history(named("numbers"), t).unwrap();
    });
    let r = record(&format!(
        r#"{{"event":"result","value":{value},"_schema":{{"id":"x.result","version":"1.0.0"}}}}"#
    ));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &r);
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    (h, p, run)
}

fn integer_schema() -> Value {
    json!({"type": "object", "properties": {"value": {"type": "integer"}}})
}

/// The result line's text on the segment, if it is there.
fn result_text(h: &Host) -> Option<String> {
    text(h, SEGMENT)
        .lines()
        .find(|l| l.contains("\"event\":\"result\""))
        .map(str::to_owned)
}

/// A transform that sets the result's `value` to the number written `token`.
fn set_value(token: &'static str) -> Box<dyn HistoryTransform> {
    tf(move |mut r| {
        if r["event"] == "result" {
            r["value"] = serde_json::from_str(token).unwrap();
        }
        Ok(Some(r))
    })
}

#[test]
fn an_identity_transform_carries_a_number_beyond_the_safe_range_digit_for_digit() {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let saw = Arc::clone(&seen);
    let identity = tf(move |r| {
        if r["event"] == "result" {
            saw.lock().unwrap().push(r["value"].to_string());
        }
        Ok(Some(r))
    });
    let (h, _, run) = numeric_run("9007199254740993", integer_schema(), &[], identity);
    assert_eq!(seen.lock().unwrap().as_slice(), ["9007199254740993"]);
    let receipt_line = receipt_text(&h, &run)
        .lines()
        .find(|l| l.contains("\"event\":\"result\""))
        .unwrap()
        .to_owned();
    assert_eq!(result_text(&h), Some(receipt_line));
}

#[test]
fn a_transform_that_computes_beyond_the_safe_range_writes_its_exact_result() {
    let (h, _, run) = numeric_run(
        "9007199254740993",
        integer_schema(),
        &[],
        set_value("9007199254740995"),
    );
    assert!(
        result_text(&h)
            .unwrap()
            .contains("\"value\":9007199254740995")
    );
    assert_eq!(withheld_warnings(&receipt_text(&h, &run)).len(), 0);
}

#[test]
fn a_number_the_receipt_writes_beyond_the_safe_range_reaches_the_transform_as_the_receipt_states_it()
 {
    for (value, written) in [
        ("9007199254740992", "9007199254740992"),
        ("1e21", "1000000000000000000000"),
    ] {
        let seen: Arc<Mutex<Vec<String>>> = Arc::default();
        let saw = Arc::clone(&seen);
        let identity = tf(move |r| {
            if r["event"] == "result" {
                saw.lock().unwrap().push(r["value"].to_string());
            }
            Ok(Some(r))
        });
        let (h, _, _) = numeric_run(value, integer_schema(), &[], identity);
        assert_eq!(seen.lock().unwrap().as_slice(), [written], "{value}");
        assert!(
            result_text(&h)
                .unwrap()
                .contains(&format!("\"value\":{written}")),
            "{value}"
        );
    }
}

#[test]
fn a_projected_number_that_breaks_its_bound_is_withheld_and_no_rounded_copy_reaches_the_stream() {
    let cases: [(&str, Value, &'static str); 3] = [
        (
            "negative under minimum 0",
            json!({"type": "object", "properties": {"value": {"type": "integer", "minimum": 0}}}),
            "-9007199254740993",
        ),
        // The TypeScript writer cannot compare this one exactly and calls it uncheckable; the core
        // compares decimal text exactly, so it is decided: invalid.
        (
            "one past maximum 2^64-1",
            json!({"type": "object", "properties": {"value": {"type": "integer", "maximum": 18_446_744_073_709_551_615_u64}}}),
            "18446744073709551616",
        ),
        (
            "4,097 digits",
            integer_schema(),
            Box::leak(format!("1{}", "0".repeat(4096)).into_boxed_str()),
        ),
    ];
    for (which, schema, token) in cases {
        let (h, _, run) = numeric_run("1", schema, &[], set_value(token));
        assert_eq!(result_text(&h), None, "{which}");
        let found = withheld_warnings(&receipt_text(&h, &run));
        assert_eq!(found.len(), 1, "{which}");
        assert_eq!(found[0]["code"], TRANSFORM_INVALID_CODE, "{which}");
        assert!(
            !text(&h, SEGMENT).contains(token.get(..16).unwrap()),
            "{which}"
        );
    }
}

#[test]
fn a_transform_that_restores_a_numeric_secret_is_withheld_as_unredacted() {
    for token in ["900719925474099312", "9.00719925474099312e17"] {
        let (h, p, run) = numeric_run(
            "900719925474099312",
            json!({"type": "object"}),
            &["900719925474099312"],
            set_value(token),
        );
        let receipt = receipt_text(&h, &run);
        assert!(receipt.contains("\"value\":\"[redacted]\""), "{receipt}");
        assert_eq!(result_text(&h), None, "{token}");
        let found = withheld_warnings(&receipt);
        assert_eq!(found.len(), 1, "{token}");
        assert_eq!(found[0]["code"], TRANSFORM_UNREDACTED_CODE, "{token}");
        assert!(!text(&h, SEGMENT).contains("900719925474099312"), "{token}");
        assert!(!stream(&p, StreamName::Stderr).contains("900719925474099312"));
    }
}

#[test]
fn a_protocol_pair_is_re_validated_against_the_shipped_schema_whatever_the_tool_holds() {
    let mut h = host();
    let mut p = proc();
    let drop_because = tf(|mut r| {
        if r["decision"] == "read" {
            r.as_object_mut().unwrap().remove("because");
        }
        Ok(Some(r))
    });
    let mut run = start_with(&mut h, &mut p, how("count"), |run| {
        // A document that accepts anything, held for the protocol's own step.
        run.hold_schema("parley-vous.receipt.step", "1.0.0", json!({}));
        run.project_history(named("careless"), drop_because)
            .unwrap();
    });
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(at_seq(&segment(&h), STEP_SEQ), None);
    let found = withheld_warnings(&receipt_text(&h, &run));
    assert_eq!(
        found.len(),
        2,
        "the step, and the result no document is held for"
    );
    assert_eq!(found[0]["code"], TRANSFORM_INVALID_CODE);
}

// Codex round 1

/// A transform that fails on every record, and panics once it has been called `bound` times: a
/// run that would loop for ever fails at once instead of hanging the suite.
fn failing_within(bound: usize) -> Box<dyn HistoryTransform> {
    let mut calls = 0;
    tf(move |_| {
        calls += 1;
        assert!(
            calls <= bound,
            "the transform was called {calls} times: the run does not end"
        );
        Err(TransformFailed)
    })
}

#[test]
fn one_receipt_element_cannot_vouch_for_two_copies_of_a_secret() {
    // Finding 1: the receipt's `b` holds the name `role`, a secret; `[b, b]` puts it there twice.
    let elements = json!([{"path": "a.txt"}, {"path": "b.txt", "role": "cfg"}]);
    let (h, _, run) = run_inputs(
        &elements,
        on_inputs(|a| {
            let b = a[1].clone();
            *a = vec![b.clone(), b];
        }),
    );
    let found = withheld_warnings(&receipt_text(&h, &run));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["code"], TRANSFORM_UNREDACTED_CODE);
    assert!(segment(&h).iter().all(|l| l["decision"] != "inputs"));
}

#[test]
fn a_name_that_carries_a_secret_cannot_make_warnings_raise_warnings_for_ever() {
    // Finding 2: every warning names the transform, so each has its name redacted and a
    // `redaction` event follows it, which the transform fails on in turn.
    let mut h = host();
    let mut p = proc();
    let mut how = how("count");
    how.secrets = &["hunter2"];
    let mut run = start_with(
        &mut h,
        &mut p,
        how,
        configured("by-hunter2", failing_within(200)),
    );
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let receipt = parsed(&receipt_text(&h, &run));
    assert_eq!(receipt.last().unwrap()["event"], "end");
    assert!(receipt.iter().any(|l| l["event"] == "redaction"));
    assert!(!receipt_text(&h, &run).contains("hunter2"));
    assert_eq!(segment(&h).len(), 1, "the opening line alone");
}

#[test]
fn a_refused_head_leaves_no_opening_line_and_no_seq_taken() {
    // Finding 3: the head is refused for secrets that differ, then written as it should be.
    let mut h = host();
    let mut p = proc();
    let (mut run, head, supplied) = prepare(
        &mut h,
        &mut p,
        how("count"),
        configured("narrow", tf(|r| Ok(Some(r)))),
    );
    let argv = vec!["count".to_owned()];
    let mut env = p.env.clone();
    env.set_var("OTHER", "s3cret");
    let other = collect_secret_values(&argv, &DeclaredSecrets::classify(["OTHER"]), &env).unwrap();
    assert_eq!(
        run.write_head(&mut h.fs, &mut h.clock, &mut p.streams, &head, &other),
        Err(Refusal::SecretsDiffer)
    );
    assert!(h.fs.metadata(SEGMENT).is_err(), "nothing on the stream");
    assert_eq!(run.started().writer.next_seq(), 1, "no seq taken");
    run.write_head(&mut h.fs, &mut h.clock, &mut p.streams, &head, &supplied)
        .unwrap();
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let stream_lines = segment(&h);
    assert_eq!(
        stream_lines
            .iter()
            .filter(|l| l["event"] == "history.transform")
            .count(),
        1
    );
    let mut all: Vec<u64> = seqs(&stream_lines);
    all.extend(seqs(&parsed(&receipt_text(&h, &run))));
    all.sort_unstable();
    all.dedup();
    let expected: Vec<u64> = (1..=*all.last().unwrap()).collect();
    assert_eq!(all, expected, "contiguous");
}

#[test]
fn a_value_nested_thousands_of_levels_deep_is_withheld_without_overflowing() {
    // Finding 4: built iteratively, so only the writer's handling of it can recurse.
    let mut h = host();
    let mut p = proc();
    let deep = tf(|mut r| {
        if r["event"] == "result" {
            let mut nested = json!(1);
            for _ in 0..200_000 {
                nested = Value::Array(vec![nested]);
            }
            r["deep"] = nested;
        }
        Ok(Some(r))
    });
    let mut run = projected_run(&mut h, &mut p, "deep", deep);
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let found = withheld_warnings(&receipt_text(&h, &run));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["code"], TRANSFORM_FAILED_CODE);
    assert_eq!(at_seq(&segment(&h), RESULT_SEQ), None);

    // And a deep value that is not even a record.
    let mut h = host();
    let mut p = proc();
    let deep_array = tf(|r| {
        if r["event"] == "result" {
            let mut nested = json!(1);
            for _ in 0..200_000 {
                nested = Value::Array(vec![nested]);
            }
            Ok(Some(nested))
        } else {
            Ok(Some(r))
        }
    });
    let mut run = projected_run(&mut h, &mut p, "deep", deep_array);
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(withheld_warnings(&receipt_text(&h, &run)).len(), 1);
}

#[test]
fn a_transform_that_withholds_end_is_reported_in_the_ended_run() {
    // Finding 5: nothing may follow `end`, so its withholding is told to the caller.
    let mut h = host();
    let mut p = proc();
    let on_end = tf(|r| {
        if r["event"] == "end" {
            Err(TransformFailed)
        } else {
            Ok(Some(r))
        }
    });
    let mut run = projected_run(&mut h, &mut p, "endless", on_end);
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    let ended = run.end(&mut h.fs, &mut h.clock, &mut p.streams, 0).unwrap();
    assert_eq!(ended.status, 0);
    assert_eq!(ended.history_withheld, Some(WithholdCause::Failed));
    let receipt = parsed(&receipt_text(&h, &run));
    assert_eq!(receipt.last().unwrap()["event"], "end");
    assert_eq!(withheld_warnings(&receipt_text(&h, &run)).len(), 0);
    assert!(segment(&h).iter().all(|l| l["event"] != "end"));

    // A run whose `end` reached the stream says so.
    let mut h = host();
    let mut p = proc();
    let mut run = projected_run(&mut h, &mut p, "identity", tf(|r| Ok(Some(r))));
    let ended = run.end(&mut h.fs, &mut h.clock, &mut p.streams, 0).unwrap();
    assert_eq!(ended.history_withheld, None);
}

#[test]
fn differing_secrets_are_refused_before_the_clock_is_read() {
    // CodeRabbit on PR #391: staging the opening line must not read the clock before the head's
    // secret state is checked. With differing secrets and a clock out of range, the refusal is
    // still `SecretsDiffer`, and a corrected retry on a good clock ends with status 0.
    let mut h = host();
    let mut p = proc();
    let (mut run, head, supplied) = prepare(
        &mut h,
        &mut p,
        how("count"),
        configured("narrow", tf(|r| Ok(Some(r)))),
    );
    let argv = vec!["count".to_owned()];
    let mut env = p.env.clone();
    env.set_var("OTHER", "s3cret");
    let other = collect_secret_values(&argv, &DeclaredSecrets::classify(["OTHER"]), &env).unwrap();
    h.clock.set_wall(UnixMillis::new(-1));
    assert_eq!(
        run.write_head(&mut h.fs, &mut h.clock, &mut p.streams, &head, &other),
        Err(Refusal::SecretsDiffer)
    );
    assert!(h.fs.metadata(SEGMENT).is_err(), "nothing on the stream");
    assert_eq!(run.started().writer.next_seq(), 1, "no seq taken");
    h.clock.set_wall(UnixMillis::new(history_common::NOW_MS));
    run.write_head(&mut h.fs, &mut h.clock, &mut p.streams, &head, &supplied)
        .unwrap();
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
}

#[test]
fn an_opening_line_that_failed_to_append_is_described_as_reserved_not_delivered() {
    // Codex round 6 on PR #391: when the opening line's append fails, the segment does not hold
    // it, and the receipt step says only that its `seq` was reserved.
    let mut h = host();
    let mut p = proc();
    let (mut run, head, supplied) = prepare(
        &mut h,
        &mut p,
        how("count"),
        configured("narrow", tf(|r| Ok(Some(r)))),
    );
    for op in [Op::Append, Op::CreateNew] {
        h.fs.inject(
            op,
            Paths::Exactly(SEGMENT),
            Fault::Refuse(FsErrorKind::Other, "no space".into()),
            0,
            Some(1),
        )
        .unwrap();
    }
    run.write_head(&mut h.fs, &mut h.clock, &mut p.streams, &head, &supplied)
        .unwrap();
    h.fs.clear_faults();
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert!(
        h.fs.metadata(SEGMENT).is_err()
            || segment(&h)
                .iter()
                .all(|l| l["event"] != "history.transform"),
        "the opening line is not on the stream"
    );
    let receipt = parsed(&receipt_text(&h, &run));
    let step = receipt
        .iter()
        .find(|l| {
            is_step(l)
                && l["decision"]
                    .as_str()
                    .unwrap()
                    .contains("a projection by narrow")
        })
        .expect("the projection step");
    let because = step["because"].as_str().unwrap();
    assert!(because.contains("seq 1 is reserved for"), "{because}");
    assert!(!because.contains("reaches the stream"), "{because}");
}

// flyingrobots/parley-vous#817: parley-vous.lens@2.0.0 uses `uniqueItems: true` on runs[].dropped
// and must sit inside the writer declared-schema subset with zero exemption.

fn lens_2_0_0_body(asker_tool: &str, dropped: &[&str]) -> parley_vous_core::write::Record {
    record(
        &json!({
            "event": "lens",
            "query": {"run": "01M81NYC9E28S33150VJB09002", "seq": 1},
            "asker": {"tool": asker_tool},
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
            "runs": [{
                "run": "01M81NYC9E28S33150VJB09001",
                "reported": {
                    "terminal": "end",
                    "code": 0,
                    "source": {"run": "01M81NYC9E28S33150VJB09001", "seq": 2}
                },
                "assessment": {"status": "succeeded"},
                "dropped": dropped
            }],
            "records": [],
            "_schema": {"id": "parley-vous.lens", "version": "2.0.0"}
        })
        .to_string(),
    )
}

#[test]
fn lens_2_0_0_schema_is_inside_the_writer_subset_without_exemption() {
    let raw = include_str!("../../../schemas/parley-vous.lens.schema.json");
    let schema: Value = serde_json::from_str(raw).unwrap();
    assert_eq!(subset_gap(&schema), None);
}

#[test]
fn projected_and_redacted_lens_2_0_0_lines_validate_without_unchecked_warnings() {
    let lens_schema: Value = serde_json::from_str(include_str!(
        "../../../schemas/parley-vous.lens.schema.json"
    ))
    .unwrap();

    // 1. Valid projection + redaction of a parley-vous.lens@2.0.0 line:
    //    no history.transform_uncheckable, no redaction.schema_unchecked, no output.record_unchecked.
    let mut h = host();
    let mut p = proc();
    let mut cfg = how("count");
    cfg.secrets = &["zq7kx9secret"];
    let mut run = start_with(&mut h, &mut p, cfg, move |run| {
        run.hold_schema("parley-vous.lens", "2.0.0", lens_schema);
        run.project_history(named("identity"), tf(|r| Ok(Some(r))))
            .unwrap();
    });
    let lens_clean = lens_2_0_0_body("check-clean", &["resolved", "argv"]);
    let lens_secret = lens_2_0_0_body("check-zq7kx9secret", &["resolved", "argv"]);
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Stdout,
        &lens_clean,
        &Scrub::Tool,
    )
    .unwrap();
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Stdout,
        &lens_secret,
        &Scrub::Tool,
    )
    .unwrap();
    assert_eq!(end(&mut h, &mut p, &mut run), 0);

    let receipt = receipt_text(&h, &run);
    let stream_text = text(&h, SEGMENT);
    assert!(!receipt.contains("zq7kx9secret"));
    assert!(!stream_text.contains("zq7kx9secret"));
    assert_eq!(withheld_warnings(&receipt), Vec::<Value>::new());
    for sink in [&receipt, &stream(&p, StreamName::Stderr)] {
        for line in parsed(sink) {
            let code = line["code"].as_str().unwrap_or_default();
            assert_ne!(code, TRANSFORM_UNCHECKABLE_CODE, "{line}");
            assert_ne!(code, "redaction.schema_unchecked", "{line}");
            assert_ne!(code, "output.record_unchecked", "{line}");
        }
    }
    let projected_lenses: Vec<Value> = segment(&h)
        .into_iter()
        .filter(|l| l["event"] == "lens")
        .collect();
    assert_eq!(projected_lenses.len(), 2);
    assert_eq!(projected_lenses[0]["asker"]["tool"], "check-clean");
    assert_eq!(projected_lenses[1]["asker"]["tool"], "check-[redacted]");
    assert!(all_valid(&receipt) > 0);
    assert!(all_valid(&stream_text) > 0);

    // 2. A transform that introduces a duplicate into runs[0].dropped is withheld as
    //    history.transform_invalid (not passed, and not history.transform_uncheckable).
    let mut h = host();
    let mut p = proc();
    let duplicate_dropped = tf(|mut r| {
        if r["event"] == "lens" {
            r["runs"][0]["dropped"] = json!(["resolved", "resolved"]);
        }
        Ok(Some(r))
    });
    let mut run = projected_run(&mut h, &mut p, "dup-dropped", duplicate_dropped);
    emit(
        &mut h,
        &mut p,
        &mut run,
        Route::Stdout,
        &lens_2_0_0_body("check-clean", &["resolved", "argv"]),
    );
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let found = withheld_warnings(&receipt_text(&h, &run));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["code"], TRANSFORM_INVALID_CODE);
    assert!(
        segment(&h).iter().all(|l| l["event"] != "lens"),
        "duplicate runs[].dropped must be withheld from history"
    );
}

// Regression tests for flyingrobots/parley-vous#809:
// ProjectionContext::for_line must protect writer-owned identity roots on 2.0.0 records
// (`parley-vous.cache.hit@2.0.0`, `parley-vous.history.transform@2.0.0`) as well as 1.0.0.

#[test]
fn declared_projection_protects_cache_hit_2_0_0_identity_roots() {
    let hex = format!("{}deadbeef{}", "a".repeat(28), "b".repeat(28));
    let mut h = host();
    let mut p = proc();
    let mut run = start_with(&mut h, &mut p, how("count"), |run| {
        let proj = DeclaredProjection::new(&[
            "inv-secret-200",
            "core/1",
            "receipt-bytes/1",
            "sha256",
            "deadbeef",
            "receipt_id",
            "private-host",
            "extra-secret",
        ])
        .unwrap();
        run.project_history(DeclaredProjection::identity(), Box::new(proj))
            .unwrap();
    });
    let cache_hit = record(
        &json!({
            "event": "cache.hit",
            "inv": "sha256:inv-secret-200",
            "inv_derivation": "core/1",
            "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
            "receipt_id": {
                "over": "receipt-bytes/1",
                "alg": "sha256",
                "hex": hex,
                "note": "extra-secret"
            },
            "receipt": "/home/private-host/receipt.jsonl",
            "_schema": {"id": "parley-vous.cache.hit", "version": "2.0.0"}
        })
        .to_string(),
    );
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Receipt,
        &cache_hit,
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    assert_eq!(end(&mut h, &mut p, &mut run), 0);

    let receipt = receipt_text(&h, &run);
    assert_eq!(
        withheld_warnings(&receipt),
        Vec::<Value>::new(),
        "cache.hit@2.0.0 must not be withheld when secrets overlap writer identity roots"
    );
    let projected = segment(&h)
        .into_iter()
        .find(|l| l["event"] == "cache.hit")
        .expect("cache.hit@2.0.0 must reach the projected history segment");
    assert_eq!(projected["inv"], "sha256:inv-secret-200");
    assert_eq!(projected["inv_derivation"], "core/1");
    assert_eq!(projected["receipt_id"]["over"], "receipt-bytes/1");
    assert_eq!(projected["receipt_id"]["alg"], "sha256");
    assert_eq!(projected["receipt_id"]["hex"], hex);
    // Free / non-identity fields remain scrubbed on the projected copy.
    assert_eq!(projected["receipt"], "/home/[redacted]/receipt.jsonl");
    assert_eq!(projected["receipt_id"]["note"], "[redacted]");
    assert!(all_valid(&text(&h, SEGMENT)) > 0);
    assert!(all_valid(&receipt) > 0);
}

#[test]
fn declared_projection_protects_history_transform_2_0_0_identity_roots() {
    let digest = format!("{}cafebabe{}", "1".repeat(28), "2".repeat(28));
    let mut h = host();
    let mut p = proc();
    let mut run = start_with(&mut h, &mut p, how("count"), |run| {
        let proj = DeclaredProjection::new(&["narrow-secret", "cafebabe", "ext-secret"]).unwrap();
        run.project_history(DeclaredProjection::identity(), Box::new(proj))
            .unwrap();
    });
    let transform_record = record(
        &json!({
            "event": "history.transform",
            "name": "narrow-secret",
            "sha256": digest,
            "losses": {"known": "unknown"},
            "note": "ext-secret",
            "_schema": {"id": "parley-vous.history.transform", "version": "2.0.0"}
        })
        .to_string(),
    );
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Receipt,
        &transform_record,
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    assert_eq!(end(&mut h, &mut p, &mut run), 0);

    let receipt = receipt_text(&h, &run);
    assert_eq!(
        withheld_warnings(&receipt),
        Vec::<Value>::new(),
        "history.transform@2.0.0 must not be withheld when secrets overlap name or sha256"
    );
    // Skip seq 1 (the stream's own opening line) and inspect the emitted record.
    let projected = segment(&h)
        .into_iter()
        .find(|l| l["event"] == "history.transform" && l["seq"].as_u64().unwrap() > 1)
        .expect("emitted history.transform@2.0.0 must reach the projected history segment");
    assert_eq!(projected["name"], "narrow-secret");
    assert_eq!(projected["sha256"], digest);
    assert_eq!(projected["note"], "[redacted]");
    assert!(all_valid(&text(&h, SEGMENT)) > 0);
    assert!(all_valid(&receipt) > 0);
}

#[test]
fn declared_projection_does_not_protect_tool_cache_hit_2_0_0_or_undeclared_1_0_0_extensions() {
    let hex = format!("{}deadbeef{}", "c".repeat(28), "d".repeat(28));

    // A tool-emitted `cache.hit@2.0.0` (`Scrub::Tool`) gets no writer identity protection:
    // `DeclaredProjection` scrubs `receipt_id.hex`, breaking `parley-vous-hex`, so the line is
    // withheld as `history.transform_invalid`.
    let mut h = host();
    let mut p = proc();
    let mut run = start_with(&mut h, &mut p, how("count"), |run| {
        let proj = DeclaredProjection::new(&["deadbeef"]).unwrap();
        run.project_history(DeclaredProjection::identity(), Box::new(proj))
            .unwrap();
    });
    let tool_cache_hit = record(
        &json!({
            "event": "cache.hit",
            "inv": "sha256:tool-inv",
            "inv_derivation": "core/1",
            "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
            "receipt_id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": hex},
            "_schema": {"id": "parley-vous.cache.hit", "version": "2.0.0"}
        })
        .to_string(),
    );
    emit(&mut h, &mut p, &mut run, Route::Receipt, &tool_cache_hit);
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    assert!(
        segment(&h).iter().all(|l| l["event"] != "cache.hit"),
        "tool-emitted cache.hit@2.0.0 must be withheld when hex is scrubbed"
    );
    let found = withheld_warnings(&receipt_text(&h, &run));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["code"], TRANSFORM_INVALID_CODE);

    // On a writer-built `cache.hit@1.0.0`, `inv` is protected, while undeclared 2.0.0-only
    // extension fields (`inv_derivation`, `receipt_id`) are scrubbed as free data.
    let mut h = host();
    let mut p = proc();
    let mut run = start_with(&mut h, &mut p, how("count"), |run| {
        let proj = DeclaredProjection::new(&["inv-v1", "deriv-v1", "hex-v1"]).unwrap();
        run.project_history(DeclaredProjection::identity(), Box::new(proj))
            .unwrap();
    });
    let v1_cache_hit = record(
        &json!({
            "event": "cache.hit",
            "inv": "sha256:inv-v1",
            "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
            "receipt": "/work/r.jsonl",
            "inv_derivation": "deriv-v1",
            "receipt_id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": "hex-v1"},
            "_schema": {"id": "parley-vous.cache.hit", "version": "1.0.0"}
        })
        .to_string(),
    );
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Receipt,
        &v1_cache_hit,
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let projected = segment(&h)
        .into_iter()
        .find(|l| l["event"] == "cache.hit")
        .expect("cache.hit@1.0.0 must reach the projected history segment");
    assert_eq!(projected["inv"], "sha256:inv-v1");
    assert_eq!(projected["inv_derivation"], "[redacted]");
    assert_eq!(projected["receipt_id"]["hex"], "[redacted]");
}

#[test]
fn declared_projection_protects_1_0_0_derivation_and_completeness_roots() {
    let mut h = host();
    let mut p = proc();
    let mut run = start_with(&mut h, &mut p, how("count"), |run| {
        let proj =
            DeclaredProjection::new(&["core/1", "claimed_complete", "known_partial"]).unwrap();
        run.project_history(DeclaredProjection::identity(), Box::new(proj))
            .unwrap();
    });
    let inputs_record = record(
        &json!({
            "event": "receipt.inputs",
            "inputs": [],
            "inv": "sha256:1234",
            "inv_derivation": "core/1",
            "complete": "known_partial",
            "_schema": {"id": "parley-vous.receipt.inputs", "version": "1.0.0"}
        })
        .to_string(),
    );
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Receipt,
        &inputs_record,
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    run.record_output(ObservedOutput {
        path: String::from("/work/out.txt"),
        effect: OutputEffect::Produce {
            bytes: b"hello".to_vec(),
        },
    })
    .unwrap();
    run.emit_outputs(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Some(CompletenessClaim::ClaimedComplete),
    )
    .unwrap();
    assert_eq!(end(&mut h, &mut p, &mut run), 0);

    let receipt = receipt_text(&h, &run);
    assert_eq!(withheld_warnings(&receipt), Vec::<Value>::new());
    let lines = segment(&h);
    let projected_inputs = lines
        .iter()
        .find(|l| l["event"] == "receipt.inputs")
        .expect("receipt.inputs@1.0.0 must reach segment");
    assert_eq!(projected_inputs["inv_derivation"], "core/1");
    assert_eq!(projected_inputs["complete"], "known_partial");
    let projected_outputs = lines
        .iter()
        .find(|l| l["event"] == "receipt.outputs")
        .expect("receipt.outputs@1.0.0 must reach segment");
    assert_eq!(projected_outputs["complete"], "claimed_complete");
    assert!(all_valid(&text(&h, SEGMENT)) > 0);
}

#[test]
fn declared_projection_does_not_silently_corrupt_2_0_0_string_identity_roots() {
    // Secrets overlap only non-format-constrained identity fields (`inv`, `inv_derivation`,
    // `receipt_id.over`, `receipt_id.alg` on `cache.hit@2.0.0`, and `name` on
    // `history.transform@2.0.0`), which without protection would be silently scrubbed to
    // `[redacted]` and still pass schema validation.
    let hex = "0".repeat(64);
    let mut h = host();
    let mut p = proc();
    let mut run = start_with(&mut h, &mut p, how("count"), |run| {
        let proj = DeclaredProjection::new(&[
            "inv-only-200",
            "core/1",
            "receipt-bytes/1",
            "sha256",
            "transform-label",
        ])
        .unwrap();
        run.project_history(DeclaredProjection::identity(), Box::new(proj))
            .unwrap();
    });
    let cache_hit = record(
        &json!({
            "event": "cache.hit",
            "inv": "inv-only-200",
            "inv_derivation": "core/1",
            "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
            "receipt_id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": hex},
            "_schema": {"id": "parley-vous.cache.hit", "version": "2.0.0"}
        })
        .to_string(),
    );
    let transform_record = record(
        &json!({
            "event": "history.transform",
            "name": "transform-label",
            "sha256": hex,
            "losses": {"known": "unknown"},
            "_schema": {"id": "parley-vous.history.transform", "version": "2.0.0"}
        })
        .to_string(),
    );
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Receipt,
        &cache_hit,
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Receipt,
        &transform_record,
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    assert_eq!(end(&mut h, &mut p, &mut run), 0);

    let lines = segment(&h);
    let projected_hit = lines
        .iter()
        .find(|l| l["event"] == "cache.hit")
        .expect("cache.hit@2.0.0 in segment");
    assert_eq!(projected_hit["inv"], "inv-only-200");
    assert_eq!(projected_hit["inv_derivation"], "core/1");
    assert_eq!(projected_hit["receipt_id"]["over"], "receipt-bytes/1");
    assert_eq!(projected_hit["receipt_id"]["alg"], "sha256");

    let projected_tf = lines
        .iter()
        .find(|l| l["event"] == "history.transform" && l["seq"].as_u64().unwrap() > 1)
        .expect("history.transform@2.0.0 in segment");
    assert_eq!(projected_tf["name"], "transform-label");
}

fn receipt_id_fixture_records(hex_with_secret: &str) -> Vec<parley_vous_core::write::Record> {
    vec![
        record(
            &json!({
                "event": "cache.hit", "inv": "sha256:v1-run",
                "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV", "receipt": "/work/r1.jsonl",
                "receipt_id": {"over": "over-secret", "alg": "alg-secret", "hex": "deadbeef"},
                "_schema": {"id": "parley-vous.cache.hit", "version": "1.0.0"}
            })
            .to_string(),
        ),
        record(
            &json!({
                "event": "cache.hit", "inv": "sha256:v1-proj",
                "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV", "receipt": "/work/r2.jsonl",
                "receipt_id": {"over": "proj-over", "alg": "proj-alg", "hex": "proj-hex"},
                "_schema": {"id": "parley-vous.cache.hit", "version": "1.0.0"}
            })
            .to_string(),
        ),
        record(
            &json!({
                "event": "receipt.step", "decision": "inspect", "because": "check extension",
                "receipt_id": {"over": "over-secret", "alg": "alg-secret", "hex": "deadbeef"},
                "_schema": {"id": "parley-vous.receipt.step", "version": "1.0.0"}
            })
            .to_string(),
        ),
        record(
            &json!({
                "event": "cache.hit", "inv": "inv-over-secret", "inv_derivation": "alg-secret/1",
                "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
                "receipt_id": {
                    "over": "over-secret", "alg": "alg-secret",
                    "hex": hex_with_secret, "note": "over-secret"
                },
                "_schema": {"id": "parley-vous.cache.hit", "version": "2.0.0"}
            })
            .to_string(),
        ),
        record(
            &json!({
                "event": "cache.hit", "inv": "sha256:v3-future",
                "served_run": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
                "receipt_id": {"over": "over-secret", "alg": "alg-secret", "hex": "deadbeef"},
                "_schema": {"id": "parley-vous.cache.hit", "version": "3.0.0"}
            })
            .to_string(),
        ),
    ]
}

#[test]
fn writer_scrub_redacts_receipt_id_extensions_on_non_owning_schemas_and_preserves_cache_hit_2_0_0()
{
    // Regression test for PR #841 Codex P1 finding: `/receipt_id/{over,alg,hex}` must only be
    // exempted on schemas that own `receipt_id` (`parley-vous.cache.hit@2.0.0`), never globally
    // in `Scrub::Writer` mode on non-owning schemas (`cache.hit@1.0.0`, `receipt.step@1.0.0`,
    // `cache.hit@3.0.0`).
    let hex_with_secret = format!("{}deadbeef{}", "a".repeat(28), "b".repeat(28));
    let mut h = host();
    let mut p = proc();
    let mut cfg = how("count");
    cfg.secrets = &["over-secret", "alg-secret", "deadbeef"];
    let mut run = start_with(&mut h, &mut p, cfg, |run| {
        let proj = DeclaredProjection::new(&[
            "over-secret",
            "alg-secret",
            "deadbeef",
            "proj-over",
            "proj-alg",
            "proj-hex",
            "receipt_id",
        ])
        .unwrap();
        run.project_history(DeclaredProjection::identity(), Box::new(proj))
            .unwrap();
    });

    for rec in &receipt_id_fixture_records(&hex_with_secret) {
        run.emit(
            &mut h.fs,
            &mut h.clock,
            &mut p.streams,
            Route::Receipt,
            rec,
            &Scrub::Writer { verbatim: &[] },
        )
        .unwrap();
    }
    assert_eq!(end(&mut h, &mut p, &mut run), 0);

    let receipt = parsed(&receipt_text(&h, &run));
    let stream_lines = segment(&h);

    for (label, found) in [
        (
            "cache.hit@1.0.0",
            receipt
                .iter()
                .find(|l| l["event"] == "cache.hit" && l["inv"] == "sha256:v1-run")
                .unwrap(),
        ),
        (
            "receipt.step@1.0.0",
            receipt
                .iter()
                .find(|l| l["event"] == "receipt.step" && l["decision"] == "inspect")
                .unwrap(),
        ),
        (
            "cache.hit@3.0.0",
            receipt
                .iter()
                .find(|l| l["event"] == "cache.hit" && l["_schema"]["version"] == "3.0.0")
                .unwrap(),
        ),
    ] {
        assert_eq!(found["receipt_id"]["over"], "[redacted]", "{label}");
        assert_eq!(found["receipt_id"]["alg"], "[redacted]", "{label}");
        assert_eq!(found["receipt_id"]["hex"], "[redacted]", "{label}");
    }

    // Non-owning `cache.hit@1.0.0`: projection secrets rename `"receipt_id"` key and scrub values.
    let proj_v1 = stream_lines
        .iter()
        .find(|l| l["event"] == "cache.hit" && l["inv"] == "sha256:v1-proj")
        .expect("v1 proj cache.hit in segment");
    assert!(proj_v1.get("receipt_id").is_none());
    assert_eq!(
        proj_v1["[redacted]"],
        json!({"over": "[redacted]", "alg": "[redacted]", "hex": "[redacted]"})
    );

    // Owning `cache.hit@2.0.0`: commitment fields survive both receipt write and projection;
    // free extension `receipt_id.note` is redacted in both.
    for (label, lines) in [("receipt", &receipt), ("segment", &stream_lines)] {
        let hit = lines
            .iter()
            .find(|l| l["event"] == "cache.hit" && l["_schema"]["version"] == "2.0.0")
            .unwrap_or_else(|| panic!("cache.hit@2.0.0 in {label}"));
        assert_eq!(hit["inv"], "inv-over-secret", "{label}");
        assert_eq!(hit["inv_derivation"], "alg-secret/1", "{label}");
        assert_eq!(hit["receipt_id"]["over"], "over-secret", "{label}");
        assert_eq!(hit["receipt_id"]["alg"], "alg-secret", "{label}");
        assert_eq!(hit["receipt_id"]["hex"], hex_with_secret, "{label}");
        assert_eq!(hit["receipt_id"]["note"], "[redacted]", "{label}");
    }
}

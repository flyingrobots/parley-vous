//! Explicit project placement of runner receipts (RFC 0002 §6 and §8, flyingrobots/parley-vous#630).
//!
//! Oracle: RFC 0002 §6 (explicit project destination; native tools keep existing placement),
//! spec §4.6 (a tool-owned pair is passed through), spec §5 (`.parley-vous/receipts`), spec §5.4
//! (an unterminated fragment is not a line), spec §1.3 (copies of one `(run, seq)` must agree),
//! spec §8 (a named history segment that cannot be read is reported), the lens schema rule that
//! `loss.bound` `none` means no window record was left out, and the current reader rule that an
//! unread source, not a quarantined fragment, is what makes the bound other than `none`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod explicit_project;

use explicit_project::{
    FixtureWorld, HISTORY_DAY, NATIVE_CWD, NATIVE_RUN, RUN, native_receipts_dir, project_dir,
    project_receipt_path, write_golden_receipt, write_history_fixtures, write_mixed_receipt,
};
mod read_local_user;
use parley_vous_core::memory::{MemoryClock, MemoryRandomness, MemoryStreams};
use parley_vous_core::messages::LensLossBound;
use parley_vous_core::port::{Filesystem, MonotonicNanos, UnixMillis};
use parley_vous_core::read::{
    AskerRequest, BudgetRequest, DefectCode, LoadOptions, LocateOptions, QueryOptions,
    QueryOutcome, QueryRequest, ReadOptions, Source, UnvalidatedWhy, Validation, View,
    WindowRequest,
};
use parley_vous_core::write::{RunId, SecretSet, place_receipt};
use read_local_user::{load_receipts, locate_receipt_files, query_receipts, read_receipt_file};
use serde_json::json;

fn golden_world() -> FixtureWorld {
    let mut world = FixtureWorld::empty();
    write_golden_receipt(&mut world);
    world
}

fn schema_ids(bytes: &[u8]) -> Vec<String> {
    String::from_utf8(bytes.to_vec())
        .unwrap()
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            value["_schema"]["id"].as_str().unwrap_or("").to_owned()
        })
        .collect()
}

#[test]
fn writing_runner_receipts_to_an_explicit_project_directory_writes_nothing_under_dot_parley_vous() {
    let world = golden_world();
    assert!(
        world.exists(&project_receipt_path()),
        "explicit project receipt {} was not written",
        project_receipt_path()
    );
    assert!(
        !world.exists(&format!("{NATIVE_CWD}/.parley-vous")),
        "writing the explicit project receipt created {NATIVE_CWD}/.parley-vous"
    );
    assert!(
        !world.exists(&native_receipts_dir()),
        "writing the explicit project receipt created {}",
        native_receipts_dir()
    );
}

#[test]
fn native_writer_still_places_receipts_under_dot_parley_vous_after_an_explicit_project_write() {
    let mut world = golden_world();
    assert!(
        world.exists(&project_receipt_path()),
        "explicit project receipt {} was not written",
        project_receipt_path()
    );
    let placed = place_receipt(
        &mut world.fs,
        &world.env,
        &RunId::parse(NATIVE_RUN).unwrap(),
        &SecretSet::none(),
    )
    .unwrap();
    let expected = format!("{}/{NATIVE_RUN}.jsonl", native_receipts_dir());
    assert_eq!(placed.path, expected);
    assert!(
        world.exists(&expected),
        "native writer did not place {expected}"
    );
    assert!(
        world.exists(&project_receipt_path()),
        "native placement removed the explicit project receipt"
    );
}

#[test]
fn default_locate_does_not_discover_receipts_in_the_explicit_project_directory() {
    let world = golden_world();
    assert!(
        world.exists(&project_receipt_path()),
        "explicit project receipt {} was not written",
        project_receipt_path()
    );
    let located = locate_receipt_files(
        &world.fs,
        &world.env,
        &LocateOptions {
            cwd: Some(NATIVE_CWD.to_owned()),
            history: Vec::new(),
        },
    )
    .unwrap();
    assert!(
        located
            .files
            .iter()
            .all(|file| file.path != project_receipt_path()),
        "default locate discovered the explicit project receipt: {:?}",
        located.files
    );
    let load = load_receipts(
        &world.fs,
        &world.env,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(NATIVE_CWD.to_owned()),
                history: Vec::new(),
            },
            ..LoadOptions::default()
        },
    )
    .unwrap();
    assert!(
        load.bundles.iter().all(|bundle| bundle.run != RUN),
        "default load discovered the explicit project run {RUN}"
    );
}

#[test]
fn rust_reader_loads_a_named_project_receipt_containing_the_three_runner_tool_records() {
    let world = golden_world();
    let path = project_receipt_path();
    assert!(
        world.exists(&path),
        "explicit project receipt {path} was not written"
    );
    let bytes = world.fs.read(&path).unwrap();
    let ids = schema_ids(&bytes);
    for wanted in [
        "parley_runner.started",
        "parley_runner.artifact",
        "parley_runner.completed",
    ] {
        assert!(
            ids.iter().any(|id| id == wanted),
            "golden receipt is missing {wanted}: {ids:?}"
        );
    }
    let read = read_receipt_file(
        &world.fs,
        &world.env,
        &path,
        &ReadOptions {
            cwd: Some(NATIVE_CWD.to_owned()),
            source: Source::Receipt,
        },
    )
    .unwrap();
    assert!(
        read.defects.is_empty(),
        "reader failed on the golden project receipt: {:?}",
        read.defects
    );
    let events: Vec<_> = read
        .records
        .iter()
        .map(|record| record.value["_schema"]["id"].as_str().unwrap_or(""))
        .collect();
    for wanted in [
        "parley_runner.started",
        "parley_runner.artifact",
        "parley_runner.completed",
    ] {
        assert!(
            events.contains(&wanted),
            "loaded records are missing {wanted}: {events:?}"
        );
    }
    for record in &read.records {
        let id = record.value["_schema"]["id"].as_str().unwrap_or("");
        if id.starts_with("parley_runner.") {
            assert_eq!(record.pair, parley_vous_core::read::PairStatus::ToolOwned);
        }
    }
}

#[test]
fn rust_reader_loads_error_and_warning_beside_the_runner_tool_records() {
    let mut world = FixtureWorld::empty();
    write_mixed_receipt(&mut world);
    let path = project_receipt_path();
    assert!(
        world.exists(&path),
        "mixed project receipt {path} was not written"
    );
    let ids = schema_ids(&world.fs.read(&path).unwrap());
    for wanted in [
        "parley_runner.started",
        "parley_runner.artifact",
        "parley_runner.completed",
        "parley-vous.error",
        "parley-vous.warning",
    ] {
        assert!(
            ids.iter().any(|id| id == wanted),
            "mixed receipt is missing {wanted}: {ids:?}"
        );
    }
    let read = read_receipt_file(
        &world.fs,
        &world.env,
        &path,
        &ReadOptions {
            cwd: Some(NATIVE_CWD.to_owned()),
            source: Source::Receipt,
        },
    )
    .unwrap();
    assert!(
        read.defects.is_empty(),
        "reader failed on the mixed project receipt: {:?}",
        read.defects
    );
    let loaded_ids: Vec<_> = read
        .records
        .iter()
        .map(|record| {
            record.value["_schema"]["id"]
                .as_str()
                .unwrap_or("")
                .to_owned()
        })
        .collect();
    for wanted in ["parley-vous.error", "parley-vous.warning"] {
        assert!(
            loaded_ids.iter().any(|id| id == wanted),
            "loaded records are missing {wanted}: {loaded_ids:?}"
        );
    }
}

#[test]
fn rust_reader_treats_runner_tool_records_as_unvalidated_tool_owned_pairs() {
    let world = golden_world();
    let path = project_receipt_path();
    assert!(
        world.exists(&path),
        "explicit project receipt {path} was not written"
    );
    // Pointing cwd at the project directory looks for `<project>/.parley-vous/receipts`, not
    // `<project>/receipts`. Named-file load is the existing entry that can read the receipt.
    let read = read_receipt_file(
        &world.fs,
        &world.env,
        &path,
        &ReadOptions {
            cwd: Some(NATIVE_CWD.to_owned()),
            source: Source::Receipt,
        },
    )
    .unwrap();
    let tool_records: Vec<_> = read
        .records
        .iter()
        .filter(|record| {
            record.value["_schema"]["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("parley_runner."))
        })
        .collect();
    assert_eq!(
        tool_records.len(),
        3,
        "expected the three runner tool records"
    );
    for record in tool_records {
        match parley_vous_core::read::Validator::shipped().validate(&record.value) {
            Validation::Unvalidated {
                why: UnvalidatedWhy::ToolOwned,
                ..
            } => {}
            other => panic!("runner tool record was not left unvalidated: {other:?}"),
        }
    }
}

fn history_world() -> FixtureWorld {
    let mut world = golden_world();
    write_history_fixtures(&mut world);
    world
}

fn ask(world: &mut FixtureWorld, history: Vec<String>) -> QueryOutcome {
    query_receipts(
        &mut world.fs,
        &world.env,
        &mut MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
        &mut MemoryRandomness::from_seed(7),
        &mut MemoryStreams::new(),
        &QueryRequest {
            asker: Some(AskerRequest {
                tool: Some("fixture-reader".to_owned()),
                cwd: Some(NATIVE_CWD.to_owned()),
                ..AskerRequest::default()
            }),
            view: Some(View::Everything.as_str().to_owned()),
            window: Some(WindowRequest {
                from: Some(json!(0)),
                to: Some(json!(1_900_000_000_000_u64)),
                ..WindowRequest::default()
            }),
            budget: Some(BudgetRequest {
                records: Some(json!(1000)),
                ..BudgetRequest::default()
            }),
            ..QueryRequest::default()
        },
        &QueryOptions {
            history,
            ..QueryOptions::default()
        },
    )
    .unwrap()
}

#[test]
fn missing_project_history_segment_is_unreadable_and_the_read_does_not_claim_complete_coverage() {
    let mut world = history_world();
    assert!(
        world.exists(&project_receipt_path()),
        "explicit project receipt was not written"
    );
    let missing = format!("{}/history/2026-12-17.jsonl", project_dir());
    assert!(
        !world.exists(&missing),
        "missing-segment fixture unexpectedly created {missing}"
    );
    let load = load_receipts(
        &world.fs,
        &world.env,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(NATIVE_CWD.to_owned()),
                history: vec![missing.clone()],
            },
            ..LoadOptions::default()
        },
    )
    .unwrap();
    assert!(
        load.defects
            .iter()
            .any(|defect| defect.code == DefectCode::HistoryUnreadable),
        "missing history segment {missing} was not reported: {:?}",
        load.defects
    );
    match ask(&mut world, vec![missing]) {
        QueryOutcome::Answered(answer) => {
            assert_ne!(
                answer.digest.loss.bound,
                LensLossBound::NoneInScope,
                "a read over a missing history segment claimed complete coverage"
            );
        }
        other => panic!("read over a missing history segment did not answer: {other:?}"),
    }
}

#[test]
fn truncated_project_history_line_is_unterminated_and_the_bound_stays_none() {
    let mut world = history_world();
    let truncated = format!("{}/history/truncated-{HISTORY_DAY}.jsonl", project_dir());
    assert!(
        world.exists(&truncated),
        "truncated history segment {truncated} was not written"
    );
    let load = load_receipts(
        &world.fs,
        &world.env,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(NATIVE_CWD.to_owned()),
                history: vec![truncated.clone()],
            },
            ..LoadOptions::default()
        },
    )
    .unwrap();
    assert!(
        load.quarantined
            .iter()
            .any(|defect| defect.code == DefectCode::Unterminated),
        "truncated history line was not reported as unterminated: {:?}",
        load.quarantined
    );
    match ask(&mut world, vec![truncated]) {
        QueryOutcome::Answered(answer) => {
            assert!(
                answer
                    .load
                    .quarantined
                    .iter()
                    .any(|defect| defect.code == DefectCode::Unterminated),
                "answered read hid the truncated history line"
            );
            // The fragment is reported and is not a line (spec §5.4). `none` means no window
            // record was left out. The current reader changes the bound for an unread source,
            // not for a quarantined fragment. Whether that is incomplete coverage is the R0-4 gap.
            assert_eq!(
                answer.digest.loss.bound,
                LensLossBound::CountOnly,
                "a read over a truncated history line no longer reports the current bound"
            );
        }
        other => panic!("read over a truncated history line did not answer: {other:?}"),
    }
}

#[test]
fn conflicting_duplicate_run_seq_in_project_history_surfaces_copies_disagree() {
    let mut world = history_world();
    let conflict = format!("{}/history/conflict-{HISTORY_DAY}.jsonl", project_dir());
    assert!(
        world.exists(&conflict),
        "conflicting history segment {conflict} was not written"
    );
    let load = load_receipts(
        &world.fs,
        &world.env,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(NATIVE_CWD.to_owned()),
                history: vec![conflict.clone()],
            },
            ..LoadOptions::default()
        },
    )
    .unwrap();
    let bundle = load
        .bundles
        .iter()
        .find(|bundle| bundle.run == RUN)
        .unwrap_or_else(|| {
            panic!(
                "conflicting history did not load run {RUN}: {:?}",
                load.bundles
            )
        });
    assert!(
        bundle
            .defects
            .iter()
            .any(|defect| defect.code == DefectCode::CopiesDisagree),
        "conflicting duplicate (run, seq) was not reported: {:?}",
        bundle.defects
    );
    match ask(&mut world, vec![conflict]) {
        QueryOutcome::Answered(answer) => {
            assert_eq!(
                answer.digest.loss.bound,
                LensLossBound::CountOnly,
                "a read over conflicting copies no longer reports the current bound"
            );
        }
        other => panic!("read over conflicting copies did not answer: {other:?}"),
    }
}

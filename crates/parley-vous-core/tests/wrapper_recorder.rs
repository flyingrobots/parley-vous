//! Wrapper-to-recorder compatibility fixtures (RFC 0002 §§3–5 and §8, flyingrobots/parley-vous#629).
//!
//! The outer wrapper is simulated: no child process and no PTY. Recorder bytes go to dedicated
//! sinks. Child stdout and stderr are separate buffers. Oracle: ADR 0012's contract boundary,
//! spec §3.2–§3.4, and the three `parley_runner.*` schemas.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

#[path = "wrapper_recorder/harness.rs"]
mod harness;

use harness::{CHILD_STDERR, CHILD_STDOUT, Outcome, SECRET};
use serde_json::Value;

fn events(lines: &[Value]) -> Vec<&str> {
    lines
        .iter()
        .map(|line| line["event"].as_str().unwrap_or(""))
        .collect()
}

fn end_line(outcome: &Outcome) -> Value {
    outcome
        .stdout_lines()
        .into_iter()
        .chain(outcome.receipt_lines())
        .find(|line| line["event"] == "end")
        .unwrap_or_else(|| panic!("no end line in recorder stdout or receipt"))
}

fn recorder_bytes_in(buffer: &[u8]) -> bool {
    let text = String::from_utf8_lossy(buffer);
    text.contains("\"event\"")
        || text.contains("parley-vous.")
        || text.contains("parley_runner.")
        || text.contains("startup.failed")
}

fn assert_child_console_has_no_recorder_bytes(outcome: &Outcome) {
    assert!(
        !recorder_bytes_in(&outcome.child_stdout),
        "recorder bytes entered child stdout: {:?}",
        String::from_utf8_lossy(&outcome.child_stdout)
    );
    assert!(
        !recorder_bytes_in(&outcome.child_stderr),
        "recorder bytes entered child stderr: {:?}",
        String::from_utf8_lossy(&outcome.child_stderr)
    );
}

fn protocol_end_statuses(outcome: &Outcome) -> Vec<i64> {
    outcome
        .stdout_lines()
        .into_iter()
        .chain(outcome.stderr_lines())
        .chain(outcome.receipt_lines())
        .filter(|line| line["event"] == "end")
        .filter_map(|line| line["status"].as_i64())
        .collect()
}

#[test]
fn healthy_child_exit_0_ends_with_status_0_and_outer_wrapper_returns_0() {
    let outcome = harness::healthy_child_exit_0();
    assert_eq!(outcome.outer_exit, Some(0));
    assert_eq!(outcome.recorder_status, Some(0));
    let end = end_line(&outcome);
    assert_eq!(end["status"], 0);
    assert_ne!(end["status"], 3);
    assert_child_console_has_no_recorder_bytes(&outcome);
}

#[test]
fn child_exit_3_records_child_code_3_a_structured_error_and_end_status_2() {
    let outcome = harness::child_exit_3();
    assert_eq!(
        outcome.outer_exit,
        Some(3),
        "the outer wrapper returns the child's code"
    );
    assert_eq!(outcome.recorder_status, Some(2));
    let receipt = outcome.receipt_lines();
    let completed = receipt
        .iter()
        .find(|line| line["event"] == "runner.completed")
        .expect("parley_runner.completed");
    assert_eq!(completed["termination"]["kind"], "exit_code");
    assert_eq!(completed["termination"]["code"], 3);
    assert!(
        receipt
            .iter()
            .any(|line| line["event"] == "error" && line["_schema"]["id"] == "parley-vous.error"),
        "a structured parley-vous.error is required: {receipt:?}"
    );
    let end = end_line(&outcome);
    assert_eq!(end["status"], 2);
    assert_ne!(end["status"], 3, "protocol end status is never 3");
    for status in protocol_end_statuses(&outcome) {
        assert_ne!(status, 3, "protocol end status is never 3");
    }
}

#[test]
fn protocol_end_status_is_never_3() {
    let outcome = harness::protocol_end_status_3();
    assert!(
        outcome.reserved_status_3_refused,
        "end(3) must be refused; status 3 is reserved for a startup failure"
    );
    assert!(
        protocol_end_statuses(&outcome)
            .iter()
            .all(|status| *status != 3)
    );
}

#[test]
fn recorder_bytes_never_enter_child_stdout_or_stderr_across_the_lifecycle() {
    let outcome = harness::lifecycle_with_warning_and_error();
    assert_eq!(outcome.child_stdout, CHILD_STDOUT);
    assert_eq!(outcome.child_stderr, CHILD_STDERR);
    assert_child_console_has_no_recorder_bytes(&outcome);
    let stdout_lines = outcome.stdout_lines();
    let stderr_lines = outcome.stderr_lines();
    let stdout = events(&stdout_lines);
    let stderr = events(&stderr_lines);
    assert!(stdout.contains(&"run"), "start wrote bootstrap: {stdout:?}");
    assert!(
        stdout.contains(&"runner.started"),
        "emit wrote a runner record: {stdout:?}"
    );
    assert!(
        stderr.contains(&"warning"),
        "warning reached dedicated stderr: {stderr:?}"
    );
    assert!(
        stderr.contains(&"error"),
        "error reached dedicated stderr: {stderr:?}"
    );
    assert!(
        stdout.contains(&"end"),
        "end reached dedicated stdout: {stdout:?}"
    );
}

#[test]
fn discovery_run_writes_protocol_lines_to_dedicated_sinks_only() {
    let outcome = harness::discovery_run();
    assert_eq!(outcome.start_code.as_deref(), Some("run.discovered"));
    assert_eq!(outcome.recorder_status, Some(0));
    let stdout_lines = outcome.stdout_lines();
    let stdout = events(&stdout_lines);
    assert_eq!(stdout.first().copied(), Some("run"));
    assert!(stdout.contains(&"command"), "{stdout:?}");
    assert!(stdout.contains(&"schema"), "{stdout:?}");
    assert_eq!(stdout.last().copied(), Some("end"));
    assert_child_console_has_no_recorder_bytes(&outcome);
    assert!(
        outcome.child_stdout.is_empty() && outcome.child_stderr.is_empty(),
        "discovery does not simulate a child"
    );
}

#[test]
fn valid_redacted_runner_records_are_written_without_the_declared_secret() {
    let outcome = harness::redacted_runner_records();
    let receipt = outcome.receipt_lines();
    let started = receipt
        .iter()
        .find(|line| line["event"] == "runner.started")
        .expect("valid runner.started");
    let completed = receipt
        .iter()
        .find(|line| line["event"] == "runner.completed")
        .expect("valid runner.completed");
    assert_eq!(started["_schema"]["id"], "parley_runner.started");
    assert_eq!(completed["_schema"]["id"], "parley_runner.completed");
    let everywhere = format!(
        "{}{}{}",
        outcome.recorder_stdout, outcome.recorder_stderr, outcome.receipt
    );
    assert!(
        !everywhere.contains(SECRET),
        "declared secret leaked into recorder output: {everywhere}"
    );
    assert!(
        everywhere.contains("[redacted]"),
        "writer must replace the declared secret: {everywhere}"
    );
}

#[test]
fn declared_secret_in_runner_args_and_metadata_is_redacted_independently_of_any_artifact_filter() {
    // No artifact byte filter runs in this fixture. Receipt redaction is the writer's.
    let outcome = harness::redacted_runner_records();
    let started = outcome
        .receipt_lines()
        .into_iter()
        .find(|line| line["event"] == "runner.started")
        .expect("runner.started");
    let args = started["request"]["args"].to_string();
    assert!(
        !args.contains(SECRET),
        "secret remained in runner args: {args}"
    );
    assert!(
        args.contains("[redacted]"),
        "runner args were not redacted: {args}"
    );
    let metadata = started
        .get("note")
        .or_else(|| started.get("future_extension"))
        .cloned()
        .unwrap_or(Value::Null)
        .to_string();
    assert!(
        !metadata.contains(SECRET),
        "secret remained in runner metadata: {metadata}"
    );
}

#[test]
fn end_redacted_matches_core_receipt_rules() {
    let redacted = harness::redacted_runner_records();
    let end = end_line(&redacted);
    let head = redacted
        .receipt_lines()
        .into_iter()
        .find(|line| line["event"] == "receipt.head")
        .expect("receipt.head");
    let saw_redaction = redacted
        .receipt_lines()
        .iter()
        .any(|line| line["event"] == "redaction");
    let head_redacted = head.get("redacted").is_some();
    assert!(
        head_redacted || saw_redaction,
        "core receipt rules require a head redacted field or a redaction event"
    );
    assert_eq!(
        end["redacted"], true,
        "end.redacted is true when the head carries redacted or a redaction event reached the receipt"
    );

    let healthy = harness::healthy_child_exit_0();
    let healthy_end = end_line(&healthy);
    let healthy_head_redacted = healthy
        .receipt_lines()
        .iter()
        .find(|line| line["event"] == "receipt.head")
        .and_then(|head| head.get("redacted"))
        .is_some();
    let healthy_saw_redaction = healthy
        .receipt_lines()
        .iter()
        .any(|line| line["event"] == "redaction");
    if !healthy_head_redacted && !healthy_saw_redaction {
        assert_eq!(healthy_end["redacted"], false);
    }
}

#[test]
fn invalid_tool_record_triggers_output_record_invalid_after_redaction() {
    let outcome = harness::invalid_tool_record();
    let warnings: Vec<Value> = outcome
        .receipt_lines()
        .into_iter()
        .chain(outcome.stderr_lines())
        .filter(|line| line["code"] == "output.record_invalid")
        .collect();
    assert!(
        !warnings.is_empty(),
        "invalid tool record must warn output.record_invalid"
    );
    let problem = warnings[0]["problem"].as_str().unwrap_or("");
    assert!(
        problem.contains("parley_runner.started"),
        "warning names the pair: {problem}"
    );
    assert_eq!(
        outcome.recorder_status,
        Some(0),
        "a warning alone does not change status"
    );
}

#[test]
fn pre_bootstrap_receipt_failure_uses_the_startup_path_and_never_writes_end() {
    let outcome = harness::pre_bootstrap_receipt_failure();
    assert_eq!(outcome.recorder_status, Some(3));
    assert_eq!(
        outcome.start_code.as_deref(),
        Some("startup.receipt_unwritable")
    );
    assert!(
        outcome.stdout_lines().is_empty(),
        "startup failure writes nothing on stdout"
    );
    let stderr = outcome.stderr_lines();
    assert_eq!(stderr.len(), 1, "{stderr:?}");
    assert_eq!(stderr[0]["event"], "startup.failed");
    assert_eq!(stderr[0]["code"], "startup.receipt_unwritable");
    assert!(
        protocol_end_statuses(&outcome).is_empty(),
        "startup path never produces an end, including end with status 3"
    );
    assert!(
        outcome.receipt.is_empty(),
        "no receipt after a refused start"
    );
    assert_child_console_has_no_recorder_bytes(&outcome);
}

#[test]
fn mid_run_required_sink_failure_ends_with_status_4() {
    let outcome = harness::mid_run_sink_failure();
    assert_eq!(outcome.recorder_status, Some(4));
    let end = end_line(&outcome);
    assert_eq!(end["status"], 4);
    assert_ne!(end["status"], 3);
    assert!(
        outcome
            .receipt_lines()
            .iter()
            .any(|line| line["event"] == "error"),
        "a sink failure before end is reported as an error where a sink still works"
    );
}

#[test]
fn post_end_close_failure_leaves_end_unamended() {
    let outcome = harness::post_end_close_failure();
    let ends: Vec<Value> = outcome
        .receipt_lines()
        .into_iter()
        .chain(outcome.stdout_lines())
        .filter(|line| line["event"] == "end")
        .collect();
    assert!(!ends.is_empty(), "end was written before the close failure");
    for end in &ends {
        assert_eq!(
            end["status"], 0,
            "the end already written keeps the status it carried: {end}"
        );
        assert_ne!(end["status"], 4);
        assert_ne!(end["status"], 3);
    }
    assert_eq!(
        outcome.recorder_status,
        Some(4),
        "a close failure after end is carried by the exit status alone"
    );
    assert!(
        outcome.after_end_write_refused,
        "nothing may follow end, including a replacement end"
    );
}

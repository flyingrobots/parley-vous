//! CLI integration tests for OG-32 (`parley-vous doctor` JSON and `--human`,
//! flyingrobots/parley-vous#592).

#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use parley_vous::messages::from_line;
use parley_vous::read::{Validation, Validator};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Scene {
    root: tempfile::TempDir,
}

impl Scene {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for dir in ["work", "home", "state"] {
            std::fs::create_dir(root.path().join(dir)).unwrap();
        }
        Self { root }
    }

    fn dir(&self, name: &str) -> PathBuf {
        std::fs::canonicalize(self.root.path().join(name)).unwrap()
    }

    fn run_raw(&self, args: &[String]) -> (Option<i32>, String, String) {
        let output = Command::new(env!("CARGO_BIN_EXE_parley-vous"))
            .current_dir(self.dir("work"))
            .env_clear()
            .env("HOME", self.dir("home"))
            .env("XDG_STATE_HOME", self.dir("state"))
            .args(args)
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    }
}

fn og32_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/og/OG-32")
        .join(name)
}

fn fixture_args(dir: &Path, claim: Option<&str>, human: bool) -> Vec<String> {
    let mut args = vec!["doctor".to_owned()];
    if human {
        args.push("--human".to_owned());
    }
    for (flag, file) in [
        ("--stdout", "stdout.jsonl"),
        ("--stderr", "stderr.jsonl"),
        ("--receipt", "receipt.jsonl"),
    ] {
        let path = dir.join(file);
        if path.exists() {
            args.push(flag.to_owned());
            args.push(path.to_string_lossy().into_owned());
        }
    }
    let exit_file = dir.join("exit-status.txt");
    if exit_file.exists() {
        args.push("--exit-status".to_owned());
        args.push(
            std::fs::read_to_string(exit_file)
                .unwrap()
                .trim()
                .to_owned(),
        );
    }
    if let Some(claim) = claim {
        args.push("--claim".to_owned());
        args.push(claim.to_owned());
    }
    args
}

fn parse_jsonl(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| from_line::<Value>(l).expect("valid JSON line"))
        .collect()
}

fn assert_all_validate(lines: &[Value]) {
    let validator = Validator::shipped();
    for line in lines {
        assert!(
            matches!(validator.validate(line), Validation::Validated { .. }),
            "line failed schema validation: {line}"
        );
    }
}

fn assert_human_matches_json(json_summary: &Value, human_stdout: &str) {
    let verdict = json_summary["verdict"].as_str().unwrap();
    let claim = json_summary["claim"].as_str().unwrap();
    assert!(
        human_stdout.contains(&format!("verdict: {verdict} (claim: {claim})")),
        "human output missing verdict/claim line:\n{human_stdout}"
    );
    for skipped in json_summary["obligations"]["skipped"].as_array().unwrap() {
        let ob = skipped["obligation"].as_str().unwrap();
        let reason = skipped["reason"].as_str().unwrap();
        assert!(
            human_stdout.contains(&format!("{ob}: {reason}")),
            "human output dropped skipped obligation {ob}: {reason}\n{human_stdout}"
        );
    }
    for lim in json_summary["limitations"].as_array().unwrap() {
        let text = lim.as_str().unwrap();
        assert!(
            human_stdout.contains(text),
            "human output dropped limitation {text}\n{human_stdout}"
        );
    }
}

#[test]
fn cli_og32_fully_checked_json_and_human() {
    let scene = Scene::new();
    let dir = og32_dir("fully-checked");

    let (status, out, err) = scene.run_raw(&fixture_args(&dir, None, false));
    assert_eq!(status, Some(0), "stderr: {err}");
    let lines = parse_jsonl(&out);
    assert_all_validate(&lines);
    let summary = lines
        .iter()
        .find(|l| l["event"] == "doctor.summary")
        .unwrap();
    assert_eq!(summary["verdict"], "CONFORMS");
    assert_eq!(summary["claim"], "run.conformance");

    let (h_status, h_out, h_err) = scene.run_raw(&fixture_args(&dir, None, true));
    assert_eq!(h_status, Some(0), "stderr: {h_err}");
    assert_human_matches_json(summary, &h_out);
}

#[test]
fn cli_og32_receipt_only_refuses_conforms_in_json_and_human() {
    let scene = Scene::new();
    let dir = og32_dir("receipt-only");

    let (status, out, err) = scene.run_raw(&fixture_args(&dir, None, false));
    assert_eq!(status, Some(1), "stderr: {err}");
    let lines = parse_jsonl(&out);
    assert_all_validate(&lines);
    let summary = lines
        .iter()
        .find(|l| l["event"] == "doctor.summary")
        .unwrap();
    assert_eq!(summary["verdict"], "PARTIAL");

    let (h_status, h_out, h_err) = scene.run_raw(&fixture_args(&dir, None, true));
    assert_eq!(h_status, Some(1), "stderr: {h_err}");
    assert_human_matches_json(summary, &h_out);
}

#[test]
fn cli_og32_tool_owned_line_refuses_conforms_in_json_and_human() {
    let scene = Scene::new();
    let dir = og32_dir("tool-owned-line");

    let (status, out, err) = scene.run_raw(&fixture_args(&dir, None, false));
    assert_eq!(status, Some(1), "stderr: {err}");
    let lines = parse_jsonl(&out);
    assert_all_validate(&lines);
    let summary = lines
        .iter()
        .find(|l| l["event"] == "doctor.summary")
        .unwrap();
    assert_eq!(summary["verdict"], "PARTIAL");
    assert_eq!(summary["partial"], 2);

    let (h_status, h_out, h_err) = scene.run_raw(&fixture_args(&dir, None, true));
    assert_eq!(h_status, Some(1), "stderr: {h_err}");
    assert_human_matches_json(summary, &h_out);
}

#[test]
fn cli_og32_exit_status_mismatch_reports_violation_in_json_and_human() {
    let scene = Scene::new();
    let dir = og32_dir("exit-status-mismatch");

    let (status, out, err) = scene.run_raw(&fixture_args(&dir, None, false));
    assert_eq!(status, Some(1), "stderr: {err}");
    let lines = parse_jsonl(&out);
    assert_all_validate(&lines);
    let violation = lines
        .iter()
        .find(|l| l["event"] == "doctor.violation")
        .unwrap();
    assert_eq!(violation["rule"], "R7.exit_status_mismatch");
    let summary = lines
        .iter()
        .find(|l| l["event"] == "doctor.summary")
        .unwrap();
    assert_eq!(summary["verdict"], "NON_CONFORMING");

    let (h_status, h_out, h_err) = scene.run_raw(&fixture_args(&dir, None, true));
    assert_eq!(h_status, Some(1), "stderr: {h_err}");
    assert_human_matches_json(summary, &h_out);
    assert!(
        h_out.contains("R7.exit_status_mismatch"),
        "human missing violation:\n{h_out}"
    );
}

#[test]
fn cli_og32_narrow_passes_where_broad_refuses_on_same_inputs() {
    let scene = Scene::new();
    let dir = og32_dir("narrow-vs-broad");

    let (n_status, n_out, n_err) =
        scene.run_raw(&fixture_args(&dir, Some("protocol.envelope"), false));
    assert_eq!(n_status, Some(0), "stderr: {n_err}");
    let n_lines = parse_jsonl(&n_out);
    assert_all_validate(&n_lines);
    let n_summary = n_lines
        .iter()
        .find(|l| l["event"] == "doctor.summary")
        .unwrap();
    assert_eq!(n_summary["verdict"], "CONFORMS");

    let (b_status, b_out, b_err) =
        scene.run_raw(&fixture_args(&dir, Some("run.conformance"), false));
    assert_eq!(b_status, Some(1), "stderr: {b_err}");
    let b_lines = parse_jsonl(&b_out);
    assert_all_validate(&b_lines);
    let b_summary = b_lines
        .iter()
        .find(|l| l["event"] == "doctor.summary")
        .unwrap();
    assert_eq!(b_summary["verdict"], "PARTIAL");
}

#[test]
fn cli_doctor_rejects_unknown_claim_with_status_3() {
    let scene = Scene::new();
    let dir = og32_dir("fully-checked");
    let (status, _out, err) = scene.run_raw(&fixture_args(&dir, Some("not.a.claim"), false));
    assert_eq!(status, Some(3), "stderr: {err}");
}

#[test]
#[ignore = "RED: awaiting fix for flyingrobots/parley-vous#816"]
fn cli_missing_stderr_yields_partial_and_exit_1_in_json_and_human() {
    // Oracle: RFC 0001 C10 Law of Non-Overstatement / OG-32 (#592, #816).
    let scene = Scene::new();
    let dir = og32_dir("fully-checked");
    let base_args = [
        "doctor".to_owned(),
        "--stdout".to_owned(),
        dir.join("stdout.jsonl").to_string_lossy().into_owned(),
        "--receipt".to_owned(),
        dir.join("receipt.jsonl").to_string_lossy().into_owned(),
        "--exit-status".to_owned(),
        "0".to_owned(),
    ];

    let (status, out, err) = scene.run_raw(&base_args);
    assert_eq!(status, Some(1), "stdout: {out}\nstderr: {err}");
    let lines = parse_jsonl(&out);
    assert_all_validate(&lines);
    let summary = lines
        .iter()
        .find(|l| l["event"] == "doctor.summary")
        .unwrap();
    assert_eq!(summary["verdict"], "PARTIAL");
    assert_eq!(summary["passed"], true);
    assert_eq!(summary["violations"], 0);
    assert_eq!(summary["inputs"]["stdout"], true);
    assert_eq!(summary["inputs"]["stderr"], false);
    let skipped: Vec<&str> = summary["obligations"]["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["obligation"].as_str().unwrap())
        .collect();
    for name in ["R4.bootstrap", "R7.terminal", "R9.retention"] {
        assert!(
            skipped.contains(&name),
            "expected {name} in skipped: {skipped:?}"
        );
    }
    assert_ne!(summary["limitations"].as_array().unwrap().len(), 0);

    let mut human_args = vec!["doctor".to_owned(), "--human".to_owned()];
    human_args.extend_from_slice(&base_args[1..]);
    let (h_status, h_out, h_err) = scene.run_raw(&human_args);
    assert_eq!(h_status, Some(1), "stderr: {h_err}");
    assert_human_matches_json(summary, &h_out);
}

#[test]
#[ignore = "RED: awaiting fix for flyingrobots/parley-vous#816"]
fn cli_missing_stdout_skips_discovery_and_yields_partial_and_exit_1() {
    // Oracle: RFC 0001 C10 Law of Non-Overstatement / OG-32 (#592, #816).
    let scene = Scene::new();
    let dir = og32_dir("fully-checked");
    let base_args = [
        "doctor".to_owned(),
        "--stderr".to_owned(),
        dir.join("stderr.jsonl").to_string_lossy().into_owned(),
        "--receipt".to_owned(),
        dir.join("receipt.jsonl").to_string_lossy().into_owned(),
    ];

    let (status, out, err) = scene.run_raw(&base_args);
    assert_eq!(status, Some(1), "stdout: {out}\nstderr: {err}");
    let lines = parse_jsonl(&out);
    assert_all_validate(&lines);
    let summary = lines
        .iter()
        .find(|l| l["event"] == "doctor.summary")
        .unwrap();
    assert_eq!(summary["verdict"], "PARTIAL");
    assert_eq!(summary["passed"], true);
    assert_eq!(summary["violations"], 0);
    assert_eq!(summary["inputs"]["stdout"], false);
    assert_eq!(summary["inputs"]["stderr"], true);
    let skipped: Vec<&str> = summary["obligations"]["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["obligation"].as_str().unwrap())
        .collect();
    for name in [
        "R4.bootstrap",
        "R7.terminal",
        "R9.retention",
        "R10.discovery",
    ] {
        assert!(
            skipped.contains(&name),
            "expected {name} in skipped: {skipped:?}"
        );
    }

    let mut human_args = vec!["doctor".to_owned(), "--human".to_owned()];
    human_args.extend_from_slice(&base_args[1..]);
    let (h_status, h_out, h_err) = scene.run_raw(&human_args);
    assert_eq!(h_status, Some(1), "stderr: {h_err}");
    assert_human_matches_json(summary, &h_out);
}

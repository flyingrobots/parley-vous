//! Conformance tests for OG-32: the doctor's claim model, obligations, limitations, and
//! exit-status disagreement check (flyingrobots/parley-vous#592, RFC 0001 C10 / OG-32).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use parley_vous_core::doctor::{Capture, Claim, Receipt, Verdict, check_claim, records};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn og32_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/og/OG-32")
        .join(name)
}

fn read_opt(dir: &Path, name: &str) -> Option<Vec<u8>> {
    let p = dir.join(name);
    p.exists().then(|| std::fs::read(p).unwrap())
}

fn read_exit(dir: &Path) -> Option<i64> {
    let p = dir.join("exit-status.txt");
    p.exists()
        .then(|| std::fs::read_to_string(p).unwrap().trim().parse().unwrap())
}

fn read_expected(dir: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(dir.join("expected.json")).unwrap()).unwrap()
}

fn run_fixture(
    name: &str,
    claim: Claim,
    exit_override: Option<i64>,
) -> (
    parley_vous_core::doctor::Report,
    Vec<serde_json::Map<String, Value>>,
) {
    let dir = og32_dir(name);
    let stdout = read_opt(&dir, "stdout.jsonl");
    let stderr = read_opt(&dir, "stderr.jsonl");
    let receipt_bytes = read_opt(&dir, "receipt.jsonl");
    let receipt = match &receipt_bytes {
        Some(bytes) => Receipt::Present(bytes),
        None => Receipt::NotNamed,
    };
    let exit_status = exit_override.or_else(|| read_exit(&dir));
    let capture = Capture {
        stdout: stdout.as_deref(),
        stderr: stderr.as_deref(),
        receipt,
        exit_status,
    };
    let report = check_claim(&capture, claim);
    let emitted = records(&report).expect("records should serialize");
    (report, emitted)
}

#[test]
fn og32_fully_checked_conforms_with_zero_limitations() {
    let expected = read_expected(&og32_dir("fully-checked"));
    let (report, emitted) = run_fixture("fully-checked", Claim::RunConformance, None);
    let summary = emitted.last().unwrap();

    assert_eq!(
        report.summary.verdict,
        Verdict::Conforms,
        "findings: {:?}",
        report.findings
    );
    assert_eq!(summary["verdict"], expected["expected"]["verdict"]);
    assert_eq!(summary["claim"], "run.conformance");
    assert_eq!(summary["passed"], true);
    assert_eq!(summary["violations"], 0);
    assert_eq!(summary["partial"], 0);
    assert_eq!(summary["inputs"]["stdout"], true);
    assert_eq!(summary["inputs"]["stderr"], true);
    assert_eq!(summary["inputs"]["receipt"], "present");
    assert_eq!(summary["inputs"]["exit_status"], 0);
    assert_eq!(
        summary["obligations"]["skipped"].as_array().unwrap().len(),
        0
    );
    assert_eq!(summary["limitations"].as_array().unwrap().len(), 0);
}

#[test]
fn og32_receipt_only_refuses_conforms_and_names_skipped_obligations() {
    let expected = read_expected(&og32_dir("receipt-only"));
    let (report, emitted) = run_fixture("receipt-only", Claim::RunConformance, None);
    let summary = emitted.last().unwrap();

    assert_eq!(
        report.summary.verdict,
        Verdict::Partial,
        "findings: {:?}",
        report.findings
    );
    assert_eq!(summary["verdict"], expected["expected"]["verdict"]);
    assert_eq!(summary["passed"], true);
    assert_eq!(summary["violations"], 0);
    assert_eq!(summary["inputs"]["stdout"], false);
    assert_eq!(summary["inputs"]["stderr"], false);
    assert_eq!(summary["inputs"]["receipt"], "present");
    assert!(summary["inputs"].get("exit_status").is_none());

    let skipped: Vec<&str> = summary["obligations"]["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["obligation"].as_str().unwrap())
        .collect();
    for must in expected["expected"]["skipped_obligations_must_include"]
        .as_array()
        .unwrap()
    {
        let name = must.as_str().unwrap();
        assert!(
            skipped.contains(&name),
            "expected {name} in skipped: {skipped:?}"
        );
    }
    let empty: &[Value] = &[];
    assert_ne!(summary["limitations"].as_array().unwrap().as_slice(), empty);
}

#[test]
fn og32_tool_owned_line_refuses_conforms() {
    let expected = read_expected(&og32_dir("tool-owned-line"));
    let (report, emitted) = run_fixture("tool-owned-line", Claim::RunConformance, None);
    let summary = emitted.last().unwrap();

    assert_eq!(
        report.summary.verdict,
        Verdict::Partial,
        "findings: {:?}",
        report.findings
    );
    assert_eq!(summary["verdict"], expected["expected"]["verdict"]);
    assert_eq!(summary["passed"], true);
    assert_eq!(summary["violations"], 0);
    assert_eq!(summary["partial"], 2);

    let skipped: Vec<&str> = summary["obligations"]["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["obligation"].as_str().unwrap())
        .collect();
    assert!(
        skipped.contains(&"R3.schema"),
        "expected R3.schema in skipped: {skipped:?}"
    );
    let empty: &[Value] = &[];
    assert_ne!(summary["limitations"].as_array().unwrap().as_slice(), empty);
}

#[test]
fn og32_exit_status_mismatch_reports_spec_3_3_violation() {
    let expected = read_expected(&og32_dir("exit-status-mismatch"));
    let (report, emitted) = run_fixture("exit-status-mismatch", Claim::RunConformance, None);
    let summary = emitted.last().unwrap();

    assert_eq!(report.summary.verdict, Verdict::NonConforming);
    assert_eq!(summary["verdict"], expected["expected"]["verdict"]);
    assert_eq!(summary["passed"], false);
    assert_eq!(summary["violations"], 1, "findings: {:?}", report.findings);
    assert_eq!(summary["inputs"]["exit_status"], 1);
    assert_eq!(summary["status"], 0);

    let v = &emitted[0];
    assert_eq!(v["event"], "doctor.violation");
    assert_eq!(v["rule"], "R7.exit_status_mismatch");
    assert_eq!(v["section"], "§3.3");
    assert_eq!(v["stream"], "stdout");
    assert_eq!(v["line"], 2);
}

#[test]
fn og32_narrow_claim_conforms_where_broad_claim_refuses() {
    let _expected = read_expected(&og32_dir("narrow-vs-broad"));

    let (narrow, narrow_emitted) = run_fixture("narrow-vs-broad", Claim::ProtocolEnvelope, None);
    let narrow_summary = narrow_emitted.last().unwrap();
    assert_eq!(narrow.summary.verdict, Verdict::Conforms);
    assert_eq!(narrow_summary["verdict"], "CONFORMS");
    assert_eq!(narrow_summary["claim"], "protocol.envelope");
    let checked: Vec<&str> = narrow_summary["obligations"]["checked"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(checked, vec!["R1.lines", "R2.envelope"]);
    let narrow_skipped: Vec<&str> = narrow_summary["obligations"]["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["obligation"].as_str().unwrap())
        .collect();
    for name in [
        "R3.schema",
        "R4.bootstrap",
        "R9.retention",
        "exit_status.agrees",
    ] {
        assert!(
            narrow_skipped.contains(&name),
            "expected {name} in narrow skipped: {narrow_skipped:?}"
        );
    }

    let (broad, broad_emitted) = run_fixture("narrow-vs-broad", Claim::RunConformance, None);
    let broad_summary = broad_emitted.last().unwrap();
    assert_eq!(broad.summary.verdict, Verdict::Partial);
    assert_eq!(broad_summary["verdict"], "PARTIAL");
    assert_eq!(broad_summary["claim"], "run.conformance");
    assert_eq!(broad_summary["partial"], 1);
}

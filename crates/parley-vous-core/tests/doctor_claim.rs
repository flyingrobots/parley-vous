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
use parley_vous_core::messages::{DoctorSummary, DoctorViolation};
use parley_vous_core::read::{Validation, Validator};
use serde_json::{Value, json};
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
    assert_ne!(summary["limitations"].as_array().unwrap().len(), 0);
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
    assert_ne!(summary["limitations"].as_array().unwrap().len(), 0);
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

#[test]
fn missing_stderr_skips_stderr_obligations_and_refuses_conforms() {
    // Oracle: RFC 0001 C10 Law of Non-Overstatement / OG-32 (#592, #816).
    let dir = og32_dir("fully-checked");
    let stdout = read_opt(&dir, "stdout.jsonl").unwrap();
    let receipt = read_opt(&dir, "receipt.jsonl").unwrap();
    let capture = Capture {
        stdout: Some(&stdout),
        stderr: None,
        receipt: Receipt::Present(&receipt),
        exit_status: Some(0),
    };
    let report = check_claim(&capture, Claim::RunConformance);
    let emitted = records(&report).expect("records should serialize");
    let summary = emitted.last().unwrap();

    assert_eq!(
        report.summary.verdict,
        Verdict::Partial,
        "findings: {:?}",
        report.findings
    );
    assert_eq!(summary["verdict"], "PARTIAL");
    assert_eq!(summary["passed"], true);
    assert_eq!(summary["violations"], 0);
    assert_eq!(summary["inputs"]["stdout"], true);
    assert_eq!(summary["inputs"]["stderr"], false);
    assert_eq!(summary["inputs"]["receipt"], "present");
    assert_eq!(summary["inputs"]["exit_status"], 0);

    let skipped: Vec<(&str, &str)> = summary["obligations"]["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["obligation"].as_str().unwrap(),
                s["reason"].as_str().unwrap(),
            )
        })
        .collect();
    for name in ["R4.bootstrap", "R7.terminal", "R9.retention"] {
        assert!(
            skipped.contains(&(name, "no stderr given")),
            "expected ({name}, \"no stderr given\") in skipped: {skipped:?}"
        );
    }
    let checked: Vec<&str> = summary["obligations"]["checked"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(
        checked.contains(&"R10.discovery"),
        "expected R10.discovery checked when stdout is given: {checked:?}"
    );
    assert!(
        checked.contains(&"exit_status.agrees"),
        "expected exit_status.agrees checked: {checked:?}"
    );
    assert_ne!(summary["limitations"].as_array().unwrap().len(), 0);
}

#[test]
fn missing_stdout_skips_discovery_and_stdout_obligations_with_partial_verdict() {
    // Oracle: RFC 0001 C10 Law of Non-Overstatement / OG-32 (#592, #816).
    let dir = og32_dir("fully-checked");
    let stderr = read_opt(&dir, "stderr.jsonl").unwrap();
    let receipt = read_opt(&dir, "receipt.jsonl").unwrap();
    let capture = Capture {
        stdout: None,
        stderr: Some(&stderr),
        receipt: Receipt::Present(&receipt),
        exit_status: Some(0),
    };
    let report = check_claim(&capture, Claim::RunConformance);
    let emitted = records(&report).expect("records should serialize");
    let summary = emitted.last().unwrap();

    assert_eq!(
        report.summary.verdict,
        Verdict::Partial,
        "findings: {:?}",
        report.findings
    );
    assert_eq!(summary["verdict"], "PARTIAL");
    assert_eq!(summary["passed"], true);
    assert_eq!(summary["violations"], 0);
    assert_eq!(summary["inputs"]["stdout"], false);
    assert_eq!(summary["inputs"]["stderr"], true);
    assert_eq!(summary["inputs"]["receipt"], "present");

    let skipped: Vec<(&str, &str)> = summary["obligations"]["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["obligation"].as_str().unwrap(),
                s["reason"].as_str().unwrap(),
            )
        })
        .collect();
    for name in [
        "R4.bootstrap",
        "R7.terminal",
        "R9.retention",
        "R10.discovery",
    ] {
        assert!(
            skipped.contains(&(name, "no stdout given")),
            "expected ({name}, \"no stdout given\") in skipped: {skipped:?}"
        );
    }
    assert_ne!(summary["limitations"].as_array().unwrap().len(), 0);
}

#[test]
fn missing_stderr_with_status_2_does_not_emit_false_status2_no_error() {
    // Oracle: spec §3.4 & RFC 0001 C10 — omitting stderr must skip R7.terminal rather than
    // fabricating R7.status2_no_error from an absent stream.
    let stdout = concat!(
        r#"{"event":"run","t":1795326412345,"seq":0,"tool":"demo-tool","v":"0.1.0","inv":"inv_01234567","inv_derivation":"parley-vous/1","run":"01OG32STAT2000000000000001","session":"ses_og32","paths":{"receipt":"/work/site/.parley-vous/receipts/01OG32STAT2000000000000001.jsonl"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
        r#"{"event":"end","t":1795326412401,"seq":3,"run":"01OG32STAT2000000000000001","status":2,"receipt":"/work/site/.parley-vous/receipts/01OG32STAT2000000000000001.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
    );
    let receipt = concat!(
        r#"{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01OG32STAT2000000000000001","tool":"demo-tool","v":"0.1.0","inv":"inv_01234567","inv_derivation":"parley-vous/1","session":"ses_og32","argv":["demo-tool","run"],"resolved":{"command":"run","cwd":"/work/site"},"inputs":[],"effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
        r#"{"event":"error","t":1795326412370,"seq":2,"run":"01OG32STAT2000000000000001","code":"input.invalid","problem":"bad input","remedy":"fix input","remedy_target":"input.txt","_schema":{"id":"parley-vous.error","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
        r#"{"event":"end","t":1795326412401,"seq":3,"run":"01OG32STAT2000000000000001","status":2,"receipt":"/work/site/.parley-vous/receipts/01OG32STAT2000000000000001.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
    );
    let capture = Capture {
        stdout: Some(stdout.as_bytes()),
        stderr: None,
        receipt: Receipt::Present(receipt.as_bytes()),
        exit_status: Some(2),
    };
    let report = check_claim(&capture, Claim::RunConformance);

    assert_eq!(
        report.summary.verdict,
        Verdict::Partial,
        "findings: {:?}",
        report.findings
    );
    assert!(
        report.findings.is_empty(),
        "findings: {:?}",
        report.findings
    );
    assert!(
        report
            .summary
            .obligations
            .skipped
            .iter()
            .any(|s| s.obligation == "R7.terminal" && s.reason == "no stderr given"),
        "skipped: {:?}",
        report.summary.obligations.skipped
    );
}

#[test]
fn missing_stdout_exit_status_mismatch_attributes_finding_to_receipt() {
    // Oracle: spec §3.3 — when stdout is not given, end.status comes from the receipt's end line.
    let dir = og32_dir("fully-checked");
    let stderr = read_opt(&dir, "stderr.jsonl").unwrap();
    let receipt = read_opt(&dir, "receipt.jsonl").unwrap();
    let capture = Capture {
        stdout: None,
        stderr: Some(&stderr),
        receipt: Receipt::Present(&receipt),
        exit_status: Some(1),
    };
    let report = check_claim(&capture, Claim::RunConformance);

    assert_eq!(report.summary.verdict, Verdict::NonConforming);
    assert_eq!(report.findings.len(), 1, "findings: {:?}", report.findings);
    assert_eq!(report.findings[0].rule, "R7.exit_status_mismatch");
    assert_eq!(
        report.findings[0].source,
        parley_vous_core::doctor::Source::Receipt
    );
    assert_eq!(report.findings[0].line, 4);
}

#[test]
fn receipt_conformance_claim_conforms_without_streams() {
    // Oracle: Claim::ReceiptConformance checks R1-R3, R5-R8 on a receipt alone.
    let (report, emitted) = run_fixture("receipt-only", Claim::ReceiptConformance, None);
    let summary = emitted.last().unwrap();

    assert_eq!(
        report.summary.verdict,
        Verdict::Conforms,
        "findings: {:?}",
        report.findings
    );
    assert_eq!(summary["verdict"], "CONFORMS");
    assert_eq!(summary["limitations"].as_array().unwrap().len(), 0);
    let checked: Vec<&str> = summary["obligations"]["checked"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(
        checked,
        vec![
            "R1.lines",
            "R2.envelope",
            "R3.schema",
            "R5.receipt_head",
            "R6.one_run",
            "R7.terminal",
            "R8.redacted",
        ]
    );
}

#[test]
fn receipt_conformance_with_stdout_and_no_stderr_rejects_status_2_without_receipt_error() {
    // Oracle: spec §3.4 & RFC 0001 C10 — omitting stderr must not suppress receipt-level
    // R7.status2_no_error validation on a bootstrapped run under receipt.conformance.
    let stdout = concat!(
        r#"{"event":"run","t":1795326412345,"seq":0,"tool":"demo-tool","v":"0.1.0","inv":"inv_01234567","inv_derivation":"parley-vous/1","run":"01OG32STAT2000000000000002","session":"ses_og32","paths":{"receipt":"/work/site/.parley-vous/receipts/01OG32STAT2000000000000002.jsonl"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
        r#"{"event":"end","t":1795326412401,"seq":2,"run":"01OG32STAT2000000000000002","status":2,"receipt":"/work/site/.parley-vous/receipts/01OG32STAT2000000000000002.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
    );
    let receipt = concat!(
        r#"{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01OG32STAT2000000000000002","tool":"demo-tool","v":"0.1.0","inv":"inv_01234567","inv_derivation":"parley-vous/1","session":"ses_og32","argv":["demo-tool","run"],"resolved":{"command":"run","cwd":"/work/site"},"inputs":[],"effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
        r#"{"event":"end","t":1795326412401,"seq":2,"run":"01OG32STAT2000000000000002","status":2,"receipt":"/work/site/.parley-vous/receipts/01OG32STAT2000000000000002.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
    );
    let capture = Capture {
        stdout: Some(stdout.as_bytes()),
        stderr: None,
        receipt: Receipt::Present(receipt.as_bytes()),
        exit_status: Some(2),
    };
    let report = check_claim(&capture, Claim::ReceiptConformance);

    assert_eq!(report.summary.verdict, Verdict::NonConforming);
    assert_eq!(report.findings.len(), 1, "findings: {:?}", report.findings);
    assert_eq!(report.findings[0].rule, "R7.status2_no_error");
    assert_eq!(
        report.findings[0].source,
        parley_vous_core::doctor::Source::Receipt
    );
    assert_eq!(report.findings[0].line, 2);
}

#[test]
fn receipt_conformance_with_stdout_and_no_stderr_rejects_status_0_with_receipt_error() {
    // Oracle: spec §3.4 & RFC 0001 C10 — omitting stderr must still catch R7.status0_with_error
    // against recorded errors in the receipt.
    let stdout = concat!(
        r#"{"event":"run","t":1795326412345,"seq":0,"tool":"demo-tool","v":"0.1.0","inv":"inv_01234567","inv_derivation":"parley-vous/1","run":"01OG32STAT0000000000000003","session":"ses_og32","paths":{"receipt":"/work/site/.parley-vous/receipts/01OG32STAT0000000000000003.jsonl"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
        r#"{"event":"end","t":1795326412401,"seq":3,"run":"01OG32STAT0000000000000003","status":0,"receipt":"/work/site/.parley-vous/receipts/01OG32STAT0000000000000003.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
    );
    let receipt = concat!(
        r#"{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01OG32STAT0000000000000003","tool":"demo-tool","v":"0.1.0","inv":"inv_01234567","inv_derivation":"parley-vous/1","session":"ses_og32","argv":["demo-tool","run"],"resolved":{"command":"run","cwd":"/work/site"},"inputs":[],"effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
        r#"{"event":"error","t":1795326412370,"seq":2,"run":"01OG32STAT0000000000000003","code":"input.invalid","problem":"bad input","remedy":"fix input","remedy_target":"input.txt","_schema":{"id":"parley-vous.error","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
        r#"{"event":"end","t":1795326412401,"seq":3,"run":"01OG32STAT0000000000000003","status":0,"receipt":"/work/site/.parley-vous/receipts/01OG32STAT0000000000000003.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
    );
    let capture = Capture {
        stdout: Some(stdout.as_bytes()),
        stderr: None,
        receipt: Receipt::Present(receipt.as_bytes()),
        exit_status: Some(0),
    };
    let report = check_claim(&capture, Claim::ReceiptConformance);

    assert_eq!(report.summary.verdict, Verdict::NonConforming);
    assert_eq!(report.findings.len(), 1, "findings: {:?}", report.findings);
    assert_eq!(report.findings[0].rule, "R7.status0_with_error");
    assert_eq!(
        report.findings[0].source,
        parley_vous_core::doctor::Source::Receipt
    );
    assert_eq!(report.findings[0].line, 3);
}

#[test]
fn stdout_only_status_2_without_stderr_or_receipt_stays_partial_without_false_status2_no_error() {
    // Oracle: spec §3.4 & RFC 0001 C10 — when neither stderr nor receipt is supplied,
    // doctor cannot observe error events and must skip R7.terminal rather than fabricating
    // R7.status2_no_error.
    let stdout = concat!(
        r#"{"event":"run","t":1795326412345,"seq":0,"tool":"demo-tool","v":"0.1.0","inv":"inv_01234567","inv_derivation":"parley-vous/1","run":"01OG32STAT2000000000000004","session":"ses_og32","paths":{"receipt":"/work/site/.parley-vous/receipts/01OG32STAT2000000000000004.jsonl"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
        r#"{"event":"end","t":1795326412401,"seq":3,"run":"01OG32STAT2000000000000004","status":2,"receipt":"/work/site/.parley-vous/receipts/01OG32STAT2000000000000004.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"},"producer":{"tool":"demo-tool","v":"0.1.0","hostname":"localhost"}}"#,
        "\n",
    );
    let capture = Capture {
        stdout: Some(stdout.as_bytes()),
        stderr: None,
        receipt: Receipt::NotNamed,
        exit_status: Some(2),
    };
    let report = check_claim(&capture, Claim::RunConformance);

    assert_eq!(
        report.summary.verdict,
        Verdict::Partial,
        "findings: {:?}",
        report.findings
    );
    assert!(
        report.findings.is_empty(),
        "findings: {:?}",
        report.findings
    );
}

fn complete_doctor_envelope(mut record: serde_json::Map<String, Value>, seq: i64) -> Value {
    record.insert("t".to_owned(), json!(1_797_662_466_546_i64));
    record.insert("seq".to_owned(), json!(seq));
    record.insert("run".to_owned(), json!("01MA6GGRFFMRVN1CX8ZJXCKFCY"));
    record.insert(
        "producer".to_owned(),
        json!({"tool": "parley-vous", "v": "0.1.0", "hostname": "localhost"}),
    );
    Value::Object(record)
}

#[test]
#[ignore = "RED: doctor::records still stamps 1.0.0 on parley-vous.doctor.summary (#810)"]
fn doctor_records_emit_summary_schema_2_0_0_and_validate_under_shipped_schema() {
    // Oracle: spec §4.5, schemas/parley-vous.doctor.summary.schema.json (2.0.0), and generated
    // DoctorSummary::SCHEMA_VERSION / DoctorViolation::SCHEMA_VERSION (#810).
    let validator = Validator::shipped();
    let mut summary_count = 0usize;
    let mut violation_count = 0usize;

    for fixture in ["fully-checked", "receipt-only", "exit-status-mismatch"] {
        let (_report, emitted) = run_fixture(fixture, Claim::RunConformance, None);
        for (idx, record) in emitted.into_iter().enumerate() {
            let seq = i64::try_from(idx + 1).unwrap();
            let event = record["event"].as_str().unwrap().to_owned();
            let line = complete_doctor_envelope(record, seq);

            match event.as_str() {
                "doctor.summary" => {
                    assert_eq!(
                        line["_schema"],
                        json!({
                            "id": DoctorSummary::SCHEMA_ID,
                            "version": DoctorSummary::SCHEMA_VERSION,
                        }),
                        "{fixture}: unexpected doctor.summary _schema: {line}"
                    );
                    assert_eq!(line["_schema"]["version"], "2.0.0", "{fixture}: {line}");
                    match validator.validate(&line) {
                        Validation::Validated { schema } => {
                            assert_eq!(schema.id, "parley-vous.doctor.summary");
                            assert_eq!(schema.version, "2.0.0");
                        }
                        other => panic!("{fixture}: doctor.summary failed validation: {other:?}"),
                    }
                    summary_count += 1;
                }
                "doctor.violation" => {
                    assert_eq!(
                        line["_schema"],
                        json!({
                            "id": DoctorViolation::SCHEMA_ID,
                            "version": DoctorViolation::SCHEMA_VERSION,
                        }),
                        "{fixture}: unexpected doctor.violation _schema: {line}"
                    );
                    assert_eq!(line["_schema"]["version"], "1.0.0", "{fixture}: {line}");
                    match validator.validate(&line) {
                        Validation::Validated { schema } => {
                            assert_eq!(schema.id, "parley-vous.doctor.violation");
                            assert_eq!(schema.version, "1.0.0");
                        }
                        other => {
                            panic!("{fixture}: doctor.violation failed validation: {other:?}")
                        }
                    }
                    violation_count += 1;
                }
                other => panic!("{fixture}: unexpected doctor record event {other:?}: {line}"),
            }
        }
    }

    assert_eq!(summary_count, 3);
    assert_eq!(violation_count, 1);
}

#[test]
#[ignore = "RED: doctor::records still stamps 1.0.0 on parley-vous.doctor.summary (#810)"]
fn doctor_summary_2_0_0_validation_enforces_required_2_0_0_fields() {
    // Oracle: schemas/parley-vous.doctor.summary.schema.json (2.0.0) requires verdict, claim,
    // inputs, obligations, and limitations (#810).
    let validator = Validator::shipped();
    let (_report, emitted) = run_fixture("fully-checked", Claim::RunConformance, None);
    let summary = emitted
        .into_iter()
        .find(|record| record["event"] == "doctor.summary")
        .expect("doctor.summary emitted");
    let valid_line = complete_doctor_envelope(summary.clone(), 1);

    match validator.validate(&valid_line) {
        Validation::Validated { schema } => {
            assert_eq!(schema.id, "parley-vous.doctor.summary");
            assert_eq!(schema.version, "2.0.0");
        }
        other => panic!("expected 2.0.0 validation pass, got {other:?}"),
    }

    for required_field in ["verdict", "claim", "inputs", "obligations", "limitations"] {
        let mut mutated = summary.clone();
        assert!(
            mutated.remove(required_field).is_some(),
            "expected field {required_field} on doctor.summary"
        );
        let invalid_line = complete_doctor_envelope(mutated, 1);
        match validator.validate(&invalid_line) {
            Validation::Invalid { schema, errors } => {
                assert_eq!(schema.id, "parley-vous.doctor.summary");
                assert_eq!(schema.version, "2.0.0");
                assert!(
                    !errors.is_empty(),
                    "missing {required_field} should report schema errors"
                );
            }
            other => panic!(
                "removing {required_field} must fail 2.0.0 validation, got {other:?}: {invalid_line}"
            ),
        }
    }
}

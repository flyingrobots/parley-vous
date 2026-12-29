//! The core's doctor against its migration oracle (flyingrobots/parley-vous#436): every case under
//! `tests/fixtures/doctor/` is a captured run, and `oracle.json` beside it is what
//! `scripts/doctor.ts` says of it (`scripts/doctor-oracle.ts` writes both, and
//! `scripts/doctor-oracle.test.ts` fails when they are stale). The core must say the same: each
//! violation, in order, by its rule, section, stream and line, and the summary. A case where the
//! specification says the TypeScript doctor is wrong carries `divergence.json`, written by hand,
//! naming the section and the core's verdict; the test then also holds that the two differ, so a
//! divergence that is not one cannot stay listed.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use parley_vous_core::doctor::{Capture, Receipt, Report, check, records};
use serde_json::{Number, Value, json};
use std::path::{Path, PathBuf};

fn cases_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/doctor")
}

fn read(dir: &Path, name: &str) -> Option<Vec<u8>> {
    let path = dir.join(name);
    path.exists().then(|| std::fs::read(path).unwrap())
}

/// The verdict as the oracle writes it: each violation's place, and the summary.
fn verdict(report: &Report) -> Value {
    let findings: Vec<Value> = report
        .findings
        .iter()
        .map(|f| {
            json!({"rule": f.rule, "section": f.section, "stream": f.source.as_str(), "line": f.line})
        })
        .collect();
    let s = &report.summary;
    json!({
        "findings": findings,
        "summary": {
            "passed": s.passed,
            "violations": s.violations,
            "lines": {"stdout": s.lines.stdout, "stderr": s.lines.stderr, "receipt": s.lines.receipt},
            "run": s.run,
            "status": s.status,
            "partial": s.partial,
        },
    })
}

fn run_case(dir: &Path) -> Value {
    let stdout = read(dir, "stdout.jsonl");
    let stderr = read(dir, "stderr.jsonl");
    let receipt_text = read(dir, "receipt.jsonl");
    let receipt = match (&receipt_text, dir.join("receipt.absent").exists()) {
        (Some(text), _) => Receipt::Present(text),
        (None, true) => Receipt::Absent,
        (None, false) => Receipt::NotNamed,
    };
    let capture = Capture {
        stdout: stdout.as_deref(),
        stderr: stderr.as_deref(),
        receipt,
        exit_status: None,
    };
    verdict(&check(&capture))
}

fn json_file(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn every_case_has_the_oracles_verdict_or_a_listed_divergence() {
    let mut names: Vec<PathBuf> = std::fs::read_dir(cases_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    names.sort();
    assert!(names.len() > 40, "the cases are missing");
    let mut wrong = Vec::new();
    for dir in &names {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let oracle = json_file(&dir.join("oracle.json"));
        let got = run_case(dir);
        let divergence = dir.join("divergence.json");
        if divergence.exists() {
            let listed = json_file(&divergence);
            assert!(
                listed["section"]
                    .as_str()
                    .is_some_and(|s| s.starts_with('§')),
                "{name}: a divergence names its section"
            );
            assert_ne!(
                listed["expected"], oracle,
                "{name}: listed as a divergence, but the oracle agrees"
            );
            if got != listed["expected"] {
                wrong.push(format!(
                    "{name} (divergence)\n  want {}\n  got  {got}",
                    listed["expected"]
                ));
            }
        } else if got != oracle {
            wrong.push(format!("{name}\n  want {oracle}\n  got  {got}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} case(s) differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

const BOOTSTRAP_LINE: &str = r#"{"event":"run","t":1795326412345,"seq":0,"tool":"theme-book","v":"0.2.1","inv":"inv_7f3a9c1e","inv_derivation":"parley-vous/1","run":"01JD3KN8A3B6C1D4E9F2G7H5J8","session":"ses_9c4f","paths":{"receipt":"/work/site/.parley-vous/receipts/01JD3KN8A3B6C1D4E9F2G7H5J8.jsonl"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"},"producer":{"tool":"theme-book","v":"0.2.1","hostname":"unknown"}}"#;

const ERROR_LINE: &str = r#"{"event":"error","t":1795326412371,"seq":3,"run":"01JD3KN8A3B6C1D4E9F2G7H5J8","producer":{"tool":"count","v":"0.1.0","hostname":"unknown"},"code":"x.failed","problem":"it failed","_schema":{"id":"parley-vous.error","version":"1.0.0"}}"#;

const RECEIPT_HEAD_NO_REDACTION: &str = r#"{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01JD3KN8A3B6C1D4E9F2G7H5J8","tool":"theme-book","v":"0.2.1","inv":"inv_7f3a9c1e","inv_derivation":"parley-vous/1","session":"ses_9c4f","argv":["theme-book","count"],"resolved":{"command":"count"},"inputs":[],"effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"},"producer":{"tool":"theme-book","v":"0.2.1","hostname":"unknown"}}"#;

fn non_protocol_end_stdout(raw_status: &str) -> Vec<u8> {
    format!(
        "{BOOTSTRAP_LINE}\n{{\"event\":\"end\",\"t\":1795326412401,\"seq\":7,\"run\":\"01JD3KN8A3B6C1D4E9F2G7H5J8\",\"status\":{raw_status},\"receipt\":\"/work/site/.parley-vous/receipts/01JD3KN8A3B6C1D4E9F2G7H5J8.jsonl\",\"redacted\":false,\"producer\":{{\"tool\":\"count\",\"v\":\"0.1.0\",\"hostname\":\"unknown\"}}}}\n"
    )
    .into_bytes()
}

#[test]
#[ignore = "RED: #818 doctor status normalization not yet implemented"]
fn doctor_normalizes_negative_zero_and_fractional_exponent_integer_end_statuses() {
    // Oracle: spec §1.5 (integer fields written as digits, never -0/fraction/exponent) and
    // schemas/parley-vous.doctor.summary.schema.json (status integer in -2^31..=2^53-1).
    let cases = [
        ("-0", 0_i64),
        ("-0.0", 0),
        ("0.0", 0),
        ("-0e5", 0),
        ("0e0", 0),
        ("1.0", 1),
        ("1e2", 100),
        ("1.5e2", 150),
        ("-1.0", -1),
        ("-2147483648.0", -2_147_483_648),
        ("9007199254740991.0", 9_007_199_254_740_991),
    ];

    for (raw_status, expected) in cases {
        let stdout = non_protocol_end_stdout(raw_status);
        let report = check(&Capture {
            stdout: Some(&stdout),
            stderr: None,
            receipt: Receipt::NotNamed,
            exit_status: None,
        });
        let expected_num = Number::from(expected);
        assert_eq!(
            report.summary.status.as_ref().map(ToString::to_string),
            Some(expected.to_string()),
            "raw {raw_status}: summary.status was {:?}",
            report.summary.status
        );
        assert_eq!(report.summary.status, Some(expected_num.clone()));

        let emitted = records(&report).expect("records() must succeed");
        assert!(
            emitted.iter().any(|r| r["event"] == "doctor.violation"),
            "raw {raw_status}: expected at least one doctor.violation"
        );
        let summary = emitted
            .iter()
            .find(|r| r["event"] == "doctor.summary")
            .expect("doctor.summary record");
        assert_eq!(
            summary.get("status"),
            Some(&Value::Number(expected_num)),
            "raw {raw_status}: doctor.summary status mismatch: {summary:?}"
        );
        let wire = serde_json::to_string(summary).unwrap();
        assert!(
            !wire.contains("\"status\":-0"),
            "raw {raw_status}: serialized doctor.summary emitted -0: {wire}"
        );
        assert!(
            wire.contains(&format!("\"status\":{expected}")),
            "raw {raw_status}: serialized doctor.summary missing canonical status: {wire}"
        );
    }
}

#[test]
#[ignore = "RED: #818 doctor status normalization not yet implemented"]
fn doctor_terminal_rules_apply_equally_to_non_canonical_integer_end_statuses() {
    // Oracle: spec §3.3 (exit status agreement and fail-closed status 4) and §3.4 (status 0/2
    // agreement with structured errors).
    for zero_spelling in ["-0", "0.0", "-0.0"] {
        let stdout = non_protocol_end_stdout(zero_spelling);
        let stderr = format!("{ERROR_LINE}\n").into_bytes();
        let report = check(&Capture {
            stdout: Some(&stdout),
            stderr: Some(&stderr),
            receipt: Receipt::NotNamed,
            exit_status: Some(0),
        });
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.rule == "R7.status0_with_error"),
            "{zero_spelling}: expected R7.status0_with_error, got {:?}",
            report.findings
        );
        assert!(
            report
                .summary
                .obligations
                .checked
                .contains(&"exit_status.agrees"),
            "{zero_spelling}: exit_status.agrees should be checked"
        );
    }

    for two_spelling in ["2.0", "2e0"] {
        let stdout = non_protocol_end_stdout(two_spelling);
        let report = check(&Capture {
            stdout: Some(&stdout),
            stderr: Some(b""),
            receipt: Receipt::NotNamed,
            exit_status: Some(0),
        });
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.rule == "R7.status2_no_error"),
            "{two_spelling}: expected R7.status2_no_error, got {:?}",
            report.findings
        );
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.rule == "R7.exit_status_mismatch"),
            "{two_spelling}: expected R7.exit_status_mismatch, got {:?}",
            report.findings
        );
    }

    // Status 4.0 with redacted: true and no recorded redactions is fail-closed (§3.3).
    let stdout = format!(
        "{BOOTSTRAP_LINE}\n{{\"event\":\"end\",\"t\":1795326412401,\"seq\":7,\"run\":\"01JD3KN8A3B6C1D4E9F2G7H5J8\",\"status\":4.0,\"receipt\":\"/work/site/.parley-vous/receipts/01JD3KN8A3B6C1D4E9F2G7H5J8.jsonl\",\"redacted\":true,\"producer\":{{\"tool\":\"count\",\"v\":\"0.1.0\",\"hostname\":\"unknown\"}}}}\n"
    )
    .into_bytes();
    let receipt = format!(
        "{RECEIPT_HEAD_NO_REDACTION}\n{{\"event\":\"end\",\"t\":1795326412401,\"seq\":7,\"run\":\"01JD3KN8A3B6C1D4E9F2G7H5J8\",\"status\":4.0,\"receipt\":\"/work/site/.parley-vous/receipts/01JD3KN8A3B6C1D4E9F2G7H5J8.jsonl\",\"redacted\":true,\"producer\":{{\"tool\":\"count\",\"v\":\"0.1.0\",\"hostname\":\"unknown\"}}}}\n"
    )
    .into_bytes();
    let report = check(&Capture {
        stdout: Some(&stdout),
        stderr: Some(b""),
        receipt: Receipt::Present(&receipt),
        exit_status: Some(4),
    });
    assert!(
        !report
            .findings
            .iter()
            .any(|f| f.rule == "R8.redacted_aggregate"),
        "4.0 fail-closed end must not trigger R8.redacted_aggregate: {:?}",
        report.findings
    );
}

#[test]
#[ignore = "RED: #818 doctor status normalization not yet implemented"]
fn doctor_records_normalizes_raw_arbitrary_precision_status_directly() {
    // Oracle: spec §1.5 — even if a Report carries a raw arbitrary_precision Number directly,
    // doctor::records must emit a canonical integer rather than cloning raw "-0" or dropping "1.0"/"1e2".
    let base = check(&Capture {
        stdout: Some(&non_protocol_end_stdout("0")),
        stderr: None,
        receipt: Receipt::NotNamed,
        exit_status: None,
    });

    for (raw, expected) in [("-0", 0_i64), ("-0.0", 0), ("1.0", 1), ("1e2", 100)] {
        let mut report = base.clone();
        report.summary.status = Some(serde_json::from_str::<Number>(raw).unwrap());
        let emitted = records(&report).expect("records() must succeed");
        let summary = emitted
            .iter()
            .find(|r| r["event"] == "doctor.summary")
            .expect("doctor.summary");
        let wire = serde_json::to_string(summary).unwrap();
        assert_eq!(
            summary.get("status"),
            Some(&Value::Number(Number::from(expected))),
            "raw {raw}: expected canonical {expected}, got {:?}",
            summary.get("status")
        );
        assert!(
            !wire.contains("\"status\":-0"),
            "raw {raw}: serialized -0 in {wire}"
        );
    }
}

#[test]
fn doctor_preserves_out_of_range_and_beyond_i64_integer_statuses_while_omitting_from_summary_record()
 {
    // Oracle: schemas/parley-vous.doctor.summary.schema.json bounds status to -2^31..=2^53-1;
    // integers outside those bounds (including beyond i64) remain integer statuses on Report
    // while being omitted cleanly from the emitted doctor.summary record.
    for raw_status in [
        "-2147483649",
        "9007199254740992",
        "99999999999999999999999999999",
        "1e30",
        "-1e30",
        "1e5000",
    ] {
        let stdout = non_protocol_end_stdout(raw_status);
        let report = check(&Capture {
            stdout: Some(&stdout),
            stderr: None,
            receipt: Receipt::NotNamed,
            exit_status: None,
        });
        assert!(
            report.summary.status.is_some(),
            "raw {raw_status}: exact integer status should be preserved on Summary"
        );
        let emitted = records(&report).expect("records() must succeed");
        let summary = emitted
            .iter()
            .find(|r| r["event"] == "doctor.summary")
            .expect("doctor.summary");
        assert!(
            !summary.contains_key("status"),
            "raw {raw_status}: out-of-range status must be omitted from doctor.summary: {summary:?}"
        );
    }

    // Non-integer status must remain None and omitted.
    let stdout = non_protocol_end_stdout("1.5");
    let report = check(&Capture {
        stdout: Some(&stdout),
        stderr: None,
        receipt: Receipt::NotNamed,
        exit_status: None,
    });
    assert_eq!(report.summary.status, None);
    let emitted = records(&report).expect("records() must succeed");
    let summary = emitted
        .iter()
        .find(|r| r["event"] == "doctor.summary")
        .expect("doctor.summary");
    assert!(!summary.contains_key("status"));
}

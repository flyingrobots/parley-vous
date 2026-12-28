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

use parley_vous_core::doctor::{Capture, Receipt, Report, check};
use serde_json::{Value, json};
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

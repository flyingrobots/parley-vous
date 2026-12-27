//! Thin conformance runner for the Rust crate (`parley-vous`).
//!
//! Implements the runner contract in `conformance/README.md`:
//! reads JSON Lines cases from the path passed on argv[1], runs each line through
//! `parley_vous::read::{scan_line, Validator}`, and prints `<name><TAB>accepted`
//! or `<name><TAB>refused` in file order with nothing else on stdout. Exits 0
//! when every case ran (whatever the verdicts) and 2 when it could not.

use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use parley_vous::read::{LineOutcome, Validation, Validator, scan_line};
use serde_json::Value;

fn fail(message: &str) -> ExitCode {
    let _ = writeln!(io::stderr(), "conformance_lines: {message}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return fail("usage: conformance_lines <cases.jsonl>");
    };
    let raw = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(err) => return fail(&format!("cannot read {path}: {err}")),
    };

    let validator = Validator::shipped();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for (idx, raw_line) in raw.lines().enumerate() {
        if raw_line.is_empty() {
            continue;
        }
        let line_no = idx + 1;
        let case: Value = match serde_json::from_str(raw_line) {
            Ok(value) => value,
            Err(err) => return fail(&format!("line {line_no}: invalid JSON: {err}")),
        };
        let (Some(name), Some(line_text)) = (
            case.get("name")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty()),
            case.get("line").and_then(Value::as_str),
        ) else {
            return fail(&format!(
                "line {line_no}: case must have string 'name' and 'line' fields"
            ));
        };

        let accepted = match scan_line("/vectors.jsonl", 1, line_text.as_bytes()) {
            LineOutcome::Record(record) => {
                if !record.violations.is_empty()
                    || matches!(
                        validator.validate(&record.value),
                        Validation::Invalid { .. }
                    )
                {
                    false
                } else if let (Some(field), Some(expected)) = (
                    case.get("field").and_then(Value::as_str),
                    case.get("value").and_then(Value::as_str),
                ) {
                    record.value.get(field).is_some_and(|val| {
                        expected
                            .parse::<u64>()
                            .is_ok_and(|want| val.as_u64() == Some(want))
                    })
                } else {
                    true
                }
            }
            LineOutcome::Defect(_) => false,
        };

        let verdict = if accepted { "accepted" } else { "refused" };
        if writeln!(out, "{name}\t{verdict}").is_err() {
            return fail("failed to write stdout");
        }
    }

    ExitCode::SUCCESS
}

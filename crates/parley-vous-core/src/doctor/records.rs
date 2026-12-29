//! The records `parley-vous doctor` emits: one `parley-vous.doctor.violation` per finding, then
//! one `parley-vous.doctor.summary`. Each is the payload the writer completes with `t`, `seq` and
//! `run` (flyingrobots/parley-vous#436). The capture's run is `capture`, because the line's own
//! `run` is the doctor's execution (spec §2.1). An absent capture or status is left out, never
//! written as null.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Number, Value, json};

use super::terminal::exact_i64;
use super::{Finding, Report, Summary};
use crate::messages::{DoctorSummary, DoctorViolation};

/// The records for `report`, violations first and the summary last.
///
/// `None` when a count or a line number is past the largest integer a line may state
/// (spec §1.5), so the caller writes nothing it cannot hold.
pub fn records(report: &Report) -> Option<Vec<Map<String, Value>>> {
    let mut out = Vec::with_capacity(report.findings.len().saturating_add(1));
    for finding in &report.findings {
        out.push(violation(finding)?);
    }
    out.push(summary(&report.summary)?);
    Some(out)
}

fn violation(finding: &Finding) -> Option<Map<String, Value>> {
    let line = i64::try_from(finding.line).ok()?;
    if line > crate::read::MAX_INTEGER {
        return None;
    }
    let mut record = Map::new();
    record.insert("event".to_owned(), json!("doctor.violation"));
    record.insert(
        "_schema".to_owned(),
        json!({"id": DoctorViolation::SCHEMA_ID, "version": DoctorViolation::SCHEMA_VERSION}),
    );
    record.insert("rule".to_owned(), json!(finding.rule));
    record.insert("section".to_owned(), json!(finding.section));
    record.insert("stream".to_owned(), json!(finding.source.as_str()));
    record.insert("line".to_owned(), json!(line));
    record.insert("problem".to_owned(), json!(finding.problem));
    Some(record)
}

fn summary(summary: &Summary) -> Option<Map<String, Value>> {
    let mut record = Map::new();
    record.insert("event".to_owned(), json!("doctor.summary"));
    record.insert(
        "_schema".to_owned(),
        json!({"id": DoctorSummary::SCHEMA_ID, "version": DoctorSummary::SCHEMA_VERSION}),
    );
    record.insert("passed".to_owned(), json!(summary.passed));
    record.insert("verdict".to_owned(), json!(summary.verdict.as_str()));
    record.insert("claim".to_owned(), json!(summary.claim.as_str()));
    let mut inputs = Map::new();
    inputs.insert("stdout".to_owned(), json!(summary.inputs.stdout));
    inputs.insert("stderr".to_owned(), json!(summary.inputs.stderr));
    inputs.insert("receipt".to_owned(), json!(summary.inputs.receipt));
    if let Some(exit_status) = summary.inputs.exit_status
        && (-2_147_483_648..=crate::read::MAX_INTEGER).contains(&exit_status)
    {
        inputs.insert("exit_status".to_owned(), json!(exit_status));
    }
    record.insert("inputs".to_owned(), Value::Object(inputs));
    let skipped: Vec<Value> = summary
        .obligations
        .skipped
        .iter()
        .map(|s| json!({"obligation": s.obligation, "reason": s.reason}))
        .collect();
    record.insert(
        "obligations".to_owned(),
        json!({
            "checked": summary.obligations.checked,
            "skipped": skipped,
        }),
    );
    record.insert("limitations".to_owned(), json!(summary.limitations));
    record.insert("violations".to_owned(), json!(count(summary.violations)?));
    record.insert(
        "lines".to_owned(),
        json!({
            "stdout": count(summary.lines.stdout)?,
            "stderr": count(summary.lines.stderr)?,
            "receipt": count(summary.lines.receipt)?,
        }),
    );
    if let Some(capture) = &summary.run
        && !capture.is_empty()
    {
        record.insert("capture".to_owned(), json!(capture));
    }
    if let Some(status) = summary.status.as_ref().and_then(exact_i64)
        && (-2_147_483_648..=crate::read::MAX_INTEGER).contains(&status)
    {
        record.insert("status".to_owned(), Value::Number(Number::from(status)));
    }
    record.insert("partial".to_owned(), json!(count(summary.partial)?));
    Some(record)
}

fn count(n: usize) -> Option<i64> {
    let n = i64::try_from(n).ok()?;
    (n <= crate::read::MAX_INTEGER).then_some(n)
}

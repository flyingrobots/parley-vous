//! Stream rendering for an opt-in human run (§1.2). Receipts always take the canonical line.

use alloc::{boxed::Box, format, string::String, vec::Vec};
use core::fmt;
use serde_json::Value;

use super::{Line, SecretSet};
use crate::port::{StreamError, StreamName, Streams};

/// The host caught a failure in the tool's renderer.
#[derive(Clone, Copy, Debug)]
pub struct RenderFailed;

type Renderer = dyn FnMut(&Value) -> Result<Option<String>, RenderFailed> + Send + Sync;

/// The stream representation selected for a run. Its default is JSON Lines.
#[derive(Default)]
pub struct OutputMode {
    human: Option<Human>,
}

struct Human {
    renderer: Option<Box<Renderer>>,
    verbatim: bool,
    warning_due: bool,
}

impl fmt::Debug for OutputMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.human.is_some() {
            "Human"
        } else {
            "JsonLines"
        })
    }
}

impl OutputMode {
    pub(super) fn is_protocol(&self) -> bool {
        self.human.is_none()
    }

    /// Use built-in prose, with silent bootstrap and successful end.
    pub fn prose() -> Self {
        Self {
            human: Some(Human {
                renderer: None,
                verbatim: false,
                warning_due: false,
            }),
        }
    }

    /// Give the tool's renderer the scrubbed stream record, including exact numbers.
    /// `None` requests default prose. A returned string gets a final newline unless it
    /// already has one or `verbatim` is set. On failure the run uses default prose thereafter.
    pub fn human(
        verbatim: bool,
        renderer: impl FnMut(&Value) -> Result<Option<String>, RenderFailed> + Send + Sync + 'static,
    ) -> Self {
        Self {
            human: Some(Human {
                renderer: Some(Box::new(renderer)),
                verbatim,
                warning_due: false,
            }),
        }
    }

    pub(super) fn bytes(&mut self, line: &Line, secrets: &SecretSet) -> Vec<u8> {
        let Some(human) = &mut self.human else {
            return line.to_bytes();
        };
        // LineWriter validated this text before assigning the line a sequence number.
        let Ok(record) = crate::messages::sorted_value(line.text()) else {
            return line.to_bytes();
        };
        if record.get("event").and_then(Value::as_str) != Some("startup.failed")
            && let Some(renderer) = &mut human.renderer
        {
            match renderer(&record) {
                Ok(Some(text)) => {
                    let mut safe = secrets.replace(&text).unwrap_or(text);
                    if !human.verbatim && !safe.ends_with('\n') {
                        safe.push('\n');
                    }
                    return safe.into_bytes();
                }
                Ok(None) => {}
                Err(RenderFailed) => {
                    human.renderer = None;
                    human.warning_due = true;
                }
            }
        }
        default_prose(&record, line).into_bytes()
    }

    /// A failure waits until after the record it rendered has reached the receipt.
    pub(super) fn take_warning(&mut self) -> bool {
        self.human
            .as_mut()
            .is_some_and(|h| core::mem::take(&mut h.warning_due))
    }

    pub(super) fn write<S: Streams>(
        &mut self,
        streams: &mut S,
        name: StreamName,
        line: &Line,
        secrets: &SecretSet,
    ) -> Result<(), StreamError> {
        write_bytes(streams, name, &self.bytes(line, secrets))
    }
}

pub(super) fn write_bytes<S: Streams>(
    streams: &mut S,
    name: StreamName,
    bytes: &[u8],
) -> Result<(), StreamError> {
    if bytes.is_empty() {
        Ok(())
    } else {
        streams.write(name, bytes)
    }
}

fn default_prose(record: &Value, line: &Line) -> String {
    let event = record["event"].as_str().unwrap_or_default();
    match event {
        "run" => String::new(),
        "end" if record["status"] == 0 => String::new(),
        "end" => format!(
            "end: status {}{}; receipt at {}\n",
            record["status"],
            if record["redacted"] == true {
                ", receipt redacted"
            } else {
                ""
            },
            record["receipt"].as_str().unwrap_or_default()
        ),
        "error" | "warning" | "startup.failed" => {
            let label = if event == "startup.failed" {
                "startup failed"
            } else {
                event
            };
            let code = record["code"].as_str().unwrap_or_default();
            let problem = record["problem"].as_str().unwrap_or_default();
            let remedy = record["remedy"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map_or_else(String::new, |s| format!(" ({s})"));
            format!("{label} {code}: {problem}{remedy}\n")
        }
        "doctor.violation" => render_doctor_violation(record),
        "doctor.summary" => render_doctor_summary(record),
        "lens" => render_lens(record),
        _ => format!("{event}: {}\n", line.text()),
    }
}

/// Renders a `lens` record directly from its JSON structure so coverage claims carry their
/// coordinates and snapshot limitation (flyingrobots/parley-vous#589, RFC 0001 ruling U4 / OG-61).
fn render_lens(record: &Value) -> String {
    use core::fmt::Write as _;

    let mut out = String::new();
    let view = record["view"].as_str().unwrap_or_default();
    let _ = writeln!(out, "view: {view}");
    if let Some(window) = record.get("window")
        && let (Some(from), Some(to)) = (window.get("from"), window.get("to"))
    {
        let axis = window
            .get("axis")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty());
        if let Some(axis) = axis {
            let _ = writeln!(out, "window: {axis} {from}..{to}");
        } else {
            let _ = writeln!(out, "window: {from}..{to}");
        }
    }
    let coverage = record.get("coverage");
    if let Some(coverage) = coverage {
        let scope = coverage["scope"].as_str().unwrap_or_default();
        let basis = coverage["basis"].as_str().unwrap_or_default();
        let inventory = coverage["inventory"].as_str().unwrap_or_default();
        let examined = coverage["examined"].as_str().unwrap_or_default();
        let evidence = record.get("evidence");
        let stable = evidence
            .and_then(|e| e.get("stable"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("unknown");
        let sources = evidence
            .and_then(|e| e.get("sources"))
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        let _ = write!(
            out,
            "coverage: {examined} (scope={scope}, basis={basis}, inventory={inventory}, stable={stable}, sources={sources})"
        );
        if examined == "whole" && basis == "listing" && stable == "unknown" {
            let _ = write!(
                out,
                " — every enumerated record was examined; stable snapshot was not established"
            );
        } else if stable == "unknown" {
            let _ = write!(out, " — stable snapshot was not established");
        }
        out.push('\n');
    }
    if let Some(unvalidated) = record
        .get("validation")
        .and_then(|v| v.get("unvalidated"))
        .and_then(Value::as_i64)
        .filter(|n| *n != 0)
    {
        let _ = writeln!(out, "validation: {unvalidated} record(s) not validated");
    }
    if let Some(authority) = record.get("authority") {
        let policy_id = authority
            .get("policy")
            .and_then(|p| p.get("id"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        let policy_version = authority
            .get("policy")
            .and_then(|p| p.get("version"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        let disclosure = authority["disclosure"].as_str().unwrap_or_default();
        let narrowing = authority["narrowing"].as_str().unwrap_or_default();
        let _ = writeln!(
            out,
            "authority: policy={policy_id}@{policy_version}, disclosure={disclosure}, narrowing={narrowing}"
        );
    }
    if let Some(loss) = record.get("loss") {
        let bound = loss["bound"].as_str().unwrap_or_default();
        let excluded = loss
            .get("excluded")
            .map_or_else(|| String::from("0"), alloc::string::ToString::to_string);
        let _ = write!(out, "loss: {bound}");
        if let Some(coverage) = coverage {
            let scope = coverage["scope"].as_str().unwrap_or_default();
            let basis = coverage["basis"].as_str().unwrap_or_default();
            if !scope.is_empty() && !basis.is_empty() {
                let _ = write!(out, " (scope={scope}, basis={basis})");
            }
        }
        let _ = write!(out, ", {excluded} excluded");
        if let Some(folded) = loss.get("folded") {
            let _ = write!(out, ", {folded} folded");
        }
        out.push('\n');
    }
    out
}

fn render_doctor_violation(record: &Value) -> String {
    let rule = record["rule"].as_str().unwrap_or_default();
    let section = record["section"].as_str().unwrap_or_default();
    let stream = record["stream"].as_str().unwrap_or_default();
    let line = record
        .get("line")
        .map_or_else(|| String::from("0"), alloc::string::ToString::to_string);
    let problem = record["problem"].as_str().unwrap_or_default();
    format!("violation {rule} ({section}) {stream}:{line}: {problem}\n")
}

/// Renders a `doctor.summary` record directly from its JSON structure so `--human` and JSON
/// outputs always state the same verdict, claim, inputs, obligations, and limitations
/// (flyingrobots/parley-vous#592, RFC 0001 C10 / OG-32).
fn render_doctor_summary(record: &Value) -> String {
    use core::fmt::Write as _;

    let mut out = String::new();
    let verdict = record["verdict"].as_str().unwrap_or_default();
    let claim = record["claim"].as_str().unwrap_or_default();
    let _ = writeln!(out, "verdict: {verdict} (claim: {claim})");
    if let Some(capture) = record.get("capture").and_then(Value::as_str) {
        let _ = writeln!(out, "capture: {capture}");
    }
    if let Some(status) = record.get("status") {
        let _ = writeln!(out, "status: {status}");
    }
    if let Some(inputs) = record.get("inputs") {
        let stdout = inputs
            .get("stdout")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let stderr = inputs
            .get("stderr")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let receipt = inputs["receipt"].as_str().unwrap_or_default();
        let _ = write!(
            out,
            "inputs: stdout={stdout}, stderr={stderr}, receipt={receipt}"
        );
        if let Some(exit_status) = inputs.get("exit_status") {
            let _ = write!(out, ", exit_status={exit_status}");
        }
        out.push('\n');
    }
    let violations = record
        .get("violations")
        .map_or_else(|| String::from("0"), alloc::string::ToString::to_string);
    let partial = record
        .get("partial")
        .map_or_else(|| String::from("0"), alloc::string::ToString::to_string);
    let _ = writeln!(out, "violations: {violations}, partial: {partial}");
    if let Some(obligations) = record.get("obligations") {
        if let Some(checked) = obligations.get("checked").and_then(Value::as_array) {
            let names: Vec<&str> = checked.iter().filter_map(Value::as_str).collect();
            let _ = writeln!(
                out,
                "checked: {}",
                if names.is_empty() {
                    String::from("none")
                } else {
                    names.join(", ")
                }
            );
        }
        if let Some(skipped) = obligations.get("skipped").and_then(Value::as_array) {
            if skipped.is_empty() {
                let _ = writeln!(out, "skipped: none");
            } else {
                let _ = writeln!(out, "skipped ({}):", skipped.len());
                for item in skipped {
                    let ob = item["obligation"].as_str().unwrap_or_default();
                    let reason = item["reason"].as_str().unwrap_or_default();
                    let _ = writeln!(out, "  {ob}: {reason}");
                }
            }
        }
    }
    if let Some(limitations) = record.get("limitations").and_then(Value::as_array) {
        if limitations.is_empty() {
            let _ = writeln!(out, "limitations: none");
        } else {
            let _ = writeln!(out, "limitations ({}):", limitations.len());
            for item in limitations {
                if let Some(text) = item.as_str() {
                    let _ = writeln!(out, "  {text}");
                }
            }
        }
    }
    out
}

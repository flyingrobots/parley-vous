//! This module owns reading one captured stream into the lines the doctor judges, and rule R1:
//! what is not a line, or not a protocol line (spec §1.1, §1.4, §1.5, §5.4).
//!
//! Each complete line goes through the core reader's own [`scan_line`], so the doctor quarantines
//! exactly what every reader of the core quarantines: a line that is not a JSON object, and a line
//! whose text §1.5 makes invalid (a repeated member name, an integer field not written as digits).
//! A line beyond this reader's limits is not invalid (§1.5) and is not judged; it is counted as
//! partial. A JSON object with no usable `run` and `seq` is still a protocol line here, and the
//! envelope rule (R2) says what it lacks.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::{Finding, Source};
use crate::messages::from_line;
use crate::read::{DefectCode, LineOutcome, scan_line, split_lines};

/// The largest integer a line can hold (spec §1.5).
const LARGEST: u64 = 9_007_199_254_740_991;

/// The findings so far, in the order the rules make them.
#[derive(Debug, Default)]
pub(super) struct Findings(pub(super) Vec<Finding>);

impl Findings {
    pub(super) fn add(
        &mut self,
        (rule, section): (&'static str, &'static str),
        source: Source,
        line: usize,
        problem: impl Into<String>,
    ) {
        self.0.push(Finding {
            rule,
            section,
            source,
            line,
            problem: problem.into(),
        });
    }
}

/// A protocol line: a JSON object, where it was.
#[derive(Debug, Clone)]
pub(super) struct Line {
    pub(super) source: Source,
    pub(super) n: usize,
    pub(super) value: Map<String, Value>,
}

impl Line {
    pub(super) fn get(&self, key: &str) -> Option<&Value> {
        self.value.get(key)
    }

    pub(super) fn is(&self, event: &str) -> bool {
        self.get("event").and_then(Value::as_str) == Some(event)
    }

    pub(super) fn run(&self) -> Option<&str> {
        self.get("run").and_then(Value::as_str)
    }

    /// The `seq`, when it is an integer.
    pub(super) fn seq(&self) -> Option<u64> {
        count(self.get("seq"))
    }

    /// The event's identity, its `(run, seq)` (§1.3); none when either is not usable.
    pub(super) fn key(&self) -> Option<(String, u64)> {
        Some((String::from(self.run()?), self.seq()?))
    }
}

/// An integer from 0 to 2^53-1 (§1.3, §1.5), as written.
pub(super) fn count(value: Option<&Value>) -> Option<u64> {
    value
        .and_then(Value::as_number)
        .and_then(serde_json::Number::as_u64)
        .filter(|n| *n <= LARGEST)
}

/// A value for a message: a scalar as itself, anything else by its kind, never by walking it.
pub(super) fn describe(value: Option<&Value>) -> String {
    match value {
        None => String::from("missing"),
        Some(Value::Null) => String::from("null"),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Array(_)) => String::from("an array"),
        Some(Value::Object(_)) => String::from("an object"),
    }
}

/// Whether two members are the same as a strict comparison of scalars says: both absent, or the
/// same scalar. An array or an object is never the same as another value.
pub(super) fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Array(_) | Value::Object(_)), _)
        | (_, Some(Value::Array(_) | Value::Object(_))) => false,
        (Some(x), Some(y)) => crate::read::values_agree(x, y),
        _ => false,
    }
}

/// One stream, read.
#[derive(Debug, Default)]
pub(super) struct Stream {
    /// The protocol lines, in order.
    pub(super) lines: Vec<Line>,
    /// How many newline-terminated lines it held.
    pub(super) count: usize,
    /// Lines beyond this reader's limits: not judged, and partial.
    pub(super) held: usize,
}

/// Reads `bytes` as the stream `source`, reporting R1's findings.
pub(super) fn read_stream(source: Source, bytes: &[u8], out: &mut Findings) -> Stream {
    let split = split_lines(bytes);
    let mut stream = Stream {
        count: split.lines.len(),
        ..Stream::default()
    };
    if let Some(rest) = &split.unterminated {
        out.add(
            ("R1.unterminated", "§5.4"),
            source,
            rest.n,
            "final line has no newline; ignored as not written",
        );
    }
    for raw in &split.lines {
        match scan_line(source.as_str(), raw.n, &raw.bytes) {
            LineOutcome::Record(record) => {
                if let Value::Object(value) = record.value {
                    stream.lines.push(Line {
                        source,
                        n: raw.n,
                        value,
                    });
                }
            }
            LineOutcome::Defect(defect) => match defect.code {
                DefectCode::Blank => out.add(("R1.blank", "§1.1"), source, raw.n, "blank line"),
                DefectCode::NoEnvelope => match object(&raw.bytes) {
                    Some(value) => stream.lines.push(Line {
                        source,
                        n: raw.n,
                        value,
                    }),
                    None => stream.held += 1,
                },
                DefectCode::Quarantined if defect.section == "§1.5" => {
                    out.add(("R1.invalid_line", "§1.5"), source, raw.n, defect.problem);
                }
                DefectCode::BeyondReaderLimit => stream.held += 1,
                _ => not_an_object(source, raw.n, out),
            },
        }
    }
    stream
}

/// A line the scan found to be an object with no usable envelope, read as one.
fn object(bytes: &[u8]) -> Option<Map<String, Value>> {
    let text = core::str::from_utf8(bytes).ok()?;
    match from_line::<Value>(text).ok()? {
        Value::Object(map) => Some(map),
        _ => None,
    }
}

fn not_an_object(source: Source, n: usize, out: &mut Findings) {
    if source == Source::Stdout {
        out.add(
            ("R1.stdout_not_json", "§1"),
            source,
            n,
            "not a JSON object on stdout: contract failure",
        );
    } else {
        out.add(
            ("R1.quarantined", "§1.4"),
            source,
            n,
            "not a JSON object; quarantined, not a protocol line",
        );
    }
}

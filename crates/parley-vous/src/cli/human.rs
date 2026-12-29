//! Opt-in `--human` / `--humanize` prose rendering for `parley-vous` (`query` and `open`,
//! flyingrobots/parley-vous#138).
//!
//! Spec §1.2, §1.6 and Open Question 4 (RFC 0001 C11): human prose is post-composed onto the
//! core's authoritative records at the stream boundary. Receipts on disk always remain canonical
//! JSON Lines written directly by the core.
#![forbid(unsafe_code)]

use crate::bridge::{OpenedKind, OpenedRecord};
use crate::messages::from_line;
use crate::port::{StreamError, StreamName, Streams};
use serde_json::{Map, Value};
use std::fmt::Write as _;

/// Wraps a process stream sink and translates each canonical JSON Line written by the core into
/// human-readable prose while preserving [`StreamError`] propagation (spec §3.4).
pub(crate) struct HumanStreams<'a, S: Streams> {
    inner: &'a mut S,
}

impl<'a, S: Streams> HumanStreams<'a, S> {
    pub(crate) const fn new(inner: &'a mut S) -> Self {
        Self { inner }
    }
}

impl<S: Streams> Streams for HumanStreams<'_, S> {
    fn write(&mut self, stream: StreamName, bytes: &[u8]) -> Result<(), StreamError> {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return self.inner.write(stream, bytes);
        };
        let line = text.strip_suffix('\n').unwrap_or(text);
        let Ok(record) = from_line::<Value>(line) else {
            return self.inner.write(stream, bytes);
        };
        let prose = render_record(&record, line);
        if prose.is_empty() {
            Ok(())
        } else {
            self.inner.write(stream, prose.as_bytes())
        }
    }
}

/// Renders the records returned by a `parley-vous open --human` drill-down to stdout.
///
/// # Errors
/// Propagates [`StreamError`] if stdout refuses the bytes (spec §3.4).
pub(crate) fn render_opened(
    streams: &mut impl Streams,
    opened: &[OpenedRecord],
) -> Result<(), StreamError> {
    let mut out = String::new();
    for item in opened {
        let _ = writeln!(
            out,
            "{}:{} {}",
            item.id.run,
            item.id.seq,
            opened_kind_label(item.outcome)
        );
        if let Some(bundle) = &item.bundle {
            let status = bundle
                .status
                .map_or_else(|| String::from("none"), |s| s.to_string());
            let reuse = if bundle.reuse.unavailable {
                if bundle.reuse.reasons.is_empty() {
                    String::from("unavailable")
                } else {
                    format!("unavailable ({})", bundle.reuse.reasons.join(", "))
                }
            } else {
                String::from("available")
            };
            let _ = writeln!(
                out,
                "  bundle: terminated={}, status={status}, redacted={}, reuse={reuse}",
                bundle.terminated, bundle.redacted
            );
        }
        if let Some(problem) = &item.problem {
            let _ = writeln!(out, "  problem: {problem}");
        }
        if let Some(remedy) = &item.remedy {
            let _ = writeln!(out, "  remedy: {remedy}");
        }
        if let Some(bytes) = item.bytes {
            let _ = writeln!(out, "  bytes: {bytes}");
        }
        if let Some(sidecar) = &item.sidecar {
            let _ = write!(out, "  sidecar: seq={}, path={}", sidecar.seq, sidecar.path);
            if let Some(resolved) = &sidecar.resolved {
                let _ = write!(out, " (resolved: {resolved})");
            }
            if let Some(source) = sidecar.source {
                let _ = write!(out, " source={source}");
            }
            out.push('\n');
        }
        if let Some(record) = &item.record {
            write_indented_object(&mut out, "record", record);
        }
        if let Some(held) = &item.held {
            write_indented_object(&mut out, "held", held);
        }
    }
    if out.is_empty() {
        Ok(())
    } else {
        streams.write(StreamName::Stdout, out.as_bytes())
    }
}

const fn opened_kind_label(kind: OpenedKind) -> &'static str {
    match kind {
        OpenedKind::Opened => "opened",
        OpenedKind::OverBudget => "over_budget",
        OpenedKind::SidecarUnavailable => "sidecar_unavailable",
        OpenedKind::RunNotFound => "run_not_found",
        OpenedKind::SeqNotFound => "seq_not_found",
    }
}

fn write_indented_object(out: &mut String, label: &str, object: &Map<String, Value>) {
    let _ = writeln!(out, "  {label}:");
    let formatted = serde_json::to_string_pretty(object)
        .unwrap_or_else(|_| Value::Object(object.clone()).to_string());
    for line in formatted.lines() {
        let _ = writeln!(out, "    {line}");
    }
}

fn field_str<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn render_record(record: &Value, raw_line: &str) -> String {
    let event = field_str(record, "event");
    match event {
        "run" | "query" | "page" => String::new(),
        "end" if record.get("status").and_then(Value::as_u64) == Some(0) => String::new(),
        "end" => {
            let status = record
                .get("status")
                .map_or_else(|| String::from("unknown"), ToString::to_string);
            let redacted = if record.get("redacted").and_then(Value::as_bool) == Some(true) {
                ", receipt redacted"
            } else {
                ""
            };
            format!(
                "end: status {status}{redacted}; receipt at {}\n",
                field_str(record, "receipt")
            )
        }
        "error" | "warning" | "startup.failed" => render_diagnostic(event, record),
        "lens" => render_lens(record),
        _ => format!("{event}: {raw_line}\n"),
    }
}

fn render_diagnostic(event: &str, record: &Value) -> String {
    let label = if event == "startup.failed" {
        "startup failed"
    } else {
        event
    };
    let code = field_str(record, "code");
    let problem = field_str(record, "problem");
    let remedy = record
        .get("remedy")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map_or_else(String::new, |s| format!(" ({s})"));
    format!("{label} {code}: {problem}{remedy}\n")
}

fn render_lens(record: &Value) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "view: {}", field_str(record, "view"));

    if let Some(asker) = record.get("asker") {
        write_asker(&mut out, asker);
    }
    if let Some(query) = record.get("query")
        && let (Some(run), Some(seq)) = (
            query.get("run").and_then(Value::as_str),
            query.get("seq").and_then(Value::as_u64),
        )
    {
        let _ = writeln!(out, "query: {run}:{seq}");
    }
    if let Some(window) = record.get("window")
        && let (Some(from), Some(to)) = (window.get("from"), window.get("to"))
    {
        if let Some(axis) = window
            .get("axis")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            let _ = writeln!(out, "window: {axis} {from}..{to}");
        } else {
            let _ = writeln!(out, "window: {from}..{to}");
        }
    }
    if let Some(budget) = record.get("budget") {
        write_budget(&mut out, budget, record.get("fold"));
    }
    if let Some(coverage) = record.get("coverage") {
        write_coverage(&mut out, coverage, record.get("evidence"));
    }
    if let Some(validation) = record.get("validation") {
        write_validation(&mut out, validation);
    }
    if let Some(authority) = record.get("authority") {
        write_authority(&mut out, authority);
    }
    if let Some(loss) = record.get("loss") {
        write_loss(&mut out, loss, record.get("coverage"));
    }
    write_runs(&mut out, record.get("runs").and_then(Value::as_array));
    write_records(&mut out, record.get("records").and_then(Value::as_array));
    out
}

fn write_asker(out: &mut String, asker: &Value) {
    let _ = write!(out, "asker: {}", field_str(asker, "tool"));
    if let Some(task) = asker.get("task").and_then(Value::as_str) {
        let _ = write!(out, " (task: {task})");
    }
    if let Some(cwd) = asker.get("cwd").and_then(Value::as_str) {
        let _ = write!(out, " in {cwd}");
    }
    out.push('\n');
}

fn write_budget(out: &mut String, budget: &Value, fold: Option<&Value>) {
    let records = budget
        .get("records")
        .map_or_else(|| String::from("0"), ToString::to_string);
    let _ = write!(out, "budget: {records} records");
    if let Some(bytes) = budget.get("bytes") {
        let _ = write!(out, ", {bytes} bytes");
    }
    if let Some(ms) = budget.get("ms") {
        let _ = write!(out, ", {ms} ms");
    }
    if let Some(fold) = fold.and_then(Value::as_bool) {
        let _ = write!(out, " (fold: {fold})");
    }
    out.push('\n');
}

fn write_coverage(out: &mut String, coverage: &Value, evidence: Option<&Value>) {
    let scope = field_str(coverage, "scope");
    let basis = field_str(coverage, "basis");
    let inventory = field_str(coverage, "inventory");
    let examined = field_str(coverage, "examined");
    let stable = evidence.map_or("unknown", |e| {
        let s = field_str(e, "stable");
        if s.is_empty() { "unknown" } else { s }
    });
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

fn write_validation(out: &mut String, validation: &Value) {
    let unvalidated = validation
        .get("unvalidated")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if unvalidated != 0 {
        let _ = writeln!(out, "validation: {unvalidated} record(s) not validated");
    }
}

fn write_authority(out: &mut String, authority: &Value) {
    let policy_id = authority.get("policy").map_or("", |p| field_str(p, "id"));
    let policy_version = authority
        .get("policy")
        .map_or("", |p| field_str(p, "version"));
    let disclosure = field_str(authority, "disclosure");
    let narrowing = field_str(authority, "narrowing");
    let _ = writeln!(
        out,
        "authority: policy={policy_id}@{policy_version}, disclosure={disclosure}, narrowing={narrowing}"
    );
}

fn write_loss(out: &mut String, loss: &Value, coverage: Option<&Value>) {
    let bound = field_str(loss, "bound");
    let excluded = loss
        .get("excluded")
        .map_or_else(|| String::from("0"), ToString::to_string);
    let _ = write!(out, "loss: {bound}");
    if let Some(coverage) = coverage {
        let scope = field_str(coverage, "scope");
        let basis = field_str(coverage, "basis");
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

fn write_runs(out: &mut String, runs: Option<&Vec<Value>>) {
    let Some(runs) = runs else {
        return;
    };
    if runs.is_empty() {
        let _ = writeln!(out, "runs: 0");
        return;
    }
    let _ = writeln!(out, "runs ({}):", runs.len());
    for entry in runs {
        let _ = write!(out, "  {}", field_str(entry, "run"));
        if let Some(tool) = entry.get("tool").and_then(Value::as_str) {
            let _ = write!(out, " {tool}");
        }
        if let Some(version) = entry.get("v").and_then(Value::as_str) {
            let _ = write!(out, " {version}");
        }
        if let Some(outcome) = entry.get("outcome").and_then(Value::as_str) {
            let _ = write!(out, " [{outcome}");
            if let Some(reason) = entry.get("reason").and_then(Value::as_str) {
                let _ = write!(out, " ({reason})");
            }
            out.push(']');
        }
        if entry.get("head").and_then(Value::as_str) == Some("not_in_window") {
            let _ = write!(out, " head=not_in_window");
        }
        if let Some(inv) = entry.get("inv").and_then(Value::as_str) {
            let _ = write!(out, " inv={inv}");
        }
        if let Some(folded) = entry.get("folded").and_then(Value::as_object) {
            let others = folded.get("others").and_then(Value::as_u64).unwrap_or(0);
            let records = folded.get("records").and_then(Value::as_u64).unwrap_or(0);
            let _ = write!(out, " folded=+{others} runs ({records} records)");
        }
        if let Some(dropped) = entry.get("dropped").and_then(Value::as_array) {
            let names: Vec<&str> = dropped.iter().filter_map(Value::as_str).collect();
            if !names.is_empty() {
                let _ = write!(out, " dropped={}", names.join(","));
            }
        }
        out.push('\n');
    }
}

fn write_records(out: &mut String, records: Option<&Vec<Value>>) {
    let Some(records) = records else {
        let _ = writeln!(out, "records: 0");
        return;
    };
    if records.is_empty() {
        let _ = writeln!(out, "records: 0");
        return;
    }
    let _ = writeln!(out, "records ({}):", records.len());
    for entry in records {
        let run = field_str(entry, "run");
        let seq = entry
            .get("seq")
            .map_or_else(|| String::from("?"), ToString::to_string);
        let _ = write!(out, "  {run}:{seq}");
        if let Some(event) = entry.get("event").and_then(Value::as_str) {
            let _ = write!(out, " {event}");
        }
        if let Some(code) = entry.get("code").and_then(Value::as_str) {
            let _ = write!(out, " ({code})");
        }
        if let Some(t) = entry.get("t") {
            let _ = write!(out, " at t={t}");
        }
        out.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use super::render_lens;
    use serde_json::json;

    #[test]
    #[ignore = "red before #826 fix"]
    fn render_lens_applies_table_3a_v_fallbacks_for_unknown_coordinates_and_loss_entries() {
        // Unknown coverage.scope must degrade inventory, examined, and loss.bound to unknown.
        let unknown_scope = json!({
            "event": "lens",
            "t": 100,
            "seq": 3,
            "run": "01M82600000000000000000001",
            "producer": {"tool": "parley-vous", "v": "0.4.0", "hostname": "localhost"},
            "query": {"run": "01M82600000000000000000001", "seq": 1},
            "asker": {"tool": "cli-test"},
            "authority": {
                "policy": {"id": "local-user", "version": "1.0.0"},
                "disclosure": "authorized_scope",
                "narrowing": "none"
            },
            "evidence": {"identity": "unidentified", "stable": "unknown", "sources": []},
            "coverage": {
                "scope": "future_scope",
                "basis": "listing",
                "inventory": "established",
                "examined": "whole"
            },
            "validation": {"unvalidated": 0},
            "view": "everything",
            "budget": {"records": 20},
            "window": {"axis": "writer_t", "from": 0, "to": 1000},
            "loss": {"bound": "none_in_scope", "by": [], "excluded": 0, "folded": 0},
            "runs": [],
            "records": [],
            "_schema": {"id": "parley-vous.lens", "version": "2.0.0"}
        });
        let rendered = render_lens(&unknown_scope);
        assert!(
            rendered.contains(
                "coverage: unknown (scope=future_scope, basis=listing, inventory=unknown,"
            ),
            "{rendered}"
        );
        assert!(
            !rendered.contains("every enumerated record was examined"),
            "{rendered}"
        );
        assert!(
            rendered.contains("loss: unknown (scope=future_scope, basis=listing)"),
            "{rendered}"
        );

        // Unknown window.axis keeps inventory=established but degrades examined and loss.bound to unknown.
        let mut unknown_axis = unknown_scope.clone();
        unknown_axis["coverage"]["scope"] = json!("window");
        unknown_axis["window"] = json!({"axis": "seq_axis"});
        let rendered_axis = render_lens(&unknown_axis);
        assert!(
            rendered_axis.contains("window: seq_axis\n"),
            "{rendered_axis}"
        );
        assert!(
            rendered_axis
                .contains("coverage: unknown (scope=window, basis=listing, inventory=established,"),
            "{rendered_axis}"
        );
        assert!(
            rendered_axis.contains("loss: unknown (scope=window, basis=listing)"),
            "{rendered_axis}"
        );
    }

    #[test]
    #[ignore = "red before #826 fix"]
    fn render_lens_renders_200_conflicting_and_preserves_100_legacy_run_outcomes() {
        let lens_200 = json!({
            "view": "everything",
            "runs": [
                {
                    "run": "r1",
                    "tool": "t",
                    "v": "1.0.0",
                    "reported": {
                        "terminal": "conflicting",
                        "codes": [0, 2],
                        "unread": [{"run": "r1", "seq": 9}]
                    },
                    "assessment": {
                        "status": "not_established",
                        "reason": "records_conflict"
                    }
                },
                {
                    "run": "r2",
                    "tool": "t",
                    "v": "1.0.0",
                    "outcome": "undetermined",
                    "reason": "no_end_in_window"
                }
            ],
            "records": []
        });
        let rendered = render_lens(&lens_200);
        assert!(
            rendered.contains(
                "reported=conflicting(0,2) +1 unread; assessment=not_established (records_conflict)"
            ),
            "{rendered}"
        );
        assert!(
            rendered.contains("  r2 t 1.0.0 [undetermined (no_end_in_window)]"),
            "{rendered}"
        );
    }
}

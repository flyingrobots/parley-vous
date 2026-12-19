//! Simulated outer wrapper for the wrapper-to-recorder fixture.
//!
//! Phase 0 does not spawn a child or open a PTY. The harness owns the child's stdout and
//! stderr buffers separately from the recorder's dedicated sinks. The RED bodies return
//! empty outcomes so the suite fails on missing behaviour, not on a missing module.

#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "RED harness is a compilable stub; test code fails loudly"
)]

use serde_json::Value;

/// Child console markers the simulated wrapper forwards. They are not protocol bytes.
pub(crate) const CHILD_STDOUT: &[u8] = b"child-stdout-marker\n";
/// Distinct child stderr so isolation can tell the two child streams apart.
pub(crate) const CHILD_STDERR: &[u8] = b"child-stderr-marker\n";
/// Declared secret used in runner args and metadata. Long enough not to be `secret.short`.
pub(crate) const SECRET: &str = "fixture_declared_secret_value";

/// One simulated wrapper run: child buffers, dedicated recorder sinks, receipt, and exits.
#[derive(Debug, Default)]
pub(crate) struct Outcome {
    /// Bytes the simulated child wrote, as the wrapper would forward them.
    pub(crate) child_stdout: Vec<u8>,
    /// Bytes the simulated child wrote on stderr.
    pub(crate) child_stderr: Vec<u8>,
    /// Recorder protocol stdout, a dedicated sink, never the child's.
    pub(crate) recorder_stdout: String,
    /// Recorder protocol stderr, a dedicated sink, never the child's.
    pub(crate) recorder_stderr: String,
    /// Receipt file bytes, empty when startup never placed one.
    pub(crate) receipt: String,
    /// What the outer wrapper returns to its caller.
    pub(crate) outer_exit: Option<u8>,
    /// Protocol status: startup 3, or the status `end` / a sink failure reports.
    pub(crate) recorder_status: Option<u8>,
    /// Bridge or writer start code, when the call finished without an open handle.
    pub(crate) start_code: Option<String>,
    /// Whether `end(3)` was refused as a reserved status and the run stayed open.
    pub(crate) reserved_status_3_refused: bool,
    /// Whether a later emit or second end after `end` was refused.
    pub(crate) after_end_write_refused: bool,
}

impl Outcome {
    /// Empty observation: the RED stub. Tests that need a lifecycle fail against this.
    pub(crate) fn empty() -> Self {
        Self::default()
    }

    /// Parsed JSON Lines from the recorder's dedicated stdout.
    pub(crate) fn stdout_lines(&self) -> Vec<Value> {
        parse_lines(&self.recorder_stdout)
    }

    /// Parsed JSON Lines from the recorder's dedicated stderr.
    pub(crate) fn stderr_lines(&self) -> Vec<Value> {
        parse_lines(&self.recorder_stderr)
    }

    /// Parsed JSON Lines from the receipt, when one exists.
    pub(crate) fn receipt_lines(&self) -> Vec<Value> {
        parse_lines(&self.receipt)
    }
}

fn parse_lines(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_str(line).unwrap_or(Value::Null))
        .collect()
}

/// Healthy simulated child exit 0, recorder ends 0, outer wrapper returns 0.
pub(crate) fn healthy_child_exit_0() -> Outcome {
    Outcome::empty()
}

/// Simulated child exit 3: recorded child code 3, protocol error, end 2, outer 3.
pub(crate) fn child_exit_3() -> Outcome {
    Outcome::empty()
}

/// Start, emit, warning, error and end, with the child writing its own markers.
pub(crate) fn lifecycle_with_warning_and_error() -> Outcome {
    Outcome::empty()
}

/// Discovery (`--schema`) on dedicated recorder sinks.
pub(crate) fn discovery_run() -> Outcome {
    Outcome::empty()
}

/// Valid runner records, with a declared secret in args and metadata.
pub(crate) fn redacted_runner_records() -> Outcome {
    Outcome::empty()
}

/// Invalid `parley_runner.started` after the schema is held: post-redaction warning.
pub(crate) fn invalid_tool_record() -> Outcome {
    Outcome::empty()
}

/// Receipt cannot be placed: startup path, status 3, no `end`.
pub(crate) fn pre_bootstrap_receipt_failure() -> Outcome {
    Outcome::empty()
}

/// Required recorder stdout fails after bootstrap: status 4.
pub(crate) fn mid_run_sink_failure() -> Outcome {
    Outcome::empty()
}

/// Close/flush failure after `end` began: `end` stays as written.
pub(crate) fn post_end_close_failure() -> Outcome {
    Outcome::empty()
}

/// Attempt to close a healthy run with protocol status 3.
pub(crate) fn protocol_end_status_3() -> Outcome {
    Outcome::empty()
}

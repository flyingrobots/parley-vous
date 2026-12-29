//! This module owns the doctor's rules: what a captured run (its stdout, its stderr and its
//! receipt, or the receipt alone) says about whether the program that wrote it conforms to the
//! specification, each finding naming the rule, the section and the line (flyingrobots/parley-vous#436).
//!
//! It is the migration of `scripts/doctor.ts`, rule by rule, with that script's verdicts as the
//! oracle (`tests/doctor_oracle.rs`), except where the specification says the script is wrong;
//! `docs/topics/parley-read/core-doctor.md` lists each such divergence with its section. It
//! performs no I/O: the caller hands it the bytes it captured.

mod alone;
mod claim;
mod copies;
mod envelope;
mod lines;
mod records;
mod start;
mod terminal;

pub use claim::{Claim, InputsGiven, Obligations, SkippedObligation, Verdict};
pub use records::records;

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Number;

use lines::{Findings, Line, Stream, read_stream};

/// Where a line the doctor judges came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The run's stdout.
    Stdout,
    /// The run's stderr.
    Stderr,
    /// The run's receipt.
    Receipt,
}

impl Source {
    /// The stream's name, as a finding names it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stdout => "stdout",
            Self::Stderr => "stderr",
            Self::Receipt => "receipt",
        }
    }
}

/// The receipt the doctor was asked about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Receipt<'a> {
    /// No receipt was named: only the streams are checked.
    NotNamed,
    /// A receipt was named and does not exist: a finding of its own (spec §3.1).
    Absent,
    /// The receipt's bytes.
    Present(&'a [u8]),
}

/// A captured run: the streams that were kept, and the receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capture<'a> {
    /// What the run wrote to stdout, when it was kept.
    pub stdout: Option<&'a [u8]>,
    /// What the run wrote to stderr, when it was kept.
    pub stderr: Option<&'a [u8]>,
    /// The run's receipt.
    pub receipt: Receipt<'a>,
    /// The captured process exit status, when known (spec §3.3).
    pub exit_status: Option<i64>,
}

/// One violation of the specification, at one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The rule, such as `R7.no_end`.
    pub rule: &'static str,
    /// The section of the specification it is in, such as `§3.3`.
    pub section: &'static str,
    /// The stream the line is on.
    pub source: Source,
    /// The line's 1-based number; `0` for a finding about the whole stream.
    pub line: usize,
    /// What is wrong, in one sentence.
    pub problem: String,
}

/// How many newline-terminated lines each stream held.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineCounts {
    /// Lines on stdout.
    pub stdout: usize,
    /// Lines on stderr.
    pub stderr: usize,
    /// Lines in the receipt.
    pub receipt: usize,
}

/// What the doctor concluded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Whether no violation was found.
    pub passed: bool,
    /// The verdict for the named claim: `CONFORMS` only when zero violations and every obligation
    /// of `claim` was checked on `inputs`.
    pub verdict: Verdict,
    /// The claim checked.
    pub claim: Claim,
    /// The inputs given to the doctor.
    pub inputs: InputsGiven,
    /// The obligations checked and skipped.
    pub obligations: Obligations,
    /// Material limitations accompanying this verdict.
    pub limitations: Vec<String>,
    /// How many violations were found.
    pub violations: usize,
    /// The lines each stream held.
    pub lines: LineCounts,
    /// The run the capture is about, when one is named.
    pub run: Option<String>,
    /// The status the run's `end` gave, when it has one that is an integer.
    pub status: Option<Number>,
    /// Lines the doctor did not validate in full: a tool's own pair, a repository pair it ships no
    /// schema for, or a line beyond this reader's limits (spec §1.5, §4.6).
    pub partial: usize,
}

/// Every violation, in the order the rules found them, and the summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The violations.
    pub findings: Vec<Finding>,
    /// The conclusion.
    pub summary: Summary,
}

/// Whether a receipt was supplied, absent at the named path, or not named.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum ReceiptState {
    #[default]
    NotNamed,
    Absent,
    Present,
}

/// The protocol lines of each stream, read.
#[derive(Debug, Default)]
struct Captured {
    stdout: Vec<Line>,
    stderr: Vec<Line>,
    receipt: Vec<Line>,
    counts: LineCounts,
    /// Stdout bytes were given.
    stdout_present: bool,
    /// Stderr bytes were given.
    stderr_present: bool,
    /// Whether the receipt was named, absent, or supplied.
    receipt_state: ReceiptState,
    /// Lines beyond this reader's limits, on any stream.
    held: usize,
}

impl Captured {
    fn read(capture: &Capture<'_>, out: &mut Findings) -> Self {
        let mut read = |source, bytes: Option<&[u8]>| {
            bytes.map_or_else(Stream::default, |b| read_stream(source, b, out))
        };
        let stdout = read(Source::Stdout, capture.stdout);
        let stderr = read(Source::Stderr, capture.stderr);
        let receipt = read(
            Source::Receipt,
            match capture.receipt {
                Receipt::Present(bytes) => Some(bytes),
                Receipt::NotNamed | Receipt::Absent => None,
            },
        );
        Self {
            counts: LineCounts {
                stdout: stdout.count,
                stderr: stderr.count,
                receipt: receipt.count,
            },
            held: stdout.held + stderr.held + receipt.held,
            stdout: stdout.lines,
            stderr: stderr.lines,
            receipt: receipt.lines,
            stdout_present: capture.stdout.is_some(),
            stderr_present: capture.stderr.is_some(),
            receipt_state: match capture.receipt {
                Receipt::NotNamed => ReceiptState::NotNamed,
                Receipt::Absent => ReceiptState::Absent,
                Receipt::Present(_) => ReceiptState::Present,
            },
        }
    }

    /// Whether the receipt's bytes were given.
    fn receipt_given(&self) -> bool {
        self.receipt_state == ReceiptState::Present
    }

    /// Whether a receipt was named and does not exist.
    fn receipt_absent(&self) -> bool {
        self.receipt_state == ReceiptState::Absent
    }

    /// Every protocol line: stdout's, then stderr's, then the receipt's.
    fn all(&self) -> impl Iterator<Item = &Line> {
        self.stdout.iter().chain(&self.stderr).chain(&self.receipt)
    }
}

/// Checks a captured run against the specification under the default `run.conformance` claim.
pub fn check(capture: &Capture<'_>) -> Report {
    check_claim(capture, Claim::RunConformance)
}

/// Checks a captured run against the specification under the named `claim`.
pub fn check_claim(capture: &Capture<'_>, claim: Claim) -> Report {
    let mut out = Findings::default();
    let c = Captured::read(capture, &mut out);
    let all: Vec<&Line> = c.all().collect();
    envelope::envelope(&all, &mut out);
    let partial = envelope::exact_pairs(&all, &mut out) + c.held;
    let receipt_only = capture.stdout.is_none()
        && capture.stderr.is_none()
        && capture.receipt != Receipt::NotNamed;
    let (run, status) = if receipt_only {
        if c.receipt_absent() {
            out.add(
                ("R5.receipt_missing", "§3.1"),
                Source::Receipt,
                0,
                "the receipt to check does not exist",
            );
            (None, None)
        } else {
            alone::receipt_alone(&c.receipt, c.counts.receipt, &mut out)
        }
    } else {
        streams(&c, &all, &mut out)
    };
    if let Some(captured_exit) = capture.exit_status
        && let Some(end_status) = status.as_ref().and_then(Number::as_i64)
        && end_status != captured_exit
    {
        let (source, line) = if let Some(end) = c.stdout.last().filter(|l| l.is("end")) {
            (Source::Stdout, end.n)
        } else if c.receipt_given() {
            (
                Source::Receipt,
                c.receipt
                    .iter()
                    .find(|l| l.is("end"))
                    .map_or(c.counts.receipt, |l| l.n),
            )
        } else {
            (Source::Stdout, c.counts.stdout)
        };
        out.add(
            ("R7.exit_status_mismatch", "§3.3"),
            source,
            line,
            alloc::format!(
                "delivered end status {end_status} disagrees with captured exit status {captured_exit}"
            ),
        );
    }
    let findings: Vec<Finding> = out
        .0
        .into_iter()
        .filter(|f| rule_in_claim(claim, f.rule))
        .collect();
    let (inputs, obligations, limitations, verdict) = claim::evaluate(&claim::VerdictContext {
        claim,
        capture,
        partial,
        has_end_status: status.as_ref().and_then(Number::as_i64).is_some(),
        findings: &findings,
    });
    Report {
        summary: Summary {
            passed: findings.is_empty(),
            verdict,
            claim,
            inputs,
            obligations,
            limitations,
            violations: findings.len(),
            lines: c.counts,
            run,
            status,
            partial,
        },
        findings,
    }
}

fn rule_in_claim(claim: Claim, rule: &str) -> bool {
    let obligation = if rule.starts_with("R1.") {
        "R1.lines"
    } else if rule.starts_with("R2.") {
        "R2.envelope"
    } else if rule.starts_with("R3.") {
        "R3.schema"
    } else if rule.starts_with("R4.") {
        "R4.bootstrap"
    } else if rule.starts_with("R5.") {
        "R5.receipt_head"
    } else if rule.starts_with("R6.") {
        "R6.one_run"
    } else if rule == "R7.exit_status_mismatch" {
        "exit_status.agrees"
    } else if rule.starts_with("R7.") {
        "R7.terminal"
    } else if rule.starts_with("R8.") {
        "R8.redacted"
    } else if rule.starts_with("R9.") {
        "R9.retention"
    } else if rule.starts_with("R10.") {
        "R10.discovery"
    } else {
        return true;
    };
    claim.requires(obligation)
}

/// R4 to R10 over the streams and the receipt beside them.
fn streams(c: &Captured, all: &[&Line], out: &mut Findings) -> (Option<String>, Option<Number>) {
    let named = start::begin(c, out);
    start::head(c, &named, out);
    copies::one_run(all, &named, out);
    let mut status = None;
    if named.boot.is_some() {
        status = terminal::bootstrapped(c, &named, out);
    }
    if named.unbootstrapped {
        status = terminal::unbootstrapped(c, &named, out);
    }
    if c.receipt_given() {
        terminal::redacted(c, &named, out);
    }
    terminal::discovery(c, status.as_ref(), out);
    (named.run, status)
}

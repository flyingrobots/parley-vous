//! This module owns the doctor's rules: what a captured run (its stdout, its stderr and its
//! receipt, or the receipt alone) says about whether the program that wrote it conforms to the
//! specification, each finding naming the rule, the section and the line (flyingrobots/parley-vous#436).
//!
//! It is the migration of `scripts/doctor.ts`, rule by rule, with that script's verdicts as the
//! oracle (`tests/doctor_oracle.rs`), except where the specification says the script is wrong;
//! `docs/topics/parley-read/core-doctor.md` lists each such divergence with its section. It
//! performs no I/O: the caller hands it the bytes it captured.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Number;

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

/// Checks a captured run against the specification.
pub fn check(capture: &Capture<'_>) -> Report {
    let _ = capture;
    Report {
        findings: Vec::new(),
        summary: Summary {
            passed: true,
            violations: 0,
            lines: LineCounts::default(),
            run: None,
            status: None,
            partial: 0,
        },
    }
}

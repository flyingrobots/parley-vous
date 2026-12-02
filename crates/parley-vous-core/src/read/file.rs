//! Reading one receipt file: lines, records and quarantine.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde_json::Value;

use super::defect::Defect;
use crate::port::{Environment, Filesystem};

/// Which kind of file a read is of, which decides how a defect is attributed (§5, §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    /// A receipt, whose name is `<run>.jsonl` (§5).
    #[default]
    Receipt,
    /// A segment of the shared history stream, which names a date and holds many runs (§8).
    History,
}

/// What a read is told besides the file.
#[derive(Debug, Clone, Default)]
pub struct ReadOptions {
    /// The directory a relative path is resolved against: the caller's stated working directory.
    /// When `None`, the environment's.
    pub cwd: Option<String>,
    /// Which kind of file it is.
    pub source: Source,
}

/// One way a record breaks the constraint of its schema (spec §1.5): an integer outside its range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// The JSON Pointer of the integer.
    pub pointer: String,
    /// What is wrong, as `/t must be <= 9007199254740991`.
    pub problem: String,
}

/// A line that is a record: an object placed in a run by `(run, seq)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// The normalised path of the file.
    pub file: String,
    /// The line's 1-based number.
    pub line: usize,
    /// The run the line names.
    pub run: String,
    /// The `seq` the line states.
    pub seq: u64,
    /// The line, verbatim.
    pub raw: String,
    /// The line as a value, numbers kept as written.
    pub value: Value,
    /// The integers of the line that break their bounds; empty when none does.
    pub violations: Vec<Violation>,
}

/// What one line is.
#[derive(Debug, Clone, PartialEq)]
pub enum LineOutcome {
    /// A record.
    Record(Box<Record>),
    /// Not a record.
    Defect(Defect),
}

/// Why a file could not be attempted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// The path could not be normalised.
    Path(super::PathError),
    /// The path is relative and the environment has no working directory to resolve it against.
    NoCurrentDir(String),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(e) => write!(f, "{e}"),
            Self::NoCurrentDir(why) => write!(f, "no working directory: {why}"),
        }
    }
}

impl core::error::Error for ReadError {}

/// Everything one receipt file held.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FileRead {
    /// The normalised path read.
    pub path: String,
    /// The run the file's name names, for a receipt.
    pub run: Option<String>,
    /// How many complete lines it held.
    pub lines: usize,
    /// The runs its records belong to, sorted.
    pub runs: Vec<String>,
    /// Its records, in file order.
    pub records: Vec<Record>,
    /// Its quarantined lines and its unterminated fragment, in file order, attributed.
    pub quarantined: Vec<Defect>,
    /// Set when the file could not be read at all; then it holds no record.
    pub unreadable: Option<Defect>,
}

impl FileRead {
    /// The runs a line of this file was held back from, by name or because it names none.
    pub fn held_back_runs(&self) -> Vec<String> {
        Vec::new()
    }

    /// The quarantined lines that count against `run`.
    pub fn defects_for_run(&self, run: &str) -> Vec<&Defect> {
        let _ = run;
        Vec::new()
    }
}

/// The outcome of one complete line.
pub fn scan_line(file: &str, n: usize, bytes: &[u8]) -> LineOutcome {
    let _ = (file, n, bytes);
    LineOutcome::Defect(Defect {
        code: super::DefectCode::Blank,
        section: "",
        file: String::new(),
        line: 0,
        problem: String::new(),
        run: None,
        seq: None,
        raw: Vec::new(),
    })
}

/// Reads one receipt file.
///
/// # Errors
///
/// [`ReadError`] when the path cannot be normalised.
pub fn read_receipt_file(
    fs: &impl Filesystem,
    env: &impl Environment,
    path: &str,
    opts: &ReadOptions,
) -> Result<FileRead, ReadError> {
    let _ = (fs, env, path, opts);
    Ok(FileRead::default())
}

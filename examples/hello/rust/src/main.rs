//! Read the TypeScript hello tool's lines with the crate's reader and write each accepted
//! line back unchanged.
//!
//! The crate's writer starts a new run, so it would stamp a new run id, time and sequence.
//! That would not be the input. This program uses the reader, then writes the record's own
//! text.

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use parley_vous::read::{LineOutcome, scan_line};

fn main() -> ExitCode {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for (index, line) in stdin.lock().lines().enumerate() {
        let Ok(line) = line else {
            return ExitCode::from(1);
        };
        if line.is_empty() {
            continue;
        }
        let n = index.saturating_add(1);
        match scan_line("stdin", n, line.as_bytes()) {
            LineOutcome::Record(record) => {
                if writeln!(stdout, "{}", record.raw).is_err() {
                    return ExitCode::from(1);
                }
            }
            LineOutcome::Defect(_) => return ExitCode::from(1),
        }
    }
    ExitCode::SUCCESS
}

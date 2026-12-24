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
    let mut reader = stdin.lock();
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    let mut buf = Vec::new();
    let mut n: usize = 0;

    loop {
        buf.clear();
        let read = match reader.read_until(b'\n', &mut buf) {
            Ok(count) => count,
            Err(err) => {
                let _ = writeln!(stderr, "hello-rust: failed to read stdin: {err}");
                return ExitCode::from(1);
            }
        };
        if read == 0 {
            break;
        }
        n = n.saturating_add(1);
        let Some(line) = buf.strip_suffix(b"\n") else {
            let _ = writeln!(stderr, "hello-rust: line {n}: unterminated line at EOF");
            return ExitCode::from(1);
        };
        match scan_line("stdin", n, line) {
            LineOutcome::Record(record) => {
                if !record.violations.is_empty() {
                    let _ = writeln!(
                        stderr,
                        "hello-rust: line {n}: {} integer violation(s)",
                        record.violations.len()
                    );
                    return ExitCode::from(1);
                }
                if let Err(err) = writeln!(stdout, "{}", record.raw) {
                    let _ = writeln!(stderr, "hello-rust: failed to write stdout: {err}");
                    return ExitCode::from(1);
                }
            }
            LineOutcome::Defect(defect) => {
                let _ = writeln!(
                    stderr,
                    "hello-rust: line {n}: {:?}: {}",
                    defect.code, defect.problem
                );
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::SUCCESS
}

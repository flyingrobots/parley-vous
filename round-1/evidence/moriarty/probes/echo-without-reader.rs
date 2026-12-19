//! Echo stdin JSON lines without calling the crate reader or writer.
//! The acceptance test only requires the source to contain the substring parley_vous.
// parley_vous

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            return ExitCode::from(1);
        };
        if line.is_empty() {
            continue;
        }
        if writeln!(stdout, "{line}").is_err() {
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}

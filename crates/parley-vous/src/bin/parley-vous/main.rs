//! `parley-vous`: read the working directory's receipts from a shell (flyingrobots/parley-vous#138).
//!
//! Every line it prints is the core's. `query` and `open` are the bridge's read, recorded under
//! this program's name and version (`ReadRequest.reader`); `--schema` and `--help` are the core's
//! discovery; a refusal is the core's `startup.failed` line. The program builds no line of its
//! own. Its arguments are checked before the bootstrap line, so a usage error is a startup failure
//! with status 3 and no receipt (spec §3.2).
#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(parley_vous::cli::run_local_user())
}

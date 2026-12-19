//! `parley-vous`: read the working directory's receipts from a shell (flyingrobots/parley-vous#138).
//!
//! Every line it prints is the core's. `query` and `open` are the bridge's read, recorded under
//! this program's name and version (`ReadRequest.reader`); `--schema` and `--help` are the core's
//! discovery of [`declaration::declaration`]; a refusal is the core's `startup.failed` line. The
//! program builds no line of its own. Its arguments are checked before the bootstrap line, so a
//! usage error is a startup failure with status 3 and no receipt (spec §3.2).
#![forbid(unsafe_code)]

mod arguments;
mod declaration;
mod doctor;
mod refusal;

use arguments::{Read, query_record};
use declaration::{COMMANDS, TOOL, VERSION, declaration};
use parley_vous::bridge::{ReadRequest, ReaderPackage, StartConfiguration};
use parley_vous::{Adapter, process_arguments};
use parley_vous_core::write::{Invocation, StartupFailure, parse_invocation};
use refusal::{SINK_FAILED, finish, refuse};
use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(status())
}

/// Does what the arguments ask and returns the exit status (spec §3.4).
fn status() -> u8 {
    // The linked core is the one this crate was built against; nothing can be written otherwise.
    let Ok(mut adapter) = Adapter::new() else {
        return SINK_FAILED;
    };
    let argv = match process_arguments() {
        Ok(argv) => argv,
        Err(error) => {
            return refuse(
                &mut adapter,
                StartupFailure::arguments_invalid(&error.to_string()),
            );
        }
    };
    // The writer's own rules choose the command and find `--schema` and `--help` (spec §4.1).
    match parse_invocation(&argv, &COMMANDS) {
        Ok(Invocation {
            discovery: None,
            command: Some(name),
            human,
            dry_run,
            rest,
        }) => command(&mut adapter, &name, &rest, (human, dry_run), argv),
        // Discovery, or no command named: the core starts the run and writes what it says.
        _ => discover(&mut adapter, argv),
    }
}

/// `query`, `open` or `doctor`. `rest` is the command's own arguments; `process_argv` is the whole invocation, which the doctor's own run records.
fn command(
    adapter: &mut Adapter,
    name: &str,
    rest: &[String],
    (human, dry_run): (bool, bool),
    process_argv: Vec<String>,
) -> u8 {
    let unsupported = if human {
        Some("--human is not available: this command prints JSON Lines only")
    } else if dry_run {
        Some("--dry-run is not available: a read records itself and has nothing to rehearse")
    } else {
        None
    };
    if let Some(message) = unsupported {
        return refuse(adapter, StartupFailure::arguments_invalid(message));
    }
    if name == "doctor" {
        return doctor::run(adapter, rest, process_argv);
    }
    let Some(read) = Read::named(name) else {
        return refuse(adapter, StartupFailure::unknown_command(&COMMANDS));
    };
    let query = match query_record(read, name, rest) {
        Ok(query) => query,
        Err(message) => return refuse(adapter, StartupFailure::arguments_invalid(&message)),
    };
    let request = ReadRequest {
        reader: Some(ReaderPackage {
            name: TOOL.to_owned(),
            version: VERSION.to_owned(),
        }),
        query,
        load: None,
        complete: None,
    };
    match adapter.read(&request) {
        Ok(answer) => finish(adapter, &answer),
        Err(_) => SINK_FAILED,
    }
}

/// A run the core starts from the arguments as given: a discovery run, which writes its lines
/// and ends, or a startup failure, which writes its one line.
fn discover(adapter: &mut Adapter, argv: Vec<String>) -> u8 {
    let config = StartConfiguration {
        argv,
        source_member_order: None,
        interactive_failure: None,
        capture_directories: None,
        argument_failure: None,
        history_sink: None,
        present_sources: None,
        captured: None,
        human_renderer: None,
        history_projection: None,
        resolved: None,
        inputs: None,
        session: None,
        inv: None,
    };
    let Ok(started) = adapter.start(&declaration(), &config) else {
        return SINK_FAILED;
    };
    // Only discovery or a failure reach here, and neither leaves a run open; should one be, it is
    // given up rather than left without an `end` that says so.
    if let Some(handle) = started.run.and_then(|run| u32::try_from(run).ok()) {
        let _ = adapter.abort(handle);
    }
    // The bridge keeps a startup failure's status and says apart when stderr refused its line:
    // protocol output that failed outranks it (spec §3.4).
    if started.stderr_refused == Some(true) {
        return SINK_FAILED;
    }
    started
        .status
        .and_then(|status| u8::try_from(status).ok())
        .unwrap_or(SINK_FAILED)
}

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
mod human;
mod refusal;

use arguments::{Read, query_record};
use declaration::{COMMANDS, TOOL, VERSION, declaration};
use human::{HumanStreams, render_opened};
use parley_vous::bridge::{
    AuthoritySelectionInput, AuthoritySelectionKind, Host, HostAuthorityInput, HostAuthorityKind,
    ReadAnswer, ReadAuthority, ReadRequest, ReaderPackage, SourceSelectionInput,
    StartConfiguration,
};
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
                false,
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
    if dry_run {
        return refuse(
            adapter,
            human,
            StartupFailure::arguments_invalid(
                "--dry-run is not available: a read records itself and has nothing to rehearse",
            ),
        );
    }
    if name == "doctor" {
        return doctor::run(adapter, human, rest, process_argv);
    }
    let Some(read) = Read::named(name) else {
        return refuse(adapter, human, StartupFailure::unknown_command(&COMMANDS));
    };
    let query = match query_record(read, name, rest) {
        Ok(query) => query,
        Err(message) => {
            return refuse(adapter, human, StartupFailure::arguments_invalid(&message));
        }
    };
    let request = ReadRequest {
        reader: Some(ReaderPackage {
            name: TOOL.to_owned(),
            version: VERSION.to_owned(),
        }),
        query,
        load: None,
        complete: None,
        authority: Some(local_read_authority()),
    };
    let Some(answer) = read_with_mode(adapter, &request, human) else {
        return SINK_FAILED;
    };
    let status = finish(adapter, &answer, human);
    if human
        && read == Read::Open
        && let Some(opened) = answer.opened.as_deref()
    {
        let (_, host) = adapter.wire();
        if render_opened(host.streams, opened).is_err() {
            return SINK_FAILED;
        }
    }
    status
}

/// Builds the CLI read authority from the OS-verified local-user host check (RFC 0001 C4, U2, V1, W1).
/// Never fabricates an established host context when verification fails.
fn local_read_authority() -> ReadAuthority {
    let host_ctx = parley_vous::establish_local_user_context();
    let (host, sources) = match &host_ctx {
        parley_vous::HostAuthorityContext::Established(ctx) => {
            let cfg = ctx.config();
            (
                HostAuthorityInput {
                    kind: HostAuthorityKind::Established,
                    sources: (!cfg.sources().is_empty()).then(|| cfg.sources().to_vec()),
                    allow_env_vars: (!cfg.allow_env_vars().is_empty())
                        .then(|| cfg.allow_env_vars().to_vec()),
                    allow_builtin_discovery: Some(cfg.allow_builtin_discovery()),
                    reason: None,
                },
                SourceSelectionInput {
                    explicit_sources: (!cfg.sources().is_empty()).then(|| cfg.sources().to_vec()),
                    env_var: None,
                    builtin_discovery: Some(cfg.allow_builtin_discovery()),
                },
            )
        }
        parley_vous::HostAuthorityContext::NotEstablished(reason) => (
            HostAuthorityInput {
                kind: HostAuthorityKind::NotEstablished,
                sources: None,
                allow_env_vars: None,
                allow_builtin_discovery: None,
                reason: Some(reason.code().to_owned()),
            },
            SourceSelectionInput {
                explicit_sources: None,
                env_var: None,
                builtin_discovery: Some(false),
            },
        ),
    };
    ReadAuthority {
        selection: AuthoritySelectionInput {
            kind: AuthoritySelectionKind::Named,
            id: Some("local-user".to_owned()),
            version: Some("1.0.0".to_owned()),
        },
        host,
        sources,
    }
}

/// Runs the bridge's read, wrapping the process streams in [`HumanStreams`] when `--human` /
/// `--humanize` was requested. Receipts always remain canonical JSON Lines.
fn read_with_mode(adapter: &mut Adapter, request: &ReadRequest, human: bool) -> Option<ReadAnswer> {
    if !human {
        return adapter.read(request).ok();
    }
    let payload = serde_json::to_vec(request).ok()?;
    let (bridge, host) = adapter.wire();
    let mut human_streams = HumanStreams::new(host.streams);
    let mut human_host = Host {
        fs: host.fs,
        env: host.env,
        clock: host.clock,
        randomness: host.randomness,
        streams: &mut human_streams,
    };
    let bytes = bridge.read_with_callbacks(&mut human_host, &payload);
    serde_json::from_slice(&bytes).ok()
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
        hostname: None,
        pid: Some(i64::from(std::process::id())),
        instance: None,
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

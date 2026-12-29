//! Internal implementation of the `parley-vous` shell command (`query`, `open`, `doctor`).
//!
//! The `parley-vous` binary enters exclusively through [`run_local_user`], which establishes host
//! authority via [`crate::establish_local_user_context`] without consulting environment variables,
//! working directories, or command-line flags (RFC 0001 C4, U2, V1, W1).

mod arguments;
mod declaration;
mod doctor;
mod human;
mod refusal;

use crate::bridge::{
    AuthoritySelectionInput, AuthoritySelectionKind, Host, HostAuthorityInput, HostAuthorityKind,
    ReadAnswer, ReadAuthority, ReadRequest, ReaderPackage, SourceSelectionInput,
    StartConfiguration,
};
use crate::port::Streams;
use crate::{
    Adapter, HostAuthorityContext, NativeStreams, establish_local_user_context, process_arguments,
};
use arguments::{Read, query_record};
use declaration::{COMMANDS, TOOL, VERSION, declaration};
use human::{HumanStreams, render_opened};
use parley_vous_core::write::{Invocation, StartupFailure, parse_invocation};
use refusal::{SINK_FAILED, finish_with_streams, refuse_with_streams};

/// Runs the `parley-vous` command using the OS-verified local-user host authority check.
///
/// This is the sole entry point used by the `parley-vous` binary.
pub fn run_local_user() -> u8 {
    let mut streams = NativeStreams;
    run_with_authority_and_streams(&local_user_authority(), &mut streams)
}

/// Builds a [`ReadAuthority`] for `local-user@1.0.0` from [`establish_local_user_context`].
/// Never fabricates an established host context when verification fails.
pub fn local_user_authority() -> ReadAuthority {
    authority_from_host_context(&establish_local_user_context())
}

/// Converts an evaluated [`HostAuthorityContext`] into a bridge [`ReadAuthority`].
pub fn authority_from_host_context(host_ctx: &HostAuthorityContext) -> ReadAuthority {
    let (host, sources) = match host_ctx {
        HostAuthorityContext::Established(ctx) => {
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
        HostAuthorityContext::NotEstablished(reason) => (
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

/// Runs the `parley-vous` command with a caller-supplied [`ReadAuthority`] and stream sink.
pub fn run_with_authority_and_streams<S: Streams>(
    authority: &ReadAuthority,
    streams: &mut S,
) -> u8 {
    let Ok(mut adapter) = Adapter::new() else {
        return SINK_FAILED;
    };
    let argv = match process_arguments() {
        Ok(argv) => argv,
        Err(error) => {
            return refuse_with_streams(
                &mut adapter,
                streams,
                false,
                StartupFailure::arguments_invalid(&error.to_string()),
            );
        }
    };
    run_parsed(&mut adapter, streams, argv, authority)
}

/// Runs the `parley-vous` command with explicit `argv`, [`ReadAuthority`], and stream sink,
/// returning the exit status (spec §3.4). Intended for integration tests that inject an
/// established host authority in an isolated subprocess.
pub fn run_argv_with_authority_and_streams<S: Streams>(
    argv: Vec<String>,
    authority: &ReadAuthority,
    streams: &mut S,
) -> u8 {
    let Ok(mut adapter) = Adapter::new() else {
        return SINK_FAILED;
    };
    run_parsed(&mut adapter, streams, argv, authority)
}

fn run_parsed<S: Streams>(
    adapter: &mut Adapter,
    streams: &mut S,
    argv: Vec<String>,
    authority: &ReadAuthority,
) -> u8 {
    match parse_invocation(&argv, &COMMANDS) {
        Ok(Invocation {
            discovery: None,
            command: Some(name),
            human,
            dry_run,
            rest,
        }) => command(
            adapter,
            streams,
            &name,
            &rest,
            (human, dry_run),
            argv,
            authority,
        ),
        _ => discover(adapter, streams, argv),
    }
}

fn command<S: Streams>(
    adapter: &mut Adapter,
    streams: &mut S,
    name: &str,
    rest: &[String],
    (human, dry_run): (bool, bool),
    process_argv: Vec<String>,
    authority: &ReadAuthority,
) -> u8 {
    if dry_run {
        return refuse_with_streams(
            adapter,
            streams,
            human,
            StartupFailure::arguments_invalid(
                "--dry-run is not available: a read records itself and has nothing to rehearse",
            ),
        );
    }
    if name == "doctor" {
        return doctor::run(adapter, streams, human, rest, process_argv);
    }
    let Some(read) = Read::named(name) else {
        return refuse_with_streams(
            adapter,
            streams,
            human,
            StartupFailure::unknown_command(&COMMANDS),
        );
    };
    let query = match query_record(read, name, rest, &authority.selection) {
        Ok(query) => query,
        Err(message) => {
            return refuse_with_streams(
                adapter,
                streams,
                human,
                StartupFailure::arguments_invalid(&message),
            );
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
        authority: Some(authority.clone()),
    };
    let Some(answer) = read_with_mode(adapter, streams, &request, human) else {
        return SINK_FAILED;
    };
    let status = finish_with_streams(adapter, streams, &answer, human);
    if human
        && read == Read::Open
        && let Some(opened) = answer.opened.as_deref()
        && render_opened(streams, opened).is_err()
    {
        return SINK_FAILED;
    }
    status
}

/// Runs the bridge's read, wrapping `streams` in [`HumanStreams`] when `--human` / `--humanize`
/// was requested. Receipts always remain canonical JSON Lines.
fn read_with_mode<S: Streams>(
    adapter: &mut Adapter,
    streams: &mut S,
    request: &ReadRequest,
    human: bool,
) -> Option<ReadAnswer> {
    let payload = serde_json::to_vec(request).ok()?;
    let (bridge, host) = adapter.wire();
    let bytes = if human {
        let mut human_streams = HumanStreams::new(streams);
        let mut human_host = Host {
            fs: host.fs,
            env: host.env,
            clock: host.clock,
            randomness: host.randomness,
            streams: &mut human_streams,
        };
        bridge.read_with_callbacks(&mut human_host, &payload)
    } else {
        let mut read_host = Host {
            fs: host.fs,
            env: host.env,
            clock: host.clock,
            randomness: host.randomness,
            streams,
        };
        bridge.read_with_callbacks(&mut read_host, &payload)
    };
    serde_json::from_slice(&bytes).ok()
}

/// A run the core starts from the arguments as given: a discovery run, which writes its lines
/// and ends, or a startup failure, which writes its one line.
fn discover<S: Streams>(adapter: &mut Adapter, streams: &mut S, argv: Vec<String>) -> u8 {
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
    let (Ok(tool_bytes), Ok(config_bytes)) = (
        serde_json::to_vec(&declaration()),
        serde_json::to_vec(&config),
    ) else {
        return SINK_FAILED;
    };
    let started: crate::bridge::StartOutcome = {
        let (bridge, host) = adapter.wire();
        let mut start_host = Host {
            fs: host.fs,
            env: host.env,
            clock: host.clock,
            randomness: host.randomness,
            streams,
        };
        let bytes = bridge.start(&mut start_host, &tool_bytes, &config_bytes);
        let Ok(outcome) = serde_json::from_slice(&bytes) else {
            return SINK_FAILED;
        };
        outcome
    };
    if let Some(handle) = started.run.and_then(|run| u32::try_from(run).ok()) {
        let _ = adapter.abort(handle);
    }
    if started.stderr_refused == Some(true) {
        return SINK_FAILED;
    }
    started
        .status
        .and_then(|status| u8::try_from(status).ok())
        .unwrap_or(SINK_FAILED)
}

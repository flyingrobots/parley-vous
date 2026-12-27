//! The exit status of a read, and the core's startup failure for arguments it cannot take.

use crate::arguments::flag_of;
use crate::declaration::{TOOL, VERSION};
use crate::human::HumanStreams;
use parley_vous::Adapter;
use parley_vous::bridge::{Outcome, PAYLOAD_INVALID, ReadAnswer, ReadPlanRefusal};
use parley_vous::port::Streams;
use parley_vous::read::OVER_BUDGET;
use parley_vous_core::write::{
    STARTUP_FAILED_STATUS, SecretSet, StartConfig, StartError, StartFailed, StartupCode,
    StartupFailure, reserve_run,
};

/// Protocol output could not be written, or the protocol has nothing to say (spec §3.4).
pub(crate) const SINK_FAILED: u8 = 4;

/// Writes the core's one `startup.failed` line for `failure` and returns its status, 3: the
/// run is given up before its bootstrap line, with no receipt (spec §3.2,
/// `write::StartConfig::early_failure`).
pub(crate) fn refuse(adapter: &mut Adapter, human: bool, failure: StartupFailure) -> u8 {
    let (_, host) = adapter.wire();
    let config = StartConfig {
        tool: TOOL,
        version: VERSION,
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::default(),
        early_failure: Some(failure.clone()),
    };
    if human {
        let mut streams = HumanStreams::new(host.streams);
        refuse_to(
            host.fs,
            host.env,
            host.clock,
            host.randomness,
            &mut streams,
            &config,
            failure,
        )
    } else {
        refuse_to(
            host.fs,
            host.env,
            host.clock,
            host.randomness,
            host.streams,
            &config,
            failure,
        )
    }
}

fn refuse_to<S: Streams>(
    fs: &mut parley_vous::NativeFilesystem,
    env: &parley_vous::NativeEnvironment,
    clock: &mut parley_vous::NativeClock,
    randomness: &mut parley_vous::NativeRandomness,
    streams: &mut S,
    config: &StartConfig<'_>,
    failure: StartupFailure,
) -> u8 {
    match reserve_run(fs, env, clock, randomness, streams, config) {
        Err(StartError::Failed(failed)) => said(&failed),
        // The clock gave a time no line can hold: nothing could be written.
        Err(StartError::Refused { .. }) => SINK_FAILED,
        // An early failure is always reported before a receipt exists; were one reserved, it is
        // given back by the same rule.
        Ok(reserved) => said(&reserved.abandon(fs, clock, streams, config, failure)),
    }
}

/// A startup failure's status, unless its line could not reach stderr: protocol output that
/// failed outranks the failure it would have reported (spec §3.4).
fn said(failed: &StartFailed) -> u8 {
    if failed.stderr_failure.is_some() {
        SINK_FAILED
    } else {
        failed.status
    }
}

/// What the read's outcome says of the arguments, when it refused them: its code, and the flags
/// that state what it refused. Nothing was written for it (the bridge's `read`, its outcomes).
fn refused(outcome: &Outcome) -> Option<String> {
    let code = outcome.code.as_str();
    let refusal = (code.starts_with("query.") && code != OVER_BUDGET)
        || code.starts_with("open.")
        || code == PAYLOAD_INVALID;
    if !refusal {
        return None;
    }
    let mut flags: Vec<&str> = outcome
        .pointers
        .iter()
        .flatten()
        .map(|pointer| flag_of(pointer))
        .collect();
    flags.dedup();
    let flags = if flags.is_empty() {
        String::from("the arguments")
    } else {
        flags.join("; ")
    };
    Some(format!("the read refused them as {code}: see {flags}"))
}

/// Builds a `startup.failed` line from the core's structured refusals without inventing wording.
fn core_refusal(refusals: &[ReadPlanRefusal]) -> StartupFailure {
    let problem = refusals
        .iter()
        .map(|r| format!("{}: {}", r.code, r.problem))
        .collect::<Vec<_>>()
        .join("; ");
    let mut remedies: Vec<&str> = Vec::new();
    for r in refusals {
        if !r.remedy.is_empty() && !remedies.contains(&r.remedy.as_str()) {
            remedies.push(r.remedy.as_str());
        }
    }
    StartupFailure {
        code: StartupCode::QueryRefused,
        problem,
        remedy: remedies.join("; "),
    }
}

/// The exit status a read ended with, once the core wrote what it writes. A question the core
/// refused is a usage error found before the bootstrap line, and carries the core's own diagnostic
/// in a `startup.failed` line (`startup.query_refused`). A read whose own run could not start has
/// had its `startup.failed` line written by the core. Any other read without a status wrote no
/// `end` (spec §3.4: 4).
pub(crate) fn finish(adapter: &mut Adapter, answer: &ReadAnswer, human: bool) -> u8 {
    if let Some(refusals) = answer.refusals.as_deref()
        && !refusals.is_empty()
    {
        return refuse(adapter, human, core_refusal(refusals));
    }
    if let Some(message) = refused(&answer.outcome) {
        let failure = if answer.outcome.code == PAYLOAD_INVALID {
            StartupFailure::arguments_invalid(&message)
        } else {
            StartupFailure {
                code: StartupCode::QueryRefused,
                problem: message,
                remedy: String::from("fix the arguments; see the command's --help"),
            }
        };
        return refuse(adapter, human, failure);
    }
    match answer.status {
        Some(status) => u8::try_from(status).unwrap_or(SINK_FAILED),
        None if answer.outcome.code.starts_with("startup.") => STARTUP_FAILED_STATUS,
        None => SINK_FAILED,
    }
}

//! `doctor`: read the capture files the arguments name, ask the core for the verdict, and emit
//! the records the core built. The command builds no line of its own.

use std::fs;
use std::io;

use crate::Adapter;
use crate::bridge::{
    EmitOutcome, EmitRequest, EndOutcome, Host, Route, StartConfiguration, StartOutcome,
};
use crate::port::Streams;
use parley_vous_core::doctor::{self, Capture, Claim, Receipt, Verdict};
use parley_vous_core::write::StartupFailure;

use super::declaration::{TOOL, declaration};
use super::refusal::{SINK_FAILED, refuse_with_streams};

/// The flags `doctor` takes, each once, each followed by a value.
const FLAGS: [&str; 5] = [
    "--stdout",
    "--stderr",
    "--receipt",
    "--claim",
    "--exit-status",
];

/// Checks the capture the arguments name and returns the exit status: 0 when the named claim
/// `CONFORMS` (zero violations and every obligation checked on the inputs given), 1 when it is
/// `PARTIAL` or `NON_CONFORMING`, 3 for arguments the command cannot take, 4 when a sink failed.
pub(crate) fn run<S: Streams>(
    adapter: &mut Adapter,
    streams: &mut S,
    human: bool,
    rest: &[String],
    process_argv: Vec<String>,
) -> u8 {
    let files = match read_capture(rest) {
        Ok(files) => files,
        Err(message) => {
            return refuse_with_streams(
                adapter,
                streams,
                human,
                StartupFailure::arguments_invalid(&message),
            );
        }
    };
    let receipt = match files.receipt.as_deref() {
        None if files.receipt_named => Receipt::Absent,
        None => Receipt::NotNamed,
        Some(bytes) => Receipt::Present(bytes),
    };
    let report = doctor::check_claim(
        &Capture {
            stdout: files.stdout.as_deref(),
            stderr: files.stderr.as_deref(),
            receipt,
            exit_status: files.exit_status,
        },
        files.claim,
    );
    let Some(records) = doctor::records(&report) else {
        return refuse_with_streams(
            adapter,
            streams,
            human,
            StartupFailure::arguments_invalid(
                "a count or a line number is past the largest integer a line may state",
            ),
        );
    };
    let status = u8::from(report.summary.verdict != Verdict::Conforms);
    let config = StartConfiguration {
        argv: process_argv,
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
    let Some(started) = start_with_streams(adapter, streams, &config) else {
        return SINK_FAILED;
    };
    let Some(handle) = started.run.and_then(|run| u32::try_from(run).ok()) else {
        if started.stderr_refused == Some(true) {
            return SINK_FAILED;
        }
        return started
            .status
            .and_then(|status| u8::try_from(status).ok())
            .unwrap_or(SINK_FAILED);
    };
    for record in records {
        let request = EmitRequest {
            record,
            receipt_extra: None,
            route: Route::Stdout,
        };
        match emit_with_streams(adapter, streams, handle, &request) {
            Some(outcome) if outcome.outcome.code == "write.written" => {}
            _ => {
                let _ = end_with_streams(adapter, streams, handle, SINK_FAILED);
                let _ = adapter.close(handle);
                return SINK_FAILED;
            }
        }
    }
    match end_with_streams(adapter, streams, handle, status) {
        Some(ended) => {
            let code = ended
                .status
                .and_then(|status| u8::try_from(status).ok())
                .unwrap_or(SINK_FAILED);
            let _ = adapter.close(handle);
            code
        }
        None => SINK_FAILED,
    }
}

fn start_with_streams<S: Streams>(
    adapter: &mut Adapter,
    streams: &mut S,
    config: &StartConfiguration,
) -> Option<StartOutcome> {
    let tool_bytes = serde_json::to_vec(&declaration()).ok()?;
    let config_bytes = serde_json::to_vec(config).ok()?;
    let (bridge, host) = adapter.wire();
    let mut start_host = Host {
        fs: host.fs,
        env: host.env,
        clock: host.clock,
        randomness: host.randomness,
        streams,
    };
    let bytes = bridge.start(&mut start_host, &tool_bytes, &config_bytes);
    serde_json::from_slice(&bytes).ok()
}

fn emit_with_streams<S: Streams>(
    adapter: &mut Adapter,
    streams: &mut S,
    handle: u32,
    request: &EmitRequest,
) -> Option<EmitOutcome> {
    let payload = serde_json::to_vec(request).ok()?;
    let (bridge, host) = adapter.wire();
    let mut emit_host = Host {
        fs: host.fs,
        env: host.env,
        clock: host.clock,
        randomness: host.randomness,
        streams,
    };
    let bytes = bridge.emit(&mut emit_host, handle, &payload);
    serde_json::from_slice(&bytes).ok()
}

fn end_with_streams<S: Streams>(
    adapter: &mut Adapter,
    streams: &mut S,
    handle: u32,
    status: u8,
) -> Option<EndOutcome> {
    let (bridge, host) = adapter.wire();
    let mut end_host = Host {
        fs: host.fs,
        env: host.env,
        clock: host.clock,
        randomness: host.randomness,
        streams,
    };
    let bytes = bridge.end(&mut end_host, handle, status);
    serde_json::from_slice(&bytes).ok()
}

struct Named {
    stdout: Option<String>,
    stderr: Option<String>,
    receipt: Option<String>,
    claim: Option<String>,
    exit_status: Option<String>,
}

fn named(args: &[String]) -> Result<Named, String> {
    let mut named = Named {
        stdout: None,
        stderr: None,
        receipt: None,
        claim: None,
        exit_status: None,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if !FLAGS.contains(&arg.as_str()) {
            return Err(format!("doctor has no flag {arg}"));
        }
        let Some(value) = args.next() else {
            return Err(format!("{arg} needs a value"));
        };
        let slot = match arg.as_str() {
            "--stdout" => &mut named.stdout,
            "--stderr" => &mut named.stderr,
            "--receipt" => &mut named.receipt,
            "--claim" => &mut named.claim,
            _ => &mut named.exit_status,
        };
        if slot.is_some() {
            return Err(format!("{arg} is given twice"));
        }
        *slot = Some(value.clone());
    }
    if named.stdout.is_none() && named.stderr.is_none() && named.receipt.is_none() {
        return Err(format!(
            "{TOOL} doctor needs --stdout FILE, --stderr FILE or --receipt FILE"
        ));
    }
    Ok(named)
}

/// The capture files and options the arguments name. `receipt_named` distinguishes a receipt path
/// that was given and is not there, which the doctor reports, from no receipt path at all.
struct CaptureFiles {
    stdout: Option<Vec<u8>>,
    stderr: Option<Vec<u8>>,
    receipt: Option<Vec<u8>>,
    receipt_named: bool,
    claim: Claim,
    exit_status: Option<i64>,
}

fn read_capture(rest: &[String]) -> Result<CaptureFiles, String> {
    let named = named(rest)?;
    let claim = match named.claim.as_deref() {
        None => Claim::RunConformance,
        Some(name) => Claim::parse(name).ok_or_else(|| {
            format!(
                "--claim {name} is not known; expected one of {}",
                Claim::ALL
                    .iter()
                    .map(|c| c.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?,
    };
    let exit_status = match named.exit_status.as_deref() {
        None => None,
        Some(text) => Some(
            text.parse::<i64>()
                .ok()
                .filter(|v| (-2_147_483_648..=9_007_199_254_740_991).contains(v))
                .ok_or_else(|| {
                    format!(
                        "--exit-status {text} is not an integer in -2147483648..=9007199254740991"
                    )
                })?,
        ),
    };
    let stdout = read_named(named.stdout.as_deref(), "--stdout")?;
    let stderr = read_named(named.stderr.as_deref(), "--stderr")?;
    let receipt_named = named.receipt.is_some();
    let receipt = match named.receipt.as_deref() {
        None => None,
        Some(path) => match fs::read(path) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(format!("--receipt {path} could not be read: {error}")),
        },
    };
    Ok(CaptureFiles {
        stdout,
        stderr,
        receipt,
        receipt_named,
        claim,
        exit_status,
    })
}

fn read_named(path: Option<&str>, flag: &str) -> Result<Option<Vec<u8>>, String> {
    let Some(path) = path else {
        return Ok(None);
    };
    fs::read(path)
        .map(Some)
        .map_err(|error| format!("{flag} {path} could not be read: {error}"))
}

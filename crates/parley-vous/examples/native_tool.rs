//! A Rust tool using the native writer, or the reader when invoked with `query`.
use parley_vous::bridge::{EmitRequest, ReadRequest, StartConfiguration, ToolDeclaration};
use parley_vous::messages::from_line;
use parley_vous::{Adapter, AdapterError, process_arguments};
use std::error::Error;
use std::process::ExitCode;

fn run_query(adapter: &mut Adapter) -> Result<ExitCode, Box<dyn Error>> {
    let request = ReadRequest {
        reader: None,
        query: from_line(
            r#"{"event":"query","asker":{"tool":"sample"},"view":"what-ran","window":{"axis":"writer_t","from":0,"to":9007199254740991},"_schema":{"id":"parley-vous.query","version":"2.0.0"}}"#,
        )?,
        load: None,
        complete: None,
        authority: Some(parley_vous::cli::local_user_authority()),
    };
    let answer = adapter.read(&request)?;
    if let Some(status) = answer.status {
        return Ok(ExitCode::from(u8::try_from(status)?));
    }
    if let Some(refusal) = answer.refusals.as_deref().and_then(|list| list.first()) {
        eprintln!("{}: {} ({})", refusal.code, refusal.problem, refusal.remedy);
    } else {
        eprintln!("query refused: {}", answer.outcome.code);
    }
    Ok(ExitCode::from(3))
}

fn run_count(adapter: &mut Adapter, argv: Vec<String>) -> Result<ExitCode, Box<dyn Error>> {
    let tool: ToolDeclaration = from_line(
        r#"{"tool":"sample","version":"1.0.0","commands":[{"name":"count","intent":"count one value","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":[],"emits":[{"id":"sample.result","version":"1.0.0","schema":{"type":"object"}}]}]}"#,
    )?;
    let config = StartConfiguration {
        source_member_order: None,
        argument_failure: None,
        present_sources: None,
        captured: None,
        capture_directories: None,
        interactive_failure: None,
        human_renderer: None,
        history_sink: None,
        history_projection: None,
        argv,
        resolved: None,
        inputs: None,
        session: None,
        inv: None,
        hostname: None,
        pid: Some(i64::from(std::process::id())),
        instance: None,
    };
    let result: EmitRequest = from_line(
        r#"{"record":{"event":"result","value":9007199254740993,"_schema":{"id":"sample.result","version":"1.0.0"}},"route":"stdout"}"#,
    )?;
    let warning: EmitRequest = from_line(
        r#"{"record":{"event":"warning","code":"sample.notice","problem":"example diagnostic","_schema":{"id":"parley-vous.warning","version":"1.0.0"}},"route":"stderr"}"#,
    )?;
    let handled = adapter.run(&tool, &config, |api, run| -> Result<u8, AdapterError> {
        for message in [&result, &warning] {
            if api.emit(run, message)?.outcome.code != parley_vous::bridge::RECORD_WRITTEN {
                return Ok(1);
            }
        }
        Ok(0)
    })?;
    let status = handled
        .end
        .and_then(|end| end.status)
        .or(handled.start.status);
    Ok(ExitCode::from(u8::try_from(
        status.ok_or("run remains open")?,
    )?))
}

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let argv = process_arguments().map_err(|error| error.to_string())?;
    let mut adapter = Adapter::new().map_err(|error| error.to_string())?;
    if argv.first().is_some_and(|arg| arg == "query") {
        run_query(&mut adapter)
    } else {
        run_count(&mut adapter, argv)
    }
}

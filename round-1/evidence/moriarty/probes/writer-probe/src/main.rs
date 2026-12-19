//! Start a new crate-writer run and emit one hello.greeting result.
//! Compare the written stdout lines with a captured TypeScript hello stream.
use parley_vous::bridge::{EmitRequest, StartConfiguration, ToolDeclaration};
use parley_vous::messages::from_line;
use parley_vous::{Adapter, AdapterError};
use std::env;
use std::error::Error;
use std::fs;
use std::process::ExitCode;

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let input_path = env::args().nth(1).expect("usage: writer-probe HELLO.jsonl");
    let original = fs::read_to_string(&input_path)?;
    let mut adapter = Adapter::new().map_err(|error| error.to_string())?;
    let tool: ToolDeclaration = from_line(
        r#"{"tool":"hello-rust-writer-probe","version":"0.0.0","commands":[{"name":"greet","intent":"emit one greeting","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":[],"emits":[{"id":"hello.greeting","version":"1.0.0","schema":{"type":"object"}}]}]}"#,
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
        argv: vec!["hello-rust-writer-probe".into(), "greet".into()],
        resolved: None,
        inputs: None,
        session: None,
        inv: None,
    };
    let result: EmitRequest = from_line(
        r#"{"record":{"event":"result","greeting":"hello, world","target":"world","_schema":{"id":"hello.greeting","version":"1.0.0"}},"route":"stdout"}"#,
    )?;
    let handled = adapter.run(&tool, &config, |api, run| -> Result<u8, AdapterError> {
        if api.emit(run, &result)?.outcome.code != parley_vous::bridge::RECORD_WRITTEN {
            return Ok(1);
        }
        Ok(0)
    })?;
    let status = handled
        .end
        .and_then(|end| end.status)
        .or(handled.start.status)
        .unwrap_or(1);
    eprintln!("writer_status={status}");
    eprintln!("original_bytes={}", original.len());
    Ok(ExitCode::from(u8::try_from(status).unwrap_or(1)))
}

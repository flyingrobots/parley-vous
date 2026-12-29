//! Public entry points and port contracts of the native Rust adapter.
#![cfg(unix)]

use parley_vous::bridge::{EmitRequest, Route};
use parley_vous::port::{Clock, Environment, Randomness};
use parley_vous::{Adapter, NativeClock, NativeEnvironment, NativeRandomness};
use std::error::Error;

#[test]
fn native_ports_observe_the_process() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        NativeEnvironment.current_dir()?,
        std::env::current_dir()?.to_str().ok_or("cwd")?
    );
    assert_eq!(NativeEnvironment.var("PATH")?, std::env::var("PATH").ok());
    assert!(NativeEnvironment.var("bad\0name").is_err());
    let mut clock = NativeClock::default();
    assert!(clock.wall().get() > 0);
    assert!(clock.monotonic().get() <= clock.monotonic().get());
    let (mut first, mut second) = ([0; 32], [0; 32]);
    NativeRandomness.fill(&mut first);
    NativeRandomness.fill(&mut second);
    assert_ne!(first, second);
    Ok(())
}

#[test]
fn native_home_is_absolute_or_absent() -> Result<(), Box<dyn Error>> {
    use parley_vous::port::EnvErrorKind;
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::process::Command;

    const CASE: &str = "PARLEY_TEST_NATIVE_HOME_CASE";
    if let Ok(case) = std::env::var(CASE) {
        let home = NativeEnvironment.home_dir();
        match case.as_str() {
            "absolute" => assert_eq!(home?.as_deref(), Some("/example/home")),
            "relative" => assert_eq!(home?, None),
            "absolute-nonunicode" | "relative-nonunicode" => {
                assert_eq!(home.unwrap_err().kind(), EnvErrorKind::NotUnicode);
            }
            _ => panic!("unexpected child case"),
        }
        return Ok(());
    }

    for (case, home) in [
        ("absolute", b"/example/home".as_slice()),
        ("absolute-nonunicode", b"/bad-\xff"),
        ("relative-nonunicode", b"bad-\xff"),
        ("relative", b"relative-home"),
    ] {
        let output = Command::new(std::env::current_exe()?)
            .args(["--exact", "native_home_is_absolute_or_absent"])
            .env(CASE, case)
            .env("HOME", OsStr::from_bytes(home))
            .output()?;
        let report = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && report.contains("1 passed"),
            "{case}: {report}"
        );
    }
    Ok(())
}

#[test]
fn typed_operations_return_core_refusals() -> Result<(), Box<dyn Error>> {
    let mut adapter = Adapter::new()?;
    let identity = Adapter::identity()?;
    assert_eq!(identity.core, env!("CARGO_PKG_VERSION"));
    let request = EmitRequest {
        record: serde_json::Map::new(),
        receipt_extra: None,
        route: Route::Receipt,
    };
    assert_eq!(
        adapter.emit(0, &request)?.outcome.code,
        "bridge.unknown_handle"
    );
    assert_eq!(adapter.end(0, 0)?.outcome.code, "bridge.unknown_handle");
    assert_eq!(adapter.abort(0)?.outcome.code, "bridge.unknown_handle");
    assert_eq!(adapter.close(0)?.outcome.code, "bridge.unknown_handle");
    Ok(())
}

#[test]
fn reader_refusals_and_original_payload_bytes_reach_the_core() -> Result<(), Box<dyn Error>> {
    use parley_vous::read::{
        AuthoritySelection, HostAuthorityState, HostPolicyConfig, OpenOutcome, OpenRequest,
        QueryOptions, QueryOutcome, QueryRequest, SourceSelection,
    };
    let mut adapter = Adapter::new()?;
    let options = QueryOptions::default();
    let selection = AuthoritySelection::local_user();
    let host_state = HostAuthorityState::Established(HostPolicyConfig {
        allow_builtin_discovery: true,
        ..HostPolicyConfig::default()
    });
    let sources = SourceSelection::builtin_discovery();
    assert!(matches!(
        adapter.open(
            &OpenRequest::default(),
            &options,
            &selection,
            &host_state,
            &sources,
        )?,
        Ok(OpenOutcome::Refused(_))
    ));
    assert!(matches!(
        adapter.query(
            &QueryRequest::default(),
            &options,
            &selection,
            &host_state,
            &sources,
        )?,
        Ok(QueryOutcome::Refused(_))
    ));
    let (bridge, mut host) = adapter.wire();
    let reply = bridge.start(&mut host, br#"{"tool":"a","tool":"b"}"#, b"{}");
    assert_eq!(
        reply,
        br#"{"outcome":{"code":"bridge.payload_unreadable"}}"#
    );
    Ok(())
}

#[test]
fn input_operation_reports_a_typed_core_outcome() -> Result<(), Box<dyn Error>> {
    let mut adapter = Adapter::new()?;
    let request = parley_vous::messages::from_line(r#"{"action":"finalise"}"#)?;
    let outcome = adapter.input(0, &request)?;
    assert_eq!(outcome.outcome.code, "bridge.unknown_handle");
    Ok(())
}

#[test]
fn adapter_read_records_query_with_explicit_authority() -> Result<(), Box<dyn Error>> {
    use parley_vous::bridge::{
        AuthoritySelectionInput, AuthoritySelectionKind, HostAuthorityInput, HostAuthorityKind,
        ReadAuthority, ReadRequest, SourceSelectionInput, StartConfiguration, ToolDeclaration,
    };
    use std::process::Command;

    const CASE: &str = "PARLEY_TEST_NATIVE_READ_CHILD";
    if let Ok(dir) = std::env::var(CASE) {
        let mut adapter = Adapter::new()?;
        let tool: ToolDeclaration = parley_vous::messages::from_line(
            r#"{"tool":"sample","version":"1.0.0","commands":[{"name":"count","intent":"count","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":[],"emits":[]}]}"#,
        )?;
        let config: StartConfiguration = parley_vous::messages::from_line(r#"{"argv":["count"]}"#)?;
        let handled = adapter.run(&tool, &config, |_api, _run| Ok(0))?;
        assert_eq!(handled.end.and_then(|e| e.status), Some(0));

        let receipts_dir = format!("{dir}/.parley-vous/receipts");
        let request = ReadRequest {
            reader: None,
            query: parley_vous::messages::from_line(
                r#"{"event":"query","asker":{"tool":"sample"},"view":"what-ran","window":{"axis":"writer_t","from":0,"to":9007199254740991},"_schema":{"id":"parley-vous.query","version":"2.0.0"}}"#,
            )?,
            load: None,
            complete: None,
            authority: Some(ReadAuthority {
                selection: AuthoritySelectionInput {
                    kind: AuthoritySelectionKind::Named,
                    id: Some("local-user".to_owned()),
                    version: Some("1.0.0".to_owned()),
                },
                host: HostAuthorityInput {
                    kind: HostAuthorityKind::Established,
                    sources: Some(vec![receipts_dir.clone()]),
                    allow_env_vars: None,
                    allow_builtin_discovery: Some(false),
                    reason: None,
                },
                sources: SourceSelectionInput {
                    explicit_sources: Some(vec![receipts_dir]),
                    env_var: None,
                    builtin_discovery: Some(false),
                },
            }),
        };
        let answer = adapter.read(&request)?;
        assert_eq!(answer.outcome.code, "read.recorded");
        assert_eq!(answer.status, Some(0));
        assert!(answer.answer.is_some());
        return Ok(());
    }

    let tmp = tempfile::tempdir()?;
    let work = std::fs::canonicalize(tmp.path())?;
    let output = Command::new(std::env::current_exe()?)
        .args([
            "--exact",
            "adapter_read_records_query_with_explicit_authority",
        ])
        .current_dir(&work)
        .env_clear()
        .env("HOME", &work)
        .env("XDG_STATE_HOME", work.join("state"))
        .env("PARLEY_VOUS_HISTORY", "off")
        .env(CASE, &work)
        .output()?;
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

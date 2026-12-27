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

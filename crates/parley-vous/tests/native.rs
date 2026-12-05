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
fn typed_operations_return_core_refusals() -> Result<(), Box<dyn Error>> {
    let mut adapter = Adapter::new()?;
    let identity = Adapter::identity()?;
    assert_eq!(identity.core, env!("CARGO_PKG_VERSION"));
    let request = EmitRequest {
        record: serde_json::Map::new(),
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
    use parley_vous::read::{OpenOutcome, OpenRequest, QueryOptions, QueryOutcome, QueryRequest};
    let mut adapter = Adapter::new()?;
    let options = QueryOptions::default();
    assert!(matches!(
        adapter.open(&OpenRequest::default(), &options),
        Ok(OpenOutcome::Refused(_))
    ));
    assert!(matches!(
        adapter.query(&QueryRequest::default(), &options),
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

//! This module owns the bridge export (flyingrobots/parley-vous#311): each function of
//! `wit/parley-vous.wit`'s `bridge` interface hands its bytes to [`Bridge`], the core's, over
//! [`ImportedPorts`], and returns the core's bytes unaltered. Every rule, every payload and every
//! outcome is the core's; this module only holds the one [`Bridge`] an instance has.

use alloc::vec::Vec;

use parley_vous_core::bridge::{Bridge, Host};

use crate::Exports;
use crate::bindings::exports::parley_vous::core::bridge::Guest;
use crate::instance::with_bridge;
use crate::ports::ImportedPorts;

/// Calls `operation` with the instance's bridge and the five ports over the imports.
fn hosted(
    operation: impl FnOnce(
        &mut Bridge,
        &mut Host<'_, ImportedPorts, ImportedPorts, ImportedPorts, ImportedPorts, ImportedPorts>,
    ) -> Vec<u8>,
) -> Vec<u8> {
    let (mut fs, env, mut clock, mut randomness, mut streams) = (
        ImportedPorts,
        ImportedPorts,
        ImportedPorts,
        ImportedPorts,
        ImportedPorts,
    );
    let mut host = Host {
        fs: &mut fs,
        env: &env,
        clock: &mut clock,
        randomness: &mut randomness,
        streams: &mut streams,
    };
    with_bridge(|bridge| operation(bridge, &mut host))
}

impl Guest for Exports {
    fn direct_run(request: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.direct_run(host, &request))
    }

    fn writer_operation(run: u32, request: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.writer_operation(host, run, &request))
    }

    fn rank_standalone(request: Vec<u8>) -> Vec<u8> {
        with_bridge(|bridge| bridge.rank_standalone(&request))
    }

    fn canonical(request: Vec<u8>) -> Vec<u8> {
        Bridge::canonical(&request)
    }

    fn compute_inv(request: Vec<u8>) -> Vec<u8> {
        Bridge::compute_inv(&request)
    }

    fn scrub(request: Vec<u8>) -> Vec<u8> {
        Bridge::scrub(&request)
    }

    fn redact_secrets(request: Vec<u8>) -> Vec<u8> {
        Bridge::redact_secrets(&request)
    }

    fn validate_record(request: Vec<u8>) -> Vec<u8> {
        Bridge::validate_record(&request)
    }

    fn open_standalone(request: Vec<u8>) -> Vec<u8> {
        Bridge::open_standalone(&request)
    }

    fn digest_tree(request: Vec<u8>) -> Vec<u8> {
        hosted(|_, host| Bridge::digest_tree(host, &request))
    }

    fn retain_history(request: Vec<u8>) -> Vec<u8> {
        hosted(|_, host| Bridge::retain_history(host, &request))
    }

    fn identity() -> Vec<u8> {
        Bridge::identity()
    }

    fn plan_invocation(declaration: Vec<u8>, configuration: Vec<u8>) -> Vec<u8> {
        Bridge::plan_invocation(&declaration, &configuration)
    }

    fn identify_start(declaration: Vec<u8>, configuration: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.identify_start(host, &declaration, &configuration))
    }

    fn reserve_start(run: u32) -> Vec<u8> {
        hosted(|bridge, host| bridge.reserve_start(host, run))
    }

    fn complete_start(run: u32, resolution: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.complete_start(host, run, &resolution))
    }

    fn run_state(run: u32) -> Vec<u8> {
        with_bridge(|bridge| bridge.run_state(run))
    }

    fn start(declaration: Vec<u8>, configuration: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.start(host, &declaration, &configuration))
    }

    fn emit(run: u32, request: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.emit(host, run, &request))
    }

    fn capture(run: u32, request: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.capture(host, run, &request))
    }

    fn uncaught(run: u32, request: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.uncaught(host, run, &request))
    }

    fn input(run: u32, request: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.input(host, run, &request))
    }

    fn end(run: u32, status: u8) -> Vec<u8> {
        hosted(|bridge, host| bridge.end(host, run, status))
    }

    fn abort(run: u32) -> Vec<u8> {
        let mut fs = ImportedPorts;
        with_bridge(|bridge| bridge.abort(&mut fs, run))
    }

    fn close(run: u32) -> Vec<u8> {
        with_bridge(|bridge| bridge.close(run))
    }

    fn load_receipts(request: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.load_receipts(host.fs, host.env, &request))
    }

    fn plan_query(request: Vec<u8>) -> Vec<u8> {
        Bridge::plan_query(&request)
    }

    fn plan_open(request: Vec<u8>) -> Vec<u8> {
        Bridge::plan_open(&request)
    }

    fn read(request: Vec<u8>) -> Vec<u8> {
        hosted(|bridge, host| bridge.read_with_callbacks(host, &request))
    }
}

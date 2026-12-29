//! Local-user admission wrappers for integration tests that exercise reader behaviour beyond
//! policy selection. Every helper calls through the real `*_authorized` entry point so no test
//! bypasses `fix_sources`.

#![allow(
    dead_code,
    unreachable_pub,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::too_many_arguments,
    reason = "shared test helper delegating to the authorized read API"
)]

use std::collections::BTreeSet;

use parley_vous_core::port::{Clock, Environment, Filesystem, FsError, Randomness, Streams};
use parley_vous_core::read::{
    AuthoritySelection, FileRead, HostAuthorityState, HostPolicyConfig, Load, LoadOptions, Loaded,
    LocateError, LocateOptions, Located, OpenOutcome, OpenRequest, Placed, QueryError,
    QueryOptions, QueryOutcome, QueryRequest, ReadError, ReadOptions, RunsLoad, SourceSelection,
    Split, load_receipts_authorized, load_runs_authorized, locate_receipt_files_authorized,
    open_records_authorized, query_receipts_authorized, read_lines_authorized,
    read_located_authorized, read_receipt_file_authorized, receipt_locations_authorized,
};

pub fn local_user_host() -> HostAuthorityState {
    HostAuthorityState::Established(HostPolicyConfig {
        allow_builtin_discovery: true,
        ..HostPolicyConfig::default()
    })
}

pub fn read_lines(
    fs: &impl Filesystem,
    env: &impl Environment,
    path: &str,
) -> Result<Split, FsError> {
    read_lines_authorized(
        fs,
        env,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
        path,
    )
    .expect("local-user admission")
}

pub fn read_receipt_file(
    fs: &impl Filesystem,
    env: &impl Environment,
    path: &str,
    opts: &ReadOptions,
) -> Result<FileRead, ReadError> {
    read_receipt_file_authorized(
        fs,
        env,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
        path,
        opts,
    )
    .expect("local-user admission")
}

pub fn receipt_locations(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: Option<&str>,
) -> Result<Placed, LocateError> {
    receipt_locations_authorized(
        fs,
        env,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
        cwd,
    )
    .expect("local-user admission")
}

pub fn locate_receipt_files(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
) -> Result<Located, LocateError> {
    locate_receipt_files_authorized(
        fs,
        env,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
        opts,
    )
    .expect("local-user admission")
}

pub fn read_located(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
) -> Result<Loaded, LocateError> {
    read_located_authorized(
        fs,
        env,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
        opts,
    )
    .expect("local-user admission")
}

pub fn load_receipts(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LoadOptions,
) -> Result<Load, LocateError> {
    load_receipts_authorized(
        fs,
        env,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
        opts,
    )
    .expect("local-user admission")
}

pub fn load_runs(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LoadOptions,
    runs: &BTreeSet<String>,
) -> Result<RunsLoad, LocateError> {
    load_runs_authorized(
        fs,
        env,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
        opts,
        runs,
    )
    .expect("local-user admission")
}

pub fn query_receipts<F, E, C, R, S>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    request: &QueryRequest,
    opts: &QueryOptions,
) -> Result<QueryOutcome, QueryError>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    query_receipts_authorized(
        fs,
        env,
        clock,
        randomness,
        streams,
        request,
        opts,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
    )
    .expect("local-user admission")
}

pub fn open_records<F, E, C, R, S>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    request: &OpenRequest,
    opts: &QueryOptions,
) -> Result<OpenOutcome, QueryError>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    open_records_authorized(
        fs,
        env,
        clock,
        randomness,
        streams,
        request,
        opts,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
    )
    .expect("local-user admission")
}

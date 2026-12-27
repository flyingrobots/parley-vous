//! Non-selectability proof for the test-only withholding policy (RFC 0001 ruling V2;
//! flyingrobots/parley-vous#590).
//!
//! Verifies that naming the test-only policy at every released authorized entry point of
//! `parley-vous-core` is refused with `authority.policy_unsupported` and performs zero filesystem
//! calls (no list, open, or probe) before the refusal.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "integration tests assert loudly"
)]

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::port::{
    Access, ByteWindow, DirHandle, Filesystem, FsError, IfAbsent, Metadata, MonotonicNanos,
    UnixMillis, UnixNanos,
};
use parley_vous_core::read::{
    AuthorityRefusal, AuthorityRefusalCode, AuthoritySelection, HostAuthorityState,
    HostPolicyConfig, LoadOptions, LocateOptions, OpenRequest, QueryOptions, QueryRequest,
    ReadOptions, SourceSelection, fix_sources, load_receipts_authorized, load_runs_authorized,
    locate_receipt_files_authorized, open_records_authorized, query_receipts_authorized,
    read_lines_authorized, read_located_authorized, read_receipt_file_authorized,
    receipt_locations_authorized,
};

const TEST_POLICY_ID: &str = "test-withhold";
const TEST_POLICY_VERSION: &str = "1.0.0";
const RECEIPTS: &str = "/work/.parley-vous/receipts";

#[derive(Clone)]
struct RecordingFs {
    inner: MemoryFilesystem,
    calls: Rc<RefCell<Vec<(&'static str, String)>>>,
}

impl RecordingFs {
    fn new() -> Self {
        let mut inner = MemoryFilesystem::new(UnixNanos::new(0));
        inner
            .create_dir_all(RECEIPTS, Access::Default)
            .expect("create receipts");
        Self {
            inner,
            calls: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn record(&self, op: &'static str, path: &str) {
        self.calls.borrow_mut().push((op, path.to_owned()));
    }

    fn call_count(&self) -> usize {
        self.calls.borrow().len()
    }
}

impl Filesystem for RecordingFs {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.record("read", path);
        self.inner.read(path)
    }

    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.record("read_at", path);
        self.inner.read_at(path, window)
    }

    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.record("metadata", path);
        self.inner.metadata(path)
    }

    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.record("list_dir", path);
        self.inner.list_dir(path)
    }

    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.record("canonicalize", path);
        self.inner.canonicalize(path)
    }

    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.record("create_dir_all", path);
        self.inner.create_dir_all(path, access)
    }

    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.record("create_new", path);
        self.inner.create_new(path, bytes, access)
    }

    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.record("append", path);
        self.inner.append(path, bytes, if_absent)
    }

    fn hard_link(&mut self, existing: &str, new_link: &str) -> Result<(), FsError> {
        self.record("hard_link", new_link);
        self.inner.hard_link(existing, new_link)
    }

    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.record("remove_file", path);
        self.inner.remove_file(path)
    }

    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.record("remove_dir_all", path);
        self.inner.remove_dir_all(path)
    }

    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.record("open_dir", path);
        self.inner.open_dir(path)
    }

    fn close_dir(&mut self, dir: DirHandle) {
        self.inner.close_dir(dir);
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "helper consumes the Result::unwrap_err() value directly"
)]
fn assert_refused_unsupported(label: &str, err: AuthorityRefusal, fs: &RecordingFs) {
    assert_eq!(
        err.code,
        AuthorityRefusalCode::PolicyUnsupported,
        "{label}: expected policy_unsupported, got {err:?}"
    );
    assert_eq!(
        fs.call_count(),
        0,
        "{label}: performed filesystem call(s) before refusing test policy"
    );
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "exercises every released entry point under the withholding policy"
)]
fn test_withholding_policy_is_refused_at_every_released_entry_point() {
    let selection = AuthoritySelection::Named {
        id: String::from(TEST_POLICY_ID),
        version: String::from(TEST_POLICY_VERSION),
    };
    let host = HostAuthorityState::Established(HostPolicyConfig {
        sources: vec![String::from(RECEIPTS)],
        allow_env_vars: Vec::new(),
        allow_builtin_discovery: false,
    });
    let sources = SourceSelection::explicit(vec![String::from(RECEIPTS)]);
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("PARLEY_VOUS_POLICY", TEST_POLICY_ID);

    // 1. fix_sources
    let fs = RecordingFs::new();
    let err = fix_sources(&env, &selection, &host, &sources).expect_err("fix_sources");
    assert_refused_unsupported("fix_sources", err, &fs);

    // 2. read_lines_authorized
    let fs = RecordingFs::new();
    let err = read_lines_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &format!("{RECEIPTS}/run.jsonl"),
    )
    .expect_err("read_lines_authorized");
    assert_refused_unsupported("read_lines_authorized", err, &fs);

    // 3. read_receipt_file_authorized
    let fs = RecordingFs::new();
    let err = read_receipt_file_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &format!("{RECEIPTS}/run.jsonl"),
        &ReadOptions::default(),
    )
    .expect_err("read_receipt_file_authorized");
    assert_refused_unsupported("read_receipt_file_authorized", err, &fs);

    // 4. receipt_locations_authorized
    let fs = RecordingFs::new();
    let err = receipt_locations_authorized(&fs, &env, &selection, &host, &sources, Some("/work"))
        .expect_err("receipt_locations_authorized");
    assert_refused_unsupported("receipt_locations_authorized", err, &fs);

    // 5. locate_receipt_files_authorized
    let fs = RecordingFs::new();
    let err = locate_receipt_files_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LocateOptions::default(),
    )
    .expect_err("locate_receipt_files_authorized");
    assert_refused_unsupported("locate_receipt_files_authorized", err, &fs);

    // 6. read_located_authorized
    let fs = RecordingFs::new();
    let err = read_located_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LocateOptions::default(),
    )
    .expect_err("read_located_authorized");
    assert_refused_unsupported("read_located_authorized", err, &fs);

    // 7. load_receipts_authorized
    let fs = RecordingFs::new();
    let err = load_receipts_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LoadOptions::default(),
    )
    .expect_err("load_receipts_authorized");
    assert_refused_unsupported("load_receipts_authorized", err, &fs);

    // 8. load_runs_authorized
    let fs = RecordingFs::new();
    let runs = BTreeSet::from([String::from("run-secret")]);
    let err = load_runs_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LoadOptions::default(),
        &runs,
    )
    .expect_err("load_runs_authorized");
    assert_refused_unsupported("load_runs_authorized", err, &fs);

    // 9. query_receipts_authorized
    let mut fs = RecordingFs::new();
    let mut clock = MemoryClock::new(UnixMillis::new(0), MonotonicNanos::new(0));
    let mut rng = MemoryRandomness::from_seed(1);
    let mut streams = MemoryStreams::new();
    let err = query_receipts_authorized(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &QueryRequest::default(),
        &QueryOptions::default(),
        &selection,
        &host,
        &sources,
    )
    .expect_err("query_receipts_authorized");
    assert_refused_unsupported("query_receipts_authorized", err, &fs);

    // 10. open_records_authorized
    let mut fs = RecordingFs::new();
    let mut clock = MemoryClock::new(UnixMillis::new(0), MonotonicNanos::new(0));
    let mut rng = MemoryRandomness::from_seed(1);
    let mut streams = MemoryStreams::new();
    let open_req = OpenRequest {
        asker: None,
        view: None,
        window: None,
        budget: None,
        records: None,
        note: None,
    };
    let err = open_records_authorized(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &open_req,
        &QueryOptions::default(),
        &selection,
        &host,
        &sources,
    )
    .expect_err("open_records_authorized");
    assert_refused_unsupported("open_records_authorized", err, &fs);
}

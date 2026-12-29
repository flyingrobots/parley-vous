//! Tests for policy-first source fixing and authorization before any listing, open, or probe
//! (RFC 0001 C4, contracts rulings U2, V1 and W1; flyingrobots/parley-vous#581).
//!
//! Covers:
//! - OG-51: the three typed refusals in exact contract order across every authorized read entry
//!   point, with zero filesystem calls before any refusal, and store-independent refusal text.
//! - Source selection (V1, W1): refused (inherited env var without opt-in, built-in discovery
//!   without opt-in, empty source set) and admitted (explicit arg, trusted host config, opted-in
//!   env var, opted-in built-in discovery).
//! - No policy read from the environment.
//! - OG-23 / OG-43 (first-release portion): asserted `on_behalf_of` never widens admitted sources
//!   or disclosure and is never copied into `authority`.
//! - OG-38 (reduced): two stores that differ only outside admitted sources yield byte-identical
//!   reads and open/list/probe nothing outside those sources.
//! - OG-44: a read with default (non-enabling) host config refuses with nothing reaching stdout or
//!   stderr.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "integration tests assert loudly"
)]

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::messages::{LensCoverageExamined, LensCoverageInventory};
use parley_vous_core::port::{
    Access, ByteWindow, DirHandle, EnvError, Environment, Filesystem, FsError, IfAbsent, Metadata,
    MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::read::{
    AskerRequest, AuthorityRefusal, AuthorityRefusalCode, AuthoritySelection, HostAuthorityState,
    HostPolicyConfig, LOCAL_USER_DISCLOSURE, LOCAL_USER_NARROWING, LOCAL_USER_POLICY_ID,
    LOCAL_USER_POLICY_VERSION, LoadOptions, LocateOptions, OpenOutcome, OpenRequest, QueryOptions,
    QueryOutcome, QueryRequest, ReadOptions, RecordRequest, SOURCE_UNREADABLE_WARNING,
    SourceSelection, WindowRequest, fix_sources, load_receipts_authorized, load_runs_authorized,
    locate_receipt_files_authorized, open_records_authorized, query_receipts_authorized,
    read_lines_authorized, read_located_authorized, read_receipt_file_authorized,
    receipt_locations_authorized,
};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Eq)]
struct FsCall {
    op: &'static str,
    path: String,
}

#[derive(Clone)]
struct RecordingFs {
    inner: MemoryFilesystem,
    calls: Rc<RefCell<Vec<FsCall>>>,
}

impl RecordingFs {
    fn new(inner: MemoryFilesystem) -> Self {
        Self {
            inner,
            calls: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn record(&self, op: &'static str, path: &str) {
        self.calls.borrow_mut().push(FsCall {
            op,
            path: path.to_owned(),
        });
    }

    fn calls(&self) -> Vec<FsCall> {
        self.calls.borrow().clone()
    }

    fn clear_calls(&self) {
        self.calls.borrow_mut().clear();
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
        self.record("writer:create_dir_all", path);
        self.inner.create_dir_all(path, access)
    }

    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.record("writer:create_new", path);
        self.inner.create_new(path, bytes, access)
    }

    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.record("writer:append", path);
        self.inner.append(path, bytes, if_absent)
    }

    fn hard_link(&mut self, existing: &str, new_link: &str) -> Result<(), FsError> {
        self.record("writer:hard_link", new_link);
        self.inner.hard_link(existing, new_link)
    }

    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.record("writer:remove_file", path);
        self.inner.remove_file(path)
    }

    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.record("writer:remove_dir_all", path);
        self.inner.remove_dir_all(path)
    }

    fn creates_anchored(&self) -> bool {
        self.inner.creates_anchored()
    }

    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.record("open_dir", path);
        self.inner.open_dir(path)
    }

    fn close_dir(&mut self, dir: DirHandle) {
        self.inner.close_dir(dir);
    }

    fn create_new_in(
        &mut self,
        dir: DirHandle,
        name: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        self.record("writer:create_new_in", name);
        self.inner.create_new_in(dir, name, bytes, access)
    }

    fn append_in(&mut self, dir: DirHandle, name: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.record("writer:append_in", name);
        self.inner.append_in(dir, name, bytes)
    }

    fn remove_in(&mut self, dir: DirHandle, name: &str) -> Result<(), FsError> {
        self.record("writer:remove_in", name);
        self.inner.remove_in(dir, name)
    }

    fn metadata_in(&self, dir: DirHandle, name: &str) -> Result<Metadata, FsError> {
        self.record("metadata_in", name);
        self.inner.metadata_in(dir, name)
    }

    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        self.record("list_dir_in", relative);
        self.inner.list_dir_in(dir, relative)
    }
}

fn seed_receipt_line(run: &str, seq: u64, t: u64, event: &str) -> String {
    format!(
        "{}\n",
        json!({
            "event": event,
            "t": t,
            "seq": seq,
            "run": run,
            "tool": "demo",
            "v": "0.1.0",
            "ok": true,
            "status": 0,
            "duration_ms": 1,
            "_schema": {"id": "parley-vous.end", "version": "1.0.0"}
        })
    )
}

fn make_store(admitted_bytes: &str, outside_bytes: &str) -> (RecordingFs, MemoryEnvironment) {
    let mut inner = MemoryFilesystem::new(UnixNanos::new(0));
    inner.create_dir_all("/work", Access::Default).unwrap();
    inner
        .create_dir_all("/admitted/receipts", Access::Default)
        .unwrap();
    inner
        .create_dir_all("/outside/receipts", Access::Default)
        .unwrap();
    inner
        .create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    inner
        .create_dir_all("/state/parley-vous/repo/receipts", Access::Default)
        .unwrap();
    inner
        .create_new(
            "/admitted/receipts/01RUNA.jsonl",
            admitted_bytes.as_bytes(),
            Access::Default,
        )
        .unwrap();
    inner
        .create_new(
            "/outside/receipts/01RUNB.jsonl",
            outside_bytes.as_bytes(),
            Access::Default,
        )
        .unwrap();
    inner
        .create_new(
            "/work/.parley-vous/receipts/01RUNC.jsonl",
            outside_bytes.as_bytes(),
            Access::Default,
        )
        .unwrap();
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    (RecordingFs::new(inner), env)
}

fn established_empty() -> HostAuthorityState {
    HostAuthorityState::Established(HostPolicyConfig::default())
}

fn not_established(reason: &str) -> HostAuthorityState {
    HostAuthorityState::NotEstablished {
        reason: reason.to_owned(),
    }
}

fn sample_query() -> QueryRequest {
    QueryRequest {
        asker: Some(AskerRequest {
            tool: Some("tester".to_owned()),
            cwd: Some("/work".to_owned()),
            task: None,
            ..AskerRequest::default()
        }),
        view: Some("everything".to_owned()),
        window: Some(WindowRequest {
            from: Some(json!(0)),
            to: Some(json!(9_000_000_000_000u64)),
            ..WindowRequest::default()
        }),
        budget: None,
        note: None,
        fold: None,
    }
}

fn sample_open() -> OpenRequest {
    OpenRequest {
        asker: Some(AskerRequest {
            tool: Some("tester".to_owned()),
            cwd: Some("/work".to_owned()),
            task: None,
            ..AskerRequest::default()
        }),
        view: Some("everything".to_owned()),
        window: Some(WindowRequest {
            from: Some(json!(0)),
            to: Some(json!(9_000_000_000_000u64)),
            ..WindowRequest::default()
        }),
        note: None,
        records: Some(vec![RecordRequest {
            run: Some("01RUNA".to_owned()),
            seq: Some(json!(0)),
        }]),
        budget: None,
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "single helper exercises every authorized entry point against the same fixture"
)]
fn assert_all_entry_points_refuse(
    selection: &AuthoritySelection,
    host: &HostAuthorityState,
    sources: &SourceSelection,
    expected: AuthorityRefusalCode,
) -> Vec<AuthorityRefusal> {
    let line = seed_receipt_line("01RUNA", 0, 1000, "end");
    let (mut fs, env) = make_store(&line, &line);
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let mut rng = MemoryRandomness::from_seed(1);
    let mut streams = MemoryStreams::new();
    let mut refusals = Vec::new();

    let r = read_lines_authorized(
        &fs,
        &env,
        selection,
        host,
        sources,
        "/admitted/receipts/01RUNA.jsonl",
    )
    .unwrap_err();
    refusals.push(r);

    let r = read_receipt_file_authorized(
        &fs,
        &env,
        selection,
        host,
        sources,
        "/admitted/receipts/01RUNA.jsonl",
        &ReadOptions::default(),
    )
    .unwrap_err();
    refusals.push(r);

    let r = receipt_locations_authorized(&fs, &env, selection, host, sources, Some("/work"))
        .unwrap_err();
    refusals.push(r);

    let r = locate_receipt_files_authorized(
        &fs,
        &env,
        selection,
        host,
        sources,
        &LocateOptions::default(),
    )
    .unwrap_err();
    refusals.push(r);

    let r = read_located_authorized(
        &fs,
        &env,
        selection,
        host,
        sources,
        &LocateOptions::default(),
    )
    .unwrap_err();
    refusals.push(r);

    let r = load_receipts_authorized(&fs, &env, selection, host, sources, &LoadOptions::default())
        .unwrap_err();
    refusals.push(r);

    let mut runs = BTreeSet::new();
    runs.insert("01RUNA".to_owned());
    let r = load_runs_authorized(
        &fs,
        &env,
        selection,
        host,
        sources,
        &LoadOptions::default(),
        &runs,
    )
    .unwrap_err();
    refusals.push(r);

    let r = query_receipts_authorized(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &sample_query(),
        &QueryOptions::default(),
        selection,
        host,
        sources,
    )
    .unwrap_err();
    refusals.push(r);

    let r = open_records_authorized(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &sample_open(),
        &QueryOptions::default(),
        selection,
        host,
        sources,
    )
    .unwrap_err();
    refusals.push(r);

    assert_eq!(
        fs.calls(),
        Vec::new(),
        "no filesystem call (list/metadata/read/writer) may precede {expected}"
    );
    assert!(
        streams.written(StreamName::Stdout).is_empty(),
        "nothing may reach stdout on refusal"
    );
    assert!(
        streams.written(StreamName::Stderr).is_empty(),
        "nothing may reach stderr on refusal"
    );
    for r in &refusals {
        assert_eq!(r.code, expected);
        assert!(
            r.remedy.contains("host.json") || r.remedy.contains("explicit"),
            "remedy must explain how to configure or select sources: {}",
            r.remedy
        );
    }
    refusals
}

#[test]
fn og51_three_refusals_in_contract_order_with_zero_fs_calls() {
    // 1. Missing policy beats not-established host and missing sources.
    assert_all_entry_points_refuse(
        &AuthoritySelection::None,
        &not_established("config_absent"),
        &SourceSelection::none(),
        AuthorityRefusalCode::PolicyRequired,
    );

    // 2. Unsupported policy id beats not-established host.
    assert_all_entry_points_refuse(
        &AuthoritySelection::Named {
            id: "multi-tenant".to_owned(),
            version: "1.0.0".to_owned(),
        },
        &not_established("config_absent"),
        &SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]),
        AuthorityRefusalCode::PolicyUnsupported,
    );

    // 2b. Unsupported version of local-user beats not-established host.
    assert_all_entry_points_refuse(
        &AuthoritySelection::Named {
            id: LOCAL_USER_POLICY_ID.to_owned(),
            version: "2.0.0".to_owned(),
        },
        &not_established("config_absent"),
        &SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]),
        AuthorityRefusalCode::PolicyUnsupported,
    );

    // 3. Valid policy with not-established host gives policy_not_applicable.
    assert_all_entry_points_refuse(
        &AuthoritySelection::local_user(),
        &not_established("config_absent"),
        &SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]),
        AuthorityRefusalCode::PolicyNotApplicable,
    );
}

#[test]
fn og51_refusal_text_is_identical_across_differing_stores() {
    let (_, env) = make_store(
        &seed_receipt_line("01RUNA", 0, 1000, "end"),
        "secret-store-a",
    );
    let (_, env_b) = make_store(
        &seed_receipt_line("01DIFFERENT", 9, 9999, "end"),
        "completely-different-store-b",
    );

    for (selection, host, sources) in [
        (
            AuthoritySelection::None,
            established_empty(),
            SourceSelection::none(),
        ),
        (
            AuthoritySelection::Named {
                id: "other".to_owned(),
                version: "1.0.0".to_owned(),
            },
            established_empty(),
            SourceSelection::none(),
        ),
        (
            AuthoritySelection::local_user(),
            not_established("untrusted_file_permissions"),
            SourceSelection::none(),
        ),
    ] {
        let a = fix_sources(&env, &selection, &host, &sources).unwrap_err();
        let b = fix_sources(&env_b, &selection, &host, &sources).unwrap_err();
        assert_eq!(a, b);
    }
}

#[test]
fn policy_is_never_read_from_environment() {
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("PARLEY_VOUS_POLICY", "local-user");
    env.set_var("PARLEY_VOUS_POLICY_VERSION", "1.0.0");

    let err = fix_sources(
        &env,
        &AuthoritySelection::None,
        &established_empty(),
        &SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyRequired);
}

#[test]
fn source_selection_v1_w1_refused_cases() {
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("PARLEY_VOUS_RECEIPTS", "/admitted/receipts");
    env.set_var("XDG_STATE_HOME", "/state");

    // Inherited env var with no enabling config.
    let err = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &SourceSelection::env_var("PARLEY_VOUS_RECEIPTS"),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);

    // Built-in discovery with no enabling config (W1).
    let err = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &SourceSelection::builtin_discovery(),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);

    // OG-44: default (empty) config with no explicit source argument.
    let err = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &SourceSelection::none(),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);
}

#[test]
fn source_selection_v1_w1_admitted_cases() {
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("PARLEY_VOUS_RECEIPTS", "/env/receipts:/env/more");

    // 1. Explicit source argument.
    let admitted = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &SourceSelection::explicit(vec!["/explicit/receipts".to_owned()]),
    )
    .unwrap();
    assert_eq!(admitted.sources(), &["/explicit/receipts"]);
    assert!(!admitted.allow_builtin_discovery());

    // 2. Trusted host config sources.
    let host_sources = HostAuthorityState::Established(HostPolicyConfig {
        sources: vec!["/trusted/receipts".to_owned()],
        allow_env_vars: Vec::new(),
        allow_builtin_discovery: false,
    });
    let admitted = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &host_sources,
        &SourceSelection::none(),
    )
    .unwrap();
    assert_eq!(admitted.sources(), &["/trusted/receipts"]);

    // 3. Enabled environment variable.
    let host_env = HostAuthorityState::Established(HostPolicyConfig {
        sources: Vec::new(),
        allow_env_vars: vec!["PARLEY_VOUS_RECEIPTS".to_owned()],
        allow_builtin_discovery: false,
    });
    let admitted = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &host_env,
        &SourceSelection::env_var("PARLEY_VOUS_RECEIPTS"),
    )
    .unwrap();
    assert_eq!(admitted.sources(), &["/env/receipts", "/env/more"]);

    // 4. Enabled built-in discovery (W1).
    let host_discovery = HostAuthorityState::Established(HostPolicyConfig {
        sources: Vec::new(),
        allow_env_vars: Vec::new(),
        allow_builtin_discovery: true,
    });
    let admitted = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &host_discovery,
        &SourceSelection::builtin_discovery(),
    )
    .unwrap();
    assert!(admitted.allow_builtin_discovery());
}

#[test]
fn og38_reduced_two_stores_differing_outside_admitted_sources_match_and_stay_scoped() {
    let shared = seed_receipt_line("01RUNA", 0, 1000, "end");
    let (fs_a, env_a) = make_store(&shared, &seed_receipt_line("01RUNB", 0, 2000, "end"));
    let (fs_b, env_b) = make_store(&shared, "corrupted outside evidence {{{{");
    let sources = SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]);

    let load_a = load_receipts_authorized(
        &fs_a,
        &env_a,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
        &LoadOptions::default(),
    )
    .unwrap()
    .unwrap();

    let load_b = load_receipts_authorized(
        &fs_b,
        &env_b,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
        &LoadOptions::default(),
    )
    .unwrap()
    .unwrap();

    assert_eq!(load_a, load_b);
    assert_eq!(load_a.files.len(), 1);
    assert_eq!(load_a.files[0].file, "/admitted/receipts/01RUNA.jsonl");

    // Verify neither run listed, probed, or read anything outside /admitted/receipts.
    for call in fs_a.calls().into_iter().chain(fs_b.calls()) {
        assert!(
            !call.path.starts_with("/outside")
                && !call.path.starts_with("/work/.parley-vous")
                && !call.path.starts_with("/state"),
            "unexpected filesystem access outside admitted sources: {call:?}"
        );
    }

    // Direct single-file reader also refuses paths outside admitted sources with zero fs calls.
    fs_a.clear_calls();
    let err = read_receipt_file_authorized(
        &fs_a,
        &env_a,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
        "/outside/receipts/01RUNB.jsonl",
        &ReadOptions::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);
    assert_eq!(fs_a.calls(), []);
}

#[test]
fn og23_query_records_named_authority_and_never_copies_on_behalf_of() {
    let shared = seed_receipt_line("01RUNA", 0, 1000, "end");
    let (mut fs, env) = make_store(&shared, &seed_receipt_line("01RUNB", 0, 2000, "end"));
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let mut rng = MemoryRandomness::from_seed(42);
    let mut streams = MemoryStreams::new();
    let sources = SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]);

    let outcome = query_receipts_authorized(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &sample_query(),
        &QueryOptions::default(),
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
    )
    .unwrap()
    .unwrap();

    let QueryOutcome::Answered(answer) = outcome else {
        panic!("expected answered query, got {outcome:?}");
    };
    assert_eq!(answer.digest.authority.policy.id, LOCAL_USER_POLICY_ID);
    assert_eq!(
        answer.digest.authority.policy.version,
        LOCAL_USER_POLICY_VERSION
    );
    assert_eq!(answer.digest.authority.disclosure, LOCAL_USER_DISCLOSURE);
    assert_eq!(answer.digest.authority.narrowing, LOCAL_USER_NARROWING);
    assert!(answer.asker_is_unspoofed());

    let stdout = String::from_utf8(streams.written(StreamName::Stdout).to_vec()).unwrap();
    let query_line: Value = stdout
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|v| v["event"] == "query")
        .unwrap();
    assert_eq!(query_line["authority"]["source"], "named");
    assert_eq!(query_line["authority"]["policy"]["id"], "local-user");
    assert_eq!(query_line["authority"]["policy"]["version"], "1.0.0");
}

trait AnswerAskerCheck {
    fn asker_is_unspoofed(&self) -> bool {
        false
    }
}

impl AnswerAskerCheck for parley_vous_core::read::QueryAnswer {
    fn asker_is_unspoofed(&self) -> bool {
        self.digest.asker.on_behalf_of.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum EnvCall {
    Var(String),
    CurrentDir,
    HomeDir,
}

#[derive(Clone)]
struct RecordingEnv {
    inner: MemoryEnvironment,
    calls: Rc<RefCell<Vec<EnvCall>>>,
}

impl RecordingEnv {
    fn new(inner: MemoryEnvironment) -> Self {
        Self {
            inner,
            calls: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn calls(&self) -> Vec<EnvCall> {
        self.calls.borrow().clone()
    }
}

impl Environment for RecordingEnv {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        self.calls.borrow_mut().push(EnvCall::Var(name.to_owned()));
        self.inner.var(name)
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        self.calls.borrow_mut().push(EnvCall::CurrentDir);
        self.inner.current_dir()
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        self.calls.borrow_mut().push(EnvCall::HomeDir);
        self.inner.home_dir()
    }
}

fn is_admitted_prefix_or_child(path: &str, admitted_dir: &str) -> bool {
    let root = admitted_dir.trim_end_matches('/');
    if path == root
        || path
            .strip_prefix(root)
            .is_some_and(|rest| rest.starts_with('/'))
    {
        return true;
    }
    // Presence checks walk each ancestor directory component of `admitted_dir`.
    let mut prefix = String::new();
    for component in root.split('/').filter(|c| !c.is_empty()) {
        prefix.push('/');
        prefix.push_str(component);
        if path == prefix {
            return true;
        }
    }
    false
}

fn make_git_store_with_empty_env(admitted_bytes: &str) -> (RecordingFs, RecordingEnv) {
    let mut inner = MemoryFilesystem::new(UnixNanos::new(0));
    inner.create_dir_all("/work/.git", Access::Default).unwrap();
    inner
        .create_dir_all("/admitted/receipts", Access::Default)
        .unwrap();
    inner
        .create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    inner
        .create_new(
            "/admitted/receipts/01RUNA.jsonl",
            admitted_bytes.as_bytes(),
            Access::Default,
        )
        .unwrap();
    inner
        .create_new(
            "/work/.parley-vous/receipts/01RUNC.jsonl",
            admitted_bytes.as_bytes(),
            Access::Default,
        )
        .unwrap();
    let env = RecordingEnv::new(MemoryEnvironment::new("/work"));
    (RecordingFs::new(inner), env)
}

fn assert_no_state_env_probes(env: &RecordingEnv) {
    for call in env.calls() {
        assert_ne!(
            call,
            EnvCall::Var("XDG_STATE_HOME".to_owned()),
            "explicit-source read must not probe XDG_STATE_HOME"
        );
        assert_ne!(
            call,
            EnvCall::HomeDir,
            "explicit-source read must not probe home_dir"
        );
    }
}

fn head_effect_reads(fs: &RecordingFs, receipt_path: &str) -> Vec<String> {
    let bytes = fs.inner.read(receipt_path).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    let head: Value = text
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|v| v["event"] == "receipt.head")
        .expect("recorded run must emit receipt.head");
    head.get("effects")
        .and_then(|effects| effects.get("reads"))
        .and_then(Value::as_array)
        .expect("receipt.head must declare effects.reads")
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn explicit_source_locate_and_load_skip_builtin_discovery_and_state_probes_with_empty_env() {
    // Oracle: RFC 0001 V1/W1, OG-38 — explicit-source reads with allow_builtin_discovery=false
    // must never probe builtin repo/state dirs, .git ancestors, HOME, or XDG_STATE_HOME, and
    // must never inject DefectCode::StateBaseUnavailable.
    let line = seed_receipt_line("01RUNA", 0, 1000, "end");
    let (fs, env) = make_git_store_with_empty_env(&line);
    let sources = SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]);

    let placed = receipt_locations_authorized(
        &fs,
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
        Some("/work"),
    )
    .unwrap()
    .unwrap();
    assert!(
        placed.problems.is_empty(),
        "unexpected placement problems: {:?}",
        placed.problems
    );

    let located = locate_receipt_files_authorized(
        &fs,
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
        &LocateOptions::default(),
    )
    .unwrap()
    .unwrap();
    assert!(
        located.problems.is_empty(),
        "unexpected locate problems: {:?}",
        located.problems
    );

    let load = load_receipts_authorized(
        &fs,
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
        &LoadOptions::default(),
    )
    .unwrap()
    .unwrap();
    assert!(
        load.defects.is_empty(),
        "unexpected load defects: {:?}",
        load.defects
    );
    assert_eq!(load.files.len(), 1);
    assert_eq!(load.files[0].file, "/admitted/receipts/01RUNA.jsonl");

    let fs_calls = fs.calls();
    assert!(!fs_calls.is_empty(), "expected non-zero admitted fs calls");
    for call in &fs_calls {
        assert_ne!(
            call.op, "canonicalize",
            "explicit-source read must not canonicalize worktree root: {call:?}"
        );
        assert!(
            is_admitted_prefix_or_child(&call.path, "/admitted/receipts"),
            "unexpected filesystem probe outside admitted source: {call:?}"
        );
    }
    assert_no_state_env_probes(&env);
}

#[test]
fn explicit_source_load_with_xdg_state_home_set_skips_git_and_state_probes() {
    // Oracle: RFC 0001 W1, OG-38 — even when XDG_STATE_HOME is set, explicit-source reads with
    // allow_builtin_discovery=false must not probe .git ancestors, canonicalize, or read state.
    let line = seed_receipt_line("01RUNA", 0, 1000, "end");
    let (fs, _) = make_git_store_with_empty_env(&line);
    let mut mem_env = MemoryEnvironment::new("/work");
    mem_env.set_var("XDG_STATE_HOME", "/state");
    let env = RecordingEnv::new(mem_env);
    let sources = SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]);

    let load = load_receipts_authorized(
        &fs,
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
        &LoadOptions::default(),
    )
    .unwrap()
    .unwrap();
    assert!(load.defects.is_empty(), "{:?}", load.defects);
    assert_eq!(load.files.len(), 1);

    let fs_calls = fs.calls();
    assert!(!fs_calls.is_empty(), "expected non-zero admitted fs calls");
    for call in &fs_calls {
        assert_ne!(
            call.op, "canonicalize",
            "explicit-source read must not canonicalize worktree root: {call:?}"
        );
        assert!(
            is_admitted_prefix_or_child(&call.path, "/admitted/receipts"),
            "unexpected filesystem probe outside admitted source: {call:?}"
        );
    }
    assert_no_state_env_probes(&env);
}

fn valid_end_line(run: &str, receipt: &str, seq: u64, t: u64) -> String {
    format!(
        "{}\n",
        json!({
            "event": "end",
            "t": t,
            "seq": seq,
            "run": run,
            "status": 0,
            "receipt": receipt,
            "redacted": false,
            "producer": {"tool": "demo", "v": "0.1.0", "hostname": "test-host"},
            "_schema": {"id": "parley-vous.end", "version": "2.0.0"}
        })
    )
}

#[test]
fn explicit_source_query_with_empty_env_reports_established_inventory_and_scoped_effects() {
    // Oracle: RFC 0001 V1/W1, OG-38 — explicit-source query with unset HOME/XDG_STATE_HOME must
    // report established inventory, whole examination, zero read.source_unreadable warnings,
    // scoped head effects.reads, and zero .git / state env probes.
    let line = valid_end_line("01RUNA", "/admitted/receipts/01RUNA.jsonl", 1, 1000);
    let (mut fs, env) = make_git_store_with_empty_env(&line);
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let mut rng = MemoryRandomness::from_seed(7);
    let mut streams = MemoryStreams::new();
    let sources = SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]);

    let outcome = query_receipts_authorized(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &sample_query(),
        &QueryOptions::default(),
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
    )
    .unwrap()
    .unwrap();

    let QueryOutcome::Answered(answer) = outcome else {
        panic!("expected answered query, got {outcome:?}");
    };
    assert_eq!(
        answer.digest.coverage.inventory,
        LensCoverageInventory::Established
    );
    assert_eq!(answer.digest.coverage.examined, LensCoverageExamined::Whole);
    assert!(
        answer.load.defects.is_empty(),
        "unexpected load defects: {:?}",
        answer.load.defects
    );

    let stderr = String::from_utf8(streams.written(StreamName::Stderr).to_vec()).unwrap();
    assert!(
        !stderr.contains(SOURCE_UNREADABLE_WARNING),
        "unexpected {SOURCE_UNREADABLE_WARNING} warning on stderr: {stderr}"
    );

    assert_eq!(
        head_effect_reads(&fs, &answer.receipt),
        vec!["/admitted/receipts/**".to_owned()],
        "recorded query head must declare only admitted reads"
    );

    for call in fs.calls() {
        assert!(
            !call.path.ends_with("/.git"),
            "explicit-source query must not probe .git: {call:?}"
        );
        assert!(
            !(call.op == "canonicalize" && call.path == "/work"),
            "explicit-source query must not canonicalize worktree root: {call:?}"
        );
    }
}

#[test]
fn explicit_source_open_with_empty_env_declares_scoped_effects_and_skips_state_probes() {
    // Oracle: RFC 0001 V1/W1, OG-38 — explicit-source drill-down mirrors query: zero
    // StateBaseUnavailable defects, scoped head effects.reads, and zero .git/state probes.
    let line = seed_receipt_line("01RUNA", 0, 1000, "end");
    let (mut fs, env) = make_git_store_with_empty_env(&line);
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let mut rng = MemoryRandomness::from_seed(9);
    let mut streams = MemoryStreams::new();
    let sources = SourceSelection::explicit(vec!["/admitted/receipts".to_owned()]);

    let outcome = open_records_authorized(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &sample_open(),
        &QueryOptions::default(),
        &AuthoritySelection::local_user(),
        &established_empty(),
        &sources,
    )
    .unwrap()
    .unwrap();

    let OpenOutcome::Answered(answer) = outcome else {
        panic!("expected answered open, got {outcome:?}");
    };
    assert!(
        answer.load.defects.is_empty(),
        "unexpected load defects: {:?}",
        answer.load.defects
    );
    assert_eq!(
        head_effect_reads(&fs, &answer.receipt),
        vec!["/admitted/receipts/**".to_owned()],
        "recorded drill-down head must declare only admitted reads"
    );

    for call in fs.calls() {
        assert!(
            !call.path.ends_with("/.git"),
            "explicit-source open must not probe .git: {call:?}"
        );
        assert!(
            !(call.op == "canonicalize" && call.path == "/work"),
            "explicit-source open must not canonicalize worktree root: {call:?}"
        );
    }
}

#[test]
fn admits_bounds_paths_to_builtin_roots_when_builtin_discovery_is_enabled() {
    // Oracle: RFC 0001 W1 — allow_builtin_discovery=true admits only the computed builtin
    // repo/state roots (and any explicit/configured sources), never arbitrary paths on disk.
    let host_discovery = HostAuthorityState::Established(HostPolicyConfig {
        sources: Vec::new(),
        allow_env_vars: Vec::new(),
        allow_builtin_discovery: true,
    });

    // Case 1: XDG_STATE_HOME set.
    let mut env_xdg = MemoryEnvironment::new("/work");
    env_xdg.set_var("XDG_STATE_HOME", "/state");
    let admitted = fix_sources(
        &env_xdg,
        &AuthoritySelection::local_user(),
        &host_discovery,
        &SourceSelection::builtin_discovery(),
    )
    .unwrap();
    assert!(!admitted.admits("/etc/passwd"));
    assert!(!admitted.admits("/outside/path"));
    assert!(!admitted.admits("/work/secret.txt"));
    assert!(!admitted.admits("/work/.parley-vous/receipts_evil/01RUN.jsonl"));
    assert!(!admitted.admits("/work/.parley-vous/receipts/../../etc/passwd"));
    assert!(!admitted.admits("/state/other/01RUN.jsonl"));
    assert!(!admitted.admits("/state/parley-vous-evil/01RUN.jsonl"));
    assert!(!admitted.admits("relative/01RUN.jsonl"));
    assert!(admitted.admits("/work/.parley-vous/receipts/01RUN.jsonl"));
    assert!(admitted.admits("/state/parley-vous/0123456789abcdef/receipts/01RUN.jsonl"));

    // Case 2: HOME set, XDG_STATE_HOME unset.
    let mut env_home = MemoryEnvironment::new("/work");
    env_home.set_home_dir(Some("/home/alice"));
    let admitted_home = fix_sources(
        &env_home,
        &AuthoritySelection::local_user(),
        &host_discovery,
        &SourceSelection::builtin_discovery(),
    )
    .unwrap();
    assert!(!admitted_home.admits("/etc/passwd"));
    assert!(!admitted_home.admits("/home/alice/.ssh/id_rsa"));
    assert!(admitted_home.admits("/work/.parley-vous/receipts/01RUN.jsonl"));
    assert!(
        admitted_home
            .admits("/home/alice/.local/state/parley-vous/0123456789abcdef/receipts/01RUN.jsonl")
    );

    // Case 3: Neither XDG_STATE_HOME nor HOME set.
    let env_empty = MemoryEnvironment::new("/work");
    let admitted_empty = fix_sources(
        &env_empty,
        &AuthoritySelection::local_user(),
        &host_discovery,
        &SourceSelection::builtin_discovery(),
    )
    .unwrap();
    assert!(!admitted_empty.admits("/etc/passwd"));
    assert!(admitted_empty.admits("/work/.parley-vous/receipts/01RUN.jsonl"));
}

#[test]
fn single_file_readers_enforce_builtin_root_bounds_when_builtin_discovery_is_enabled() {
    // Oracle: RFC 0001 W1 — single-file authorized entry points refuse paths outside builtin
    // repo/state roots with zero fs calls, while admitting files inside repo and state dirs.
    let host_discovery = HostAuthorityState::Established(HostPolicyConfig {
        sources: Vec::new(),
        allow_env_vars: Vec::new(),
        allow_builtin_discovery: true,
    });
    let shared = seed_receipt_line("01RUNA", 0, 1000, "end");
    let (mut fs, env) = make_store(&shared, &seed_receipt_line("01RUNB", 0, 2000, "end"));
    fs.inner
        .create_new(
            "/state/parley-vous/repo/receipts/01RUND.jsonl",
            shared.as_bytes(),
            Access::Default,
        )
        .unwrap();
    fs.clear_calls();

    let err = read_receipt_file_authorized(
        &fs,
        &env,
        &AuthoritySelection::local_user(),
        &host_discovery,
        &SourceSelection::builtin_discovery(),
        "/etc/passwd",
        &ReadOptions::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);
    assert_eq!(fs.calls(), []);

    let err = read_lines_authorized(
        &fs,
        &env,
        &AuthoritySelection::local_user(),
        &host_discovery,
        &SourceSelection::builtin_discovery(),
        "/outside/receipts/01RUNB.jsonl",
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);
    assert_eq!(fs.calls(), []);

    let repo_read = read_receipt_file_authorized(
        &fs,
        &env,
        &AuthoritySelection::local_user(),
        &host_discovery,
        &SourceSelection::builtin_discovery(),
        "/work/.parley-vous/receipts/01RUNC.jsonl",
        &ReadOptions::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(repo_read.lines, 1);

    let state_read = read_receipt_file_authorized(
        &fs,
        &env,
        &AuthoritySelection::local_user(),
        &host_discovery,
        &SourceSelection::builtin_discovery(),
        "/state/parley-vous/repo/receipts/01RUND.jsonl",
        &ReadOptions::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(state_read.lines, 1);
}

#[test]
fn fix_sources_rejects_relative_and_invalid_source_paths() {
    // Oracle: AdmittedSources only admits absolute normalized paths; relative or NUL paths are
    // rejected before any filesystem access.
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("PARLEY_VOUS_RECEIPTS", "/admitted/receipts:relative/path");

    let err = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &SourceSelection::explicit(vec!["relative/receipts".to_owned()]),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);

    let err = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &SourceSelection::explicit(vec![
            "/admitted/receipts".to_owned(),
            "relative/receipts".to_owned(),
        ]),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);

    let host_rel = HostAuthorityState::Established(HostPolicyConfig {
        sources: vec!["relative/receipts".to_owned()],
        allow_env_vars: Vec::new(),
        allow_builtin_discovery: true,
    });
    let err = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &host_rel,
        &SourceSelection::builtin_discovery(),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);

    let host_env = HostAuthorityState::Established(HostPolicyConfig {
        sources: Vec::new(),
        allow_env_vars: vec!["PARLEY_VOUS_RECEIPTS".to_owned()],
        allow_builtin_discovery: false,
    });
    let err = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &host_env,
        &SourceSelection::env_var("PARLEY_VOUS_RECEIPTS"),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);

    let err = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &established_empty(),
        &SourceSelection::explicit(vec!["/admitted/a\0b".to_owned()]),
    )
    .unwrap_err();
    assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);
}

fn seed_effective_cwd_store() -> (RecordingFs, MemoryEnvironment, HostAuthorityState) {
    let line = seed_receipt_line("01RUNO", 0, 1000, "end");
    let (mut fs, env) = make_store(&line, &seed_receipt_line("01RUNB", 0, 2000, "end"));
    for (dir, file) in [
        ("/other/.parley-vous/receipts", "01RUNO.jsonl"),
        ("/work/sub/.parley-vous/receipts", "01RUNS.jsonl"),
    ] {
        fs.inner.create_dir_all(dir, Access::Default).unwrap();
        fs.inner
            .create_new(&format!("{dir}/{file}"), line.as_bytes(), Access::Default)
            .unwrap();
    }
    let host_discovery = HostAuthorityState::Established(HostPolicyConfig {
        sources: Vec::new(),
        allow_env_vars: Vec::new(),
        allow_builtin_discovery: true,
    });
    (fs, env, host_discovery)
}

#[test]
fn builtin_discovery_derives_repo_root_from_effective_read_cwd() {
    // Oracle: discovery APIs and read_receipt_file_authorized must agree on the effective read
    // cwd (ReadOptions.cwd / LocateOptions.cwd) while keeping arbitrary paths refused with zero
    // filesystem calls.
    let (fs, env, host_discovery) = seed_effective_cwd_store();
    let sel = AuthoritySelection::local_user();
    let src = SourceSelection::builtin_discovery();

    // Discovery with explicit cwd=/other locates /other/.parley-vous/receipts/01RUNO.jsonl.
    let located = locate_receipt_files_authorized(
        &fs,
        &env,
        &sel,
        &host_discovery,
        &src,
        &LocateOptions {
            cwd: Some("/other".to_owned()),
            history: Vec::new(),
        },
    )
    .unwrap()
    .unwrap();
    assert_eq!(located.files.len(), 1);
    assert_eq!(
        located.files[0].path,
        "/other/.parley-vous/receipts/01RUNO.jsonl"
    );

    // Single-file read with ReadOptions.cwd=/other admits .parley-vous/receipts/01RUNO.jsonl.
    let opts_other = ReadOptions {
        cwd: Some("/other".to_owned()),
        ..ReadOptions::default()
    };
    let rel_read = read_receipt_file_authorized(
        &fs,
        &env,
        &sel,
        &host_discovery,
        &src,
        ".parley-vous/receipts/01RUNO.jsonl",
        &opts_other,
    )
    .unwrap()
    .unwrap();
    assert_eq!(rel_read.path, "/other/.parley-vous/receipts/01RUNO.jsonl");
    assert_eq!(rel_read.lines, 1);

    // Relative ReadOptions.cwd="sub" resolves against env.current_dir()="/work" to "/work/sub".
    let opts_sub = ReadOptions {
        cwd: Some("sub".to_owned()),
        ..ReadOptions::default()
    };
    let sub_read = read_receipt_file_authorized(
        &fs,
        &env,
        &sel,
        &host_discovery,
        &src,
        ".parley-vous/receipts/01RUNS.jsonl",
        &opts_sub,
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        sub_read.path,
        "/work/sub/.parley-vous/receipts/01RUNS.jsonl"
    );
    assert_eq!(sub_read.lines, 1);

    // Unrelated paths (/etc/passwd and /work's repo dir when ReadOptions.cwd=/other) are refused
    // with zero filesystem calls.
    fs.clear_calls();
    for denied in ["/etc/passwd", "/work/.parley-vous/receipts/01RUNC.jsonl"] {
        let err = read_receipt_file_authorized(
            &fs,
            &env,
            &sel,
            &host_discovery,
            &src,
            denied,
            &opts_other,
        )
        .unwrap_err();
        assert_eq!(err.code, AuthorityRefusalCode::PolicyNotApplicable);
    }
    assert_eq!(fs.calls(), []);
}

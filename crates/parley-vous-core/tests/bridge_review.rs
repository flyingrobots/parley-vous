//! The bridge's answers when a secret cannot be read, a declaration conflicts with itself, a sink
//! or the clock fails, or a number cannot be written (flyingrobots/parley-vous#311, Codex review of
//! PR #366, round 1). Through the native host of `bridge_world`, with a filesystem and a clock that
//! fail where each test says.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod bridge_world;

use bridge_world::{PathOnly, PatternRandomness, WALL, World};
use parley_vous_core::bridge::{Bridge, Host};
use parley_vous_core::memory::{MemoryEnvironment, MemoryStreams};
use parley_vous_core::port::{
    Access, ByteWindow, Clock, EnvError, Environment, Filesystem, FsError, FsErrorKind, IfAbsent,
    Metadata, MonotonicNanos, StreamName, UnixMillis,
};
use serde_json::{Value, json};

const COUNT: &str = r#"{"tool":"count","version":"0.1.0","commands":[{"name":"count","intent":"count what it is given","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":["--token"],"emits":[{"id":"count.result","version":"1.0.0","schema":{"type":"object"}}]}]}"#;
const QUERY: &str = r#"{"query":{"event":"query","asker":{"tool":"agent"},"view":"what-ran","window":{"axis":"writer_t","from":0,"to":9007199254740991},"_schema":{"id":"parley-vous.query","version":"2.0.0"}},"authority":{"selection":{"kind":"named","id":"local-user","version":"1.0.0"},"host":{"kind":"established","allowBuiltinDiscovery":true},"sources":{"builtinDiscovery":true}}}"#;

/// A path-based filesystem that refuses an append whose bytes hold `refuse_append`, and every
/// `remove_file` when `refuse_remove` is set; otherwise the transcript's.
struct Failing {
    inner: PathOnly,
    race_receipt: bool,
    other_receipt: Option<String>,
    refuse_append: Option<&'static str>,
    refuse_remove: bool,
}

fn refused() -> FsError {
    FsError::new(FsErrorKind::Other, "refused by the test".into())
}

impl Filesystem for Failing {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.inner.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.inner.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.inner.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.inner.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        if self.race_receipt
            && std::path::Path::new(path)
                .extension()
                .is_some_and(|ext| ext == "jsonl")
        {
            self.race_receipt = false;
            self.inner.create_new(path, b"other writer\n", access)?;
            self.other_receipt = Some(path.to_owned());
            return Err(refused());
        }
        self.inner.create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        false
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        let text = String::from_utf8_lossy(bytes);
        if self
            .refuse_append
            .is_some_and(|marker| text.contains(marker))
        {
            return Err(refused());
        }
        self.inner.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.inner.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        if self.refuse_remove {
            return Err(refused());
        }
        self.inner.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_dir_all(path)
    }
}

/// A clock that reads [`WALL`] `good` times, then a time no line can hold.
struct FailingClock {
    good: u32,
}

impl Clock for FailingClock {
    fn wall(&mut self) -> UnixMillis {
        if self.good == 0 {
            return UnixMillis::new(-1);
        }
        self.good -= 1;
        UnixMillis::new(WALL)
    }
    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}

fn failing(refuse_append: Option<&'static str>, refuse_remove: bool) -> Failing {
    Failing {
        inner: World::new().fs,
        race_receipt: false,
        other_receipt: None,
        refuse_append,
        refuse_remove,
    }
}

fn env() -> MemoryEnvironment {
    World::new().env
}

fn value(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).expect("a result is JSON")
}

// ---------------------------------------------------------------------------------------------
// 1. A declared variable that cannot be read keeps every value already known secret
// ---------------------------------------------------------------------------------------------

#[test]
fn an_unreadable_secret_variable_leaves_the_known_values_secret_in_both_copies_of_the_diagnostic() {
    // Oracle: spec §5.3: a declared secret's value is never written. The value given on argv is
    // known even when another declared variable is not text. It is the run id's time part under
    // the fixed clock, so a writer that forgot it would print it in the startup line's run id.
    let declaration = COUNT.replace(r#"["--token"]"#, r#"["--token","PV_UNREADABLE"]"#);
    let configuration = r#"{"argv":["count","--token","01M8TBWYSD"],"session":"s-01M8TBWYSD"}"#;
    let mut world = World::new();
    let result = Bridge::new().start(
        &mut world.host(),
        declaration.as_bytes(),
        configuration.as_bytes(),
    );
    let result = String::from_utf8(result).unwrap();
    assert!(
        value(result.as_bytes())["outcome"]["code"]
            .as_str()
            .unwrap()
            .starts_with("startup.")
    );
    assert!(!result.contains("01M8TBWYSD"), "the result: {result}");
    assert!(
        !world.stderr().contains("01M8TBWYSD"),
        "stderr: {}",
        world.stderr()
    );
    assert!(world.stderr().contains("startup.failed"));
}

// ---------------------------------------------------------------------------------------------
// 2. A read's own status and whether its receipt took the query
// ---------------------------------------------------------------------------------------------

#[test]
fn a_read_answers_with_its_status_and_that_its_query_was_recorded() {
    let mut world = World::new();
    let answer = value(&Bridge::read(&mut world.host(), QUERY.as_bytes()));
    assert_eq!(
        (
            &answer["outcome"]["code"],
            &answer["recorded"],
            &answer["status"]
        ),
        (&json!("read.recorded"), &json!(true), &json!(0))
    );
}

#[test]
fn a_read_whose_query_append_failed_is_not_read_recorded() {
    // Oracle: read::QueryAnswer::recorded: false when the receipt did not confirm the append, and
    // the run ends with status 4 (spec §5.4).
    let mut world = World::new();
    let mut fs = failing(Some(r#""event":"query""#), false);
    let mut host = Host {
        fs: &mut fs,
        env: &world.env,
        clock: &mut world.clock,
        randomness: &mut world.randomness,
        streams: &mut world.streams,
    };
    let bytes = Bridge::read(
        &mut host,
        include_bytes!("fixtures/bridge/boundary-query.json"),
    );
    bridge_world::assert_read_response("read-append-fault.json", &bytes);
    let answer = value(&bytes);
    assert_eq!(answer["outcome"]["code"], "read.unrecorded");
    assert_eq!(
        (&answer["recorded"], &answer["status"]),
        (&json!(false), &json!(4))
    );
}

// ---------------------------------------------------------------------------------------------
// 3. Two documents for one tool-owned pair
// ---------------------------------------------------------------------------------------------

#[test]
fn two_commands_declaring_different_documents_for_one_pair_cannot_start() {
    // Oracle: spec §4.5 (exact pairs) and write::discovery_records' ConflictingDocuments, which
    // ordinary startup applies too: the run is refused before any receipt exists.
    let declaration = r#"{"tool":"pair","version":"2.0.0","commands":[{"name":"plan","intent":"plan","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":[],"emits":[{"id":"pair.result","version":"1.0.0","schema":{"type":"object"}}]},{"name":"apply","intent":"apply","effects":{"reads":[],"writes":[],"network":false,"idempotent":false},"secrets":[],"emits":[{"id":"pair.result","version":"1.0.0","schema":{"type":"object","required":["n"]}}]}]}"#;
    let mut world = World::new();
    let outcome = value(&Bridge::new().start(
        &mut world.host(),
        declaration.as_bytes(),
        br#"{"argv":["plan"]}"#,
    ));
    assert_eq!(outcome["outcome"]["code"], "startup.declaration_invalid");
    assert_eq!((outcome.get("run"), &outcome["status"]), (None, &json!(3)));
    assert!(
        world.fs.metadata("/work/.parley-vous/receipts").is_err(),
        "no receipt"
    );
}

// ---------------------------------------------------------------------------------------------
// 4. An emit the receipt did not confirm
// ---------------------------------------------------------------------------------------------

#[test]
fn an_emit_whose_receipt_append_failed_is_not_write_written() {
    // Oracle: write::Emitted::receipt: false means no confirmed append (spec §5.4).
    let mut world = World::new();
    let mut fs = failing(Some(r#""event":"progress""#), false);
    let mut host = Host {
        fs: &mut fs,
        env: &world.env,
        clock: &mut world.clock,
        randomness: &mut world.randomness,
        streams: &mut world.streams,
    };
    let mut bridge = Bridge::new();
    let started = value(&bridge.start(&mut host, COUNT.as_bytes(), br#"{"argv":["count"]}"#));
    let run = u32::try_from(started["run"].as_u64().unwrap()).unwrap();
    let request = br#"{"record":{"event":"progress","done":1,"_schema":{"id":"count.progress","version":"1.0.0"}},"route":"receipt"}"#;
    let emitted = value(&bridge.emit(&mut host, run, request));
    assert_eq!(emitted["outcome"]["code"], "write.unconfirmed");
}

// ---------------------------------------------------------------------------------------------
// 5. What a read given up leaves
// ---------------------------------------------------------------------------------------------

#[test]
fn a_read_given_up_names_what_it_left() {
    // Oracle: read::QueryError::Abandoned::left, fail closed: a receipt whose removal failed is
    // named. The clock reads a usable time for placement and the bootstrap line, then refuses the
    // head; the receipt cannot be removed.
    let mut fs = failing(None, true);
    let mut clock = FailingClock { good: 3 };
    let (mut randomness, mut streams) = (PatternRandomness::default(), MemoryStreams::new());
    let env = env();
    let mut host = Host {
        fs: &mut fs,
        env: &env,
        clock: &mut clock,
        randomness: &mut randomness,
        streams: &mut streams,
    };
    let answer = value(&Bridge::read(&mut host, QUERY.as_bytes()));
    assert_eq!(answer["outcome"]["code"], "run.abandoned");
    let left = answer["left"].as_array().expect("left is present");
    assert_eq!(left.len(), 1, "{answer}");
    assert!(
        left[0]
            .as_str()
            .unwrap()
            .starts_with("/work/.parley-vous/receipts/")
    );
}

// ---------------------------------------------------------------------------------------------
// 7. The numbers a record cannot hold
// ---------------------------------------------------------------------------------------------

#[test]
fn an_unrepresentable_number_is_named_and_a_secret_one_is_only_counted() {
    // Oracle: write::Refusal::Unrepresentable and ADR 0001 Decision 2: a number no double states
    // is named as written unless it is a declared secret or holds one, which is counted instead.
    // `b` holds the declared value in its digits.
    let mut world = World::new();
    let mut bridge = Bridge::new();
    let started = value(&bridge.start(
        &mut world.host(),
        COUNT.as_bytes(),
        br#"{"argv":["count","--token","31415926535897932384"]}"#,
    ));
    let run = u32::try_from(started["run"].as_u64().unwrap()).unwrap();
    let request = br#"{"record":{"event":"result","a":0.1000000000000000000000001,"b":0.314159265358979323846,"_schema":{"id":"count.result","version":"1.0.0"}},"route":"stdout"}"#;
    let refused = bridge.emit(&mut world.host(), run, request);
    let text = String::from_utf8(refused.clone()).unwrap();
    assert!(!text.contains("31415926535897932384"), "{text}");
    let refused = value(&refused);
    assert_eq!(refused["outcome"]["code"], "write.unrepresentable");
    assert_eq!(
        (
            &refused["outcome"]["tokens"],
            &refused["outcome"]["withheld"]
        ),
        (&json!(["0.1000000000000000000000001"]), &json!(1))
    );
}

// ---------------------------------------------------------------------------------------------
// 8. A startup line stderr refused
// ---------------------------------------------------------------------------------------------

#[test]
fn a_startup_line_stderr_refused_is_not_returned_and_the_refusal_is_said() {
    let pair = r#"{"tool":"pair","version":"2.0.0","commands":[{"name":"plan","intent":"plan","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":[],"emits":[]},{"name":"apply","intent":"apply","effects":{"reads":[],"writes":[],"network":false,"idempotent":false},"secrets":[],"emits":[]}]}"#;
    for configuration in [
        br#"{"argv":[]}"#.as_slice(),
        br#"{"argv":["--human"]}"#.as_slice(),
    ] {
        let mut world = World::new();
        world.streams.refuse(StreamName::Stderr);
        let outcome =
            value(&Bridge::new().start(&mut world.host(), pair.as_bytes(), configuration));
        assert_eq!(outcome["outcome"]["code"], "startup.unknown_command");
        assert_eq!(outcome.get("line"), None, "stderr took no line: {outcome}");
        assert_eq!(
            (&outcome["stderrRefused"], &outcome["status"]),
            (&json!(true), &json!(3))
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Round 2. 1: each declared variable is read once
// ---------------------------------------------------------------------------------------------

/// The transcript's environment, but `PV_TOKEN` holds the run id's time part on its first lookup
/// and is unset after, as a host whose environment changes between two reads.
struct Changing {
    inner: MemoryEnvironment,
    reads: core::cell::Cell<u32>,
}

impl Environment for Changing {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        if name == "PV_TOKEN" {
            self.reads.set(self.reads.get() + 1);
            return Ok((self.reads.get() == 1).then(|| "01M8TBWYSD".to_owned()));
        }
        self.inner.var(name)
    }
    fn current_dir(&self) -> Result<String, EnvError> {
        self.inner.current_dir()
    }
    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        self.inner.home_dir()
    }
}

#[test]
fn a_declared_variable_is_read_once_so_a_value_it_gave_stays_secret() {
    // Oracle: spec §5.3. A value the host gave is a secret of the run, whatever a second lookup
    // would say; the run id equal to it is never printed.
    let declaration = COUNT.replace(r#"["--token"]"#, r#"["PV_TOKEN","PV_UNREADABLE"]"#);
    let mut world = World::new();
    let env = Changing {
        inner: world.env.clone(),
        reads: core::cell::Cell::new(0),
    };
    let mut host = Host {
        fs: &mut world.fs,
        env: &env,
        clock: &mut world.clock,
        randomness: &mut world.randomness,
        streams: &mut world.streams,
    };
    let result = Bridge::new().start(&mut host, declaration.as_bytes(), br#"{"argv":["count"]}"#);
    let result = String::from_utf8(result).unwrap();
    assert!(!result.contains("01M8TBWYSD"), "the result: {result}");
    assert!(
        !world.stderr().contains("01M8TBWYSD"),
        "stderr: {}",
        world.stderr()
    );
    assert_eq!(env.reads.get(), 1, "PV_TOKEN is read once");
}

// ---------------------------------------------------------------------------------------------
// Round 2. 2: unrepresentable tokens in document order, as written
// ---------------------------------------------------------------------------------------------

#[test]
fn unrepresentable_tokens_are_in_document_order_and_spelt_as_written() {
    // Oracle: the request's own bytes: `z` comes before `a`, and `1.0000000000000000000001E-5` keeps its capital E.
    let mut world = World::new();
    let mut bridge = Bridge::new();
    let started = value(&bridge.start(
        &mut world.host(),
        COUNT.as_bytes(),
        br#"{"argv":["count"]}"#,
    ));
    let run = u32::try_from(started["run"].as_u64().unwrap()).unwrap();
    let request = br#"{"record":{"event":"result","z":1.0000000000000000000001E-5,"a":0.1000000000000000000000001,"_schema":{"id":"count.result","version":"1.0.0"}},"route":"stdout"}"#;
    let refused = value(&bridge.emit(&mut world.host(), run, request));
    assert_eq!(refused["outcome"]["code"], "write.unrepresentable");
    assert_eq!(
        refused["outcome"]["tokens"],
        json!(["1.0000000000000000000001E-5", "0.1000000000000000000000001"])
    );
}

// ---------------------------------------------------------------------------------------------
// Round 2. 3: a read that fails after its query still says whether the query was recorded
// ---------------------------------------------------------------------------------------------

#[test]
fn a_read_that_fails_after_its_query_says_the_query_was_recorded() {
    // Oracle: read::QueryAnswer::recorded, the writer's outcome for the query's receipt copy,
    // which a later failure does not undo. The clock refuses once the query is written.
    let mut fs = failing(None, false);
    let mut clock = FailingClock {
        good: QUERY_WRITTEN,
    };
    let (mut randomness, mut streams) = (PatternRandomness::default(), MemoryStreams::new());
    let env = env();
    let mut host = Host {
        fs: &mut fs,
        env: &env,
        clock: &mut clock,
        randomness: &mut randomness,
        streams: &mut streams,
    };
    let answer = value(&Bridge::read(&mut host, QUERY.as_bytes()));
    let stdout = String::from_utf8(streams.written(StreamName::Stdout).to_vec()).unwrap();
    assert!(
        stdout.contains(r#""event":"query""#),
        "the query was written: {stdout}"
    );
    assert_eq!(answer["outcome"]["code"], "port.clock_refused");
    assert_eq!(answer["recorded"], json!(true), "{answer}");
}

/// How many clock readings a read takes up to and including its query line.
const QUERY_WRITTEN: u32 = 5;

#[test]
fn successful_start_reports_ambiguous_placement_and_abort_preserves_the_other_receipt() {
    let mut world = World::new();
    let mut fs = failing(None, false);
    fs.race_receipt = true;
    let mut bridge = Bridge::new();
    let mut host = Host {
        fs: &mut fs,
        env: &world.env,
        clock: &mut world.clock,
        randomness: &mut world.randomness,
        streams: &mut world.streams,
    };
    let started = value(&bridge.start(&mut host, COUNT.as_bytes(), br#"{"argv":["count"]}"#));
    assert_eq!(started["outcome"]["code"], "run.started");
    let run = u32::try_from(started["run"].as_u64().unwrap()).unwrap();
    let other = fs.other_receipt.clone().unwrap();
    assert_eq!(fs.read(&other).unwrap(), b"other writer\n");
    assert_eq!(started["left"], json!([other]));
    let aborted = value(&bridge.abort(&mut fs, run));
    assert_eq!(
        aborted["left"],
        json!([]),
        "the successfully removed bundle was this run's"
    );
    assert_eq!(fs.read(&other).unwrap(), b"other writer\n");
}

#[test]
fn discovery_reports_ambiguous_placement() {
    check_placement_result(20, br#"{"argv":["--help"]}"#, "run.discovered");
}

#[test]
fn abandoned_start_reports_ambiguous_placement() {
    check_placement_result(4, br#"{"argv":["count"]}"#, "run.abandoned");
}

fn check_placement_result(good: u32, argv: &[u8], expected: &str) {
    let cleanup_fails = expected == "run.abandoned";
    let mut fs = failing(None, cleanup_fails);
    fs.race_receipt = true;
    let mut clock = FailingClock { good };
    let mut world = World::new();
    let mut host = Host {
        fs: &mut fs,
        env: &world.env,
        clock: &mut clock,
        randomness: &mut world.randomness,
        streams: &mut world.streams,
    };
    let response = value(&Bridge::new().start(&mut host, COUNT.as_bytes(), argv));
    assert_eq!(response["outcome"]["code"], expected, "{response}");
    let other = fs.other_receipt.clone().unwrap();
    let mut expected_paths = Vec::new();
    if cleanup_fails {
        let receipt = response["line"]["paths"]["receipt"].as_str().unwrap();
        assert!(fs.metadata(receipt).is_ok());
        expected_paths.push(receipt.to_owned());
        // The same removal fault also kept the temporary ignore file made during placement.
        let directory = "/work/.parley-vous";
        let temporary = fs
            .list_dir(directory)
            .unwrap()
            .into_iter()
            .find(|name| {
                std::path::Path::new(name)
                    .extension()
                    .is_some_and(|ext| ext == "tmp")
            })
            .unwrap();
        expected_paths.push(format!("{directory}/{temporary}"));
    }
    expected_paths.push(other.clone());
    assert_eq!(response["left"], json!(expected_paths));
    assert_eq!(fs.read(&other).unwrap(), b"other writer\n");
}

#[test]
fn a_started_run_reports_an_empty_placement_list_when_nothing_was_left() {
    for argv in [
        br#"{"argv":["count"]}"#.as_slice(),
        br#"{"argv":["--help"]}"#.as_slice(),
    ] {
        let response =
            value(&Bridge::new().start(&mut World::new().host(), COUNT.as_bytes(), argv));
        assert_eq!(response["left"], json!([]));
    }
}

#[test]
fn an_abandoned_human_run_never_reports_a_suppressed_bootstrap() {
    for (argv, expect_line) in [
        (json!(["count", "--human"]), false),
        (json!(["count"]), true),
    ] {
        let mut fs = failing(None, true);
        let mut clock = FailingClock { good: 3 };
        let (mut randomness, mut streams) = (PatternRandomness::default(), MemoryStreams::new());
        let env = env();
        let mut host = Host {
            fs: &mut fs,
            env: &env,
            clock: &mut clock,
            randomness: &mut randomness,
            streams: &mut streams,
        };
        let result = value(&Bridge::new().start(
            &mut host,
            COUNT.as_bytes(),
            json!({"argv":argv}).to_string().as_bytes(),
        ));
        assert_eq!(result["outcome"]["code"], "run.abandoned");
        assert_eq!(!streams.written(StreamName::Stdout).is_empty(), expect_line);
        assert_eq!(result.get("line").is_some(), expect_line);
    }
}

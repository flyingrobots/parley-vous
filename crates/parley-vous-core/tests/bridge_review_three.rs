//! Codex review of PR #366, round 3 (flyingrobots/parley-vous#311): a member name `serde_json`
//! reserves passes through the core unchanged; one start reads each variable once, placement
//! included; a read that failed after its query and ended says its status.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod bridge_world;

use core::cell::Cell;

use bridge_world::{PatternRandomness, WALL, World};
use parley_vous_core::bridge::{Bridge, Host};
use parley_vous_core::memory::{MemoryEnvironment, MemoryStreams};
use parley_vous_core::messages::from_line;
use parley_vous_core::port::{Clock, EnvError, Environment, MonotonicNanos, UnixMillis};
use serde_json::{Value, json};

const COUNT: &str = r#"{"tool":"count","version":"0.1.0","commands":[{"name":"count","intent":"count what it is given","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":["--token"],"emits":[{"id":"count.result","version":"1.0.0","schema":{"type":"object"}}]}]}"#;
const QUERY: &str = r#"{"query":{"event":"query","asker":{"tool":"agent"},"view":"what-ran","window":{"axis":"writer_t","from":0,"to":9007199254740991},"_schema":{"id":"parley-vous.query","version":"2.0.0"}},"authority":{"selection":{"kind":"named","id":"local-user","version":"1.0.0"},"host":{"kind":"established","allowBuiltinDiscovery":true},"sources":{"builtinDiscovery":true}}}"#;

fn value(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).expect("a result is JSON")
}

// ---------------------------------------------------------------------------------------------
// 1. `$serde_json::private::RawValue` is a member name like any other
// ---------------------------------------------------------------------------------------------

/// A record whose member is named with `serde_json`'s private raw-value key, spelt plainly.
const RAW_MEMBER: &str = r#"{"event":"result","x":{"$serde_json::private::RawValue":"[1,2]"},"_schema":{"id":"count.result","version":"1.0.0"}}"#;

#[test]
fn the_raw_value_key_is_refused_by_the_bridge_and_writes_nothing() {
    // Oracle: the core's reserved-key rule (`messages::from_line`), which covers the private
    // number key and the private raw-value key alike: a payload carrying either, at any depth, is
    // not one the core reads (`bridge.payload_unreadable`), whatever features `serde_json` has.
    let mut world = World::new();
    let mut bridge = Bridge::new();
    let started = value(&bridge.start(
        &mut world.host(),
        COUNT.as_bytes(),
        br#"{"argv":["count"]}"#,
    ));
    let run = u32::try_from(started["run"].as_u64().unwrap()).unwrap();
    let before = world.stdout();
    let request = format!(r#"{{"record":{RAW_MEMBER},"route":"stdout"}}"#);
    let emitted = value(&bridge.emit(&mut world.host(), run, request.as_bytes()));
    assert_eq!(
        emitted["outcome"]["code"], "bridge.payload_unreadable",
        "{emitted}"
    );
    assert_eq!(world.stdout(), before, "nothing of the record is written");
}

#[test]
fn the_raw_value_key_is_refused_by_the_writer_and_the_line_check() {
    // Oracle: the same rule, where the writer reads a record's text and checks a line.
    use parley_vous_core::write::{Record, Refusal, check_line};
    assert!(matches!(
        Record::parse(RAW_MEMBER),
        Err(Refusal::Unreadable(_))
    ));
    let line = RAW_MEMBER.replace(
        r#""event":"result","#,
        r#""event":"result","t":1,"seq":2,"run":"r","#,
    );
    assert!(
        matches!(check_line(&line), Err(Refusal::Unreadable(_))),
        "{line}"
    );
    assert!(from_line::<Value>(&line).is_err(), "from_line refuses it");
}

#[test]
fn the_raw_value_key_is_beyond_the_readers_limits_as_the_number_key_is() {
    // Oracle: read_quarantine's case for the private number key: kept verbatim, not a record.
    use parley_vous_core::read::{DefectCode, LineOutcome, scan_line};
    for line in [
        r#"{"event":"result","t":1,"seq":2,"run":"r","x":{"$serde_json::private::RawValue":"[1,2]"},"_schema":{"id":"count.result","version":"1.0.0"}}"#,
        r#"{"event":"result","t":1,"seq":2,"run":"r","a":[{"\u0024serde_json::private::RawValue":"1"}],"_schema":{"id":"count.result","version":"1.0.0"}}"#,
    ] {
        let LineOutcome::Defect(defect) = scan_line("r.jsonl", 1, line.as_bytes()) else {
            panic!("a record: {line}");
        };
        assert_eq!(defect.code, DefectCode::BeyondReaderLimit, "{line}");
    }
}

#[test]
fn a_line_with_the_raw_value_key_and_no_seq_is_held_back_by_the_scan_naming_its_run() {
    // Oracle: the reader's own scan, not `from_line`: a line that names its run and has no `seq`
    // is `line.no_envelope` unless the scan finds a reserved key first, which holds it beyond the
    // reader's limits and keeps its run.
    use parley_vous_core::read::{DefectCode, LineOutcome, scan_line};
    let line = r#"{"event":"result","t":1,"run":"named-run","x":{"$serde_json::private::RawValue":"[1,2]"},"_schema":{"id":"count.result","version":"1.0.0"}}"#;
    let LineOutcome::Defect(defect) = scan_line("r.jsonl", 1, line.as_bytes()) else {
        panic!("a record: {line}");
    };
    assert_eq!(
        (defect.code, defect.run.as_deref()),
        (DefectCode::BeyondReaderLimit, Some("named-run"))
    );
}

// ---------------------------------------------------------------------------------------------
// 2. One start reads each variable once, placement included
// ---------------------------------------------------------------------------------------------

/// The transcript's environment, but `XDG_STATE_HOME` is `/state-first` on its first lookup and
/// `/state-second` after.
struct Changing {
    inner: MemoryEnvironment,
    reads: Cell<u32>,
}

impl Environment for Changing {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        if name == "XDG_STATE_HOME" {
            self.reads.set(self.reads.get() + 1);
            let value = if self.reads.get() == 1 {
                "/state-first"
            } else {
                "/state-second"
            };
            return Ok(Some(value.to_owned()));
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
fn a_declared_secret_variable_is_read_once_for_the_whole_start_placement_included() {
    // Oracle: spec §5.3: a declared secret's value is never written. `XDG_STATE_HOME` is declared;
    // with the repository unwritable, placement falls back to the state directory, which must be
    // the one value read, a secret, never a second answer the run does not know.
    let declaration = COUNT.replace(r#"["--token"]"#, r#"["XDG_STATE_HOME"]"#);
    let mut world = World::new();
    world.fs.0.make_read_only("/work").unwrap();
    let env = Changing {
        inner: world.env.clone(),
        reads: Cell::new(0),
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
    // The one value read is a declared secret, so no receipt path may carry it: the run cannot
    // start (spec §3.2), and neither the value read nor a second one appears anywhere.
    assert_eq!(
        value(result.as_bytes())["outcome"]["code"],
        "startup.secret_in_path",
        "{result}"
    );
    for (what, text) in [
        ("result", &result),
        ("stdout", &world.stdout()),
        ("stderr", &world.stderr()),
    ] {
        assert!(!text.contains("state-second"), "{what}: {text}");
        assert!(!text.contains("state-first"), "{what}: {text}");
    }
    assert_eq!(env.reads.get(), 1, "XDG_STATE_HOME is read once");
}

// ---------------------------------------------------------------------------------------------
// 3. A read that failed after its query, and ended, says its status
// ---------------------------------------------------------------------------------------------

/// A clock that refuses one reading, the `refuse`-th (from 1), and reads [`WALL`] otherwise.
struct Hiccup {
    readings: u32,
    refuse: u32,
}

impl Clock for Hiccup {
    fn wall(&mut self) -> UnixMillis {
        self.readings += 1;
        UnixMillis::new(if self.readings == self.refuse {
            -1
        } else {
            WALL
        })
    }
    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}

#[test]
fn a_read_that_failed_after_its_query_and_ended_says_its_status() {
    // Oracle: write::Run::end: a run whose clock refused a line ends with status 4 (spec §5.4).
    // The clock refuses the step after the query (its sixth reading), then recovers, so the read's
    // cleanup `end` is written.
    let mut fs = World::new().fs;
    let mut clock = Hiccup {
        readings: 0,
        refuse: 6,
    };
    let (mut randomness, mut streams) = (PatternRandomness::default(), MemoryStreams::new());
    let env = World::new().env;
    let mut host = Host {
        fs: &mut fs,
        env: &env,
        clock: &mut clock,
        randomness: &mut randomness,
        streams: &mut streams,
    };
    let answer = value(&Bridge::read(&mut host, QUERY.as_bytes()));
    let stdout = String::from_utf8(
        streams
            .written(parley_vous_core::port::StreamName::Stdout)
            .to_vec(),
    )
    .unwrap();
    assert!(
        stdout.contains(r#""event":"end""#),
        "the read ended: {stdout}"
    );
    assert_eq!(answer["outcome"]["code"], "port.clock_refused", "{answer}");
    assert_eq!(
        (&answer["recorded"], &answer["status"]),
        (&json!(true), &json!(4))
    );
}

#[test]
fn a_read_whose_query_the_clock_refused_and_that_ended_says_its_status() {
    // Oracle: write::Run::end, as above: the clock refuses the query record itself (its fifth
    // reading), then recovers, so the cleanup `end` is written with status 4; the query was not
    // written, so `recorded` is absent.
    let mut fs = World::new().fs;
    let mut clock = Hiccup {
        readings: 0,
        refuse: 5,
    };
    let (mut randomness, mut streams) = (PatternRandomness::default(), MemoryStreams::new());
    let env = World::new().env;
    let mut host = Host {
        fs: &mut fs,
        env: &env,
        clock: &mut clock,
        randomness: &mut randomness,
        streams: &mut streams,
    };
    let answer = value(&Bridge::read(&mut host, QUERY.as_bytes()));
    let stdout = String::from_utf8(
        streams
            .written(parley_vous_core::port::StreamName::Stdout)
            .to_vec(),
    )
    .unwrap();
    assert!(
        !stdout.contains(r#""event":"query""#),
        "the query was refused: {stdout}"
    );
    assert!(
        stdout.contains(r#""event":"end""#),
        "the read ended: {stdout}"
    );
    assert_eq!(answer["outcome"]["code"], "port.clock_refused", "{answer}");
    assert_eq!(
        (answer.get("recorded"), &answer["status"]),
        (None, &json!(4))
    );
}

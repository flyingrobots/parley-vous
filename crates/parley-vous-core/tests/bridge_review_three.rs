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
const QUERY: &str = r#"{"query":{"event":"query","asker":{"tool":"agent"},"view":"what-ran","window":{"from":0,"to":9007199254740991},"_schema":{"id":"parley-vous.query","version":"1.0.0"}}}"#;

fn value(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).expect("a result is JSON")
}

// ---------------------------------------------------------------------------------------------
// 1. `$serde_json::private::RawValue` is a member name like any other
// ---------------------------------------------------------------------------------------------

#[test]
fn a_member_named_like_serde_jsons_raw_value_token_passes_through_the_writer_and_the_reader() {
    // Oracle: spec §1.5: a member name is text. `serde_json`'s `raw_value` feature reads an object
    // whose first key is this token as the JSON its string holds; the core never does.
    let mut world = World::new();
    let mut bridge = Bridge::new();
    let started = value(&bridge.start(
        &mut world.host(),
        COUNT.as_bytes(),
        br#"{"argv":["count"]}"#,
    ));
    let run = u32::try_from(started["run"].as_u64().unwrap()).unwrap();
    let request = br#"{"record":{"event":"result","x":{"$serde_json::private::RawValue":"[1,2]"},"_schema":{"id":"count.result","version":"1.0.0"}},"route":"stdout"}"#;
    let emitted = value(&bridge.emit(&mut world.host(), run, request));
    assert_eq!(emitted["outcome"]["code"], "write.written", "{emitted}");
    let stdout = world.stdout();
    let line = stdout.lines().nth(1).unwrap();
    assert!(
        line.contains(r#""x":{"$serde_json::private::RawValue":"[1,2]"}"#),
        "the writer: {line}"
    );
    let read: Value = from_line(line).unwrap();
    assert_eq!(
        read["x"],
        json!({"$serde_json::private::RawValue": "[1,2]"}),
        "the reader"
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
    for (what, text) in [
        ("result", &result),
        ("stdout", &world.stdout()),
        ("stderr", &world.stderr()),
    ] {
        assert!(!text.contains("state-second"), "{what}: {text}");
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

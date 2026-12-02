//! A record nested without end is refused, not a crash, whatever the run declared as secrets and
//! however the record is scrubbed. `serde_json`'s own drop of a value is recursive, so the tests
//! hand the deep value over and never drop one themselves.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::memory::{MemoryClock, MemoryRandomness};
use parley_vous_core::port::{MonotonicNanos, UnixMillis};
use parley_vous_core::write::{LineWriter, MAX_DEPTH, Record, Refusal, RunId, Scrub, SecretSet};
use serde_json::{Map, Value, json};

fn nested(levels: usize, array: bool) -> Map<String, Value> {
    let mut deep = Value::String("hunter2".into());
    for _ in 0..levels {
        deep = if array {
            Value::Array(vec![deep])
        } else {
            let mut m = Map::new();
            m.insert("a".into(), deep);
            Value::Object(m)
        };
    }
    let mut map = Map::new();
    map.insert("event".into(), json!("x"));
    map.insert("_schema".into(), json!({"id": "x.y", "version": "1"}));
    map.insert("deep".into(), deep);
    map
}

#[test]
fn a_record_nested_beyond_the_limit_is_refused_before_anything_walks_it() {
    for levels in [MAX_DEPTH, 1_000, 5_000, 100_000] {
        for array in [true, false] {
            let refused = Record::from_map(nested(levels, array)).unwrap_err();
            assert_eq!(refused, Refusal::TooDeep, "{levels} levels, array: {array}");
        }
    }
}

#[test]
fn a_record_at_the_limit_is_written_and_scrubbed_with_or_without_secrets() {
    // The line's own object is the first level: 126 wrappers below it make 127.
    for secrets in [&[][..], &["hunter2"][..]] {
        for how in [Scrub::Tool, Scrub::Writer { verbatim: &[] }] {
            let mut now = MemoryClock::new(UnixMillis::new(5), MonotonicNanos::new(0));
            let run = RunId::generate(&mut now, &mut MemoryRandomness::from_seed(1));
            let mut w = LineWriter::new(run, SecretSet::new(secrets.iter().copied()));
            let record = Record::from_map(nested(MAX_DEPTH - 1, true)).expect("at the limit");
            let line = w.line(&mut now, &record, &how).expect("written");
            assert_eq!(line.text().contains("hunter2"), secrets.is_empty());
        }
    }
}

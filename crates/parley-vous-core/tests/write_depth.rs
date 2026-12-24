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

// --- the other two constructors ---

use parley_vous_core::messages::{Error, Producer, SchemaRef};

/// Drops a value without recursing.
fn dismantle(value: Option<Value>) {
    let mut stack: Vec<Value> = value.into_iter().collect();
    while let Some(next) = stack.pop() {
        match next {
            Value::Array(items) => stack.extend(items),
            Value::Object(members) => stack.extend(members.into_iter().map(|(_, v)| v)),
            _ => {}
        }
    }
}

fn message_nested(levels: usize) -> Error {
    // The message's own object is level 1, so `measured` holding `levels` arrays is `1 + levels`.
    let mut deep = Value::Null;
    for _ in 0..levels {
        deep = Value::Array(vec![deep]);
    }
    Error {
        event: "error".into(),
        t: 0,
        seq: 0,
        run: String::new(),
        code: "x.y".into(),
        problem: "p".into(),
        measured: Some(deep),
        limit: None,
        remedy: None,
        remedy_target: None,
        retryable: None,
        schema: SchemaRef {
            id: "parley-vous.error".into(),
            version: "1.0.0".into(),
        },
        producer: Producer {
            tool: "test".into(),
            v: "0.0.0".into(),
            hostname: "localhost".into(),
            pid: None,
            instance: None,
        },
        extra: Map::new(),
    }
}

#[test]
fn a_message_nested_beyond_the_limit_is_refused_before_it_is_serialised() {
    // `serde_json` serialises, drops and clones recursively, so a message nested far enough aborts
    // the process unless the depth is bounded first. The test takes what it built apart one level
    // at a time for the same reason: dropping a value 100,000 levels deep overflows the stack.
    for levels in [MAX_DEPTH, 128, 1_000, 5_000, 100_000] {
        let mut message = message_nested(levels);
        assert_eq!(
            Record::from_message(&message).unwrap_err(),
            Refusal::TooDeep,
            "{levels}"
        );
        dismantle(message.measured.take());
    }
}

#[test]
fn a_message_at_the_limit_is_taken() {
    // 127 levels: the message's object and 126 arrays.
    let message = message_nested(MAX_DEPTH - 1);
    assert!(Record::from_message(&message).is_ok());
    let mut beyond = message_nested(MAX_DEPTH);
    assert_eq!(Record::from_message(&beyond).unwrap_err(), Refusal::TooDeep);
    dismantle(beyond.measured.take());
}

#[test]
fn a_text_nested_beyond_the_limit_is_too_deep_not_unreadable() {
    for levels in [MAX_DEPTH, 128, 1_000, 5_000, 100_000] {
        let text = format!(
            r#"{{"event":"x","_schema":{{"id":"x.y","version":"1"}},"deep":{}{}}}"#,
            "[".repeat(levels),
            "]".repeat(levels)
        );
        assert_eq!(
            Record::parse(&text).unwrap_err(),
            Refusal::TooDeep,
            "{levels}"
        );
    }
    let at_limit = format!(
        r#"{{"event":"x","_schema":{{"id":"x.y","version":"1"}},"deep":{}{}}}"#,
        "[".repeat(MAX_DEPTH - 1),
        "]".repeat(MAX_DEPTH - 1)
    );
    assert!(Record::parse(&at_limit).is_ok());
}

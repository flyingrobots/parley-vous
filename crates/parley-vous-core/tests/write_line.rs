//! Writing one line: the envelope (`t` from the clock, the single `seq`, the run id from
//! randomness), the text of the line, and what the writer refuses to write (spec §1.3, §1.5).
//!
//! Every test runs through the in-memory ports.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::memory::{MemoryClock, MemoryRandomness};
use parley_vous_core::messages::{End, Error, Producer, SchemaRef};
use parley_vous_core::port::{MonotonicNanos, UnixMillis};
use parley_vous_core::write::{
    IntegerFault, LineWriter, Record, Refusal, RunId, Scrub, SecretSet, Violation, check_line,
};
use serde_json::{Value, json};

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn clock(wall: i64) -> MemoryClock {
    MemoryClock::new(UnixMillis::new(wall), MonotonicNanos::new(0))
}

fn writer(clock: &mut MemoryClock, seed: u64) -> LineWriter {
    let run = RunId::generate(clock, &mut MemoryRandomness::from_seed(seed));
    LineWriter::new(run, SecretSet::none())
}

/// Takes `seq` 0, which is the bootstrap line's: every other message's `seq` is at least 1.
fn bootstrapped(clock: &mut MemoryClock, seed: u64) -> LineWriter {
    let mut w = writer(clock, seed);
    let line = w
        .line(clock, &record(STEP), &Scrub::Tool)
        .expect("the first line");
    assert_eq!(line.seq(), 0);
    w
}

fn record(text: &str) -> Record {
    Record::parse(text).expect("a record")
}

const STEP: &str =
    r#"{"event":"result","files":4,"_schema":{"id":"count.result","version":"1.0.0"}}"#;

fn end(status: i64) -> End {
    End {
        event: "end".into(),
        t: 0,
        seq: 0,
        run: String::new(),
        status,
        receipt: "/r/x.jsonl".into(),
        redacted: false,
        schema: SchemaRef {
            id: "parley-vous.end".into(),
            version: "1.0.0".into(),
        },
        producer: Producer {
            tool: "test".into(),
            v: "0.0.0".into(),
            hostname: "localhost".into(),
            pid: None,
            instance: None,
        },
        extra: serde_json::Map::new(),
    }
}

fn error() -> Error {
    Error {
        event: "error".into(),
        t: 0,
        seq: 0,
        run: String::new(),
        code: "x.y".into(),
        problem: "p".into(),
        measured: None,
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
        extra: serde_json::Map::new(),
    }
}

// --- the run id ---

#[test]
fn a_run_id_is_ten_characters_of_the_clock_and_sixteen_of_randomness() {
    let mut now = clock(1_796_181_228_332);
    let id = RunId::generate(&mut now, &mut MemoryRandomness::from_seed(7));
    assert_eq!(id.as_str().len(), 26);
    let mut time = 1_796_181_228_332_u64;
    let mut head = [0_u8; 10];
    for slot in head.iter_mut().rev() {
        *slot = CROCKFORD[usize::try_from(time % 32).expect("small")];
        time /= 32;
    }
    assert_eq!(
        &id.as_str()[..10],
        std::str::from_utf8(&head).expect("ascii")
    );
    // The sixteen characters are the low five bits of sixteen bytes of the generator.
    let mut bytes = [0_u8; 16];
    parley_vous_core::port::Randomness::fill(&mut MemoryRandomness::from_seed(7), &mut bytes);
    let tail: String = bytes
        .iter()
        .map(|b| char::from(CROCKFORD[usize::from(b & 31)]))
        .collect();
    assert_eq!(&id.as_str()[10..], tail);
}

#[test]
fn a_run_id_is_a_function_of_the_two_readings_alone() {
    // flyingrobots/parley-vous#206: a test that declares a short secret can collide with a run id
    // that was random. Under the ports it is not: the same readings are the same id, so a test
    // that must avoid a collision, or must have one, says so once and gets it every time.
    let ids = |seed: u64| {
        RunId::generate(
            &mut clock(1_700_000_000_000),
            &mut MemoryRandomness::from_seed(seed),
        )
    };
    assert_eq!(ids(3), ids(3));
    assert_ne!(ids(3), ids(4));
    let holding_forty_two = (0..300).filter(|s| ids(*s).as_str().contains("42")).count();
    assert_eq!(
        holding_forty_two,
        (0..300).filter(|s| ids(*s).as_str().contains("42")).count()
    );
    let id = ids(3);
    let secret = id.as_str().get(14..16).expect("two characters").to_owned();
    assert!(SecretSet::new([secret.as_str()]).occurs_in(id.as_str()));
}

#[test]
fn run_ids_sort_by_the_time_they_were_made() {
    let at = |ms| RunId::generate(&mut clock(ms), &mut MemoryRandomness::from_seed(1));
    assert!(at(1_000) < at(1_001));
    assert!(at(1_700_000_000_000) < at(1_700_000_000_001));
}

#[test]
fn a_clock_reading_a_run_id_cannot_hold_is_clamped_to_the_nearest_it_can() {
    let at = |ms| RunId::generate(&mut clock(ms), &mut MemoryRandomness::from_seed(1));
    assert_eq!(&at(-5).as_str()[..10], "0000000000");
    assert_eq!(&at(i64::MIN).as_str()[..10], "0000000000");
    assert_eq!(&at((1 << 48) - 1).as_str()[..10], "7ZZZZZZZZZ");
    assert_eq!(&at(1 << 48).as_str()[..10], "7ZZZZZZZZZ");
    assert_eq!(&at(i64::MAX).as_str()[..10], "7ZZZZZZZZZ");
}

// --- the envelope ---

#[test]
fn a_line_opens_with_its_event_and_envelope_and_ends_with_its_schema() {
    let mut now = clock(1_796_181_228_333);
    let mut w = writer(&mut now, 7);
    let run = w.id().to_owned();
    let line = w
        .line(&mut now, &record(STEP), &Scrub::Tool)
        .expect("written");
    assert_eq!(
        line.text(),
        format!(
            r#"{{"event":"result","t":1796181228333,"seq":0,"run":"{run}","producer":{{"tool":"unknown","v":"0.0.0","hostname":"unknown"}},"files":4,"_schema":{{"id":"count.result","version":"1.0.0"}}}}"#
        )
    );
    assert_eq!((line.seq(), line.t()), (0, 1_796_181_228_333));
}

#[test]
fn every_line_takes_the_next_value_of_one_sequence() {
    let mut now = clock(10);
    let mut w = writer(&mut now, 1);
    let seqs: Vec<u64> = (0..5)
        .map(|_| {
            w.line(&mut now, &record(STEP), &Scrub::Tool)
                .expect("ok")
                .seq()
        })
        .collect();
    assert_eq!(seqs, [0, 1, 2, 3, 4]);
    assert_eq!(w.next_seq(), 5);
}

#[test]
fn t_is_read_from_the_clock_for_each_line() {
    let mut now = clock(100);
    let mut w = writer(&mut now, 1);
    let first = w.line(&mut now, &record(STEP), &Scrub::Tool).expect("ok");
    now.set_wall(UnixMillis::new(250));
    let second = w.line(&mut now, &record(STEP), &Scrub::Tool).expect("ok");
    assert_eq!((first.t(), second.t()), (100, 250));
    // The wall clock may move back; the sequence is what orders a run (§1.3), and `t` says what
    // the clock said.
    now.set_wall(UnixMillis::new(90));
    let third = w.line(&mut now, &record(STEP), &Scrub::Tool).expect("ok");
    assert_eq!((third.t(), third.seq()), (90, 2));
}

#[test]
fn t_is_exactly_the_reading_when_the_reading_is_a_time_a_line_can_hold() {
    // Owner ruling 2026-12-02: `t` is what the clock said, from 0 to 2^53-1, however large.
    for reading in [0, 1, (1_i64 << 48) - 1, 1 << 48, (1 << 53) - 1] {
        let mut now = clock(reading);
        let mut w = writer(&mut now, 1);
        let line = w
            .line(&mut now, &record(STEP), &Scrub::Tool)
            .expect("written");
        assert_eq!(i64::try_from(line.t()), Ok(reading), "{reading}");
        assert!(
            line.text().contains(&format!("\"t\":{reading},")),
            "{}",
            line.text()
        );
        assert_eq!(check_line(line.text()), Ok(()), "{reading}");
    }
}

#[test]
fn a_reading_a_line_cannot_hold_refuses_the_line_and_takes_no_seq() {
    // A later part ends the run as a failed port, exit status 4 (§5.4): the clock gave nothing
    // the protocol can state as `t`.
    for reading in [-1, i64::MIN, 1 << 53, i64::MAX] {
        let mut now = clock(0);
        let mut w = bootstrapped(&mut now, 1);
        now.set_wall(UnixMillis::new(reading));
        assert_eq!(
            w.line(&mut now, &record(STEP), &Scrub::Tool).unwrap_err(),
            Refusal::ClockOutOfRange { reading },
            "{reading}"
        );
        assert_eq!(w.next_seq(), 1, "{reading}");
        now.set_wall(UnixMillis::new(7));
        assert_eq!(
            w.line(&mut now, &record(STEP), &Scrub::Tool)
                .expect("ok")
                .seq(),
            1
        );
    }
}

#[test]
fn a_refused_record_takes_no_seq_and_leaves_no_gap() {
    let mut now = clock(10);
    let mut w = writer(&mut now, 1);
    assert_eq!(
        w.line(&mut now, &record(STEP), &Scrub::Tool)
            .expect("ok")
            .seq(),
        0
    );
    let refused = w.line(
        &mut now,
        &Record::from_message(&end(256)).expect("record"),
        &Scrub::Writer { verbatim: &[] },
    );
    assert!(refused.is_err());
    assert_eq!(w.next_seq(), 1);
    assert_eq!(
        w.line(&mut now, &record(STEP), &Scrub::Tool)
            .expect("ok")
            .seq(),
        1
    );
}

#[test]
fn a_line_is_one_line_whatever_the_record_holds() {
    let mut now = clock(5);
    let mut w = writer(&mut now, 1);
    let awkward = json!({
        "event": "result",
        "text": "line one\nline two\r\n\t\u{0}\u{1f}\u{7f}\u{2028} \"quoted\" \\ é 😀",
        "list": ["a\nb", {"k\n": "v\u{8}"}],
        "_schema": {"id": "x.y", "version": "1.0.0"}
    });
    let line = w
        .line(
            &mut now,
            &Record::parse(&awkward.to_string()).expect("record"),
            &Scrub::Tool,
        )
        .expect("written");
    assert!(!line.text().contains(['\n', '\r']), "{}", line.text());
    assert!(line.to_bytes().ends_with(b"\n"));
    assert_eq!(line.to_bytes().split(|b| *b == b'\n').count(), 2);
    let back: Value = serde_json::from_str(line.text()).expect("one JSON value");
    assert_eq!(back["text"], awkward["text"]);
    assert_eq!(back["list"], awkward["list"]);
}

#[test]
fn three_hundred_random_records_each_come_out_as_one_json_line() {
    // PE-12a: whatever a record contains, the line is JSON and reads back to the same strings.
    let mut now = clock(5);
    let mut w = writer(&mut now, 9);
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let pool: Vec<char> =
        "ab \n\r\t\"\\/\u{0}\u{1}\u{1f}\u{7f}\u{80}é\u{2028}\u{2029}\u{ffff}😀{}[],:"
            .chars()
            .collect();
    for _ in 0..300 {
        let text: String = (0..(next() % 40))
            .map(|_| {
                pool[usize::try_from(next() % u64::try_from(pool.len()).expect("small"))
                    .expect("small")]
            })
            .collect();
        let body = json!({"event": "result", "s": text, "k": {text.clone(): 1}, "_schema": {"id": "x.y", "version": "1"}});
        let line = w
            .line(
                &mut now,
                &Record::parse(&body.to_string()).expect("record"),
                &Scrub::Tool,
            )
            .expect("written");
        assert!(!line.text().contains(['\n', '\r']));
        let back: Value = serde_json::from_str(line.text()).expect("JSON");
        assert_eq!(back["s"], body["s"]);
        assert_eq!(back["k"], body["k"]);
    }
}

// --- what a record may carry ---

#[test]
fn a_record_may_not_carry_what_the_writer_owns() {
    for owned in ["t", "seq", "run"] {
        let text =
            format!(r#"{{"event":"result","{owned}":1,"_schema":{{"id":"x.y","version":"1"}}}}"#);
        assert_eq!(
            Record::parse(&text).unwrap_err(),
            Refusal::OwnedMember { name: owned.into() },
            "{owned}"
        );
    }
}

#[test]
fn a_record_needs_an_event_and_a_schema() {
    for text in [
        r#"{"_schema":{"id":"x.y","version":"1"}}"#,
        r#"{"event":"","_schema":{"id":"x.y","version":"1"}}"#,
        r#"{"event":7,"_schema":{"id":"x.y","version":"1"}}"#,
    ] {
        assert_eq!(Record::parse(text).unwrap_err(), Refusal::NoEvent, "{text}");
    }
    for text in [
        r#"{"event":"x"}"#,
        r#"{"event":"x","_schema":"x.y"}"#,
        r#"{"event":"x","_schema":{"id":"x.y"}}"#,
        r#"{"event":"x","_schema":{"id":1,"version":"1"}}"#,
    ] {
        assert_eq!(
            Record::parse(text).unwrap_err(),
            Refusal::NoSchema,
            "{text}"
        );
    }
    assert!(matches!(
        Record::parse("[1]").unwrap_err(),
        Refusal::Unreadable(_)
    ));
}

// --- what §1.5 forbids ---

#[test]
fn a_float_in_an_integer_field_is_refused_however_whole() {
    let mut now = clock(5);
    let mut w = bootstrapped(&mut now, 1);
    for token in [
        "0.0",
        "1.0",
        "1e2",
        "-0",
        "-0.0",
        "256",
        "-1",
        "9007199254740993",
    ] {
        let text = format!(
            r#"{{"event":"end","status":{token},"receipt":"/p","redacted":false,"_schema":{{"id":"parley-vous.end","version":"1.0.0"}}}}"#
        );
        let refused = w.line(&mut now, &record(&text), &Scrub::Tool).unwrap_err();
        assert!(
            matches!(
                refused,
                Refusal::Invalid(Violation::Integer { ref at, .. }) if at == "/status"
            ),
            "{token}: {refused:?}"
        );
    }
    assert_eq!(w.next_seq(), 1, "a refused record takes no seq");
}

#[test]
fn an_integer_field_is_written_as_the_digits_it_was_given() {
    let mut now = clock(5);
    let mut w = bootstrapped(&mut now, 1);
    for status in [0, 1, 2, 4, 255] {
        let line = w
            .line(
                &mut now,
                &Record::from_message(&end(status)).expect("record"),
                &Scrub::Writer { verbatim: &[] },
            )
            .expect("written");
        assert!(
            line.text().contains(&format!("\"status\":{status},")),
            "{}",
            line.text()
        );
        assert_eq!(check_line(line.text()), Ok(()));
    }
}

#[test]
fn a_typed_message_outside_its_range_is_refused() {
    let mut now = clock(5);
    let mut w = bootstrapped(&mut now, 1);
    for status in [256, -1, 9_007_199_254_740_992, i64::MAX] {
        let refused = w
            .line(
                &mut now,
                &Record::from_message(&end(status)).expect("record"),
                &Scrub::Writer { verbatim: &[] },
            )
            .unwrap_err();
        assert_eq!(
            refused,
            Refusal::Invalid(Violation::Integer {
                at: "/status".into(),
                fault: IntegerFault::OutOfRange
            }),
            "{status}"
        );
    }
}

#[test]
fn a_typed_message_carries_the_writers_envelope_not_its_own() {
    let mut now = clock(77);
    let mut w = bootstrapped(&mut now, 1);
    let mut mine = end(0);
    (mine.t, mine.seq, mine.run) = (1, 99, "someone-else".into());
    let line = w
        .line(
            &mut now,
            &Record::from_message(&mine).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("written");
    let back: Value = serde_json::from_str(line.text()).expect("JSON");
    assert_eq!(
        (back["t"].as_u64(), back["seq"].as_u64()),
        (Some(77), Some(1))
    );
    assert_eq!(back["run"].as_str(), Some(w.id()));
}

#[test]
fn an_absent_optional_field_is_absent_never_null() {
    let mut now = clock(5);
    let mut w = bootstrapped(&mut now, 1);
    let line = w
        .line(
            &mut now,
            &Record::from_message(&error()).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("written");
    assert!(!line.text().contains("null"), "{}", line.text());
    // A free value may be null (§1.5 rule 3), and is kept.
    let mut e = error();
    e.measured = Some(Value::Null);
    let line = w
        .line(
            &mut now,
            &Record::from_message(&e).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("written");
    assert!(
        line.text().contains(r#""measured":null"#),
        "{}",
        line.text()
    );
}

#[test]
fn null_where_the_schema_forbids_it_is_refused() {
    let mut now = clock(5);
    let mut w = bootstrapped(&mut now, 1);
    for field in ["remedy", "remedy_target", "retryable", "code", "problem"] {
        let others = if field == "code" {
            r#""problem":"p","#
        } else if field == "problem" {
            r#""code":"x.y","#
        } else {
            r#""code":"x.y","problem":"p","#
        };
        let text = format!(
            r#"{{"event":"error",{others}"{field}":null,"_schema":{{"id":"parley-vous.error","version":"1.0.0"}}}}"#
        );
        let refused = w.line(&mut now, &record(&text), &Scrub::Tool).unwrap_err();
        assert_eq!(
            refused,
            Refusal::Invalid(Violation::Null {
                at: format!("/{field}")
            }),
            "{field}"
        );
    }
    // Null is a value of a free member and of a member no schema names.
    for member in [
        r#""measured":null"#,
        r#""limit":{"a":[null]}"#,
        r#""unnamed":null"#,
    ] {
        let text = format!(
            r#"{{"event":"error","code":"x.y","problem":"p",{member},"_schema":{{"id":"parley-vous.error","version":"1.0.0"}}}}"#
        );
        w.line(&mut now, &record(&text), &Scrub::Tool)
            .expect(member);
    }
}

#[test]
fn a_repeated_member_name_is_refused_in_any_object_at_any_depth() {
    for text in [
        r#"{"event":"result","a":1,"a":2,"_schema":{"id":"x.y","version":"1"}}"#,
        r#"{"event":"result","x":[{"b":1,"b":1}],"_schema":{"id":"x.y","version":"1"}}"#,
        r#"{"event":"result","a/b":1,"a\/b":2,"_schema":{"id":"x.y","version":"1"}}"#,
        r#"{"event":"result","a":1,"a":2,"_schema":{"id":"x.y","version":"1"}}"#,
    ] {
        assert_eq!(
            Record::parse(text).unwrap_err(),
            Refusal::Invalid(Violation::RepeatedName),
            "{text}"
        );
    }
    // Two typed members that come out as one name: an `extra` entry named like a field.
    let mut e = error();
    e.extra.insert("code".into(), json!("other"));
    assert_eq!(
        Record::from_message(&e).unwrap_err(),
        Refusal::Invalid(Violation::RepeatedName)
    );
}

#[test]
fn a_number_that_cannot_be_written_exactly_is_named_as_written_and_nothing_is_written() {
    let text = r#"{"event":"result","a":0.10000000000000001,"b":[1E-400,5],"_schema":{"id":"x.y","version":"1"}}"#;
    // From text, each number is named exactly as the tool wrote it.
    let mut now = clock(5);
    let mut w = writer(&mut now, 1);
    assert_eq!(
        w.line(&mut now, &record(text), &Scrub::Tool).unwrap_err(),
        Refusal::Unrepresentable {
            tokens: vec!["0.10000000000000001".into(), "1E-400".into()],
            withheld: 0
        }
    );
    // From a value, the same numbers, with an exponent as the value holds it; no seq is taken.
    let value: serde_json::Map<String, Value> =
        parley_vous_core::messages::from_line(text).expect("JSON");
    let refused = w
        .line(
            &mut now,
            &Record::from_map(value).expect("record"),
            &Scrub::Tool,
        )
        .unwrap_err();
    assert_eq!(
        refused,
        Refusal::Unrepresentable {
            tokens: vec!["0.10000000000000001".into(), "1e-400".into()],
            withheld: 0
        }
    );
    assert_eq!(w.next_seq(), 0);
}

#[test]
fn an_integer_in_a_free_value_is_written_exactly_beyond_the_safe_range() {
    let mut now = clock(5);
    let mut w = writer(&mut now, 1);
    let text = r#"{"event":"result","id":9007199254740993,"f":5.0,"big":1e21,"d":0.10,"neg":-0,"_schema":{"id":"x.y","version":"1"}}"#;
    let line = w
        .line(&mut now, &record(text), &Scrub::Tool)
        .expect("written");
    assert!(
        line.text().contains(
            r#""big":1000000000000000000000,"d":0.1,"f":5,"id":9007199254740993,"neg":0,"#
        ),
        "{}",
        line.text()
    );
}

#[test]
fn a_record_nested_beyond_what_the_core_writes_is_refused_not_a_crash() {
    // The depth walk is in `write_depth`, at 1,000 to 100,000 levels with and without secrets.
    let mut deep = Value::Null;
    for _ in 0..200 {
        deep = Value::Array(vec![deep]);
    }
    let mut body = serde_json::Map::new();
    body.insert("event".into(), json!("result"));
    body.insert("_schema".into(), json!({"id": "x.y", "version": "1"}));
    body.insert("deep".into(), deep);
    assert_eq!(Record::from_map(body).unwrap_err(), Refusal::TooDeep);
}

#[test]
fn a_line_the_writer_wrote_reads_back_into_the_message_it_was_built_from() {
    let mut now = clock(1_796_181_228_333);
    let mut w = bootstrapped(&mut now, 3);
    let mut sent = end(2);
    sent.redacted = true;
    let line = w
        .line(
            &mut now,
            &Record::from_message(&sent).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("written");
    let read: End = parley_vous_core::messages::from_line(line.text()).expect("an end");
    sent.producer = Producer {
        tool: "unknown".into(),
        v: "0.0.0".into(),
        hostname: "unknown".into(),
        pid: None,
        instance: None,
    };
    assert_eq!(
        read,
        End {
            t: 1_796_181_228_333,
            seq: 1,
            run: w.id().to_owned(),
            ..sent
        }
    );
    let mut problem = error();
    problem.measured = Some(json!({"n": 9_007_199_254_740_993_u64}));
    problem.remedy = Some("fix".into());
    let line = w
        .line(
            &mut now,
            &Record::from_message(&problem).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("written");
    let read: Error = parley_vous_core::messages::from_line(line.text()).expect("an error");
    assert_eq!(read.measured, problem.measured);
    assert_eq!(read.seq, 2);
}

/// Randomness that gives zeros.
struct Zeros;

impl parley_vous_core::port::Randomness for Zeros {
    fn fill(&mut self, dest: &mut [u8]) {
        dest.fill(0);
    }
}

#[test]
fn run_ids_of_ms_zero_sort_before_those_of_ms_one_and_none_is_the_placeholder() {
    // Codex full review, finding 3: ms 0 keeps its own timestamp, so ids sort by time across
    // ms 0 and ms 1 whatever their random parts; only the one all-zero id, the placeholder, is
    // never given (flyingrobots/parley-vous#362).
    for zero in 0..20 {
        for one in 0..20 {
            let at_zero = RunId::generate(&mut clock(0), &mut MemoryRandomness::from_seed(zero));
            let at_one = RunId::generate(&mut clock(1), &mut MemoryRandomness::from_seed(one));
            assert!(at_zero < at_one, "{} {}", at_zero.as_str(), at_one.as_str());
            assert_eq!(&at_zero.as_str()[..10], "0000000000");
        }
    }
    let never = RunId::generate(&mut clock(0), &mut Zeros);
    assert_ne!(never.as_str(), parley_vous_core::write::PLACEHOLDER_RUN_ID);
    assert_eq!(never.as_str(), "00000000000000000000000001");
}

//! The generated message types (`parley_vous_core::messages`, flyingrobots/parley-vous#123): real
//! Parley-vous lines each read into their type through `from_line` and write back to the same JSON
//! value, with every named field in its field and not in `extra`, and an unknown field kept at every
//! level.
//!
//! The lines come from three sources, and the fixtures' README says which message types each
//! reaches:
//!
//! - this repository's writer (`tests/fixtures/writer/`): real program output;
//! - the doctor's conforming fixtures (`scripts/fixtures/doctor/`): lines hand-modelled after the
//!   specification, not program output;
//! - the complete examples (`json` and `jsonl` fences) of the specification and of the pages that
//!   quote lines the writer and the reader produce: hand-written, and validated against the
//!   schemas by `bun run check`.
//!
//! The expected value of a line is read by `common`, a JSON reader that shares no code with
//! `serde_json`. The list of messages the tests require comes from `schemas/`, so a new schema
//! fails them until its type is registered and a line reaches it.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::as_conversions,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests; the cast is to a function pointer type"
)]

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{J, canon, parse, write};
use parley_vous_core::messages::{
    CacheHit, Command, DoctorSummary, DoctorViolation, End, Error, HistoryTransform, Lens,
    MessageSchema, Page, ReadQuery, ReceiptHead, ReceiptInputs, ReceiptOutputs, ReceiptRetention,
    ReceiptStep, Redaction, RunBootstrap, Sidecar, StartupFailed, Warning, from_line,
};
use serde::{Serialize, de::DeserializeOwned};

const WRITER_FILES: [(&str, &str); 5] = [
    (
        "files.stdout",
        include_str!("fixtures/writer/files.stdout.jsonl"),
    ),
    (
        "files.receipt",
        include_str!("fixtures/writer/files.receipt.jsonl"),
    ),
    (
        "startup-failed.stderr",
        include_str!("fixtures/writer/startup-failed.stderr.jsonl"),
    ),
    ("schema", include_str!("fixtures/writer/schema.jsonl")),
    ("help", include_str!("fixtures/writer/help.jsonl")),
];
const DOCTOR_FILES: [(&str, &str); 5] = [
    (
        "doctor receipt",
        include_str!("../../../scripts/fixtures/doctor/conforming/receipt.jsonl"),
    ),
    (
        "doctor stdout",
        include_str!("../../../scripts/fixtures/doctor/conforming/stdout.jsonl"),
    ),
    (
        "doctor stderr",
        include_str!("../../../scripts/fixtures/doctor/conforming/stderr.jsonl"),
    ),
    (
        "doctor startup stdout",
        include_str!("../../../scripts/fixtures/doctor/startup-failed/stdout.jsonl"),
    ),
    (
        "doctor startup stderr",
        include_str!("../../../scripts/fixtures/doctor/startup-failed/stderr.jsonl"),
    ),
];
const DOCUMENTS: [(&str, &str); 6] = [
    ("spec", include_str!("../../../spec/parley-vous-v0.3.md")),
    (
        "reader page",
        include_str!("../../../docs/topics/reader/README.md"),
    ),
    (
        "writer page",
        include_str!("../../../docs/topics/parley-emit/README.md"),
    ),
    (
        "doctor page",
        include_str!("../../../docs/topics/parley-read/core-doctor.md"),
    ),
    (
        "package README",
        include_str!("../../../packages/parley-vous/README.md"),
    ),
    (
        "package reference",
        include_str!("../../../docs/topics/parley-vous/reference.md"),
    ),
];
const GENERATED: &str = include_str!("../src/messages/generated.rs");

/// What reading a line through a type gave: the type's own JSON text and its `Debug` form.
struct Read {
    text: String,
    debug: String,
}
type Reader = fn(&str) -> Result<Read, String>;

fn read_as<T: DeserializeOwned + Serialize + std::fmt::Debug>(line: &str) -> Result<Read, String> {
    let value: T = from_line(line).map_err(|e| e.to_string())?;
    Ok(Read {
        text: serde_json::to_string(&value).map_err(|e| e.to_string())?,
        debug: format!("{value:?}"),
    })
}

/// Every message type, by the id its schema carries.
fn registry() -> BTreeMap<&'static str, Reader> {
    macro_rules! types {
        ($($ty:ty),* $(,)?) => {
            BTreeMap::from([$((<$ty>::SCHEMA_ID, read_as::<$ty> as Reader)),*])
        };
    }
    types!(
        CacheHit,
        Command,
        DoctorSummary,
        DoctorViolation,
        End,
        Error,
        HistoryTransform,
        Lens,
        MessageSchema,
        Page,
        ReadQuery,
        ReceiptHead,
        ReceiptInputs,
        ReceiptOutputs,
        ReceiptRetention,
        ReceiptStep,
        Redaction,
        RunBootstrap,
        Sidecar,
        StartupFailed,
        Warning
    )
}

/// The message ids of `schemas/`: one file per message, `parley-vous.<name>.schema.json`.
fn schema_ids() -> BTreeSet<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas");
    let ids: BTreeSet<String> = std::fs::read_dir(dir)
        .expect("schemas/ is readable")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".schema.json").map(str::to_owned))
        .filter(|id| id.starts_with("parley-vous."))
        .collect();
    assert!(ids.len() >= 18, "found only {ids:?}");
    ids
}

/// The names of the generated types that have an `extra` field, from the generated source.
fn types_with_extra() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut current = None;
    for line in GENERATED.lines() {
        if let Some(rest) = line.strip_prefix("pub struct ") {
            current = rest.split(' ').next().map(str::to_owned);
        } else if line.starts_with("    pub extra:") {
            found.extend(current.clone());
        }
    }
    assert!(
        !found.is_empty(),
        "no generated type with an `extra` field was found: the scan is broken"
    );
    found
}

/// The names of the types a `Debug` text shows: each capitalised word followed by ` {`.
fn type_names(debug: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let words: Vec<&str> = debug
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '{' || c == ' '))
        .collect();
    for chunk in words {
        let mut previous = "";
        for word in chunk.split(' ') {
            if (word == "{" || word.ends_with('{'))
                && previous.chars().next().is_some_and(char::is_uppercase)
            {
                names.insert(previous.to_owned());
            }
            previous = word;
        }
    }
    names
}

/// The id a line names in `_schema.id`, if it names one.
fn id_of(line: &str) -> Option<String> {
    match parse(line).ok()? {
        J::Obj(map) => match map.get("_schema")? {
            J::Obj(schema) => match schema.get("id")? {
                J::Str(id) => Some(id.clone()),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

/// Every property name any `properties` object of the schema of `id` declares.
fn declared(id: &str) -> BTreeSet<String> {
    fn walk(value: &J, under_properties: bool, out: &mut BTreeSet<String>) {
        match value {
            J::Obj(map) => {
                for (key, inner) in map {
                    if under_properties {
                        out.insert(key.clone());
                    }
                    walk(inner, key == "properties" && !under_properties, out);
                }
            }
            J::Arr(items) => items.iter().for_each(|i| walk(i, false, out)),
            _ => {}
        }
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../schemas/{id}.schema.json"));
    let text = std::fs::read_to_string(path).expect("the schema is readable");
    let mut out = BTreeSet::new();
    walk(&parse(&text).expect("the schema is JSON"), false, &mut out);
    out
}

/// The keys of every `extra: {..}` map in a `Debug` text of a message.
fn extra_keys(debug: &str) -> Vec<String> {
    let chars: Vec<char> = debug.chars().collect();
    let marker: Vec<char> = "extra: {".chars().collect();
    let (mut keys, mut at) = (Vec::new(), 0);
    while at < chars.len() {
        if chars[at..].starts_with(&marker) {
            at += marker.len();
            let (mut depth, mut in_string, mut key_start) = (1_usize, false, true);
            let mut current = String::new();
            let mut reading_key = false;
            while at < chars.len() && depth > 0 {
                let c = chars[at];
                if in_string {
                    if c == '\\' {
                        if reading_key {
                            current.push(chars.get(at + 1).copied().unwrap_or(' '));
                        }
                        at += 1;
                    } else if c == '"' {
                        in_string = false;
                        if reading_key {
                            keys.push(std::mem::take(&mut current));
                            reading_key = false;
                        }
                    } else if reading_key {
                        current.push(c);
                    }
                } else {
                    match c {
                        '"' => {
                            in_string = true;
                            reading_key = depth == 1 && key_start;
                            key_start = false;
                        }
                        '{' | '[' | '(' => depth += 1,
                        '}' | ']' | ')' => depth -= 1,
                        ',' if depth == 1 => key_start = true,
                        _ => {}
                    }
                }
                at += 1;
            }
        } else {
            at += 1;
        }
    }
    keys
}

/// Reads `line` through `reader` and requires the oracle's value of the line, and of what the
/// type wrote, to be the same. With `declared`, also that none of those property names, which the
/// message's schema declares, landed in an `extra` map instead of a field of its own. (A key the
/// schema does not declare, such as `detail` on a warning, is rightly in `extra`.)
fn check(reader: Reader, line: &str, declared: Option<&BTreeSet<String>>) -> Result<Read, String> {
    let read = reader(line)?;
    let (want, got) = (canon(line)?, canon(&read.text)?);
    if want != got {
        return Err(format!(
            "the line and what the type wrote differ\n  line: {want}\n  type: {got}"
        ));
    }
    if let Some(declared) = declared {
        let swallowed: Vec<String> = extra_keys(&read.debug)
            .into_iter()
            .filter(|k| declared.contains(k))
            .collect();
        if !swallowed.is_empty() {
            return Err(format!(
                "{swallowed:?} are declared by the schema and were read into `extra`: {}",
                read.debug
            ));
        }
    }
    Ok(read)
}

/// How many lines of each message were read through its type, by `check`.
#[derive(Default)]
struct Tally(BTreeMap<String, usize>);

/// Reads every line of `lines` that names a `parley-vous.*` message through the registry.
fn read_all(lines: &[String], no_extra: bool, tally: &mut Tally) {
    let registry = registry();
    for line in lines {
        let Some(id) = id_of(line) else { continue };
        if !id.starts_with("parley-vous.") {
            continue; // a tool's own message (`count.result`, `theme-book.count`): no generated type
        }
        let reader = registry
            .get(id.as_str())
            .unwrap_or_else(|| panic!("{id} has no registered type"));
        let declared = declared(&id);
        if let Err(e) = check(*reader, line, no_extra.then_some(&declared)) {
            panic!("{id}: {e}\n{line}");
        }
        *tally.0.entry(id).or_default() += 1;
    }
}

fn file_lines(files: &[(&str, &str)]) -> Vec<String> {
    files
        .iter()
        .flat_map(|(_, text)| text.lines())
        .filter(|l| !l.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

/// The complete examples of a Markdown page: a `json` fence is one document, a `jsonl` fence one
/// per line. A fence with a label after `json` (an incomplete example) is not one.
fn examples(markdown: &str) -> Vec<String> {
    let (mut out, mut open, mut block) = (Vec::new(), None::<&str>, String::new());
    for line in markdown.lines() {
        match (open, line.strip_prefix("```")) {
            (None, Some(info)) if info == "json" || info == "jsonl" => {
                open = Some(if info == "json" { "json" } else { "jsonl" });
                block.clear();
            }
            (None, _) => {}
            (Some(kind), Some("")) => {
                if kind == "json" {
                    out.push(block.clone());
                } else {
                    out.extend(block.lines().map(str::to_owned));
                }
                open = None;
            }
            (Some(_), _) => {
                block.push_str(line);
                block.push('\n');
            }
        }
    }
    out
}

fn document_lines() -> Vec<String> {
    DOCUMENTS
        .iter()
        .flat_map(|(_, text)| examples(text))
        .filter(|doc| {
            parse(doc).is_ok_and(|v| matches!(&v, J::Obj(m) if m.contains_key("_schema")))
        })
        .collect()
}

fn corpus() -> Vec<String> {
    let mut all = file_lines(&WRITER_FILES);
    all.extend(file_lines(&DOCTOR_FILES));
    all.extend(document_lines());
    all
}

#[test]
fn the_registry_holds_exactly_the_messages_of_schemas() {
    let registered: BTreeSet<String> = registry().keys().map(|id| (*id).to_owned()).collect();
    assert_eq!(
        registered,
        schema_ids(),
        "a schema without a registered type, or a type without a schema"
    );
}

#[test]
fn every_message_of_schemas_is_read_by_a_line() {
    let mut tally = Tally::default();
    read_all(&corpus(), true, &mut tally);
    let read: BTreeSet<String> = tally.0.keys().cloned().collect();
    let missing: Vec<_> = schema_ids().difference(&read).cloned().collect();
    assert!(missing.is_empty(), "no line or example reaches {missing:?}");
}

/// The ids of the lines of `files` that name a `parley-vous.*` message, with how many each has.
fn ids_in(files: &[(&str, &str)]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for id in file_lines(files)
        .iter()
        .filter_map(|l| id_of(l))
        .filter(|id| id.starts_with("parley-vous."))
    {
        *counts.entry(id).or_default() += 1;
    }
    counts
}

#[test]
fn every_line_of_the_writer_and_the_doctor_round_trips_with_no_field_in_extra() {
    let mut tally = Tally::default();
    read_all(&file_lines(&WRITER_FILES), true, &mut tally);
    assert_eq!(
        tally.0.values().sum::<usize>(),
        WRITER_TYPED,
        "the writer's fixtures hold {WRITER_TYPED} lines of Parley-vous messages"
    );
    let mut doctor = Tally::default();
    read_all(&file_lines(&DOCTOR_FILES), true, &mut doctor);
    assert_eq!(doctor.0.values().sum::<usize>(), DOCTOR_TYPED);
}

/// Lines of `parley-vous.*` messages in the writer's fixtures and in the doctor's.
const WRITER_TYPED: usize = 30;
const DOCTOR_TYPED: usize = 10;

#[test]
fn only_these_messages_reach_the_tests_as_program_output() {
    // The fixtures README says the same. Every other message is reached by a hand-modelled
    // doctor line or a documentation example, and the README says so.
    let ids = ids_in(&WRITER_FILES);
    let program: Vec<&str> = ids.keys().map(String::as_str).collect();
    assert_eq!(program, PROGRAM_OUTPUT);
}
const PROGRAM_OUTPUT: [&str; 7] = [
    "parley-vous.command",
    "parley-vous.end",
    "parley-vous.receipt.head",
    "parley-vous.receipt.step",
    "parley-vous.run.bootstrap",
    "parley-vous.schema",
    "parley-vous.startup.failed",
];

#[test]
fn every_complete_example_of_the_spec_and_the_pages_round_trips_with_no_field_in_extra() {
    let lines = document_lines();
    let mut tally = Tally::default();
    read_all(&lines, true, &mut tally);
    assert_eq!(tally.0.values().sum::<usize>(), DOCUMENT_TYPED);
}
const DOCUMENT_TYPED: usize = 62;

/// Adds an unknown field to every object of `value` but the `_schema` references, which a schema
/// closes (`additionalProperties: false`).
fn with_unknown_everywhere(value: &mut J) {
    match value {
        J::Obj(map) => {
            for (key, inner) in map.iter_mut() {
                if key != "_schema" && key != "producer" {
                    with_unknown_everywhere(inner);
                }
            }
            map.insert(
                "zz_unknown".to_owned(),
                J::Obj(BTreeMap::from([("n".to_owned(), J::Num("1".to_owned()))])),
            );
        }
        J::Arr(items) => items.iter_mut().for_each(with_unknown_everywhere),
        _ => {}
    }
}

#[test]
fn an_unknown_field_is_kept_in_every_type_that_has_extra() {
    let registry = registry();
    let mut reached = BTreeSet::new();
    let mut lines = corpus();
    // Cover nested 2.0.0 shapes that the corpus's prose examples leave empty or omitted.
    lines.push(
        r#"{"event":"lens","t":1767225600000,"seq":2,"run":"01M81NYC9E28S33150VJB09002","query":{"run":"01M81NYC9E28S33150VJB09002","seq":1},"asker":{"tool":"check"},"authority":{"policy":{"id":"local-user","version":"1.0.0"},"disclosure":"authorized_scope","narrowing":"none"},"evidence":{"identity":"unidentified","stable":"unknown","sources":[{"key":"repository","kind":"receipts","location":"repository"}]},"coverage":{"scope":"window","basis":"listing","inventory":"established","examined":"whole"},"validation":{"unvalidated":0},"view":"everything","budget":{"records":100},"window":{"axis":"writer_t","from":0,"to":1767312000000},"loss":{"bound":"count_only","by":[{"kind":"folded","unit":"record","quantity":"exact","count":1}],"excluded":1,"folded":1},"runs":[{"run":"01M81NYC9E28S33150VJB09001","reported":{"terminal":"end","code":0,"source":{"run":"01M81NYC9E28S33150VJB09001","seq":2}},"assessment":{"status":"succeeded"},"folded":{"others":1,"records":1,"stands_for":["01M81NYC9E28S33150VJB09003"]}}],"records":[{"run":"01M81NYC9E28S33150VJB09001","seq":2}],"_schema":{"id":"parley-vous.lens","version":"2.0.0"},"producer":{"tool":"parley-vous","v":"0.4.0","hostname":"localhost"}}"#.to_owned(),
    );
    lines.push(
        r#"{"event":"history.transform","t":1795390370293,"seq":1,"run":"01M82SNWFCYTA4NZ7K43TESPAT","name":"drop-step-detail","sha256":"3d6f8595191136c54884fe832e0fb0242116bf967441074e7c0cf577108319f3","losses":{"known":"declared","entries":[{"pointer":"/detail","effect":"removed"}]},"producer":{"tool":"example","v":"0.4.0","hostname":"localhost"},"_schema":{"id":"parley-vous.history.transform","version":"2.0.0"}}"#.to_owned(),
    );
    for line in lines {
        let Some(id) = id_of(&line).filter(|id| id.starts_with("parley-vous.")) else {
            continue;
        };
        let mut tree = parse(&line).expect("the oracle reads the corpus");
        with_unknown_everywhere(&mut tree);
        let widened = write(&tree);
        let read = check(registry[id.as_str()], &widened, None)
            .unwrap_or_else(|e| panic!("{id}: {e}\n{widened}"));
        reached.extend(type_names(&read.debug));
    }
    // Checked here too, not only inside the scan: a test that requires nothing proves nothing.
    let with_extra = types_with_extra();
    assert!(
        with_extra.len() >= 18,
        "only {} types with extra found; the scan is broken",
        with_extra.len()
    );
    let missing: Vec<_> = with_extra.difference(&reached).cloned().collect();
    assert!(
        missing.is_empty(),
        "no line puts an unknown field into {missing:?}"
    );
}

#[test]
fn an_unknown_field_inside_a_schema_reference_is_refused() {
    let line = r#"{"event":"end","t":1,"seq":4,"run":"r","status":0,"receipt":"/p","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0","zz":1}}"#;
    assert!(from_line::<End>(line).is_err());
}

// The tests above are only worth what their helper is worth. These run the helper against readers
// that are wrong in the ways a later edit could make them, and require it to say so.

fn first_end_line() -> String {
    file_lines(&WRITER_FILES)
        .into_iter()
        .find(|l| id_of(l).as_deref() == Some("parley-vous.end"))
        .expect("an end line")
}

#[test]
fn calibration_a_type_that_drops_a_field_is_caught() {
    // A real lossy type, read through the same helper the registry uses.
    #[derive(serde::Serialize, serde::Deserialize, Debug)]
    struct OnlyEvent {
        event: String,
    }
    assert!(
        check(
            read_as::<OnlyEvent>,
            &first_end_line(),
            Some(&declared("parley-vous.end"))
        )
        .is_err()
    );
}

#[test]
fn calibration_a_reader_that_loses_a_value_is_caught() {
    fn changes_status(line: &str) -> Result<Read, String> {
        let mut read = read_as::<End>(line)?;
        read.text = read.text.replace("\"status\":0", "\"status\":1");
        Ok(read)
    }
    assert!(
        check(
            changes_status,
            &first_end_line(),
            Some(&declared("parley-vous.end"))
        )
        .is_err()
    );
}

#[test]
fn calibration_a_reader_that_puts_a_named_field_in_extra_is_caught() {
    fn swallows(line: &str) -> Result<Read, String> {
        let mut read = read_as::<End>(line)?;
        read.debug = "End { extra: {\"status\": Number(0)} }".to_owned();
        Ok(read)
    }
    assert!(
        check(
            swallows,
            &first_end_line(),
            Some(&declared("parley-vous.end"))
        )
        .is_err()
    );
    assert!(
        check(swallows, &first_end_line(), None).is_ok(),
        "the check is the no-extra one"
    );
}

#[test]
fn calibration_a_reader_that_drops_an_unknown_field_is_caught() {
    fn strip(value: &mut J) {
        match value {
            J::Obj(map) => {
                map.remove("zz_unknown");
                map.values_mut().for_each(strip);
            }
            J::Arr(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    fn drops_extra(line: &str) -> Result<Read, String> {
        let mut read = read_as::<End>(line)?;
        let mut tree = parse(&read.text)?;
        strip(&mut tree);
        read.text = write(&tree);
        Ok(read)
    }
    let mut tree = parse(&first_end_line()).expect("json");
    with_unknown_everywhere(&mut tree);
    let widened = write(&tree);
    assert!(
        check(read_as::<End>, &widened, None).is_ok(),
        "the real type keeps it"
    );
    assert!(check(drops_extra, &widened, None).is_err());
}

#[test]
fn calibration_the_oracle_does_not_read_a_line_the_types_read_differently() {
    // A repeated key is one meaning to a last-wins parser and none to the oracle.
    assert!(canon(r#"{"a":1,"a":2}"#).is_err());
    assert_eq!(
        canon(r#"{"b":1.50,"a":1E5}"#),
        canon(r#"{ "a" : 1e+5, "b" : 1.50 }"#)
    );
    assert_ne!(canon("0.1"), canon("0.10"));
}

// Numbers. The spec states numbers by mathematical value (rule (A), conformance/numbers). A free
// JSON value (a `Value`, an `extra` map, a message's `schema` document) holds a number as it was
// written, so a value a double cannot hold is kept whole.

fn error_line(extra: &str) -> String {
    format!(
        r#"{{"event":"error","t":1,"seq":3,"run":"r","producer":{{"tool":"t","v":"0.1.0","hostname":"localhost"}},"code":"x.y","problem":"p",{extra},"_schema":{{"id":"parley-vous.error","version":"1.0.0"}}}}"#
    )
}

fn read_error(line: &str) -> Error {
    from_line(line).unwrap_or_else(|e| panic!("{e}: {line}"))
}

#[test]
fn a_free_value_keeps_a_number_a_double_cannot_hold() {
    let numbers = [
        "9007199254740993",     // 2^53 + 1
        "18446744073709551615", // 2^64 - 1
        "-9223372036854775809", // below i64::MIN
        "12345678901234567890123456789",
        "0.10000000000000001", // a double rounds this to 0.1
        "1.50",                // trailing zero
    ];
    for n in numbers {
        let line = error_line(&format!(
            r#""measured":{n},"limit":[{n},{{"a":{n}}}],"extra_field":{n}"#
        ));
        let parsed = read_error(&line);
        let text = serde_json::to_string(&parsed).expect("serialises");
        assert_eq!(
            text.matches(n).count(),
            4,
            "{n} was not written back as written: {text}"
        );
        assert_eq!(canon(&text), canon(&line));
    }
}

#[test]
fn a_number_beyond_a_double_s_range_keeps_its_value() {
    // The exponent is written back as `e+400`: the same value, a different spelling.
    let line = error_line(r#""measured":1e400,"limit":1E-400,"extra_field":1e400"#);
    let parsed = read_error(&line);
    let text = serde_json::to_string(&parsed).expect("serialises");
    assert!(
        text.contains(r#""measured":1e+400"#) && text.contains(r#""limit":1e-400"#),
        "{text}"
    );
    assert!(text.contains(r#""extra_field":1e+400"#), "{text}");
    assert_eq!(canon(&text), canon(&line), "the same values");
    assert_eq!(read_error(&text), parsed);
}

#[test]
fn a_null_in_an_optional_free_value_is_kept_and_an_absent_one_stays_absent() {
    let parsed = read_error(&error_line(r#""measured":null"#));
    assert_eq!(parsed.measured, Some(serde_json::Value::Null));
    assert_eq!(
        read_error(&error_line(r#""retryable":true"#)).measured,
        None
    );
}

#[test]
fn a_schema_document_a_message_carries_keeps_its_numbers() {
    let line = r#"{"event":"schema","t":1,"seq":3,"run":"r","producer":{"tool":"t","v":"0.1.0","hostname":"localhost"},"id":"count.result","version":"1.0.0","schema":{"type":"object","maximum":18446744073709551615,"multipleOf":0.10000000000000001},"_schema":{"id":"parley-vous.schema","version":"1.0.0"}}"#;
    let parsed: MessageSchema = from_line(line).expect("parses");
    let text = serde_json::to_string(&parsed).expect("serialises");
    assert!(
        text.contains("18446744073709551615") && text.contains("0.10000000000000001"),
        "{text}"
    );
    assert_eq!(canon(&text), canon(line));
}

//! The command's own flags, read into the `parley-vous.query` record the bridge's read takes.
//!
//! The parser decides only the shape: which flags exist, that each has a value and is given once,
//! and that an id is `RUN:SEQ`. Whether a value is acceptable (a view token, a bound, a budget, a
//! boolean `fold`) is the core's to decide: a number or boolean is passed as JSON when it reads
//! as one, and as its text otherwise, so the core refuses it by its own rules (`plan_query`,
//! `plan_open`) rather than this parser by different ones. Every refusal here is found before the
//! bootstrap line (spec §3.2).

use crate::messages::from_line;
use crate::read::DEFAULT_RECORDS;
use serde_json::{Map, Value, json};

/// The largest bound a line can carry (spec §1.5): the default `to`, so that the default window
/// is the whole history.
const LATEST: u64 = 9_007_199_254_740_991;

/// Which read the command makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Read {
    /// `query`: a digest of one window.
    Query,
    /// `open`: a drill-down by ids.
    Open,
}

impl Read {
    /// The command of this name, if it is one.
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "query" => Some(Self::Query),
            "open" => Some(Self::Open),
            _ => None,
        }
    }

    fn flags(self) -> &'static [&'static str] {
        const QUERY: [&str; 10] = [
            "--asker",
            "--task",
            "--view",
            "--from",
            "--to",
            "--bytes",
            "--ms",
            "--note",
            "--records",
            "--fold",
        ];
        const OPEN: [&str; 8] = [
            "--asker", "--task", "--view", "--from", "--to", "--bytes", "--ms", "--note",
        ];
        match self {
            Self::Query => &QUERY,
            Self::Open => &OPEN,
        }
    }
}

/// The flags given, each once, and the positional arguments, in order.
struct Given {
    flags: Map<String, Value>,
    ids: Vec<String>,
}

/// A number or a boolean as JSON when the text reads as one; the text otherwise.
fn scalar(text: &str) -> Value {
    match from_line::<Value>(text) {
        Ok(value @ (Value::Number(_) | Value::Bool(_))) => value,
        _ => Value::String(text.to_owned()),
    }
}

fn given(read: Read, name: &str, args: &[String]) -> Result<Given, String> {
    let mut given = Given {
        flags: Map::new(),
        ids: Vec::new(),
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if !arg.starts_with('-') {
            given.ids.push(arg.clone());
            continue;
        }
        if !read.flags().contains(&arg.as_str()) {
            return Err(format!("{name} has no flag {arg}"));
        }
        let Some(value) = args.next() else {
            return Err(format!("{arg} needs a value"));
        };
        if given.flags.contains_key(arg) {
            return Err(format!("{arg} is given twice"));
        }
        given
            .flags
            .insert(arg.clone(), Value::String(value.clone()));
    }
    Ok(given)
}

fn text(flags: &Map<String, Value>, flag: &str) -> Option<Value> {
    flags.get(flag).cloned()
}

fn scalar_of(flags: &Map<String, Value>, flag: &str) -> Option<Value> {
    flags.get(flag).and_then(Value::as_str).map(scalar)
}

/// `RUN:SEQ`, split at the last colon.
fn id(arg: &str) -> Result<Value, String> {
    let Some((run, seq)) = arg.rsplit_once(':') else {
        return Err(format!("an id is RUN:SEQ, and {arg} has no colon"));
    };
    Ok(json!({"run": run, "seq": scalar(seq)}))
}

/// An object of the members that were given; none when none was.
fn members(pairs: [(&str, Option<Value>); 3]) -> Option<Value> {
    let object: Map<String, Value> = pairs
        .into_iter()
        .filter_map(|(name, value)| value.map(|v| (name.to_owned(), v)))
        .collect();
    (!object.is_empty()).then_some(Value::Object(object))
}

/// The `parley-vous.query` record for `read`, from the arguments after the command's name.
///
/// # Errors
/// Says what is wrong with the arguments, in words for `startup.arguments_invalid`.
pub(crate) fn query_record(
    read: Read,
    name: &str,
    args: &[String],
) -> Result<Map<String, Value>, String> {
    let Given { flags, ids } = given(read, name, args)?;
    let mut record = Map::new();
    record.insert("event".to_owned(), json!("query"));
    let asker = members([
        ("tool", text(&flags, "--asker")),
        ("task", text(&flags, "--task")),
        ("cwd", None),
    ]);
    let window = json!({
        "from": scalar_of(&flags, "--from").unwrap_or_else(|| json!(0)),
        "to": scalar_of(&flags, "--to").unwrap_or_else(|| json!(LATEST)),
    });
    let (bytes, ms) = (scalar_of(&flags, "--bytes"), scalar_of(&flags, "--ms"));
    let budget = match read {
        // A stated budget needs `records`: with only `bytes` or `ms`, it is the core's default.
        Read::Query => {
            let records = scalar_of(&flags, "--records")
                .or_else(|| (bytes.is_some() || ms.is_some()).then(|| json!(DEFAULT_RECORDS)));
            members([("records", records), ("bytes", bytes), ("ms", ms)])
        }
        // A drill-down's record bound is its ids.
        Read::Open => members([("bytes", bytes), ("ms", ms), ("records", None)]),
    };
    for (member, value) in [
        ("asker", asker),
        ("view", text(&flags, "--view")),
        ("window", Some(window)),
        ("budget", budget),
        ("note", text(&flags, "--note")),
        ("fold", scalar_of(&flags, "--fold")),
    ] {
        if let Some(value) = value {
            record.insert(member.to_owned(), value);
        }
    }
    match read {
        Read::Query => {
            if let Some(extra) = ids.first() {
                return Err(format!(
                    "query takes no positional argument, and was given {extra}"
                ));
            }
        }
        Read::Open => {
            let ids = ids
                .iter()
                .map(|arg| id(arg))
                .collect::<Result<Vec<_>, _>>()?;
            record.insert("records".to_owned(), Value::Array(ids));
        }
    }
    record.insert(
        "_schema".to_owned(),
        json!({"id": "parley-vous.query", "version": "2.0.0"}),
    );
    Ok(record)
}

/// The flag that states the member of the query record a JSON Pointer names (`/query/<member>`).
pub(crate) fn flag_of(pointer: &str) -> &'static str {
    if pointer.starts_with("/authority") {
        return "host configuration or authority selection";
    }
    let member = pointer
        .strip_prefix("/query/")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or_default();
    match member {
        "asker" => "--asker or --task",
        "view" => "--view",
        "window" => "--from or --to",
        "budget" => "--records, --bytes or --ms",
        "note" => "--note",
        "fold" => "--fold",
        "records" => "the ids",
        _ => "the arguments",
    }
}

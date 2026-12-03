//! Discovery and command selection (spec §4.1 to §4.3).
//!
//! [`parse_invocation`] sets the writer's own flags aside, ends them at the first `--`, and chooses
//! the command by position. [`discovery_records`] builds the `command` and `schema` lines a
//! discovery run writes between its bootstrap line and its `end` (§4.1, §4.2). The run itself, its
//! bootstrap line, receipt and `end`, is the caller's: this module holds no port.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::read::Validator;
use crate::write::place::StartupFailure;
use crate::write::record::Record;
use crate::write::refusal::Refusal;

/// Which discovery an invocation asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discovery {
    /// `--schema`: every command and every message schema.
    Schema,
    /// `--help` or `-h`: one command, or all of them when none is named.
    Help,
}

/// What the writer's own flags and the command said, once the writer's flags are set aside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// `--human` or `--humanize` was given before the first `--`.
    pub human: bool,
    /// `--dry-run` was given before the first `--`.
    pub dry_run: bool,
    /// `--schema`, else `--help` or `-h`, before the first `--`.
    pub discovery: Option<Discovery>,
    /// The command: the first argument left, when it names one; the only command, when the tool
    /// has one; otherwise none.
    pub command: Option<String>,
    /// The arguments the tool sees, in order.
    pub rest: Vec<String>,
}

/// A command and the types it emits.
#[derive(Debug, Clone, PartialEq)]
pub struct EmittedType {
    /// The schema's id.
    pub id: String,
    /// The schema's version.
    pub version: String,
    /// The JSON Schema document, for a type of the tool's own; none for a repository message.
    pub schema: Option<Value>,
}

/// What a command declares it may do (spec §4.3), apart from its bookkeeping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effects {
    /// What it reads.
    pub reads: Vec<String>,
    /// The subject-matter writes.
    pub writes: Vec<String>,
    /// Whether it uses the network.
    pub network: bool,
    /// Whether running it twice changes nothing more.
    pub idempotent: bool,
}

/// One command a tool has.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandSpec {
    /// A one-line intent.
    pub intent: String,
    /// The declared effects.
    pub effects: Effects,
    /// The secrets it declares (§5.3).
    pub secrets: Vec<String>,
    /// The result types it can emit.
    pub emits: Vec<EmittedType>,
    /// The error types it can produce; `None` is the writer's own two.
    pub errors: Option<Vec<EmittedType>>,
}

/// A bookkeeping write the run may perform (spec §4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookkeeping {
    /// `create`, `append` or `delete`.
    pub op: String,
    /// Where.
    pub scope: String,
}

/// A tool, as discovery describes it: its commands, in the order it declared them.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolSpec {
    /// The commands by name.
    pub commands: Vec<(String, CommandSpec)>,
}

/// Why discovery lines could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscoveryError {
    /// A line could not be built: a document nested beyond what the core writes.
    Refusal(Refusal),
    /// A line would break its own schema: the tool's declaration cannot be described. `errors`
    /// name the fields, each as `<pointer> <message>`.
    Invalid {
        /// The event of the line.
        event: String,
        /// What is wrong, field by field.
        errors: Vec<String>,
    },
}

impl DiscoveryError {
    /// The startup failure this is (a stub).
    pub fn startup_failure(&self) -> StartupFailure {
        StartupFailure::arguments_invalid("stub")
    }
}

impl From<Refusal> for DiscoveryError {
    fn from(refusal: Refusal) -> Self {
        Self::Refusal(refusal)
    }
}

/// A line of a discovery run: the record, and the members of it written as built.
#[derive(Debug, Clone)]
pub struct DiscoveryLine {
    /// What to write.
    pub record: Record,
    /// The top-level members to leave unscrubbed (the `schema` line's document).
    pub verbatim: &'static [&'static str],
}

/// The flags the writer owns.
const OWN_FLAGS: [&str; 6] = [
    "--human",
    "--humanize",
    "--dry-run",
    "--schema",
    "--help",
    "-h",
];

/// Sets the writer's own flags aside and chooses the command (spec §4.1, §4.2; the spec says
/// nothing of how a command is chosen, so these are the writer's rules, flyingrobots/parley#101
/// and #103).
///
/// `args` are the arguments after the program's name; `commands` are the tool's command names.
/// The writer's flags (`--human`, `--humanize`, `--dry-run`, `--schema`, `--help`, `-h`) are
/// recognised anywhere before the first `--`, even as a tool flag's value. That `--` is removed,
/// and every argument after it reaches the tool untouched, a writer flag's text or a second `--`
/// included, and is never the command. Of the arguments left before the `--`, the first is the
/// command when it names one (exactly), and only that argument is removed; a tool with one command
/// may omit it. `--schema` wins over `--help`.
///
/// # Errors
///
/// A [`StartupFailure`] (`startup.unknown_command`) when no command is named, the tool has several
/// and no discovery was asked for.
pub fn parse_invocation(args: &[String], commands: &[&str]) -> Result<Invocation, StartupFailure> {
    let dash = args.iter().position(|a| a == "--");
    let (own, after): (&[String], &[String]) = match dash {
        Some(at) => (
            args.get(..at).unwrap_or_default(),
            args.get(at + 1..).unwrap_or_default(),
        ),
        None => (args, &[]),
    };
    let has = |flag: &str| own.iter().any(|a| a == flag);
    let human = has("--human") || has("--humanize");
    let dry_run = has("--dry-run");
    let discovery = if has("--schema") {
        Some(Discovery::Schema)
    } else if has("--help") || has("-h") {
        Some(Discovery::Help)
    } else {
        None
    };
    let kept: Vec<&String> = own
        .iter()
        .filter(|a| !OWN_FLAGS.contains(&a.as_str()))
        .collect();
    let named = kept
        .first()
        .filter(|first| commands.contains(&first.as_str()));
    let command = match (named, commands) {
        (Some(first), _) => Some((*first).clone()),
        (None, [only]) => Some((*only).to_owned()),
        (None, _) => None,
    };
    if command.is_none() && discovery.is_none() {
        return Err(StartupFailure::unknown_command(commands));
    }
    let skip = usize::from(named.is_some());
    let rest = kept
        .into_iter()
        .skip(skip)
        .cloned()
        .chain(after.iter().cloned())
        .collect();
    Ok(Invocation {
        human,
        dry_run,
        discovery,
        command,
        rest,
    })
}

/// The messages the writer itself can emit, described by `--schema` after the tool's own types.
const WRITER_SCHEMAS: [&str; 14] = [
    "parley-vous.run.bootstrap",
    "parley-vous.receipt.head",
    "parley-vous.receipt.step",
    "parley-vous.receipt.inputs",
    "parley-vous.error",
    "parley-vous.warning",
    "parley-vous.end",
    "parley-vous.startup.failed",
    "parley-vous.sidecar",
    "parley-vous.redaction",
    "parley-vous.command",
    "parley-vous.schema",
    "parley-vous.page",
    "parley-vous.history.transform",
];

/// The error types of a command that declares none: what the writer itself can put on stderr for
/// it, since every command can produce a startup failure (spec §3.2, §4.2).
const DEFAULT_ERRORS: [&str; 2] = ["parley-vous.error", "parley-vous.startup.failed"];

const SCHEMA_VERSION: &str = "1.0.0";

fn pair(id: &str, version: &str) -> Value {
    let mut m = Map::new();
    m.insert("id".to_owned(), Value::String(id.to_owned()));
    m.insert("version".to_owned(), Value::String(version.to_owned()));
    Value::Object(m)
}

fn stamp(map: &mut Map<String, Value>, id: &str) {
    map.insert("_schema".to_owned(), pair(id, SCHEMA_VERSION));
}

fn strings_of(items: &[String]) -> Value {
    Value::Array(items.iter().map(|s| Value::String(s.clone())).collect())
}

fn command_record(
    name: &str,
    spec: &CommandSpec,
    bookkeeping: &[Bookkeeping],
) -> Result<Record, Refusal> {
    let mut effects = Map::new();
    effects.insert("reads".to_owned(), strings_of(&spec.effects.reads));
    effects.insert("writes".to_owned(), strings_of(&spec.effects.writes));
    effects.insert("network".to_owned(), Value::Bool(spec.effects.network));
    effects.insert(
        "idempotent".to_owned(),
        Value::Bool(spec.effects.idempotent),
    );
    effects.insert(
        "bookkeeping".to_owned(),
        Value::Array(
            bookkeeping
                .iter()
                .map(|b| {
                    let mut m = Map::new();
                    m.insert("op".to_owned(), Value::String(b.op.clone()));
                    m.insert("scope".to_owned(), Value::String(b.scope.clone()));
                    Value::Object(m)
                })
                .collect(),
        ),
    );
    let defaults: Vec<(String, String)> = DEFAULT_ERRORS
        .iter()
        .map(|id| ((*id).to_owned(), SCHEMA_VERSION.to_owned()))
        .collect();
    let errors: Vec<(String, String)> = spec.errors.as_ref().map_or(defaults, |errors| {
        errors
            .iter()
            .map(|t| (t.id.clone(), t.version.clone()))
            .collect()
    });
    let emits: Vec<Value> = spec
        .emits
        .iter()
        .map(|t| (t.id.clone(), t.version.clone()))
        .chain(errors)
        .map(|(id, version)| pair(&id, &version))
        .collect();
    let mut m = Map::new();
    m.insert("event".to_owned(), Value::String("command".to_owned()));
    m.insert("name".to_owned(), Value::String(name.to_owned()));
    m.insert("intent".to_owned(), Value::String(spec.intent.clone()));
    m.insert("effects".to_owned(), Value::Object(effects));
    m.insert("secrets".to_owned(), strings_of(&spec.secrets));
    m.insert("emits".to_owned(), Value::Array(emits));
    stamp(&mut m, "parley-vous.command");
    Ok(Record::from_map(m)?.ordered(&["name", "intent", "effects", "secrets", "emits"]))
}

fn schema_record(id: &str, version: &str, document: Value) -> Result<Record, Refusal> {
    let mut m = Map::new();
    m.insert("event".to_owned(), Value::String("schema".to_owned()));
    m.insert("id".to_owned(), Value::String(id.to_owned()));
    m.insert("version".to_owned(), Value::String(version.to_owned()));
    m.insert("schema".to_owned(), document);
    stamp(&mut m, "parley-vous.schema");
    Ok(Record::from_map(m)?.ordered(&["id", "version", "schema"]))
}

fn warning_record(code: &str, problem: &str, remedy: &str) -> Result<Record, Refusal> {
    let mut m = Map::new();
    m.insert("event".to_owned(), Value::String("warning".to_owned()));
    m.insert("code".to_owned(), Value::String(code.to_owned()));
    m.insert("problem".to_owned(), Value::String(problem.to_owned()));
    m.insert("remedy".to_owned(), Value::String(remedy.to_owned()));
    stamp(&mut m, "parley-vous.warning");
    Ok(Record::from_map(m)?.ordered(&["code", "problem", "remedy"]))
}

/// The lines of a discovery run, between its bootstrap line and its `end` (spec §4.1, §4.2), in
/// order: a `command` line for each command described (every command for `--schema`, and for
/// `--help` with no command; the one named otherwise), then a `schema` line for each type those
/// commands emit (their results, then their errors, each type once), then, for `--schema`, the
/// writer's own messages. A type with no document, of the tool's or the repository's, is a
/// `schema.unavailable` warning in its place and the run goes on.
///
/// `bookkeeping` is what every command line declares of the run's own writes (§4.3). Write each
/// line with `Scrub::Writer` and the line's `verbatim`: the tool's schema documents are published
/// as declared.
///
/// # Errors
///
/// A [`DiscoveryError`] when a line cannot be built or would break its own schema.
pub fn discovery_records(
    tool: &ToolSpec,
    discovery: Discovery,
    command: Option<&str>,
    bookkeeping: &[Bookkeeping],
) -> Result<Vec<DiscoveryLine>, DiscoveryError> {
    let which: Vec<&(String, CommandSpec)> = match (discovery, command) {
        (Discovery::Help, Some(name)) => tool.commands.iter().filter(|(n, _)| n == name).collect(),
        _ => tool.commands.iter().collect(),
    };
    let mut out = Vec::new();
    for (name, spec) in &which {
        out.push(DiscoveryLine {
            record: command_record(name, spec, bookkeeping)?,
            verbatim: &[],
        });
    }
    // Each type once, in the order met.
    let mut types: Vec<(String, String, Option<Value>)> = Vec::new();
    let mut add = |id: &str, version: &str, document: Option<&Value>| {
        if !types.iter().any(|(i, v, _)| i == id && v == version) {
            types.push((id.to_owned(), version.to_owned(), document.cloned()));
        }
    };
    for (_, spec) in &which {
        for t in &spec.emits {
            add(&t.id, &t.version, t.schema.as_ref());
        }
        match &spec.errors {
            Some(errors) => {
                for t in errors {
                    add(&t.id, &t.version, t.schema.as_ref());
                }
            }
            None => {
                for id in DEFAULT_ERRORS {
                    add(id, SCHEMA_VERSION, None);
                }
            }
        }
    }
    if discovery == Discovery::Schema {
        for id in WRITER_SCHEMAS {
            add(id, SCHEMA_VERSION, None);
        }
    }
    let shipped = Validator::shipped();
    for (id, version, document) in types {
        let document = document.or_else(|| shipped.document(&id, &version).cloned());
        match document {
            Some(document) => out.push(DiscoveryLine {
                record: schema_record(&id, &version, document)?,
                verbatim: &["schema"],
            }),
            None => out.push(DiscoveryLine {
                record: warning_record(
                    "schema.unavailable",
                    &alloc::format!("no schema document for {id}@{version}"),
                    "declare the schema on the emitted type",
                )?,
                verbatim: &[],
            }),
        }
    }
    Ok(out)
}

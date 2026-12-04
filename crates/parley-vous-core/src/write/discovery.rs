//! Discovery and command selection (spec §4.1 to §4.3).
//!
//! [`parse_invocation`] sets the writer's own flags aside, ends them at the first `--`, and chooses
//! the command by position. [`discovery_records`] builds the `command` and `schema` lines a
//! discovery run writes between its bootstrap line and its `end` (§4.1, §4.2). The run itself, its
//! bootstrap line, receipt and `end`, is the caller's: this module holds no port.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::read::{Validation, Validator};
use crate::write::place::{StartupCode, StartupFailure};
use crate::write::record::{Record, value_nests_beyond};
use crate::write::refusal::Refusal;
use crate::write::render::MAX_DEPTH;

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
    /// A tool-owned type a described command can emit has no schema document anywhere (spec
    /// §4.2: a `schema` line for every emittable type).
    MissingDocument {
        /// The pair's id.
        id: String,
        /// The pair's version.
        version: String,
    },
    /// A document pins a pair other than the one it is declared for (spec §4.1, §4.2).
    PairMismatch {
        /// The pair it is declared for, as `id@version`.
        declared: String,
        /// The pair it pins, as `id@version`, when a `const` or an `enum` of one says so, else
        /// `another pair`: the document refused the declared pair at `_schema`.
        pinned: String,
    },
    /// A document the writer cannot evaluate where it can constrain `_schema`: it cannot be shown
    /// to be for the pair it is declared for, since what it cannot follow could pin another.
    PairUnverifiable {
        /// The pair it is declared for, as `id@version`.
        declared: String,
    },
    /// Two declarations give one pair two different documents (spec §4.5: exact pairs).
    ConflictingDocuments {
        /// The pair's id.
        id: String,
        /// The pair's version.
        version: String,
    },
}

impl DiscoveryError {
    /// The startup failure this is: `startup.declaration_invalid`, naming the field or the
    /// document and never a value.
    pub fn startup_failure(&self) -> StartupFailure {
        let what = match self {
            Self::Refusal(_) => String::from("a schema document nests deeper than the core writes"),
            Self::MissingDocument { id, version } => {
                alloc::format!("{id}@{version} can be emitted and has no schema document")
            }
            Self::PairMismatch { declared, pinned } => {
                alloc::format!("the document declared for {declared} pins {pinned}")
            }
            Self::PairUnverifiable { declared } => alloc::format!(
                "the document declared for {declared} cannot be evaluated, so it cannot be shown to be for that pair"
            ),
            Self::ConflictingDocuments { id, version } => {
                alloc::format!("{id}@{version} has two different schema documents")
            }
            Self::Invalid { event, errors } => {
                alloc::format!(
                    "the {event} line would break its schema: {}",
                    errors.join("; ")
                )
            }
        };
        StartupFailure {
            code: StartupCode::DeclarationInvalid,
            problem: alloc::format!("the tool's declaration cannot be described: {what}"),
            remedy: String::from("fix the tool's declaration of its commands and types"),
        }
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
const REQUIRED_ERRORS: [&str; 2] = ["parley-vous.error", "parley-vous.startup.failed"];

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
    // The command's results, its own errors, then the writer's two it did not name: each pair once,
    // at the place it was first named.
    let mut named: Vec<(String, String)> = Vec::new();
    let declared = spec
        .emits
        .iter()
        .chain(spec.errors.iter().flatten())
        .map(|t| (t.id.clone(), t.version.clone()));
    let required = REQUIRED_ERRORS
        .iter()
        .map(|id| ((*id).to_owned(), SCHEMA_VERSION.to_owned()));
    for entry in declared.chain(required) {
        if !named.contains(&entry) {
            named.push(entry);
        }
    }
    let emits: Vec<Value> = named
        .iter()
        .map(|(id, version)| pair(id, version))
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
/// `schema.unavailable` warning in its place and the run goes on, for a repository pair the core
/// ships no document of; a tool-owned type with no document anywhere is refused, as is a document
/// that pins another pair than the one it is declared for, and two different documents for one
/// pair (identical ones are one).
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
    let validator = Validator::shipped();
    let mut out = Vec::new();
    for (name, spec) in &which {
        let record = command_record(name, spec, bookkeeping)?;
        check_own_schema(&validator, &record)?;
        out.push(DiscoveryLine {
            record,
            verbatim: &[],
        });
    }
    let documents = declared_documents(tool)?;
    // Then the pairs of the commands described, each once, at the place it was first named.
    let mut types: Vec<(&str, &str, Option<&Value>)> = Vec::new();
    for (_, spec) in &which {
        for t in spec.emits.iter().chain(spec.errors.iter().flatten()) {
            add_type(&mut types, &t.id, &t.version, None);
        }
        // Every command can produce an error and a startup failure (spec §3.2, §4.2): the writer's
        // two follow the command's own, whatever it declares.
        for id in REQUIRED_ERRORS {
            add_type(&mut types, id, SCHEMA_VERSION, None);
        }
    }
    if discovery == Discovery::Schema {
        for id in WRITER_SCHEMAS {
            add_type(&mut types, id, SCHEMA_VERSION, None);
        }
    }
    for known in &mut types {
        known.2 = documents.get(&(known.0, known.1)).copied();
    }
    for (id, version, declared) in types {
        let document = match declared {
            Some(document) => {
                if value_nests_beyond(document, MAX_DEPTH - 1) {
                    return Err(Refusal::TooDeep.into());
                }
                Some(document.clone())
            }
            None => validator.document(id, version).cloned(),
        };
        if document.is_none() && !id.starts_with(REPOSITORY_PREFIX) {
            return Err(DiscoveryError::MissingDocument {
                id: String::from(id),
                version: String::from(version),
            });
        }
        let line = match document {
            Some(document) => DiscoveryLine {
                record: schema_record(id, version, document)?,
                verbatim: &["schema"],
            },
            None => DiscoveryLine {
                record: warning_record(
                    "schema.unavailable",
                    &alloc::format!("no schema document for {id}@{version}"),
                    "declare the schema on the emitted type",
                )?,
                verbatim: &[],
            },
        };
        check_own_schema(&validator, &line.record)?;
        out.push(line);
    }
    Ok(out)
}

/// The document each tool-owned pair is declared with, from every command's declarations, whichever
/// commands are described: one map from each pair to its document, built before anything is
/// selected. A document is only borrowed, and each is measured before anything compares it by
/// recursion: one nested beyond what the core writes is refused, however many say the same. A
/// document that pins another pair than the one it is declared for, or two different documents
/// for one pair, are refused.
fn declared_documents(tool: &ToolSpec) -> Result<BTreeMap<(&str, &str), &Value>, DiscoveryError> {
    let mut documents: BTreeMap<(&str, &str), &Value> = BTreeMap::new();
    for (_, spec) in &tool.commands {
        for t in spec.emits.iter().chain(spec.errors.iter().flatten()) {
            let Some(document) = &t.schema else { continue };
            if t.id.starts_with(REPOSITORY_PREFIX) {
                continue;
            }
            if value_nests_beyond(document, MAX_DEPTH - 1) {
                return Err(Refusal::TooDeep.into());
            }
            identity_check(document, &t.id, &t.version)?;
            match documents.entry((t.id.as_str(), t.version.as_str())) {
                alloc::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(document);
                }
                alloc::collections::btree_map::Entry::Occupied(known) => {
                    if !crate::schema::values_equal(known.get(), document) {
                        return Err(DiscoveryError::ConflictingDocuments {
                            id: t.id.clone(),
                            version: t.version.clone(),
                        });
                    }
                }
            }
        }
    }
    Ok(documents)
}

/// Notes a type: at the place it is first named, with the document of whichever declaration
/// supplies one. The repository owns its `parley-vous.*` pairs: a tool's declaration of one never
/// supplies the document, which is the core's shipped definition.
fn add_type<'a>(
    types: &mut Vec<(&'a str, &'a str, Option<&'a Value>)>,
    id: &'a str,
    version: &'a str,
    document: Option<&'a Value>,
) {
    let document = if id.starts_with(REPOSITORY_PREFIX) {
        None
    } else {
        document
    };
    match types.iter_mut().find(|(i, v, _)| *i == id && *v == version) {
        Some(known) => {
            if known.2.is_none() {
                known.2 = document;
            }
        }
        None => types.push((id, version, document)),
    }
}

/// The value a subschema fixes: its `const`, or the one member of an `enum` of one.
fn fixed(subschema: &Value) -> Option<&Value> {
    if let Some(constant) = subschema.get("const") {
        return Some(constant);
    }
    match subschema.get("enum")?.as_array()?.as_slice() {
        [only] => Some(only),
        _ => None,
    }
}

/// The part of a schema that can constrain the `_schema` member of an object, and nothing else, so
/// that a construct the writer cannot evaluate elsewhere (a `pattern` on another field, a `format`
/// it does not know) does not make the document unverifiable. Kept: the `_schema` property whole;
/// the applicators that apply to the same object, each sliced the same way (`allOf`, `anyOf`,
/// `oneOf`, `not`, `if`, `then`, `else`); the keywords that fix the whole object (`const`, `enum`,
/// `type`, `required`, `$schema`); and every construct that could reach `_schema` and that the
/// writer cannot follow (`$ref`, `additionalProperties`, `patternProperties`, ...), verbatim, so
/// that it is refused as unverifiable. Everything else is dropped: it cannot constrain `_schema`.
fn stamp_slice(schema: &Value) -> Value {
    let Value::Object(map) = schema else {
        return schema.clone();
    };
    let mut out = Map::new();
    for (key, value) in map {
        match key.as_str() {
            "$schema"
            | "type"
            | "const"
            | "enum"
            | "required"
            | "additionalProperties"
            | "$ref"
            | "$dynamicRef"
            | "$recursiveRef"
            | "patternProperties"
            | "unevaluatedProperties"
            | "dependentSchemas" => {
                out.insert(key.clone(), value.clone());
            }
            "properties" => {
                if let Some(stamp) = value.get("_schema") {
                    let mut only = Map::new();
                    only.insert("_schema".to_owned(), stamp.clone());
                    out.insert(key.clone(), Value::Object(only));
                }
            }
            "allOf" | "anyOf" | "oneOf" => {
                if let Value::Array(branches) = value {
                    out.insert(
                        key.clone(),
                        Value::Array(branches.iter().map(stamp_slice).collect()),
                    );
                } else {
                    out.insert(key.clone(), value.clone());
                }
            }
            "not" | "if" | "then" | "else" => {
                out.insert(key.clone(), stamp_slice(value));
            }
            _ => {}
        }
    }
    Value::Object(out)
}

/// Whether `document` is for the pair it is declared for, decided by EVALUATING it, not by reading
/// the ways it can spell a pin: a probe line whose `_schema` is the declared pair is held to the
/// document, and a refusal at `/_schema` (or under it) means the document pins something else,
/// through `const`, `enum`, `allOf`, `if` or whatever else the subset can state. A document the
/// evaluator cannot decide where it can constrain `_schema` ([`stamp_slice`]: a construct outside
/// the subset there, a `$ref` that may reach it, another dialect) cannot be shown to be for its
/// pair, and is refused as such; an undecidable construct elsewhere does not matter. Failures elsewhere in the probe (the members it lacks)
/// are not the document's identity.
fn identity_check(document: &Value, id: &str, version: &str) -> Result<(), DiscoveryError> {
    let declared = alloc::format!("{id}@{version}");
    let mut stamp = Map::new();
    stamp.insert("id".to_owned(), Value::String(id.to_owned()));
    stamp.insert("version".to_owned(), Value::String(version.to_owned()));
    let mut probe = Map::new();
    probe.insert("_schema".to_owned(), Value::Object(stamp));
    match crate::schema::evaluate_declared(&stamp_slice(document), &Value::Object(probe)) {
        crate::schema::Declared::Undecided { .. } => {
            Err(DiscoveryError::PairUnverifiable { declared })
        }
        crate::schema::Declared::Invalid { pointers, .. }
            if pointers
                .iter()
                .any(|p| p == "/_schema" || p.starts_with("/_schema/")) =>
        {
            let pinned = pinned_pairs(document)
                .into_iter()
                .find(|(i, v)| {
                    i.as_deref().is_some_and(|i| i != id)
                        || v.as_deref().is_some_and(|v| v != version)
                })
                .map_or_else(
                    || String::from("another pair"),
                    |(i, v)| {
                        alloc::format!(
                            "{}@{}",
                            i.as_deref().unwrap_or(id),
                            v.as_deref().unwrap_or(version)
                        )
                    },
                );
            Err(DiscoveryError::PairMismatch { declared, pinned })
        }
        _ => Ok(()),
    }
}

/// What a document pins of the pair it is for, in each way its `_schema` member can fix it: the
/// member itself fixed to `{id, version}` (`const`, or an `enum` of one), or `id` and `version`
/// each fixed (`properties`, by the same two). Each way is one `(id, version)`, either half absent
/// when that way does not fix it; a document that pins nothing gives none.
/// Used only to name the pair a document pins when it says so plainly; the decision is `identity_check`.
fn pinned_pairs(document: &Value) -> Vec<(Option<String>, Option<String>)> {
    let Some(stamp) = document.get("properties").and_then(|p| p.get("_schema")) else {
        return Vec::new();
    };
    let text = |v: Option<&Value>| v.and_then(Value::as_str).map(String::from);
    let mut found = Vec::new();
    if let Some(member) = fixed(stamp) {
        found.push((text(member.get("id")), text(member.get("version"))));
    }
    if let Some(members) = stamp.get("properties") {
        let of = |name: &str| text(members.get(name).and_then(fixed));
        found.push((of("id"), of("version")));
    }
    found.retain(|(id, version)| id.is_some() || version.is_some());
    found
}

/// The writer's own: ids under this prefix are the repository's.
const REPOSITORY_PREFIX: &str = "parley-vous.";

/// Holds a discovery line to the repository's schema for its own pair, which `Record::from_map`
/// and the §1.5 line checks do not: the enums, the lengths and the named formats. The envelope is
/// a placeholder here (the writer gives the real one); the errors name fields.
fn check_own_schema(validator: &Validator, record: &Record) -> Result<(), DiscoveryError> {
    let mut line = Map::new();
    line.insert("event".to_owned(), Value::String(record.event().to_owned()));
    line.insert("t".to_owned(), Value::from(0));
    line.insert("seq".to_owned(), Value::from(1));
    line.insert(
        "run".to_owned(),
        Value::String("00000000000000000000000000".to_owned()),
    );
    for (key, value) in record.body() {
        line.insert(key.clone(), value.clone());
    }
    line.insert(
        "_schema".to_owned(),
        pair(record.schema_id(), record.schema_version()),
    );
    match validator.validate(&Value::Object(line)) {
        Validation::Invalid { errors, .. } => Err(DiscoveryError::Invalid {
            event: record.event().to_owned(),
            errors,
        }),
        _ => Ok(()),
    }
}

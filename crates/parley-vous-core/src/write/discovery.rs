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

use crate::messages::{
    Command, End, Error, HistoryTransform, MessageSchema, Page, ReceiptHead, ReceiptInputs,
    ReceiptStep, Redaction, RunBootstrap, Sidecar, StartupFailed, Warning,
};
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
        /// What the document pins instead, in one of five forms: a full pair as `id@version`
        /// (a stamp-level `const` or `enum` of one that says so); `an id of <id>` or
        /// `a version of <version>` (one half of the stamp pins another value, the other half
        /// being the declared one); both joined as `an id of <id> and a version of <version>`;
        /// `another pair` when the document refuses the declared pair without saying what it
        /// pins instead; or the text "no stamp: the document forbids `_schema`", returned only
        /// when the document is otherwise in the supported form (it passes the dialect and
        /// root-constraint checks first, so a `patternProperties` or another unsupported
        /// constraint is `PairUnverifiable` before this) and its root has `additionalProperties:
        /// false` without `properties._schema`.
        pinned: String,
    },
    /// A document whose stamp the writer cannot satisfy though it names the declared pair: it
    /// constrains the stamp with a member the writer does not emit.
    StampNotSatisfiable {
        /// The pair it is declared for, as `id@version`.
        declared: String,
        /// What is wrong.
        why: String,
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
            Self::StampNotSatisfiable { declared, why } => alloc::format!(
                "the document declared for {declared} cannot be satisfied by the stamp the writer emits: {why}"
            ),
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

/// A failed command selection still uses the stream representation chosen before `--`.
pub(crate) fn human_requested(args: &[String]) -> bool {
    args.iter()
        .take_while(|arg| arg.as_str() != "--")
        .any(|arg| matches!(arg.as_str(), "--human" | "--humanize"))
}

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
    let human = human_requested(own);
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
const WRITER_SCHEMAS: [(&str, &str); 14] = [
    (RunBootstrap::SCHEMA_ID, RunBootstrap::SCHEMA_VERSION),
    (ReceiptHead::SCHEMA_ID, ReceiptHead::SCHEMA_VERSION),
    (ReceiptStep::SCHEMA_ID, ReceiptStep::SCHEMA_VERSION),
    (ReceiptInputs::SCHEMA_ID, ReceiptInputs::SCHEMA_VERSION),
    (Error::SCHEMA_ID, Error::SCHEMA_VERSION),
    (Warning::SCHEMA_ID, Warning::SCHEMA_VERSION),
    (End::SCHEMA_ID, End::SCHEMA_VERSION),
    (StartupFailed::SCHEMA_ID, StartupFailed::SCHEMA_VERSION),
    (Sidecar::SCHEMA_ID, Sidecar::SCHEMA_VERSION),
    (Redaction::SCHEMA_ID, Redaction::SCHEMA_VERSION),
    (Command::SCHEMA_ID, Command::SCHEMA_VERSION),
    (MessageSchema::SCHEMA_ID, MessageSchema::SCHEMA_VERSION),
    (Page::SCHEMA_ID, Page::SCHEMA_VERSION),
    (
        HistoryTransform::SCHEMA_ID,
        HistoryTransform::SCHEMA_VERSION,
    ),
];

/// The error types of a command that declares none: what the writer itself can put on stderr for
/// it, since every command can produce a startup failure (spec §3.2, §4.2).
const REQUIRED_ERRORS: [(&str, &str); 2] = [
    (Error::SCHEMA_ID, Error::SCHEMA_VERSION),
    (StartupFailed::SCHEMA_ID, StartupFailed::SCHEMA_VERSION),
];

fn pair(id: &str, version: &str) -> Value {
    let mut m = Map::new();
    m.insert("id".to_owned(), Value::String(id.to_owned()));
    m.insert("version".to_owned(), Value::String(version.to_owned()));
    Value::Object(m)
}

fn stamp(map: &mut Map<String, Value>, id: &str, version: &str) {
    map.insert("_schema".to_owned(), pair(id, version));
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
        .map(|(id, version)| ((*id).to_owned(), (*version).to_owned()));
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
    stamp(&mut m, Command::SCHEMA_ID, Command::SCHEMA_VERSION);
    Ok(Record::from_map(m)?.ordered(&["name", "intent", "effects", "secrets", "emits"]))
}

fn schema_record(id: &str, version: &str, document: Value) -> Result<Record, Refusal> {
    let mut m = Map::new();
    m.insert("event".to_owned(), Value::String("schema".to_owned()));
    m.insert("id".to_owned(), Value::String(id.to_owned()));
    m.insert("version".to_owned(), Value::String(version.to_owned()));
    m.insert("schema".to_owned(), document);
    stamp(
        &mut m,
        MessageSchema::SCHEMA_ID,
        MessageSchema::SCHEMA_VERSION,
    );
    Ok(Record::from_map(m)?.ordered(&["id", "version", "schema"]))
}

fn warning_record(code: &str, problem: &str, remedy: &str) -> Result<Record, Refusal> {
    let mut m = Map::new();
    m.insert("event".to_owned(), Value::String("warning".to_owned()));
    m.insert("code".to_owned(), Value::String(code.to_owned()));
    m.insert("problem".to_owned(), Value::String(problem.to_owned()));
    m.insert("remedy".to_owned(), Value::String(remedy.to_owned()));
    stamp(&mut m, Warning::SCHEMA_ID, Warning::SCHEMA_VERSION);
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
    discovery_preflight(tool, discovery, command, bookkeeping, &[])
}

/// Check every available document. A host serialization fault is reported by the discovery
/// run after it opens. An unrelated missing or invalid document still refuses startup.
pub(crate) fn discovery_preflight(
    tool: &ToolSpec,
    discovery: Discovery,
    command: Option<&str>,
    bookkeeping: &[Bookkeeping],
    unreadable: &[(&str, &str)],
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
        for (id, version) in REQUIRED_ERRORS {
            add_type(&mut types, id, version, None);
        }
    }
    if discovery == Discovery::Schema {
        for (id, version) in WRITER_SCHEMAS {
            add_type(&mut types, id, version, None);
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
            if unreadable.contains(&(id, version)) {
                continue;
            }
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

/// Whether the schema level `level`, which applies to the root object instance itself, could
/// constrain its `_schema` member by something the identity check does not follow, looking at this
/// level and, recursively, at the subschemas that apply to the SAME instance in place (`allOf`,
/// `anyOf`, `oneOf` and `not`, `if`, `then`, `else`, and the values of `dependentSchemas`). A level
/// is unverifiable when it:
/// - holds `$ref`, `$dynamicRef` or `$recursiveRef` (references are not followed);
/// - names `_schema` as a member: in a `required` (except the root's own), as a key or a value of
///   `dependentRequired`, as a key of `dependentSchemas`, `properties` or `patternProperties`
///   (except the root's own `properties._schema`, which is the supported form);
/// - holds `patternProperties`, `unevaluatedProperties`, or a `propertyNames` that constrains
///   anything beyond annotations, which apply to member names it does not list;
/// - holds `additionalProperties`, which applies to every member not listed in this level, except
///   at the root when the root lists `_schema` (the root's own `additionalProperties` is read
///   separately);
/// - holds `const` or `enum`, which fix the whole object.
///
/// Nothing else is scanned: `properties.<other>`, `items`, `prefixItems`, `contains`,
/// `additionalProperties` and `unevaluatedItems` subschemas, and `$defs` constrain other instances,
/// or are reachable only through a `$ref`, which is refused where it applies.
fn level_unverifiable(level: &Map<String, Value>, is_root: bool) -> bool {
    let is_stamp = |v: &Value| v.as_str() == Some("_schema");
    for (key, held) in level {
        let blocks = match key.as_str() {
            // `maxProperties`: a bound on the member count can forbid the stamp the writer adds,
            // and the check does not count members.
            "maxProperties"
            | "minProperties"
            | "$ref"
            | "$dynamicRef"
            | "$recursiveRef"
            | "patternProperties"
            | "unevaluatedProperties"
            | "const"
            | "enum" => true,
            "propertyNames" => {
                held.as_object()
                    .is_some_and(|m| m.keys().any(|k| !ANNOTATIONS.contains(&k.as_str())))
                    || held == &Value::Bool(false)
            }
            // `additionalProperties` below the root applies to members it does not list; an embedded
            // resource (`$id`, `$schema`) may switch dialect (draft-07 `dependencies`), whose
            // keywords this check does not read.
            "additionalProperties" | "$id" | "$schema" => !is_root,
            "required" => {
                !is_root
                    && held
                        .as_array()
                        .is_some_and(|names| names.iter().any(is_stamp))
            }
            "dependentRequired" => held.as_object().is_some_and(|m| {
                m.iter().any(|(k, v)| {
                    k == "_schema" || v.as_array().is_some_and(|names| names.iter().any(is_stamp))
                })
            }),
            "properties" => !is_root && held.as_object().is_some_and(|m| m.contains_key("_schema")),
            "dependentSchemas" => held.as_object().is_some_and(|m| {
                m.contains_key("_schema")
                    || m.values()
                        .any(|v| v.as_object().is_some_and(|l| level_unverifiable(l, false)))
            }),
            "allOf" | "anyOf" | "oneOf" => held.as_array().is_some_and(|list| {
                list.iter()
                    .any(|v| v.as_object().is_some_and(|l| level_unverifiable(l, false)))
            }),
            "not" | "if" | "then" | "else" => held
                .as_object()
                .is_some_and(|l| level_unverifiable(l, false)),
            _ => false,
        };
        if blocks {
            return true;
        }
    }
    false
}

/// The annotation keywords, which constrain nothing.
const ANNOTATIONS: [&str; 8] = [
    "$comment",
    "title",
    "description",
    "examples",
    "default",
    "deprecated",
    "readOnly",
    "writeOnly",
];

fn name_of(id: &str, version: &str) -> String {
    alloc::format!("{id}@{version}")
}

/// The type names a `type` keyword holds, or none when it is not a name or a list of them.
fn type_names(held: &Value) -> Option<Vec<&str>> {
    match held {
        Value::String(one) => Some(alloc::vec![one.as_str()]),
        Value::Array(list) => Some(list.iter().filter_map(Value::as_str).collect()),
        _ => None,
    }
}

/// Whether a subschema for one half of the stamp (`id` or `version`) allows `value`: only `const`,
/// `enum` and `type` (and annotations) are understood. `Ok(false)` is a mismatch, `Err(())` a
/// subschema this check does not read.
fn allows_text(sub: &Value, value: &str) -> Result<bool, ()> {
    let Value::Object(map) = sub else {
        return sub.as_bool().ok_or(());
    };
    let mut allowed = true;
    for (key, held) in map {
        match key.as_str() {
            "const" => allowed &= held.as_str() == Some(value),
            "enum" => {
                allowed &= held
                    .as_array()
                    .ok_or(())?
                    .iter()
                    .any(|v| v.as_str() == Some(value));
            }
            "type" => allowed &= type_names(held).ok_or(())?.contains(&"string"),
            other if ANNOTATIONS.contains(&other) => {}
            _ => return Err(()),
        }
    }
    Ok(allowed)
}

/// What a `const` or an `enum` of one on a half of the stamp says it is, for naming the pair.
fn named_text(sub: &Value) -> Option<String> {
    let held = sub
        .get("const")
        .or_else(|| match sub.get("enum")?.as_array()?.as_slice() {
            [only] => Some(only),
            _ => None,
        })?;
    held.as_str().map(String::from)
}

/// Whether `document` is for the pair it is declared for, by one bounded rule.
///
/// **The supported form.** A document constrains the stamp only through the root's
/// `properties._schema`: its `const` or `enum`, or its `properties.id` and `properties.version`
/// each a `const` or `enum` (and `type`), and `type`, `required` and `additionalProperties`
/// (a boolean) there. That form is read directly: a stamp that does not allow the declared pair is
/// a [`DiscoveryError::PairMismatch`].
///
/// **The principle.** Only a schema that applies to the ROOT OBJECT INSTANCE can constrain the
/// root's `_schema` member: the root schema and, recursively, the subschemas of its in-place
/// applicators at that same instance (`allOf`, `anyOf`, `oneOf`, `not`, `if`, `then`, `else`, the
/// values of `dependentSchemas`). Those levels are scanned ([`level_unverifiable`]) and nothing
/// else is: `properties.<other>`, `items`, `prefixItems`, `contains`, `unevaluatedItems`,
/// `additionalProperties` subschemas and `$defs` constrain other instances, or are reachable only
/// through a `$ref`, which is refused where it applies.
///
/// **Refused as unverifiable**, with [`DiscoveryError::PairUnverifiable`] naming the pair and
/// nothing of the document: at one of those levels, a `$ref`, `$dynamicRef` or `$recursiveRef`; a
/// member-name mention of `_schema` (a `required` other than the root's own, a
/// `dependentRequired` key or value, a `dependentSchemas`, `properties` or `patternProperties` key,
/// other than the root's own `properties._schema`); `patternProperties`, `unevaluatedProperties`, or
/// a `propertyNames` that constrains anything beyond annotations; a member-count bound
/// (`minProperties`, `maxProperties`); `additionalProperties`, `$id` or `$schema` below the
/// root; a `const` or `enum`; another dialect; or a stamp subschema using a keyword outside the
/// supported form. A construct on any other member (a `pattern`, a `format`), and `_schema` as data
/// (a `description`, a `default`, a `const` on another property), verify. A root
/// `additionalProperties: false` with no `properties._schema` forbids the stamp and is a mismatch.
fn identity_check(document: &Value, id: &str, version: &str) -> Result<(), DiscoveryError> {
    let declared = name_of(id, version);
    let unverifiable = || DiscoveryError::PairUnverifiable {
        declared: declared.clone(),
    };
    let mismatch = |pinned: String| DiscoveryError::PairMismatch {
        declared: declared.clone(),
        pinned,
    };
    let root = match document {
        Value::Bool(true) => return Ok(()),
        Value::Object(root) => root,
        _ => return Err(unverifiable()),
    };
    if root
        .get("$schema")
        .is_some_and(|d| d.as_str() != Some("https://json-schema.org/draft/2020-12/schema"))
    {
        return Err(unverifiable());
    }
    let stamp = root.get("properties").and_then(|p| p.get("_schema"));
    // Only what applies to the root object itself can constrain its stamp.
    if level_unverifiable(root, true) {
        return Err(unverifiable());
    }
    match (root.get("additionalProperties"), stamp) {
        (Some(Value::Bool(false)), None) => {
            return Err(mismatch(String::from(
                "no stamp: the document forbids `_schema`",
            )));
        }
        (Some(Value::Bool(_)) | None, _) | (Some(_), Some(_)) => {}
        (Some(_), None) => return Err(unverifiable()),
    }
    match stamp {
        Some(stamp) => stamp_form(stamp, id, version),
        None => Ok(()),
    }
}

/// Holds the stamp's `properties.id` and `properties.version` to the declared pair, each by exact
/// string equality, reading both before it reports: a half that pins another value is named by what
/// it pins (`an id of x`, `a version of y`, or both), and a half whose own `const` or `enum` allows
/// the declared value but another constraint (`type`) rejects it is a stamp the writer cannot satisfy,
/// not a pin of the declared pair. A half this check does not read makes the document unverifiable.
fn halves_allow(held: &Value, id: &str, version: &str) -> Result<(), DiscoveryError> {
    let declared = name_of(id, version);
    let Value::Object(members) = held else {
        return Err(DiscoveryError::PairUnverifiable { declared });
    };
    let mut pinned: Vec<String> = Vec::new();
    let mut unsatisfiable: Vec<&str> = Vec::new();
    for (name, sub) in members {
        let (want, article, field) = match name.as_str() {
            "id" => (id, "an id", "id"),
            "version" => (version, "a version", "version"),
            _ => continue,
        };
        let allowed = allows_text(sub, want).map_err(|()| DiscoveryError::PairUnverifiable {
            declared: declared.clone(),
        })?;
        if allowed {
            continue;
        }
        match named_text(sub) {
            // Pinned to another string that the half's own other constraints allow.
            Some(other) if other != want && allows_text(sub, &other) == Ok(true) => {
                pinned.push(alloc::format!("{article} of {other}"));
            }
            _ => unsatisfiable.push(field),
        }
    }
    // A half no emitted string can satisfy makes every stamp impossible: it is reported first, and
    // a half that also pins another value is named beside it.
    if !unsatisfiable.is_empty() {
        let mut why = alloc::format!(
            "the stamp's {} cannot be satisfied by the string the writer emits",
            unsatisfiable.join(" and ")
        );
        if !pinned.is_empty() {
            why = alloc::format!("{why}; it also pins {}", pinned.join(" and "));
        }
        return Err(DiscoveryError::StampNotSatisfiable { declared, why });
    }
    if !pinned.is_empty() {
        return Err(DiscoveryError::PairMismatch {
            declared,
            pinned: pinned.join(" and "),
        });
    }
    Ok(())
}

/// Holds a stamp-level `const` or `enum` to the whole stamp the writer emits, `{id, version}`, by
/// JSON equality: an entry with a further member does not match it.
fn whole_stamp_allows(
    key: &str,
    held: &Value,
    id: &str,
    version: &str,
) -> Result<(), DiscoveryError> {
    let declared = name_of(id, version);
    let unverifiable = || DiscoveryError::PairUnverifiable {
        declared: declared.clone(),
    };
    let mismatch = |pinned: String| DiscoveryError::PairMismatch {
        declared: declared.clone(),
        pinned,
    };
    let mut named: (Option<String>, Option<String>) = (None, None);
    let candidates: Vec<&Value> = if key == "const" {
        alloc::vec![held]
    } else {
        held.as_array().ok_or_else(unverifiable)?.iter().collect()
    };
    // The stamp the writer emits is exactly {id, version}: JSON equality with the whole
    // of it, so an entry with a further member does not match.
    let mut emitted = Map::new();
    emitted.insert("id".to_owned(), Value::String(id.to_owned()));
    emitted.insert("version".to_owned(), Value::String(version.to_owned()));
    let emitted = Value::Object(emitted);
    let mut any = false;
    for candidate in &candidates {
        let fits = crate::schema::values_equal(candidate, &emitted);
        any |= fits;
        if candidates.len() == 1 {
            named = (
                candidate
                    .get("id")
                    .and_then(Value::as_str)
                    .map(String::from),
                candidate
                    .get("version")
                    .and_then(Value::as_str)
                    .map(String::from),
            );
        }
    }
    if !any {
        // The right pair with a further member: say what is wrong, not that it pins the pair.
        let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        if candidates.iter().any(|c| {
            text(c, "id").as_deref() == Some(id) && text(c, "version").as_deref() == Some(version)
        }) {
            return Err(DiscoveryError::StampNotSatisfiable {
                declared: declared.clone(),
                why: String::from("the stamp constant has a member other than id and version"),
            });
        }
        return Err(mismatch(match named {
            (Some(i), Some(v)) => name_of(&i, &v),
            _ => String::from("another pair"),
        }));
    }
    Ok(())
}

/// Reads the root's `properties._schema` subschema directly (the supported form of
/// [`identity_check`]): a stamp that does not allow the declared pair is a mismatch, one that uses a
/// keyword outside the form is unverifiable.
fn stamp_form(stamp: &Value, id: &str, version: &str) -> Result<(), DiscoveryError> {
    let declared = name_of(id, version);
    let unverifiable = || DiscoveryError::PairUnverifiable {
        declared: declared.clone(),
    };
    let mismatch = |pinned: String| DiscoveryError::PairMismatch {
        declared: declared.clone(),
        pinned,
    };
    // Read the stamp subschema directly.
    let Value::Object(map) = stamp else {
        return if stamp.as_bool() == Some(true) {
            Ok(())
        } else {
            Err(unverifiable())
        };
    };
    for (key, held) in map {
        match key.as_str() {
            "const" | "enum" => whole_stamp_allows(key, held, id, version)?,
            "type" => {
                if !type_names(held)
                    .ok_or_else(unverifiable)?
                    .contains(&"object")
                {
                    return Err(mismatch(String::from("another pair")));
                }
            }
            "required" => {
                // The emitted stamp has `id` and `version` and nothing else: a stamp that requires
                // another member cannot be satisfied by it.
                if held.as_array().is_some_and(|r| {
                    r.iter()
                        .any(|n| !matches!(n.as_str(), Some("id" | "version")))
                }) && held
                    .as_array()
                    .is_some_and(|r| r.iter().all(Value::is_string))
                {
                    return Err(DiscoveryError::StampNotSatisfiable {
                        declared: declared.clone(),
                        why: String::from("the stamp requires a member the writer does not emit"),
                    });
                }
                if !held
                    .as_array()
                    .is_some_and(|r| r.iter().all(Value::is_string))
                {
                    return Err(unverifiable());
                }
            }
            "additionalProperties" => {
                let Value::Bool(extra_allowed) = held else {
                    return Err(unverifiable());
                };
                let listed = |name: &str| map.get("properties").and_then(|p| p.get(name)).is_some();
                if !(*extra_allowed || (listed("id") && listed("version"))) {
                    return Err(mismatch(String::from("another pair")));
                }
            }
            "properties" => halves_allow(held, id, version)?,
            other if ANNOTATIONS.contains(&other) => {}
            _ => return Err(unverifiable()),
        }
    }
    Ok(())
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
    let mut producer = Map::new();
    producer.insert("tool".to_owned(), Value::String("unknown".to_owned()));
    producer.insert("v".to_owned(), Value::String("0.0.0".to_owned()));
    producer.insert("hostname".to_owned(), Value::String("unknown".to_owned()));
    line.insert("producer".to_owned(), Value::Object(producer));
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

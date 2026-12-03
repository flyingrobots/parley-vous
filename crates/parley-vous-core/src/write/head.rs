//! This module owns the receipt head (spec §5, §5.3): the receipt's first line, which echoes the
//! raw `argv` after redaction, the resolved interpretation, a descriptor per declared input and
//! the command's effects, and records every redaction of a declared secret in `redacted`.
//!
//! What is redacted where, and how the head says so:
//!
//! - `argv`: [`redact_argv`], with the indexes in `redacted.argv`.
//! - `resolved`: the tool's own object, scrubbed in full (strings, scalars and names), with the JSON
//!   Pointers of every replacement in `redacted.resolved`.
//! - the input descriptors: `path` and `role` are the protocol's names and are never renamed, their
//!   values are the tool's and are scrubbed; the indexes are in `redacted.inputs`.
//! - the variables that were present, and the sources that were resolved, by name, in
//!   `redacted.env` and `redacted.sources`, whether or not their values reached the receipt.
//!
//! `redacted` is present, and non-empty, whenever any declared secret was supplied, and absent
//! otherwise. A declared secret that reaches a later line is replaced there too and needs no entry
//! here, because the head already says the receipt is partial (§5.3).
//!
//! The head is written to the receipt by the part that writes it; [`Head::line`] gives it its
//! envelope as the run's `seq` 1.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::messages::{HeadEffects, HeadRedacted, InputDescriptor, ReceiptHead, SchemaRef};
use crate::port::Clock;
use crate::write::declared::{DeclaredSecrets, Supplied, redact_argv};
use crate::write::line::{Line, LineWriter};
use crate::write::record::{Record, nests_beyond};
use crate::write::refusal::{Refusal, Violation};
use crate::write::render::MAX_DEPTH;
use crate::write::scrub::{Scrub, scrub_body};
use crate::write::secrets::SecretSet;

/// A declared input of the run, as the head describes it: where it is, what it is for, and the
/// digest of the content when the program has already read it. A digest that arrives later rides
/// `receipt.inputs` (§2.2, §5).
#[derive(Debug, Clone, Copy)]
pub struct InputDecl<'a> {
    /// The input's path, or `-` for standard input.
    pub path: &'a str,
    /// What it is for, when the tool says.
    pub role: Option<&'a str>,
    /// The SHA-256 of the input's content, as lowercase hexadecimal, when it has been read. It is
    /// the program's own computed value, not a secret, and is written as given.
    pub sha256: Option<&'a str>,
}

/// What the head says of the run, before any secret is replaced.
pub struct HeadInput<'a> {
    /// The program's name.
    pub tool: &'a str,
    /// The program's own version.
    pub version: &'a str,
    /// The identity of the question, when known at this point (§2.2).
    pub inv: Option<&'a str>,
    /// The session, when there is one.
    pub session: Option<&'a str>,
    /// The raw arguments as received.
    pub argv: &'a [String],
    /// The tool's interpretation of them, after defaults and the environment.
    pub resolved: &'a Map<String, Value>,
    /// The declared inputs.
    pub inputs: &'a [InputDecl<'a>],
    /// The command's declared effects, with the bookkeeping the run may perform.
    pub effects: HeadEffects,
    /// Whether this is a dry run.
    pub dry_run: bool,
}

impl core::fmt::Debug for HeadInput<'_> {
    /// Counts what the caller handed over and prints none of it: `argv`, `resolved`, the inputs and
    /// the effects hold the tool's own values, secrets among them, before the head redacts them.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("HeadInput")
            .field("argv", &self.argv.len())
            .field("resolved", &self.resolved.len())
            .field("inputs", &self.inputs.len())
            .field("dry_run", &self.dry_run)
            .finish_non_exhaustive()
    }
}

impl core::fmt::Debug for Head {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Head")
            .field("redacted", &self.redacted.is_some())
            .finish_non_exhaustive()
    }
}

/// A receipt head, redacted, ready to take its envelope.
pub struct Head {
    record: Record,
    redacted: Option<HeadRedacted>,
}

/// The head's top-level members, in the order the TypeScript and Python writers write them. Only
/// the top level matches: nested members (`resolved`, `effects`) are in key order, since the core's
/// maps are sorted.
const ORDER: [&str; 10] = [
    "tool", "v", "inv", "session", "argv", "resolved", "redacted", "inputs", "effects", "dry_run",
];

/// Builds the head: every declared secret replaced as the module's description says, and the
/// places recorded.
///
/// `declared` is every command's names and `supplied` what they collected, with the credential
/// sources of the running command that the adapter resolved and found a credential for
/// ([`Supplied::with_credentials`]): both `redacted.sources` and the secret set come from it.
///
/// # Errors
///
/// [`Refusal::TooDeep`] when `resolved`, or the effects' extra members, nest beyond what the core
/// writes (checked before anything recurses over them); otherwise a [`Refusal`] when the head cannot
/// be built: a name that two members of the tool's `resolved`
/// come to share once a secret is replaced in them (§1.5 rule 2).
pub fn build_head(
    input: &HeadInput<'_>,
    declared: &DeclaredSecrets,
    supplied: &Supplied,
) -> Result<Head, Refusal> {
    // Before anything clones or walks the caller's JSON: `serde_json` recurses to clone, scrub and
    // drop a value, so one nested far enough would overflow the stack. `resolved` and the
    // effects' own members sit one level below the head's object. The caller keeps its values, so
    // refusing is all there is to do.
    if nests_beyond(input.resolved, MAX_DEPTH - 1)
        || nests_beyond(&input.effects.extra, MAX_DEPTH - 1)
    {
        return Err(Refusal::TooDeep);
    }
    let secrets = supplied.values();
    let effects = scrub_effects(&input.effects, secrets)?;
    let (argv, argv_indexes) = redact_argv(input.argv, secrets, declared.flags());
    let (resolved, resolved_pointers) = scrub_body(input.resolved, secrets, &Scrub::Tool)?;
    // `path` and `role` are the protocol's own names and are never renamed; their values are the
    // tool's and are scrubbed.
    let mut descriptors = Vec::new();
    for decl in input.inputs {
        let mut descriptor = Map::new();
        descriptor.insert(String::from("path"), Value::String(String::from(decl.path)));
        if let Some(role) = decl.role {
            descriptor.insert(String::from("role"), Value::String(String::from(role)));
        }
        descriptors.push(Value::Object(descriptor));
    }
    let mut holder = Map::new();
    holder.insert(String::from("inputs"), Value::Array(descriptors));
    let (scrubbed, input_pointers) =
        scrub_body(&holder, secrets, &Scrub::Writer { verbatim: &[] })?;
    let mut input_indexes: Vec<i64> = Vec::new();
    for pointer in &input_pointers {
        let index = pointer
            .strip_prefix("/inputs/")
            .and_then(|rest| rest.split('/').next())
            .and_then(|digits| digits.parse::<i64>().ok());
        if let Some(index) = index
            && !input_indexes.contains(&index)
        {
            input_indexes.push(index);
        }
    }
    let mut inputs: Vec<InputDescriptor> = match scrubbed.get("inputs") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| serde_json::from_value(item.clone()).ok())
            .collect(),
        _ => Vec::new(),
    };
    // The descriptors are never dropped: a count that differs is a defect in this function.
    if inputs.len() != input.inputs.len() {
        return Err(Refusal::Invalid(Violation::Type {
            at: String::from("/inputs"),
        }));
    }
    for (descriptor, decl) in inputs.iter_mut().zip(input.inputs) {
        descriptor.sha256 = decl.sha256.map(String::from);
    }
    let names = |list: &[String]| -> Option<Vec<String>> {
        (!list.is_empty()).then(|| {
            list.iter()
                .map(|name| secrets.replace(name).unwrap_or_else(|| name.clone()))
                .collect()
        })
    };
    let redacted = HeadRedacted {
        argv: (!argv_indexes.is_empty()).then(|| {
            argv_indexes
                .iter()
                .filter_map(|i| i64::try_from(*i).ok())
                .collect()
        }),
        resolved: (!resolved_pointers.is_empty()).then_some(resolved_pointers),
        env: names(supplied.present_env()),
        inputs: (!input_indexes.is_empty()).then_some(input_indexes),
        sources: names(supplied.present_sources()),
        extra: Map::new(),
    };
    let any = redacted.argv.is_some()
        || redacted.resolved.is_some()
        || redacted.env.is_some()
        || redacted.inputs.is_some()
        || redacted.sources.is_some();
    let redacted = any.then_some(redacted);
    let message = ReceiptHead {
        event: String::from("receipt.head"),
        t: 0,
        seq: 0,
        run: String::new(),
        tool: String::from(input.tool),
        v: String::from(input.version),
        inv: input.inv.map(String::from),
        session: input.session.map(String::from),
        argv,
        resolved,
        inputs,
        effects: Some(effects),
        schema: SchemaRef {
            id: String::from(ReceiptHead::SCHEMA_ID),
            version: String::from(ReceiptHead::SCHEMA_VERSION),
        },
        redacted: redacted.clone(),
        dry_run: input.dry_run.then_some(true),
        extra: Map::new(),
    };
    Ok(Head {
        record: Record::from_message(&message)?.ordered(&ORDER),
        redacted,
    })
}

/// The effects' protocol-owned members a tool does not choose: the typed fields and the bookkeeping.
const OWNED_EFFECTS: [&str; 5] = ["reads", "writes", "network", "idempotent", "bookkeeping"];

/// The effects with every declared secret replaced. The protocol's own members (the scopes, the
/// two flags, the bookkeeping, whose `op` tokens stay) are scrubbed as the writer scrubs what it
/// built; every other member is the tool's, and is scrubbed in full, names, numbers and booleans
/// included, as `resolved` is. The head's `redacted` has no place for these pointers.
fn scrub_effects(effects: &HeadEffects, secrets: &SecretSet) -> Result<HeadEffects, Refusal> {
    let invalid = || {
        Refusal::Invalid(Violation::Type {
            at: String::from("/effects"),
        })
    };
    let Value::Object(all) = serde_json::to_value(effects).map_err(|_| invalid())? else {
        return Err(invalid());
    };
    let mut owned = Map::new();
    let mut tool = Map::new();
    for (name, value) in all {
        if OWNED_EFFECTS.contains(&name.as_str()) {
            owned.insert(name, value);
        } else {
            tool.insert(name, value);
        }
    }
    let mut holder = Map::new();
    holder.insert(String::from("effects"), Value::Object(owned));
    let (holder, _) = scrub_body(&holder, secrets, &Scrub::Writer { verbatim: &[] })?;
    let (tool, _) = scrub_body(&tool, secrets, &Scrub::Tool)?;
    let Some(Value::Object(mut merged)) = holder.get("effects").cloned() else {
        return Err(invalid());
    };
    for (name, value) in tool {
        if merged.contains_key(&name) {
            return Err(Refusal::Invalid(Violation::RepeatedName));
        }
        merged.insert(name, value);
    }
    serde_json::from_value(Value::Object(merged)).map_err(|_| invalid())
}

impl Head {
    /// The head as a record, scrubbed by the writer when it is written: its `argv`, `effects`,
    /// `inputs`, `resolved` and `redacted` are already as they are to be written ([`Head::line`] leaves them
    /// alone: text that holds a `[redacted]` is scrubbed once, never again).
    pub fn record(&self) -> &Record {
        &self.record
    }

    /// What the head records as redacted, when anything was.
    pub fn redacted(&self) -> Option<&HeadRedacted> {
        self.redacted.as_ref()
    }

    /// Whether the head says the receipt is redacted: `end.redacted` is true whenever it does (or
    /// any `redaction` event was written, §3.3).
    pub fn redacted_any(&self) -> bool {
        self.redacted.is_some()
    }

    /// Gives the head its envelope: the receipt's first line, the run's `seq` 1 after the bootstrap
    /// line. The `argv`, `inputs`, `resolved` and `redacted` members were scrubbed as they were built and are
    /// written as they are; every other string is scrubbed as a writer-built record's is.
    ///
    /// # Errors
    ///
    /// As [`LineWriter::line`].
    pub fn line<C: Clock>(&self, writer: &mut LineWriter, clock: &mut C) -> Result<Line, Refusal> {
        writer.line(
            clock,
            &self.record,
            &Scrub::Writer {
                verbatim: &["argv", "effects", "inputs", "redacted", "resolved"],
            },
        )
    }
}

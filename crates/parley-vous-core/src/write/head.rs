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
//!
//! **The line contract retention relies on.** A head's line opens with its envelope (`event`,
//! `t`, `seq`, `run`) and then `tool`, the first of its own members (`ORDER` below), before
//! `argv`, `resolved` and anything else that may be large, and ends with `_schema`, as every
//! line does. Retention (`write::retain`'s `head` module) reads a head longer than 64 KiB from
//! its first 64 KiB, for `event`, `seq`, `run` and `tool`, and its last 4 KiB, for `_schema`, so
//! a receipt with a large `resolved` is still counted, the whole line validated in bounded
//! memory. Two separate limits apply, and a head must fit both to be judged: 64 MiB is the
//! length of the whole serialised head line, every member included; and, apart from that, at
//! most `HEAD_MEMBER_BUDGET` member names may be open at once across its objects, so a
//! `resolved` well under 64 MiB with more names than that is not judged either. A head over
//! either limit is never counted or deleted, and is reported as not judged. A head that does not
//! keep this order is never counted or deleted as the tool's. Keep `tool` first in `ORDER`.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::messages::{
    HeadEffects, HeadRedacted, InputDescriptor, ReceiptHead, RecordId, SchemaRef,
};
use crate::port::Clock;
use crate::write::declared::{DeclaredSecrets, Supplied, redact_argv};
use crate::write::inv::INV_DERIVATION;
use crate::write::line::{Line, LineWriter};
use crate::write::outputs::CompletenessClaim;
use crate::write::record::{Record, nests_beyond};
use crate::write::refusal::{Refusal, Violation};
use crate::write::render::MAX_DEPTH;
use crate::write::scrub::{
    Pointer, Scrub, check_publishable, scrub_body, scrub_body_pointers, scrub_value,
};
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
    direct: bool,
    redacted: Option<HeadRedacted>,
    /// Where the effects held a replaced value, as JSON Pointers into the head.
    effects_redacted: Vec<String>,
    /// The whole supplied-secret state the head was built from: values, present variables and
    /// present sources. [`Head::line`] writes most members as they are, so it writes them only
    /// against this very state.
    supplied: Supplied,
    /// The initiating request recorded on this head (`triggered_by`, ruling A1, OG-55).
    triggered_by: Option<RecordId>,
}

/// The head's top-level members, in the order the TypeScript and Python writers write them. The adapter may retain caller order for nested members.
const ORDER: [&str; 13] = [
    "tool",
    "v",
    "inv",
    "inv_derivation",
    "triggered_by",
    "session",
    "argv",
    "resolved",
    "redacted",
    "inputs",
    "inputs_complete",
    "effects",
    "dry_run",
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
    build_head_with_order(input, declared, supplied, false)
}

pub(crate) fn build_head_with_order(
    input: &HeadInput<'_>,
    declared: &DeclaredSecrets,
    supplied: &Supplied,
    source_member_order: bool,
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
    let (effects, effects_found) = scrub_effects(&input.effects, secrets)?;
    check_publishable(secrets, &effects_found)?;
    let effects_pointers: Vec<String> = effects_found.into_iter().map(Pointer::into_text).collect();
    let (argv, argv_indexes) = redact_argv(input.argv, secrets, declared.flags());
    let (resolved, found) = scrub_body_pointers(input.resolved, secrets, &Scrub::Tool)?;
    check_publishable(secrets, &found)?;
    let resolved_pointers: Vec<String> = found.into_iter().map(Pointer::into_text).collect();
    // `path` and `role` are the protocol's own names and are never renamed; their values are the
    // tool's and are scrubbed.
    let descriptors = descriptor_values(input.inputs);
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
    let message = head_message(input, argv, resolved, inputs, effects, redacted.clone());
    Ok(Head {
        record: Record::from_message_with_order(&message, source_member_order)?.ordered(&ORDER),
        direct: false,
        redacted,
        effects_redacted: effects_pointers,
        supplied: supplied.clone(),
        triggered_by: None,
    })
}

/// The head record after redaction. Provenance and invocation members stay absent: this writer
/// does not emit them yet.
fn head_message(
    input: &HeadInput<'_>,
    argv: Vec<String>,
    resolved: Map<String, Value>,
    inputs: Vec<InputDescriptor>,
    effects: HeadEffects,
    redacted: Option<HeadRedacted>,
) -> ReceiptHead {
    ReceiptHead {
        event: String::from("receipt.head"),
        t: 0,
        seq: 0,
        run: String::new(),
        tool: String::from(input.tool),
        v: String::from(input.version),
        inv: input.inv.map(String::from),
        inv_derivation: input.inv.map(|_| String::from(INV_DERIVATION)),
        triggered_by: None,
        session: input.session.map(String::from),
        argv,
        resolved,
        inputs,
        effects: Some(effects),
        inputs_complete: None,
        schema: SchemaRef {
            id: String::from(ReceiptHead::SCHEMA_ID),
            version: String::from(ReceiptHead::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        redacted,
        dry_run: input.dry_run.then_some(true),
        extra: Map::new(),
    }
}

/// The input descriptors as JSON, before they are scrubbed: `path` and `role`, which are the
/// protocol's names.
fn descriptor_values(inputs: &[InputDecl<'_>]) -> Vec<Value> {
    inputs
        .iter()
        .map(|decl| {
            let mut descriptor = Map::new();
            descriptor.insert(String::from("path"), Value::String(String::from(decl.path)));
            if let Some(role) = decl.role {
                descriptor.insert(String::from("role"), Value::String(String::from(role)));
            }
            Value::Object(descriptor)
        })
        .collect()
}

/// The effects' members the protocol types: the scopes and the two flags.
const TYPED_EFFECTS: [&str; 4] = ["reads", "writes", "network", "idempotent"];

/// The fields the protocol defines for a bookkeeping entry; any other member of an entry is the
/// tool's.
const BOOKKEEPING_FIELDS: [&str; 2] = ["op", "scope"];

/// The effects with every declared secret replaced, and the JSON Pointer (into the head) of each
/// place. The protocol's own members (the scopes, the two flags, and a bookkeeping entry's `op` and
/// `scope`, whose `op` token stays) are scrubbed as the writer scrubs what it built; every other
/// member, an extension of a bookkeeping entry included, is the tool's and is scrubbed in full,
/// names, numbers and booleans included, as `resolved` is. So the two flags stay booleans at
/// exactly `/effects/network` and `/effects/idempotent` even when a secret is `true` or `false`,
/// and the same spelling anywhere the tool chose it is replaced (spec §5.3,
/// flyingrobots/parley-vous#387): the line check would refuse a marker in a flag, withholding the
/// head. The head's `redacted` has no place for
/// these pointers, so they are the line's [`Line::redacted_at`]: spec §5.3 has the writer follow
/// the head with a `redaction` event naming `in: 1` for each.
fn scrub_effects(
    effects: &HeadEffects,
    secrets: &SecretSet,
) -> Result<(HeadEffects, Vec<Pointer>), Refusal> {
    // Before anything is merged into one map: a member the tool added under a typed name would
    // be taken for the typed field, one of the two silently lost (§1.5 rule 2).
    if TYPED_EFFECTS
        .iter()
        .any(|name| effects.extra.contains_key(*name))
    {
        return Err(Refusal::Invalid(Violation::RepeatedName));
    }
    let invalid = || {
        Refusal::Invalid(Violation::Type {
            at: String::from("/effects"),
        })
    };
    let mut pointers: Vec<Pointer> = Vec::new();
    // The protocol's own members, and the protocol's fields of each bookkeeping entry, in one
    // holder so the writer's positions apply.
    let mut owned = Map::new();
    if let Some(reads) = &effects.reads {
        owned.insert(String::from("reads"), json_strings(reads));
    }
    if let Some(writes) = &effects.writes {
        owned.insert(String::from("writes"), json_strings(writes));
    }
    if let Some(network) = effects.network {
        owned.insert(String::from("network"), Value::Bool(network));
    }
    if let Some(idempotent) = effects.idempotent {
        owned.insert(String::from("idempotent"), Value::Bool(idempotent));
    }
    let mut extensions: Vec<Extension> = Vec::new();
    let mut bookkeeping_shape = false;
    let mut tool = Map::new();
    for (name, value) in &effects.extra {
        match (name.as_str(), value) {
            ("bookkeeping", Value::Array(entries)) => {
                bookkeeping_shape = true;
                let (protocol, ext) = split_bookkeeping(entries);
                extensions = ext;
                owned.insert(String::from("bookkeeping"), Value::Array(protocol));
            }
            _ => {
                tool.insert(name.clone(), value.clone());
            }
        }
    }
    let mut holder = Map::new();
    holder.insert(String::from("effects"), Value::Object(owned));
    let (holder, found) = scrub_body_pointers(&holder, secrets, &Scrub::Writer { verbatim: &[] })?;
    pointers.extend(found);
    let Some(Value::Object(mut merged)) = holder.get("effects").cloned() else {
        return Err(invalid());
    };
    if bookkeeping_shape {
        let Some(Value::Array(entries)) = merged.get_mut("bookkeeping") else {
            return Err(invalid());
        };
        for (index, (entry, ext)) in entries.iter_mut().zip(extensions).enumerate() {
            let at = alloc::format!("/effects/bookkeeping/{index}");
            match ext {
                Extension::Fields(ext) => {
                    let (ext, found) = scrub_body_pointers(&ext, secrets, &Scrub::Tool)?;
                    pointers.extend(found.into_iter().map(|p| p.prefixed(&at)));
                    let Value::Object(own) = entry else {
                        return Err(invalid());
                    };
                    for (k, v) in ext {
                        if own.contains_key(&k) {
                            return Err(Refusal::Invalid(Violation::RepeatedName));
                        }
                        own.insert(k, v);
                    }
                }
                Extension::Whole(value) => {
                    let (done, found) = scrub_value(&value, secrets, &Scrub::Tool)?;
                    pointers.extend(found.into_iter().map(|p| p.prefixed(&at)));
                    *entry = done;
                }
            }
        }
    }
    let (tool, found) = scrub_body_pointers(&tool, secrets, &Scrub::Tool)?;
    pointers.extend(found.into_iter().map(|p| p.prefixed("/effects")));
    for (name, value) in tool {
        if merged.contains_key(&name) {
            return Err(Refusal::Invalid(Violation::RepeatedName));
        }
        merged.insert(name, value);
    }
    let effects = serde_json::from_value(Value::Object(merged)).map_err(|_| invalid())?;
    Ok((effects, pointers))
}

/// What of a bookkeeping entry is the tool's.
enum Extension {
    /// The members of an entry shaped as the protocol's bookkeeping beyond `op` and `scope`.
    Fields(Map<String, Value>),
    /// An entry that is not shaped as the protocol's bookkeeping: all of it is the tool's, and a
    /// schema-valid value is never refused for being one.
    Whole(Value),
}

/// Whether `entry` is shaped as a protocol bookkeeping entry: an object with a string `scope` and
/// an `op` that is one of the protocol's three tokens.
fn is_protocol_bookkeeping(entry: &Value) -> bool {
    entry.as_object().is_some_and(|members| {
        members.get("scope").is_some_and(Value::is_string)
            && members
                .get("op")
                .and_then(Value::as_str)
                .is_some_and(|op| matches!(op, "create" | "append" | "delete"))
    })
}

/// A bookkeeping list's entries split into the protocol's fields, kept for the writer's own
/// positions, and what is the tool's.
fn split_bookkeeping(entries: &[Value]) -> (Vec<Value>, Vec<Extension>) {
    let mut protocol: Vec<Value> = Vec::new();
    let mut extensions: Vec<Extension> = Vec::new();
    for entry in entries {
        match entry {
            Value::Object(members) if is_protocol_bookkeeping(entry) => {
                let mut own = Map::new();
                let mut ext = Map::new();
                for (k, v) in members {
                    if BOOKKEEPING_FIELDS.contains(&k.as_str()) {
                        own.insert(k.clone(), v.clone());
                    } else {
                        ext.insert(k.clone(), v.clone());
                    }
                }
                protocol.push(Value::Object(own));
                extensions.push(Extension::Fields(ext));
            }
            other => {
                protocol.push(Value::Null);
                extensions.push(Extension::Whole(other.clone()));
            }
        }
    }
    (protocol, extensions)
}

fn json_strings(items: &[String]) -> Value {
    Value::Array(items.iter().map(|s| Value::String(s.clone())).collect())
}

impl Head {
    /// A head explicitly supplied by the low-level writer. The supplied resolved value
    /// and redaction declaration are already prepared by that caller.
    pub(super) fn from_direct(record: Record, supplied: Supplied) -> Result<Self, Refusal> {
        let secrets = supplied.values();
        // The explicit writer accepts prepared redaction metadata and resolved fields.
        // Everything else, including effects and input paths, still goes through the scrub.
        let (body, pointers) = scrub_body_pointers(
            record.body(),
            secrets,
            &Scrub::Writer {
                verbatim: &["redacted", "resolved"],
            },
        )?;
        check_publishable(secrets, &pointers)?;
        let redacted = body
            .get("redacted")
            .and_then(|value| serde_json::from_value(value.clone()).ok());
        Ok(Self {
            record: record.with_scrubbed_body(body),
            direct: true,
            supplied,
            redacted,
            effects_redacted: pointers.into_iter().map(Pointer::into_text).collect(),
            triggered_by: None,
        })
    }

    /// Records the caller's testimony about the run's input footprint on the head
    /// (`inputs_complete`, contracts Table 5). Absent by default; the writer never writes
    /// `claimed_complete` on its own account and never verifies a claim.
    #[must_use]
    pub fn with_inputs_complete(mut self, claim: CompletenessClaim) -> Self {
        let value = match claim {
            CompletenessClaim::ClaimedComplete => "claimed_complete",
            CompletenessClaim::KnownPartial => "known_partial",
            CompletenessClaim::Unknown => "unknown",
        };
        self.record.insert_member(
            String::from("inputs_complete"),
            Value::String(String::from(value)),
        );
        self
    }

    /// Sets `triggered_by` on the head after validating its shape and checking it against the
    /// head's declared secrets (RFC 0001 C7, §7, ruling A1, OG-55).
    ///
    /// # Errors
    ///
    /// [`Refusal::Invalid`] when `link.run` is empty or `link.seq` is outside `0..=2^53 - 1`, or
    /// [`Refusal::TriggeredByCarriesSecret`] when `link.run` carries a declared secret.
    pub fn with_triggered_by(mut self, link: &RecordId) -> Result<Self, Refusal> {
        crate::write::triggered_by::validate_triggered_by(link, self.supplied.values())?;
        let normalized = crate::write::triggered_by::normalize_record_id(link);
        let mut obj = Map::new();
        obj.insert(String::from("run"), Value::String(normalized.run.clone()));
        obj.insert(
            String::from("seq"),
            Value::Number(serde_json::Number::from(normalized.seq)),
        );
        self.record
            .insert_member(String::from("triggered_by"), Value::Object(obj));
        self.record = self.record.ordered(&ORDER);
        self.triggered_by = Some(normalized);
        Ok(self)
    }

    /// The `triggered_by` link recorded on this head, when present.
    pub fn triggered_by(&self) -> Option<&RecordId> {
        self.triggered_by.as_ref()
    }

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

    /// The JSON Pointers into the head of each place in its effects where a declared secret was
    /// replaced (a bookkeeping `scope` among them).
    pub(crate) fn effects_redacted(&self) -> &[String] {
        &self.effects_redacted
    }

    /// Whether the head says the receipt is redacted: `end.redacted` is true once a head that does
    /// may have reached the receipt (or any `redaction` event may have, §3.3).
    pub fn redacted_any(&self) -> bool {
        self.redacted.is_some()
    }

    /// The head's secret-state check alone: [`Refusal::SecretsDiffer`] when `supplied` is not the
    /// state the head was built from, or `writer` does not scrub with its values. It reads no
    /// clock and takes no `seq`, so a caller can check it before staging anything.
    pub(crate) fn check_supplied(
        &self,
        writer: &LineWriter,
        supplied: &Supplied,
    ) -> Result<(), Refusal> {
        if !self.supplied.same_state(supplied) || !writer.scrubs_with(supplied.values()) {
            return Err(Refusal::SecretsDiffer);
        }
        Ok(())
    }

    /// Gives the head its envelope: the receipt's first line, the run's `seq` 1 after the bootstrap
    /// line. The `argv`, `effects`, `inputs`, `resolved` and `redacted` members were scrubbed as they were
    /// built and are written as they are (the effects' places are in [`Line::redacted_at`], to be
    /// recorded in `redaction` events naming `in: 1`); every other string is scrubbed as a writer-built record's is.
    ///
    /// # Errors
    ///
    /// [`Refusal::SecretsDiffer`] when `supplied` is not the state the head was built from, or the
    /// writer does not scrub with its values (nothing is written, no `seq` is taken); otherwise as [`LineWriter::line`].
    pub fn line<C: Clock>(
        &self,
        writer: &mut LineWriter,
        clock: &mut C,
        supplied: &Supplied,
    ) -> Result<Line, Refusal> {
        self.line_with_triggered_by(writer, clock, supplied, None)
    }

    pub(crate) fn line_with_triggered_by<C: Clock>(
        &self,
        writer: &mut LineWriter,
        clock: &mut C,
        supplied: &Supplied,
        bootstrap_triggered_by: Option<&RecordId>,
    ) -> Result<Line, Refusal> {
        // Before the clock is read or a `seq` taken. The head's members were scrubbed once, from
        // one supplied-secret state, and are written as they are. A state that differs in values
        // (a credential that joined after the head was built) would let one through in the clear;
        // one that differs only in which variables or sources are present (a source supplying a
        // value already known) would leave `redacted` stale. Writing the head only against the
        // state it was built from, through a writer that scrubs with that state's values, makes
        // both impossible by construction; re-scrubbing here instead would damage the markers and
        // lose the pointers.
        self.check_supplied(writer, supplied)?;
        let direct_members;
        let verbatim: &[&str] = if self.direct {
            direct_members = self
                .record
                .body()
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>();
            &direct_members
        } else {
            &["argv", "effects", "inputs", "redacted", "resolved"]
        };
        let line = match (bootstrap_triggered_by, self.triggered_by.as_ref()) {
            (Some(boot), None) => {
                crate::write::triggered_by::validate_triggered_by(boot, self.supplied.values())?;
                let mut record = self.record.clone();
                let mut obj = Map::new();
                obj.insert(String::from("run"), Value::String(boot.run.clone()));
                obj.insert(
                    String::from("seq"),
                    Value::Number(serde_json::Number::from(boot.seq)),
                );
                record.insert_member(String::from("triggered_by"), Value::Object(obj));
                let record = record.ordered(&ORDER);
                writer.line(clock, &record, &Scrub::Writer { verbatim })?
            }
            _ => writer.line(clock, &self.record, &Scrub::Writer { verbatim })?,
        };
        Ok(line.with_redacted_at(&self.effects_redacted))
    }
}

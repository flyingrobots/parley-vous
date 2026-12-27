//! This module owns `inv`, the identity of a question (spec §2.2), and its derivation, which the
//! specification asks every supplier to document.
//!
//! # The derivation
//!
//! ```text
//! inv = SHA-256 over the canonical JSON (keys sorted, no whitespace, UTF-8) of
//!   { tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }
//! ```
//!
//! # Member order
//!
//! "Keys sorted" is the property ordering of RFC 8785 §3.2.3 (flyingrobots/parley-vous#339, the
//! owner's ruling of 2026-12-04):
//!
//! - The members of an object are ordered by their names, compared as sequences of **unsigned
//!   UTF-16 code units**. At the first unit that differs, the smaller comes first; a name that is a
//!   proper prefix of another comes before it. So `"𐀀"` (U+10000, units `D800 DC00`) comes before
//!   `"～"` (U+FF5E), though its UTF-8 bytes and its code point are greater; `""` comes first of
//!   all, and `"10"` comes before `"2"`.
//! - The rule applies to every object in the preimage, at every depth, inside arrays as well.
//!   The order of an array's elements is kept: it is part of the question.
//! - There is no locale comparison and no Unicode normalization: two names that differ only in
//!   normalization are two names.
//! - The order is of the names as decoded; the preimage is still written and hashed as UTF-8, and
//!   strings and numbers are written as below.
//!
//! This is the order the TypeScript writer's `canonical` gives (`Array.prototype.sort` compares
//! UTF-16 code units). It is RFC 8785's property ordering only, not RFC 8785 canonicalization:
//! numbers are written as the numeric corpus pins, not as RFC 8785's IEEE-754 doubles. The
//! vectors are `conformance/inv/key-order.jsonl`, which the core and the TypeScript writer run.
//!
//! # The members
//!
//! - `resolved` is the tool's interpretation after defaults, with every declared secret replaced
//!   by `[redacted]` exactly as the head replaces it ([`Scrub::Tool`]): the fact that a secret was
//!   supplied enters by name, and its value never does.
//! - The input descriptors are the redacted ones, for the same reason: a secret in a path is
//!   replaced there, so two runs that differ only in that secret share one `inv`.
//! - An input's `sha256` is over its **bytes**, never its path alone ([`digest_input`]); a `tree`
//!   digests its regular files in sorted path order ([`digest_tree`]).
//! - Numbers are written as the numeric corpus pins ([`render_value`]), so an integer beyond the
//!   safe range keeps all its digits and two questions one apart have two identities.
//! - The working directory, the run id, the receipt path, the session and the clock are not in the
//!   preimage. A descriptor with no `sha256` (an input that could not be read) means there is no
//!   `inv` at all: [`Question::inv`] returns `None`, never a placeholder.
//!
//! [`digest_input`]: crate::write::digest_input
//! [`render_value`]: crate::write::render_value
//! [`digest_tree`]: crate::write::digest_tree

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::digest::sha256_hex;
use crate::messages::InputDescriptor;
use crate::write::record::nests_beyond;
use crate::write::refusal::{Refusal, Violation};
use crate::write::render::{MAX_DEPTH, render_preimage};
use crate::write::scrub::{Scrub, scrub_body};
use crate::write::secrets::SecretSet;

/// The name of the core writer's `inv` derivation (`<name>/<version>`, RFC 0001 Table 5).
///
/// Every carrier of `inv` the core emits (`run`, `receipt.head`, `receipt.inputs`) carries this
/// value beside it. It must change whenever the preimage shape, member ordering, redaction rule,
/// or number rendering changes.
pub const INV_DERIVATION: &str = "core/1";

/// What a run was asked, before any input is read: the part of `inv`'s preimage that does not
/// depend on the inputs.
#[derive(Clone, Copy)]
pub struct Question<'a> {
    /// The tool's name.
    pub tool: &'a str,
    /// The tool's own version.
    pub version: &'a str,
    /// The command that runs.
    pub command: &'a str,
    /// The tool's interpretation of its arguments, as the head is given it: not yet redacted.
    pub resolved: &'a Map<String, Value>,
}

impl core::fmt::Debug for Question<'_> {
    /// Names the tool, version and command (public identity) and counts `resolved`, which holds
    /// the tool's own values, secrets among them.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Question")
            .field("tool", &self.tool)
            .field("version", &self.version)
            .field("command", &self.command)
            .field("resolved", &self.resolved.len())
            .finish()
    }
}

impl Question<'_> {
    /// The `inv` of this question over `inputs`, as 64 lowercase hexadecimal digits; `None` when
    /// any input has no `sha256`, because an identity that omits a subject it was asked about is
    /// not safe to claim (spec §2.2). With no inputs it is known at the bootstrap line.
    ///
    /// `inputs` are the raw descriptors; the preimage takes them redacted (`scrub_descriptors`).
    ///
    /// # Errors
    ///
    /// [`Refusal::TooDeep`] for a `resolved` nested beyond what the core writes;
    /// [`Refusal::Unrepresentable`] for a number in it that cannot be written exactly; otherwise a
    /// [`Refusal`] when redaction cannot be applied (two names that come to be one).
    pub fn inv(
        &self,
        secrets: &SecretSet,
        inputs: &[InputDescriptor],
    ) -> Result<Option<String>, Refusal> {
        if inputs.iter().any(|input| input.sha256.is_none()) {
            return Ok(None);
        }
        if nests_beyond(self.resolved, MAX_DEPTH - 1) {
            return Err(Refusal::TooDeep);
        }
        let (resolved, _) = scrub_body(self.resolved, secrets, &Scrub::Tool)?;
        let (inputs, _) = scrub_descriptors(inputs, secrets)?;
        let mut preimage = Map::new();
        preimage.insert(String::from("tool"), Value::String(String::from(self.tool)));
        preimage.insert(String::from("v"), Value::String(String::from(self.version)));
        preimage.insert(
            String::from("command"),
            Value::String(String::from(self.command)),
        );
        preimage.insert(String::from("resolved"), Value::Object(resolved));
        let described: Vec<Value> = inputs
            .iter()
            .map(|input| {
                let mut member = Map::new();
                member.insert(String::from("path"), Value::String(input.path.clone()));
                if let Some(role) = &input.role {
                    member.insert(String::from("role"), Value::String(role.clone()));
                }
                if let Some(digest) = &input.sha256 {
                    member.insert(String::from("sha256"), Value::String(digest.clone()));
                }
                Value::Object(member)
            })
            .collect();
        preimage.insert(String::from("inputs"), Value::Array(described));
        // The map holds the members in its own order; `render_preimage` writes them in the order
        // above.
        let text = render_preimage(&Value::Object(preimage))?;
        Ok(Some(sha256_hex(text.as_bytes())))
    }
}

/// The input descriptors with every declared secret replaced in `path` and `role`, which hold the
/// tool's values; `sha256` and `error` are the writer's own and stay as they are. With them, the
/// places a secret was replaced, as JSON Pointers into `{"inputs": [...]}`.
///
/// # Errors
///
/// A [`Refusal`] when redaction cannot be applied.
pub(crate) fn scrub_descriptors(
    inputs: &[InputDescriptor],
    secrets: &SecretSet,
) -> Result<(Vec<InputDescriptor>, Vec<String>), Refusal> {
    let mut holder = Map::new();
    holder.insert(
        String::from("inputs"),
        Value::Array(
            inputs
                .iter()
                .map(|input| {
                    let mut member = Map::new();
                    member.insert(String::from("path"), Value::String(input.path.clone()));
                    if let Some(role) = &input.role {
                        member.insert(String::from("role"), Value::String(role.clone()));
                    }
                    if let Some(digest) = &input.sha256 {
                        member.insert(String::from("sha256"), Value::String(digest.clone()));
                    }
                    if let Some(error) = &input.error {
                        member.insert(String::from("error"), Value::String(error.clone()));
                    }
                    Value::Object(member)
                })
                .collect(),
        ),
    );
    let (scrubbed, replaced) = scrub_body(&holder, secrets, &Scrub::Writer { verbatim: &[] })?;
    let invalid = || {
        Refusal::Invalid(Violation::Type {
            at: String::from("/inputs"),
        })
    };
    let Some(Value::Array(items)) = scrubbed.get("inputs") else {
        return Err(invalid());
    };
    let out: Vec<InputDescriptor> = items
        .iter()
        .filter_map(|item| serde_json::from_value(item.clone()).ok())
        .collect();
    // The descriptors are never dropped: a count that differs is a defect in this function.
    if out.len() == inputs.len() {
        Ok((out, replaced))
    } else {
        Err(invalid())
    }
}

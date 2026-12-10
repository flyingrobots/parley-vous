//! The recovery anchor: what a retention pass will write into `.retention.lock` (RFC 0001
//! contracts, Table 5e and "The recovery anchor"; task T11b, flyingrobots/parley-vous#575).
//!
//! The anchor is an internal, versioned type of the core. It is not a Parley-vous message, has no
//! schema id and appears on no stream. It names the acting run, that run's receipt (its custody
//! token and file name) and a `pass` token unique to the pass within the run, which the pass's
//! `intended` retention record carries too.
//!
//! Nothing calls this module yet: the lock a pass takes today still holds the receipt file name
//! alone (`write/retain.rs`), and writing the anchor during a pass is task T11c. Acting on an
//! anchor that does not decode, or is of an unknown version, is task T11d (invariant 2: an
//! obstruction). The module is crate-private: the anchor is internal (Table 5e), so its codec and
//! the variants of its results are not part of the core's public API.
//!
//! # The encoding, version 1
//!
//! One line of JSON, an object, ended by one `\n`, with exactly these members, in this order when
//! the core writes it:
//!
//! ```text
//! {"version":1,"run":"<RUN>","receipt":{"custody":"<CUSTODY>","file":"<RUN>.jsonl"},"pass":"<PASS>"}
//! ```
//!
//! - `version` is the integer `1`, written as digits.
//! - `run` is a run id ([`RunId::parse`]).
//! - `receipt.custody` is `repository-receipts` or `state-receipts`, the custody tokens of a
//!   receipt (the `custody` of a retention record); `receipt.file` is `<run>.jsonl`, the file name
//!   a run's receipt has.
//! - `pass` is 1 to [`MAX_PASS_BYTES`] bytes of printable ASCII other than the space.
//!
//! The codec is written by hand, not generated from the SDL: the SDL is the source of the
//! protocol's messages, and the anchor is not one. Why JSON Lines: it is what every file the core
//! writes already is, a person who must clear an obstruction can read it, and the closing `\n`
//! tells an anchor written whole from one cut short, since no proper prefix of an encoding ends
//! with its only newline.
//!
//! # Decoding
//!
//! [`decode_anchor`] gives exactly one [`DecodedAnchor`] for any bytes, and never panics:
//!
//! 1. More than [`MAX_ANCHOR_BYTES`] bytes: [`AnchorFault::TooLong`], not read further.
//! 2. Exactly a receipt file name (`<run>.jsonl`) and one `\n`, the content today's writers give
//!    the lock: a [`LegacyLock`], never an anchor.
//! 3. Not UTF-8, or not one line ended by its only `\n` (with no CR): [`AnchorFault::NotOneLine`].
//!    An empty file is here: there is no "absent" result.
//! 4. Not a JSON object read by [`from_line`] (which refuses a repeated member name): a fault.
//! 5. No `version`: [`AnchorFault::NoVersion`]; a `version` that is not a non-negative integer
//!    written as digits: [`AnchorFault::VersionNotInteger`]; any other integer than `1`:
//!    [`DecodedAnchor::UnknownVersion`], whatever else the object holds, since this program does
//!    not know that version's members.
//! 6. Version `1` is closed: a member it does not name, a missing member, or a member that does
//!    not validate is a fault ([`AnchorFault::UnknownMember`], [`AnchorFault::Missing`],
//!    [`AnchorFault::Invalid`]). A further member needs a further version.

// Nothing outside this module's tests calls it until T11c (flyingrobots/parley-vous#576) writes
// the anchor during a pass; remove this allowance with that first caller.
#![cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "the anchor's first caller is T11c, flyingrobots/parley-vous#576"
    )
)]

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::messages::{LineError, from_line};
use crate::write::RunId;

/// The one version of the anchor this program knows.
pub(crate) const ANCHOR_VERSION: u64 = 1;

/// The most bytes [`decode_anchor`] reads: a file longer than this is not an anchor this program
/// can read. It leaves room above [`MAX_V1_ANCHOR_BYTES`].
pub(crate) const MAX_ANCHOR_BYTES: usize = 4096;

/// The most bytes the core's encoding of a version-1 anchor takes: 401, for a `pass` token of
/// [`MAX_PASS_BYTES`] quotes, each written as two bytes, beside the longer custody token
/// (`repository-receipts`) and the newline. Without escapes it takes at most 273.
pub(crate) const MAX_V1_ANCHOR_BYTES: usize = 401;

/// The most bytes a `pass` token holds.
pub(crate) const MAX_PASS_BYTES: usize = 128;

/// The custody of the receipt an anchor names: one of the two receipt locations (spec §5), by
/// the custody token a retention record gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ReceiptCustody {
    /// The repository location, `repository-receipts`.
    Repository,
    /// The state location, `state-receipts`.
    State,
}

impl ReceiptCustody {
    /// The custody token: `repository-receipts` or `state-receipts`.
    pub(crate) fn token(self) -> &'static str {
        match self {
            Self::Repository => "repository-receipts",
            Self::State => "state-receipts",
        }
    }

    fn from_token(token: &str) -> Option<Self> {
        match token {
            "repository-receipts" => Some(Self::Repository),
            "state-receipts" => Some(Self::State),
            _ => None,
        }
    }
}

/// A recovery anchor of version 1 that validates: the only way to hold one is
/// [`RecoveryAnchor::new`] or [`decode_anchor`], and both validate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecoveryAnchor {
    run: RunId,
    custody: ReceiptCustody,
    pass: String,
}

impl RecoveryAnchor {
    /// The anchor of the pass `pass` of the run `run`, whose receipt is `<run>.jsonl` in
    /// `custody`.
    ///
    /// # Errors
    ///
    /// [`AnchorFault::Invalid`]`("pass")` when `pass` is empty, longer than [`MAX_PASS_BYTES`],
    /// or holds a byte that is not printable ASCII or is the space.
    pub(crate) fn new(
        run: RunId,
        custody: ReceiptCustody,
        pass: &str,
    ) -> Result<Self, AnchorFault> {
        if !pass_is_valid(pass) {
            return Err(AnchorFault::Invalid("pass"));
        }
        Ok(Self {
            run,
            custody,
            pass: String::from(pass),
        })
    }

    /// The acting run.
    pub(crate) fn run(&self) -> &RunId {
        &self.run
    }

    /// The custody of the acting run's receipt.
    pub(crate) fn receipt_custody(&self) -> ReceiptCustody {
        self.custody
    }

    /// The file name of the acting run's receipt, `<run>.jsonl`.
    pub(crate) fn receipt_file(&self) -> String {
        format!("{}.jsonl", self.run.as_str())
    }

    /// The pass token, which the pass's `intended` record carries too.
    pub(crate) fn pass(&self) -> &str {
        &self.pass
    }

    /// The anchor's bytes, version 1: one JSON line and its `\n` (the module's documentation).
    pub(crate) fn encode(&self) -> Vec<u8> {
        let run = self.run.as_str();
        format!(
            "{{\"version\":{ANCHOR_VERSION},\"run\":\"{run}\",\"receipt\":{{\"custody\":\"{}\",\"file\":\"{run}.jsonl\"}},\"pass\":\"{}\"}}\n",
            self.custody.token(),
            escape(&self.pass),
        )
        .into_bytes()
    }
}

/// A lock file with the content today's writers give it: the receipt file name alone. It is not
/// an anchor; what a pass or recovery does with one is task T11d's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LegacyLock {
    run: RunId,
}

impl LegacyLock {
    /// The run whose receipt the lock names.
    pub(crate) fn run(&self) -> &RunId {
        &self.run
    }

    /// The receipt file name the lock holds, `<run>.jsonl`.
    pub(crate) fn receipt_file(&self) -> String {
        format!("{}.jsonl", self.run.as_str())
    }
}

/// What [`decode_anchor`] found. There is no "absent": an empty file does not decode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DecodedAnchor {
    /// An anchor of version 1 that decodes and validates.
    Anchor(RecoveryAnchor),
    /// A legacy lock, which is not an anchor.
    Legacy(LegacyLock),
    /// An anchor whose `version` is an integer this program does not know. Never read as the
    /// known version: an obstruction (invariant 2).
    UnknownVersion {
        /// The version, as the digits the file wrote.
        version: String,
    },
    /// Not an anchor this program can read: an obstruction (invariant 2), never an empty anchor.
    Undecodable(AnchorFault),
}

/// Why bytes are not an anchor that decodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AnchorFault {
    /// More than [`MAX_ANCHOR_BYTES`] bytes.
    TooLong,
    /// Not UTF-8, or not one line ended by its only `\n`: empty, cut short, or more than one line.
    NotOneLine,
    /// The line is not JSON, or holds a key `serde_json` reserves.
    NotJson,
    /// An object repeats a member name.
    DuplicateMember,
    /// The line is JSON but not an object.
    NotAnObject,
    /// The object has no `version`.
    NoVersion,
    /// The `version` is not a non-negative integer written as digits.
    VersionNotInteger,
    /// A member version 1 does not name, by its path (`extra`, `receipt.more`).
    UnknownMember(String),
    /// A member version 1 requires is missing, by its path.
    Missing(&'static str),
    /// A member is not of its type or does not validate, by its path.
    Invalid(&'static str),
}

/// What `bytes`, the content of an anchor file, are. Total: any bytes give one result, and it
/// never panics (the module's documentation, "Decoding").
pub(crate) fn decode_anchor(bytes: &[u8]) -> DecodedAnchor {
    match decode(bytes) {
        Ok(found) => found,
        Err(fault) => DecodedAnchor::Undecodable(fault),
    }
}

fn decode(bytes: &[u8]) -> Result<DecodedAnchor, AnchorFault> {
    if bytes.len() > MAX_ANCHOR_BYTES {
        return Err(AnchorFault::TooLong);
    }
    let text = core::str::from_utf8(bytes).map_err(|_| AnchorFault::NotOneLine)?;
    let line = text
        .strip_suffix('\n')
        .filter(|line| !line.contains(['\n', '\r']))
        .ok_or(AnchorFault::NotOneLine)?;
    if let Some(run) = line.strip_suffix(".jsonl").and_then(RunId::parse) {
        return Ok(DecodedAnchor::Legacy(LegacyLock { run }));
    }
    let value: Value = from_line(line).map_err(|e| match e {
        LineError::DuplicateKey(_) => AnchorFault::DuplicateMember,
        LineError::ReservedKey | LineError::Json(_) => AnchorFault::NotJson,
    })?;
    let Value::Object(members) = value else {
        return Err(AnchorFault::NotAnObject);
    };
    let version = match members.get("version") {
        None => return Err(AnchorFault::NoVersion),
        Some(Value::Number(n)) => {
            let digits = format!("{n}");
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return Err(AnchorFault::VersionNotInteger);
            }
            digits
        }
        Some(_) => return Err(AnchorFault::VersionNotInteger),
    };
    if version != format!("{ANCHOR_VERSION}") {
        return Ok(DecodedAnchor::UnknownVersion { version });
    }
    version_one(&members).map(DecodedAnchor::Anchor)
}

/// Validates the members of an object whose `version` is `1`.
fn version_one(members: &Map<String, Value>) -> Result<RecoveryAnchor, AnchorFault> {
    closed(members, &["version", "run", "receipt", "pass"], "")?;
    let run = string(members, "run", "run")?;
    let run = RunId::parse(run).ok_or(AnchorFault::Invalid("run"))?;
    let receipt = match members.get("receipt") {
        None => return Err(AnchorFault::Missing("receipt")),
        Some(Value::Object(receipt)) => receipt,
        Some(_) => return Err(AnchorFault::Invalid("receipt")),
    };
    closed(receipt, &["custody", "file"], "receipt.")?;
    let custody = string(receipt, "custody", "receipt.custody")?;
    let custody =
        ReceiptCustody::from_token(custody).ok_or(AnchorFault::Invalid("receipt.custody"))?;
    let file = string(receipt, "file", "receipt.file")?;
    if file.strip_suffix(".jsonl") != Some(run.as_str()) {
        return Err(AnchorFault::Invalid("receipt.file"));
    }
    let pass = string(members, "pass", "pass")?;
    RecoveryAnchor::new(run, custody, pass)
}

/// The first member of `members` not in `names`, as a fault naming its path.
fn closed(members: &Map<String, Value>, names: &[&str], prefix: &str) -> Result<(), AnchorFault> {
    match members.keys().find(|k| !names.contains(&k.as_str())) {
        Some(unknown) => Err(AnchorFault::UnknownMember(format!("{prefix}{unknown}"))),
        None => Ok(()),
    }
}

/// The string member `name`, or a fault naming `path`.
fn string<'a>(
    members: &'a Map<String, Value>,
    name: &str,
    path: &'static str,
) -> Result<&'a str, AnchorFault> {
    match members.get(name) {
        None => Err(AnchorFault::Missing(path)),
        Some(Value::String(s)) => Ok(s),
        Some(_) => Err(AnchorFault::Invalid(path)),
    }
}

/// A `pass` token's rule: 1 to [`MAX_PASS_BYTES`] bytes of printable ASCII, the space excluded.
fn pass_is_valid(pass: &str) -> bool {
    !pass.is_empty() && pass.len() <= MAX_PASS_BYTES && pass.bytes().all(|b| b.is_ascii_graphic())
}

/// `text`, valid by [`pass_is_valid`], as the inside of a JSON string: only `"` and `\` need an
/// escape in printable ASCII.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '"' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests;

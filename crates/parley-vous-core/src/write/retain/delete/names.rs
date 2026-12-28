//! This module owns quarantine names (the parent module's "Quarantine names"): how a bundle's
//! parts are named while aside, how such a name is read back, and the random token they share.

use alloc::string::String;

use super::super::head::DIGEST_DIGITS;
use super::super::{StrandCause, Stranded};
use crate::port::Randomness;
use crate::write::line::RunId;

/// The prefix of every quarantine name.
const QUARANTINE_PREFIX: &str = ".retention-";

/// The suffix of a quarantined receipt.
const HELD: &str = ".held";

/// The suffix of a quarantined sidecar directory.
const SIDECARS: &str = ".sidecars";

/// The digits of a token.
const HEX: &[u8; 16] = b"0123456789abcdef";

/// How many digits a token has: 128 bits.
const TOKEN_DIGITS: usize = 32;

/// The quarantine names of one bundle, and the names they stand for.
pub(super) struct Bundle {
    pub(super) receipt: String,
    pub(super) stem: String,
    pub(super) held: String,
    pub(super) sidecars: String,
    /// The digest of the receipt's first line, which the sidecars' name records.
    pub(super) owner: String,
}

impl Bundle {
    /// The bundle of `receipt` under `token`, its sidecars' name recording `owner`, the digest
    /// of the receipt's first line.
    pub(super) fn new(receipt: &str, token: &str, owner: &str) -> Self {
        let stem = receipt.strip_suffix(".jsonl").unwrap_or(receipt);
        Self {
            receipt: String::from(receipt),
            stem: String::from(stem),
            held: alloc::format!("{QUARANTINE_PREFIX}{token}-{stem}{HELD}"),
            sidecars: alloc::format!("{QUARANTINE_PREFIX}{token}-{stem}-{owner}{SIDECARS}"),
            owner: String::from(owner),
        }
    }
}

/// How many hexadecimal digits of the owning receipt's first-line digest a sidecar quarantine
/// name carries.
const OWNER_DIGITS: usize = DIGEST_DIGITS;

/// One part of a bundle under its quarantine name.
pub(super) struct Part<'a> {
    pub(super) name: &'a str,
    pub(super) token: &'a str,
    pub(super) stem: &'a str,
    /// The receipt (`.held`), or its sidecar directory (`.sidecars`).
    pub(super) held: bool,
    /// For sidecars, the digest of their receipt's first line, which the name records.
    pub(super) owner: Option<&'a str>,
}

/// The parts of a quarantine name, or `None` for any other name.
pub(super) fn parse(name: &str) -> Option<Part<'_>> {
    let rest = name.strip_prefix(QUARANTINE_PREFIX)?;
    let token = rest.get(..TOKEN_DIGITS)?;
    if !token.bytes().all(|b| HEX.contains(&b)) {
        return None;
    }
    let rest = rest.get(TOKEN_DIGITS..)?.strip_prefix('-')?;
    // `<stem>.held`, or `<stem>-<owner>.sidecars`: a run id has no `-`, so the owner is what
    // follows the last one.
    let (stem, held, owner) = if let Some(stem) = rest.strip_suffix(HELD) {
        (stem, true, None)
    } else {
        let (stem, owner) = rest.strip_suffix(SIDECARS)?.rsplit_once('-')?;
        let shaped = owner.len() == OWNER_DIGITS && owner.bytes().all(|b| HEX.contains(&b));
        (stem, false, Some(shaped.then_some(owner)?))
    };
    // Only what this module generates: a 32-digit lowercase token, a run id and, for sidecars,
    // a 16-digit lowercase owner.
    RunId::parse(stem)?;
    Some(Part {
        name,
        token,
        stem,
        held,
        owner,
    })
}

/// The run id a quarantine name stands for, or `None` for any other name: the stem of a
/// `.held` receipt or of a `.sidecars` directory, exactly as [`parse`] admits it. Placement asks
/// it of every name in the receipt directory, so a run id a set-aside bundle still holds is never
/// given to a new run.
pub(crate) fn quarantined_stem(name: &str) -> Option<&str> {
    parse(name).map(|part| part.stem)
}

/// The run id of a receipt set aside under the quarantine name `name` (`.held`), or `None` for
/// any other name, sidecars included. A read that lists `<stem>.jsonl` and then finds it gone
/// looks for it under such a name (`read::read_receipt_file`): a retention pass may have moved it
/// aside to check it, and may give it back.
pub(crate) fn quarantined_receipt_stem(name: &str) -> Option<&str> {
    parse(name).filter(|part| part.held).map(|part| part.stem)
}

/// The `(token, stem)` of a receipt set aside under the quarantine name `name` (`.held`), or
/// `None` for any other name.
pub(crate) fn quarantined_receipt_parts(name: &str) -> Option<(&str, &str)> {
    parse(name)
        .filter(|part| part.held)
        .map(|part| (part.token, part.stem))
}

/// Whether `name` is the quarantined sidecar directory matching `token`, `stem`, and optional
/// head digest prefix `owner`.
pub(crate) fn quarantined_sidecars_matches(
    name: &str,
    token: &str,
    stem: &str,
    owner: Option<&str>,
) -> bool {
    parse(name).is_some_and(|part| {
        !part.held
            && part.token == token
            && part.stem == stem
            && owner.is_none_or(|expected| part.owner == Some(expected))
    })
}

impl Part<'_> {
    /// The name it stands for: `<stem>.jsonl` for a receipt, `<stem>` for its sidecars.
    pub(super) fn original(&self) -> String {
        if self.held {
            alloc::format!("{}.jsonl", self.stem)
        } else {
            String::from(self.stem)
        }
    }

    pub(super) fn stranded(&self, cause: StrandCause) -> Stranded {
        Stranded {
            receipt: self.original(),
            quarantined_as: String::from(self.name),
            cause,
        }
    }
}

/// A token only this call knows: 128 bits from the randomness port, as lowercase hexadecimal.
pub(super) fn token<R: Randomness>(randomness: &mut R) -> String {
    let mut bytes = [0_u8; 16];
    randomness.fill(&mut bytes);
    let mut token = String::with_capacity(TOKEN_DIGITS);
    for byte in bytes {
        for nibble in [byte >> 4, byte & 0x0f] {
            token.push(char::from(
                HEX.get(usize::from(nibble)).copied().unwrap_or(b'0'),
            ));
        }
    }
    token
}

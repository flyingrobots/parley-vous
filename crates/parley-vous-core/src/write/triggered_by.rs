//! This module owns transporting `triggered_by` across parent and child processes and validating
//! it before emission (RFC 0001 C7, contracts Tables 1c and 5, ruling A1, OG-55).
//!
//! # Environment contract
//!
//! [`TRIGGERED_BY_ENV`] (`PARLEY_VOUS_TRIGGERED_BY`) carries the initiating request as a compact
//! JSON [`RecordId`] object (`{"run":"<run>","seq":<seq>}`).
//!
//! A parent run that spawns a child **MUST** call [`child_triggered_by_env`] and apply the result
//! with [`apply_triggered_by_env`] (or an equivalent OS env mutation):
//!
//! - When the parent explicitly names an initiating request, [`TRIGGERED_BY_ENV`] is set (or
//!   replaced) with that encoded [`RecordId`] after passing the secret check.
//! - When the parent does not name an initiating request, [`TRIGGERED_BY_ENV`] is **cleared** so
//!   no parent link or stale value reaches a child or grandchild.
//!
//! `triggered_by` is never part of `inv` (`write::inv`).

use alloc::collections::BTreeMap;
use alloc::string::String;

use serde_json::{Map, Number, Value};

use crate::messages::RecordId;
use crate::port::Environment;
use crate::write::refusal::{IntegerFault, Refusal, Violation};
use crate::write::secrets::SecretSet;

/// Environment variable that transports `triggered_by` from a parent to an explicit child run.
pub const TRIGGERED_BY_ENV: &str = "PARLEY_VOUS_TRIGGERED_BY";

/// Maximum `seq` allowed by spec §1.5 rule 1 (`2^53 - 1`).
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// What a parent run writes to a child process's environment for [`TRIGGERED_BY_ENV`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TriggeredByEnvUpdate {
    /// Set or replace [`TRIGGERED_BY_ENV`] with the encoded [`RecordId`].
    Set(String),
    /// Remove [`TRIGGERED_BY_ENV`] so no stale or inherited link reaches the child.
    Clear,
}

/// Validates a `triggered_by` [`RecordId`] and checks that its `run` carries no declared secret.
///
/// # Errors
///
/// - [`Refusal::Invalid`] when `run` is empty or `seq` is negative or above `2^53 - 1`.
/// - [`Refusal::TriggeredByCarriesSecret`] when a declared secret occurs in `run`.
pub(crate) fn validate_triggered_by(link: &RecordId, secrets: &SecretSet) -> Result<(), Refusal> {
    if link.run.is_empty() {
        return Err(Refusal::Invalid(Violation::Type {
            at: String::from("/triggered_by/run"),
        }));
    }
    if !(0..=MAX_SAFE_INTEGER).contains(&link.seq) {
        return Err(Refusal::Invalid(Violation::Integer {
            at: String::from("/triggered_by/seq"),
            fault: IntegerFault::OutOfRange,
        }));
    }
    if secrets.occurs_in(&link.run) {
        return Err(Refusal::TriggeredByCarriesSecret);
    }
    Ok(())
}

/// Returns a canonical copy of `link` with no extra members.
pub(crate) fn normalize_record_id(link: &RecordId) -> RecordId {
    RecordId {
        run: link.run.clone(),
        seq: link.seq,
        extra: Map::new(),
    }
}

/// Encodes `link` as compact JSON `{"run":"<run>","seq":<seq>}` for [`TRIGGERED_BY_ENV`].
///
/// # Errors
///
/// [`Refusal::Invalid`] when `run` is empty or `seq` is outside `0..=2^53 - 1`.
pub fn encode_triggered_by(link: &RecordId) -> Result<String, Refusal> {
    validate_triggered_by(link, &SecretSet::none())?;
    let mut obj = Map::new();
    obj.insert(String::from("run"), Value::String(link.run.clone()));
    obj.insert(String::from("seq"), Value::Number(Number::from(link.seq)));
    serde_json::to_string(&Value::Object(obj))
        .map_err(|err| Refusal::Unreadable(alloc::format!("{err}")))
}

/// Strictly decodes a [`TRIGGERED_BY_ENV`] value into a [`RecordId`].
///
/// Returns `None` for empty, malformed, extra-member, negative-`seq`, fractional, or out-of-range
/// inputs so a corrupt environment value is never carried.
pub fn decode_triggered_by(raw: &str) -> Option<RecordId> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let Value::Object(obj) = serde_json::from_str::<Value>(trimmed).ok()? else {
        return None;
    };
    if obj.len() != 2 {
        return None;
    }
    let run = obj.get("run")?.as_str()?;
    if run.is_empty() {
        return None;
    }
    let seq_val = obj.get("seq")?.as_i64()?;
    if !(0..=MAX_SAFE_INTEGER).contains(&seq_val) {
        return None;
    }
    Some(RecordId {
        run: String::from(run),
        seq: seq_val,
        extra: Map::new(),
    })
}

/// Reads and strictly decodes [`TRIGGERED_BY_ENV`] from `env`.
///
/// Returns `None` when unset, non-UTF-8, empty, or malformed.
pub fn read_triggered_by_env<E: Environment>(env: &E) -> Option<RecordId> {
    let raw = env.var(TRIGGERED_BY_ENV).ok()??;
    decode_triggered_by(&raw)
}

/// Computes the [`TRIGGERED_BY_ENV`] update a parent run must apply to a child's environment.
///
/// - `Some(link)`: validates `link` (including the secret check) and returns
///   [`TriggeredByEnvUpdate::Set`].
/// - `None`: returns [`TriggeredByEnvUpdate::Clear`] so no parent or stale value leaks to the
///   child or grandchild.
///
/// # Errors
///
/// [`Refusal::Invalid`] when `link` is malformed, or [`Refusal::TriggeredByCarriesSecret`] when
/// `link.run` carries a declared secret.
pub fn child_triggered_by_env(
    link: Option<&RecordId>,
    secrets: &SecretSet,
) -> Result<TriggeredByEnvUpdate, Refusal> {
    match link {
        None => Ok(TriggeredByEnvUpdate::Clear),
        Some(link) => {
            validate_triggered_by(link, secrets)?;
            let encoded = encode_triggered_by(link)?;
            Ok(TriggeredByEnvUpdate::Set(encoded))
        }
    }
}

/// Applies `update` to a child process's environment map, removing or replacing
/// [`TRIGGERED_BY_ENV`].
pub fn apply_triggered_by_env(
    child_env: &mut BTreeMap<String, String>,
    update: &TriggeredByEnvUpdate,
) {
    match update {
        TriggeredByEnvUpdate::Set(value) => {
            child_env.insert(String::from(TRIGGERED_BY_ENV), value.clone());
        }
        TriggeredByEnvUpdate::Clear => {
            child_env.remove(TRIGGERED_BY_ENV);
        }
    }
}

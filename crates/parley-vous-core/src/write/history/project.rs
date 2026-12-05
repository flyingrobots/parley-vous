//! This module owns the history stream's transform (spec §8, informative): a projection of the
//! stream's copy of a run, configured in code.
//!
//! Stub: the types only. The rule lands with flyingrobots/parley-vous#284.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

use crate::digest::sha256_hex;
use crate::write::secrets::SecretSet;

/// The code of the warning for a line withheld because the transform failed on it.
pub const TRANSFORM_FAILED_CODE: &str = "history.transform_failed";
/// The code of the warning for a line withheld because what the transform returned cannot be
/// written or no longer validates against the schema for its exact pair.
pub const TRANSFORM_INVALID_CODE: &str = "history.transform_invalid";
/// The code of the warning for a line withheld because the writer cannot re-validate it.
pub const TRANSFORM_UNCHECKABLE_CODE: &str = "history.transform_uncheckable";
/// The code of the warning for a line withheld because it would carry a declared secret.
pub const TRANSFORM_UNREDACTED_CODE: &str = "history.transform_unredacted";
/// The code of the warning for a line never handed to the transform: it holds a number the
/// writer cannot hold exactly.
pub const NUMBER_UNREPRESENTABLE_CODE: &str = "history.number_unrepresentable";

/// What a transform is called on the stream: its name and the digest of its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformIdentity {
    name: String,
    sha256: String,
}

impl TransformIdentity {
    /// The identity of a transform named `name` whose source text is `source`.
    pub fn new(name: &str, source: &str) -> Self {
        let _ = sha256_hex(source.as_bytes());
        Self {
            name: String::from(name),
            sha256: String::new(),
        }
    }

    /// The name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The digest.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

/// A transform failed on a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransformFailed;

/// A projection of one record for the stream's copy.
pub trait HistoryTransform {
    /// Projects one record.
    ///
    /// # Errors
    ///
    /// [`TransformFailed`] when the transform cannot project it.
    fn project(&mut self, record: Value) -> Result<Option<Value>, TransformFailed>;
}

impl<F> HistoryTransform for F
where
    F: FnMut(Value) -> Result<Option<Value>, TransformFailed>,
{
    fn project(&mut self, record: Value) -> Result<Option<Value>, TransformFailed> {
        self(record)
    }
}

/// The run's projection.
pub(crate) struct Projection {
    pub(crate) identity: TransformIdentity,
    transform: Box<dyn HistoryTransform>,
}

impl core::fmt::Debug for Projection {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Projection").finish_non_exhaustive()
    }
}

/// Why a line was withheld from the stream: the warning's code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WithholdCause {
    /// [`TRANSFORM_FAILED_CODE`].
    Failed,
    /// [`TRANSFORM_INVALID_CODE`].
    Invalid,
    /// [`TRANSFORM_UNCHECKABLE_CODE`].
    Uncheckable,
    /// [`TRANSFORM_UNREDACTED_CODE`].
    Unredacted,
    /// [`NUMBER_UNREPRESENTABLE_CODE`].
    NumberUnrepresentable,
}

/// A line withheld from the stream, and what its warning says.
#[derive(Clone)]
pub(crate) struct WithheldLine {
    pub(crate) cause: WithholdCause,
    pub(crate) seq: Option<u64>,
    pub(crate) numbers: Vec<String>,
}

/// What became of one line.
pub(crate) enum Projected {
    /// The bytes to append.
    Line(Vec<u8>),
    /// Withheld; with the warning to raise, or none when the transform withheld it.
    Withheld(Option<WithheldLine>),
}

impl Projection {
    pub(crate) fn new(identity: TransformIdentity, transform: Box<dyn HistoryTransform>) -> Self {
        Self {
            identity,
            transform,
        }
    }

    /// Projects one receipt line.
    pub(crate) fn project(&mut self, bytes: &[u8], _secrets: &SecretSet) -> Projected {
        let _ = &mut self.transform;
        Projected::Line(bytes.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use alloc::rc::Rc;
    use core::cell::Cell;

    // PE-35f: receipt text holding a number the writer cannot represent. No public call writes
    // such text (the writer refuses a record it could not read back), so it is handed to the
    // projection directly.
    #[test]
    fn a_number_the_writer_cannot_represent_is_never_rounded_for_a_transform() {
        let called = Rc::new(Cell::new(false));
        let seen = Rc::clone(&called);
        let transform = move |record: Value| -> Result<Option<Value>, TransformFailed> {
            seen.set(true);
            Ok(Some(record))
        };
        let mut projection = Projection::new(
            TransformIdentity::new("identity", "fn identity"),
            Box::new(transform),
        );
        let text = concat!(
            r#"{"event":"result","t":1796181228333,"seq":5,"run":"01KBG0000000000000000000000","#,
            r#""value":0.10000000000000001,"_schema":{"id":"x.result","version":"1.0.0"}}"#,
            "\n"
        );
        let Projected::Withheld(Some(withheld)) =
            projection.project(text.as_bytes(), &SecretSet::none())
        else {
            panic!("the line is withheld, with a warning");
        };
        assert!(!called.get(), "the transform is never handed the record");
        assert_eq!(withheld.cause, WithholdCause::NumberUnrepresentable);
        assert_eq!(withheld.seq, Some(5));
        assert_eq!(withheld.numbers, ["0.10000000000000001"]);
    }
}

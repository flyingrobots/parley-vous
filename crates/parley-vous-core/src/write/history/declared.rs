//! Declared values withheld from the shared history copy (§8).
use super::project::{ENVELOPE, HistoryTransform, TransformFailed, TransformIdentity};
use crate::messages::{TransformLossEntry, TransformLosses, TransformLossesKnown};
use crate::write::{SecretSet, scrub::projection_body};
use serde_json::{Map, Value};

/// Projects caller-declared private strings out of the shared stream.
pub struct DeclaredProjection(SecretSet);

impl DeclaredProjection {
    /// An empty set configures no transform, so the stream has no opening line.
    pub fn new(values: &[&str]) -> Option<Self> {
        let set = SecretSet::new(values.iter().copied());
        (!set.is_empty()).then_some(Self(set))
    }

    /// This identity depends on the implementation and never on caller values.
    pub fn identity() -> TransformIdentity {
        TransformIdentity::new("declaredProjection", include_str!("declared.rs")).with_losses(
            TransformLosses {
                known: TransformLossesKnown::Declared,
                entries: Some(alloc::vec![TransformLossEntry {
                    pointer: alloc::string::String::from("/*"),
                    effect: alloc::string::String::from("narrowed"),
                    extra: Map::new(),
                }]),
                extra: Map::new(),
            },
        )
    }
}

impl HistoryTransform for DeclaredProjection {
    fn project(&mut self, record: Value) -> Result<Option<Value>, TransformFailed> {
        self.project_with_context(record, super::ProjectionContext::default())
            .map_err(|_| TransformFailed)
    }
    fn project_with_context(
        &mut self,
        record: Value,
        context: super::ProjectionContext,
    ) -> Result<Option<Value>, super::ProjectionError> {
        let Value::Object(mut body) = record else {
            return Err(super::ProjectionError::Failed);
        };
        let mut envelope = Map::new();
        for name in ENVELOPE {
            if let Some(v) = body.remove(name) {
                envelope.insert(name.into(), v);
            }
        }
        let scrubbed =
            projection_body(&body, &self.0, context).map_err(|_| super::ProjectionError::Failed)?;
        envelope.extend(scrubbed);
        Ok(Some(Value::Object(envelope)))
    }
}

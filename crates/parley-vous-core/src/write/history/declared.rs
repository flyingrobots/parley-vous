//! Declared values withheld from the shared history copy (§8).
use super::project::{ENVELOPE, HistoryTransform, TransformFailed, TransformIdentity};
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
        TransformIdentity::new("declaredProjection", include_str!("declared.rs"))
    }
}

impl HistoryTransform for DeclaredProjection {
    fn project(&mut self, record: Value) -> Result<Option<Value>, TransformFailed> {
        let Value::Object(mut body) = record else {
            return Err(TransformFailed);
        };
        let mut envelope = Map::new();
        for name in ENVELOPE {
            if let Some(v) = body.remove(name) {
                envelope.insert(name.into(), v);
            }
        }
        let protocol = envelope
            .get("_schema")
            .and_then(|s| s.get("id"))
            .and_then(Value::as_str)
            .is_some_and(|id| id.starts_with("parley-vous."));
        let scrubbed = projection_body(&body, &self.0, protocol).map_err(|_| TransformFailed)?;
        envelope.extend(scrubbed);
        Ok(Some(Value::Object(envelope)))
    }
}

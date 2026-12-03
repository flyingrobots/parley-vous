//! Equality of what two copies of a value state (spec rule (A) of §4.5: numbers by mathematical
//! value, not by spelling).

use serde_json::Value;

use crate::schema::values_equal;

/// Whether two values state the same thing: objects by their members whatever their order,
/// numbers by value, everything else as it is.
pub fn values_agree(a: &Value, b: &Value) -> bool {
    values_equal(a, b)
}

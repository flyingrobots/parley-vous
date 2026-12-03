//! Equality of what two copies of a value state (spec rule (A) of §4.5: numbers by mathematical
//! value, not by spelling).

use alloc::string::ToString;

use serde_json::Value;

use crate::number::value_key;

/// Whether two numbers, as written, are one number: by the exact key of `number::value_key`, of
/// any size, with no threshold. Text that is not a number is compared as text.
pub(super) fn numbers_equal(a: &str, b: &str) -> bool {
    match (value_key(a), value_key(b)) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

/// Whether two values state the same thing: objects by their members whatever their order,
/// numbers by value, everything else as it is.
pub fn values_agree(a: &Value, b: &Value) -> bool {
    values_equal(a, b)
}

/// Whether two values state the same thing: objects by their members whatever their order,
/// numbers by value, everything else as it is.
pub(super) fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => numbers_equal(&x.to_string(), &y.to_string()),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| values_equal(v, w)))
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(v, w)| values_equal(v, w))
        }
        _ => a == b,
    }
}

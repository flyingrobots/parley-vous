//! Equality of what two copies of a value state (spec rule (A) of §4.5: numbers by mathematical
//! value, not by spelling).

use alloc::borrow::ToOwned;
use alloc::string::{String, ToString};

use serde_json::Value;

/// A decimal number as sign, significant digits and power of ten, so `1`, `1.0`, `1e0` and `10e-1`
/// are one number and `9007199254740993` and `9007199254740992` are two, of any size.
#[derive(PartialEq, Eq)]
enum Decimal {
    Zero,
    Finite {
        negative: bool,
        digits: String,
        exponent: i64,
    },
    /// An exponent too large to hold: compared by the normalised text instead.
    Opaque(String),
}

fn decimal(text: &str) -> Decimal {
    let (negative, rest) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let lower = rest.to_ascii_lowercase();
    let (mantissa, exp) = match lower.split_once('e') {
        Some((m, e)) => (m.to_owned(), Some(e.to_owned())),
        None => (lower.clone(), None),
    };
    let exp: Option<i64> = match exp {
        None => Some(0),
        Some(e) => e.trim_start_matches('+').parse().ok(),
    };
    let Some(exp) = exp else {
        return Decimal::Opaque(lower);
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa.as_str(), ""));
    let mut digits: String = int.chars().chain(frac.chars()).collect();
    let fraction_len = i64::try_from(frac.len()).unwrap_or(i64::MAX);
    let trimmed = digits.trim_start_matches('0').to_owned();
    digits = trimmed;
    if digits.is_empty() {
        return Decimal::Zero;
    }
    let before = digits.len();
    let kept = digits.trim_end_matches('0').to_owned();
    let stripped = i64::try_from(before - kept.len()).unwrap_or(i64::MAX);
    Decimal::Finite {
        negative,
        digits: kept,
        exponent: exp.saturating_sub(fraction_len).saturating_add(stripped),
    }
}

/// Whether two numbers, as written, are one number.
pub(super) fn numbers_equal(a: &str, b: &str) -> bool {
    decimal(a) == decimal(b)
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

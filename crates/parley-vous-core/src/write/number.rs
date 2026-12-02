//! This module owns how a JSON number is held and written: the rules the numeric corpus
//! (`conformance/numbers`) pins, decided from the token as it was written.
//!
//! - An **integer-valued** number is written as plain digits however it was spelt: `5.0`, `5e0`
//!   and `1e3` are `5`, `5` and `1000`, `-0` is `0`, and `9007199254740993.0` is
//!   `9007199254740993`. Beyond 2^53-1 it is still the integer it states, never a double's
//!   rounding of it.
//! - A number that is **not an integer** is held only when its decimal value equals that of its
//!   standard JSON serialisation (what `JSON.stringify` writes for the double it rounds to), and
//!   is written as that serialisation. `0.1`, `0.10` and `1e-1` are one value and are written
//!   `0.1`; `0.10000000000000001` rounds to the same double and states another decimal, so it
//!   cannot be held, and neither can `1e-400`, which underflows to zero.
//! - An integer of more than [`MAX_EXACT_DIGITS`] digits cannot be held. That is this
//!   implementation's limit, not a property of JSON, and it is the corpus's.
//!
//! Nothing here allocates in proportion to a number's magnitude: `1e1000000000` is classified
//! from its digits and its exponent, found to be past the cap, and never built.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

/// The most decimal digits an integer may have and still be written exactly.
pub const MAX_EXACT_DIGITS: usize = 4096;

/// The largest integer a double holds exactly, 2^53-1: where an integer stops being safe.
pub const SAFE_INTEGER_MAX: i64 = 9_007_199_254_740_991;

/// A number token that cannot be written without changing its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unrepresentable;

/// A power of ten, exact, of any size: a sign and the digits of its magnitude with no leading
/// zero (none at all for zero, which has no sign).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Exponent {
    negative: bool,
    magnitude: String,
}

impl Exponent {
    fn new(negative: bool, digits: &str) -> Self {
        let magnitude = digits.trim_start_matches('0');
        Self {
            negative: negative && !magnitude.is_empty(),
            magnitude: String::from(magnitude),
        }
    }

    fn of(value: i128) -> Self {
        Self::new(value < 0, &format!("{}", value.unsigned_abs()))
    }

    /// The exponent as an integer, when it fits one comfortably: every cap in this crate is far
    /// inside it.
    fn small(&self) -> Option<i128> {
        if self.magnitude.len() > 36 {
            return None;
        }
        let value = self
            .magnitude
            .bytes()
            .fold(0_i128, |n, b| n * 10 + i128::from(b - b'0'));
        Some(if self.negative { -value } else { value })
    }

    /// This plus `other`, exactly, whatever their size.
    fn plus(&self, other: &Self) -> Self {
        if self.negative == other.negative {
            return Self::new(
                self.negative,
                &add_magnitudes(&self.magnitude, &other.magnitude),
            );
        }
        match compare_magnitudes(&self.magnitude, &other.magnitude) {
            core::cmp::Ordering::Equal => Self::new(false, ""),
            core::cmp::Ordering::Greater => Self::new(
                self.negative,
                &subtract_magnitudes(&self.magnitude, &other.magnitude),
            ),
            core::cmp::Ordering::Less => Self::new(
                other.negative,
                &subtract_magnitudes(&other.magnitude, &self.magnitude),
            ),
        }
    }

    /// `0` or the exponent with its `-`: one text for one value.
    fn text(&self) -> String {
        if self.magnitude.is_empty() {
            return String::from("0");
        }
        format!("{}{}", if self.negative { "-" } else { "" }, self.magnitude)
    }
}

fn compare_magnitudes(a: &str, b: &str) -> core::cmp::Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

fn add_magnitudes(a: &str, b: &str) -> String {
    let (mut a, mut b) = (a.bytes().rev(), b.bytes().rev());
    let mut out: Vec<u8> = Vec::new();
    let mut carry = 0;
    loop {
        let (x, y) = (a.next(), b.next());
        if x.is_none() && y.is_none() && carry == 0 {
            break;
        }
        let sum = x.map_or(0, |d| d - b'0') + y.map_or(0, |d| d - b'0') + carry;
        out.push(b'0' + sum % 10);
        carry = sum / 10;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// `a - b` for `a >= b`.
fn subtract_magnitudes(a: &str, b: &str) -> String {
    let mut b = b.bytes().rev();
    let mut out: Vec<u8> = Vec::new();
    let mut borrow = 0;
    for x in a.bytes().rev() {
        let mut digit = i16::from(x - b'0') - borrow - i16::from(b.next().map_or(0, |d| d - b'0'));
        borrow = 0;
        if digit < 0 {
            digit += 10;
            borrow = 1;
        }
        out.push(b'0' + u8::try_from(digit).unwrap_or(0));
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// A token as sign, significant digits (no zero at either end) and a power of ten: the value is
/// `digits * 10^exponent`. Zero has no digits.
#[derive(Debug)]
struct Decimal {
    negative: bool,
    /// The digits of the integer and fraction parts joined, with the zeros at both ends trimmed.
    digits: String,
    /// The power of ten, exact: the written exponent with the point and the trailing zeros taken
    /// into account, however many digits it has. There is no limit and no saturation.
    exponent: Exponent,
}

fn decimal(token: &str) -> Option<Decimal> {
    let (negative, rest) = match token.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, token),
    };
    let (mantissa, exponent_text) = match rest.split_once(['e', 'E']) {
        Some((m, e)) => (m, Some(e)),
        None => (rest, None),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || !fraction.bytes().all(|b| b.is_ascii_digit())
        || (mantissa.contains('.') && fraction.is_empty())
    {
        return None;
    }
    let mut written = Exponent::new(false, "");
    if let Some(text) = exponent_text {
        let (negative, digits) = match text.strip_prefix('-') {
            Some(d) => (true, d),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        written = Exponent::new(negative, digits);
    }
    let all: String = whole.chars().chain(fraction.chars()).collect();
    let trimmed_end = all.trim_end_matches('0');
    let trailing = i128::try_from(all.len() - trimmed_end.len()).ok()?;
    let digits = trimmed_end.trim_start_matches('0');
    let fraction_len = i128::try_from(fraction.len()).ok()?;
    let digits = String::from(digits);
    let exponent = if digits.is_empty() {
        Exponent::new(false, "")
    } else {
        written.plus(&Exponent::of(trailing - fraction_len))
    };
    Some(Decimal {
        negative,
        digits,
        exponent,
    })
}

/// The exact value of the number written `token`, as text: its sign, its significant digits (the
/// zeros at both ends stripped) and its power of ten, so that two spellings of one value (`1e-400`,
/// `10e-401`, `0.1e-399`, `1E-0400`) have one key and two values never do. Decided by the decimal,
/// never by a double, and with no threshold: the exponent is the written one plus the point's and
/// the trailing zeros' shift, added exactly as decimal text, however many digits it has. Every zero
/// is one key, `0`, whatever its sign or exponent. `None` for text that is not a number.
pub(crate) fn value_key(token: &str) -> Option<String> {
    let at = decimal(token)?;
    if at.digits.is_empty() {
        return Some(String::from("0"));
    }
    Some(format!(
        "{}{}e{}",
        if at.negative { "-" } else { "" },
        at.digits,
        at.exponent.text()
    ))
}

/// The text a writer emits for the number written `token`, or [`Unrepresentable`].
///
/// # Errors
///
/// [`Unrepresentable`] when the token is an integer of more than [`MAX_EXACT_DIGITS`] digits, or
/// a decimal that is not the decimal its double's standard serialisation states (including one
/// that underflows to zero), or is not a JSON number at all.
pub fn render(token: &str) -> Result<String, Unrepresentable> {
    let at = decimal(token).ok_or(Unrepresentable)?;
    if at.digits.is_empty() {
        return Ok(String::from("0"));
    }
    if !at.exponent.negative {
        // An integer. An exponent too big to hold in an integer is past the cap.
        let power = at.exponent.small().ok_or(Unrepresentable)?;
        let length = i128::try_from(at.digits.len())
            .map_err(|_| Unrepresentable)?
            .saturating_add(power);
        if length > i128::try_from(MAX_EXACT_DIGITS).map_err(|_| Unrepresentable)? {
            return Err(Unrepresentable);
        }
        let zeros = usize::try_from(power).map_err(|_| Unrepresentable)?;
        let mut out = String::with_capacity(at.digits.len() + zeros + 1);
        if at.negative {
            out.push('-');
        }
        out.push_str(&at.digits);
        out.extend(core::iter::repeat_n('0', zeros));
        return Ok(out);
    }
    // Not an integer: a number only when the double it rounds to prints the same decimal.
    let double: f64 = token.parse().map_err(|_| Unrepresentable)?;
    if !double.is_finite() || double == 0.0 {
        return Err(Unrepresentable);
    }
    let shortest = shortest(double);
    let printed = decimal(&shortest).ok_or(Unrepresentable)?;
    if printed.digits == at.digits
        && printed.exponent == at.exponent
        && printed.negative == at.negative
    {
        Ok(shortest)
    } else {
        Err(Unrepresentable)
    }
}

/// The standard JSON serialisation of a finite, nonzero double: ECMAScript's `Number::toString`,
/// which is the shortest digit string that reads back as the same double, laid out by magnitude.
fn shortest(double: f64) -> String {
    // `{:e}` prints the shortest digits that round-trip, as `d.ddde-N`.
    let scientific = format!("{:e}", double.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i64 = exponent.parse().unwrap_or(0);
    // The value is 0.DIGITS * 10^n.
    let n = exponent + 1;
    let k = i64::try_from(digits.len()).unwrap_or(i64::MAX);
    let mut out = String::new();
    if double.is_sign_negative() {
        out.push('-');
    }
    if k <= n && n <= 21 {
        out.push_str(&digits);
        out.extend(core::iter::repeat_n(
            '0',
            usize::try_from(n - k).unwrap_or(0),
        ));
    } else if 0 < n && n <= 21 {
        let point = usize::try_from(n).unwrap_or(0);
        out.extend(digits.chars().take(point));
        out.push('.');
        out.extend(digits.chars().skip(point));
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        out.extend(core::iter::repeat_n('0', usize::try_from(-n).unwrap_or(0)));
        out.push_str(&digits);
    } else {
        let mut chars = digits.chars();
        out.extend(chars.next());
        if k > 1 {
            out.push('.');
            out.extend(chars);
        }
        out.push('e');
        out.push(if n - 1 < 0 { '-' } else { '+' });
        let _ = write!(out, "{}", (n - 1).abs());
    }
    out
}

/// Every number in the JSON text `text` that cannot be written exactly, as it was written, in
/// document order.
///
/// A value read by `serde_json` respells an exponent (`1E5` becomes `1e+5`), so a refusal that
/// must name a number as the tool wrote it takes it from the text: strings are skipped by their
/// closing quote, and every other run of `-`, digits, `.`, `e`, `E` and `+` is a number.
pub fn unrepresentable_in(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        match b {
            b'"' => {
                i += 1;
                while let Some(&c) = bytes.get(i) {
                    i += 1;
                    match c {
                        b'\\' => i += 1,
                        b'"' => break,
                        _ => {}
                    }
                }
            }
            b'-' | b'0'..=b'9' => {
                let start = i;
                while bytes
                    .get(i)
                    .is_some_and(|c| matches!(c, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'))
                {
                    i += 1;
                }
                if let Some(token) = text.get(start..i)
                    && render(token).is_err()
                {
                    found.push(String::from(token));
                }
            }
            _ => i += 1,
        }
    }
    found
}

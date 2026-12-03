//! The exact value of a JSON number as written: the one place two spellings are decided to be one
//! number or two (spec rule (A) of §4.5: numbers by mathematical value, not by spelling).
//!
//! A number is a sign, significant digits and a power of ten held as exact decimal text of any
//! length, with no threshold and no saturation, so `1e9223372036854775807` and
//! `10e9223372036854775807` are two numbers and `1e99999999999999999999` and
//! `10e99999999999999999998` are one. The writer renders from it ([`crate::write`]) and the
//! reader compares by it ([`crate::read`]).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A power of ten, exact, of any size: a sign and the digits of its magnitude with no leading
/// zero (none at all for zero, which has no sign).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Exponent {
    pub(crate) negative: bool,
    pub(crate) magnitude: String,
}

impl Exponent {
    pub(crate) fn new(negative: bool, digits: &str) -> Self {
        let magnitude = digits.trim_start_matches('0');
        Self {
            negative: negative && !magnitude.is_empty(),
            magnitude: String::from(magnitude),
        }
    }

    pub(crate) fn of(value: i128) -> Self {
        Self::new(value < 0, &format!("{}", value.unsigned_abs()))
    }

    /// The exponent as an integer, when it fits one comfortably: every cap in this crate is far
    /// inside it.
    pub(crate) fn small(&self) -> Option<i128> {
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
    pub(crate) fn plus(&self, other: &Self) -> Self {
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
    pub(crate) fn text(&self) -> String {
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
pub(crate) struct Decimal {
    pub(crate) negative: bool,
    /// The digits of the integer and fraction parts joined, with the zeros at both ends trimmed.
    pub(crate) digits: String,
    /// The power of ten, exact: the written exponent with the point and the trailing zeros taken
    /// into account, however many digits it has. There is no limit and no saturation.
    pub(crate) exponent: Exponent,
}

pub(crate) fn decimal(token: &str) -> Option<Decimal> {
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
pub fn value_key(token: &str) -> Option<String> {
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

impl Exponent {
    fn order(&self, other: &Self) -> core::cmp::Ordering {
        use core::cmp::Ordering::{Equal, Greater, Less};
        match (self.negative, other.negative) {
            (false, true) => Greater,
            (true, false) => Less,
            (false, false) => compare_magnitudes(&self.magnitude, &other.magnitude),
            (true, true) => compare_magnitudes(&other.magnitude, &self.magnitude),
        }
        .then(Equal)
    }
}

/// The order of two numbers written `a` and `b`, exactly, whatever their size; `None` when either
/// is not a number.
pub fn compare(a: &str, b: &str) -> Option<core::cmp::Ordering> {
    use core::cmp::Ordering::{Equal, Greater, Less};
    let (x, y) = (decimal(a)?, decimal(b)?);
    let sign = |d: &Decimal| {
        if d.digits.is_empty() {
            0
        } else if d.negative {
            -1
        } else {
            1
        }
    };
    let (sx, sy) = (sign(&x), sign(&y));
    if sx != sy {
        return Some(sx.cmp(&sy));
    }
    if sx == 0 {
        return Some(Equal);
    }
    // Same sign, nonzero: by the position of the leading digit, then by the digits.
    let lead = |d: &Decimal| {
        d.exponent
            .plus(&Exponent::of(i128::try_from(d.digits.len()).unwrap_or(0)))
    };
    let magnitude = lead(&x)
        .order(&lead(&y))
        .then_with(|| x.digits.cmp(&y.digits));
    Some(if sx > 0 {
        magnitude
    } else {
        match magnitude {
            Less => Greater,
            Greater => Less,
            Equal => Equal,
        }
    })
}

/// Whether the number written `a` is a whole number, whatever its spelling (`5.0` and `1e3` are).
pub fn is_integer(a: &str) -> Option<bool> {
    let d = decimal(a)?;
    Some(d.digits.is_empty() || !d.exponent.negative)
}

/// Whether the number `value` is a whole multiple of the number `divisor`: `Some` when decided
/// (exactly), `None` when either is not a number, the divisor is zero or is longer than 38 digits,
/// or the exponents differ by more than a million places.
pub fn is_multiple_of(value: &str, divisor: &str) -> Option<bool> {
    let (v, d) = (decimal(value)?, decimal(divisor)?);
    if d.digits.is_empty() || d.digits.len() > 38 {
        return None;
    }
    if v.digits.is_empty() {
        return Some(true);
    }
    // value = v * 10^ve and divisor = d * 10^de: the quotient is v / d * 10^k with k = ve - de.
    let k = v
        .exponent
        .plus(&Exponent::new(
            !d.exponent.negative && !d.exponent.magnitude.is_empty(),
            &d.exponent.magnitude,
        ))
        .small()?;
    if k < 0 {
        // `v` has no trailing zero, so no power of ten divides it: it is a multiple only when
        // `d` already carries the shift, which the stripped digits cannot.
        return Some(false);
    }
    if k > 1_000_000 {
        return None;
    }
    let modulus: u128 = d.digits.parse().ok()?;
    // `rest` stays below `modulus` (at most 38 digits, so under 2^127), and every step is a sum of
    // two values below it: nothing overflows and nothing wraps, whatever the divisor.
    let add = |a: u128, b: u128| {
        if a >= modulus - b {
            a - (modulus - b)
        } else {
            a + b
        }
    };
    let mut rest: u128 = 0;
    for byte in v
        .digits
        .bytes()
        .chain(core::iter::repeat_n(b'0', usize::try_from(k).ok()?))
    {
        let mut times_ten = 0;
        for _ in 0..10 {
            times_ten = add(times_ten, rest);
        }
        rest = add(times_ten, u128::from(byte - b'0') % modulus);
    }
    Some(rest == 0)
}

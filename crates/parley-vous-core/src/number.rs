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
use core::fmt::Write as _;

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

// What the writer and the reader both decide of a number: whether the token states a value a
// double or an exact integer holds, or none that the core hands over.

/// The most decimal digits an integer may have and still be written exactly.
pub const MAX_EXACT_DIGITS: usize = 4096;

/// The largest integer a double holds exactly, 2^53-1: where an integer stops being safe.
pub const SAFE_INTEGER_MAX: i64 = 9_007_199_254_740_991;

/// A number token that cannot be written without changing its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unrepresentable;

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

/// The digits and the exponent of ECMAScript's `Number::toString` for a finite, positive double:
/// let `n` be the smallest count of digits for which some decimal of `n` digits reads back as the
/// double; of the decimals of `n` digits that do, the one closest to the double's exact value, and
/// the one with the even last digit when two are equally close. The digits come back without
/// trailing zeros, with the exponent of the first (`d.ddd` times ten to it).
///
/// Rust's `{:e}` gives `n` (its shortest form is minimal), but not the digits: on a tie it may pick
/// either decimal, and rounding the exact value to `n` digits is not enough, because the decimals
/// that read back as a double are not centred on it where the double below is closer than the one
/// above (a power of two). So the two decimals of `n` digits that bracket the exact value are tried
/// by reading each back, and the rule above chooses among those that do.
fn es_digits(double: f64) -> (String, i64) {
    let shortest = format!("{double:e}");
    let (short_digits, short_exponent) = split_scientific(&shortest);
    let count = short_digits.len();
    // A double has at most 767 significant digits, so this is its exact value.
    let exact = format!("{double:.800e}");
    let (all, exponent) = split_scientific(&exact);
    let (kept, rest) = all.split_at(count.min(all.len()));
    let reads = |digits: &[u8]| -> bool {
        let text: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
        let point = exponent - i64::try_from(count).unwrap_or(0) + 1;
        format!("{text}e{point}")
            .parse::<f64>()
            .is_ok_and(|read| read.to_bits() == double.to_bits())
    };
    let lo: Vec<u8> = kept.to_vec();
    let mut hi = lo.clone();
    let mut carry = true;
    for digit in hi.iter_mut().rev() {
        if *digit == 9 {
            *digit = 0;
        } else {
            *digit += 1;
            carry = false;
            break;
        }
    }
    if carry {
        hi.insert(0, 1);
    }
    let (ok_lo, ok_hi) = (reads(&lo), reads(&hi));
    let half = rest.first().copied().unwrap_or(0);
    let beyond = rest.iter().skip(1).any(|d| *d != 0);
    let take_hi = match (ok_lo, ok_hi) {
        (true, false) => false,
        (false, true) => true,
        // Both read back: the closer, and on an exact tie the even one.
        (true, true) => match half.cmp(&5) {
            core::cmp::Ordering::Greater => true,
            core::cmp::Ordering::Less => false,
            core::cmp::Ordering::Equal => beyond || lo.last().copied().unwrap_or(0) % 2 == 1,
        },
        // Not reachable: the shortest form reads back and is one of the two. Keep it, rather than guess.
        (false, false) => {
            return (
                short_digits.iter().map(|d| char::from(b'0' + d)).collect(),
                short_exponent,
            );
        }
    };
    let (chosen, scientific) = if take_hi {
        (hi, if carry { exponent + 1 } else { exponent })
    } else {
        (lo, exponent)
    };
    let mut text: String = chosen.iter().map(|d| char::from(b'0' + d)).collect();
    while text.len() > 1 && text.ends_with('0') {
        text.pop();
    }
    (text, scientific)
}

/// The digits of `d.ddde-N` text, and `N`.
fn split_scientific(text: &str) -> (Vec<u8>, i64) {
    let (mantissa, exponent) = text.split_once('e').unwrap_or((text, "0"));
    let digits = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect();
    (digits, exponent.parse().unwrap_or(0))
}

/// The standard JSON serialisation of a finite, nonzero double: ECMAScript's `Number::toString`
/// ([`es_digits`]), laid out by magnitude.
fn shortest(double: f64) -> String {
    let (digits, exponent) = es_digits(double.abs());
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
    unrepresentable_tokens(text).map(String::from).collect()
}

/// Yields borrowed tokens so a reader that only needs a yes/no verdict can stop at the first
/// unrepresentable one without retaining copies of every token in the line.
pub(crate) fn unrepresentable_tokens(text: &str) -> impl Iterator<Item = &str> {
    let bytes = text.as_bytes();
    let mut i = 0;
    core::iter::from_fn(move || {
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
                    while bytes.get(i).is_some_and(|c| {
                        matches!(c, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                    }) {
                        i += 1;
                    }
                    if let Some(token) = text.get(start..i)
                        && render(token).is_err()
                    {
                        return Some(token);
                    }
                }
                _ => i += 1,
            }
        }
        None
    })
}

//! `number::value_key`: two spellings have one key exactly when they state one number, however
//! large their exponents. Oracle: for numbers small enough, an exact integer scaling in `i128`;
//! for the rest, pairs worked out by hand.

#![allow(clippy::unwrap_used, reason = "test code fails loudly")]

use parley_vous_core::number::value_key;

struct Spelling {
    token: String,
    scaled: i128,
}

fn spelling(seed: &mut u64) -> Spelling {
    let mut next = |n: u64| {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed % n
    };
    let negative = next(2) == 1;
    let whole: String = (0..=next(3))
        .map(|_| {
            "015"
                .chars()
                .nth(usize::try_from(next(3)).unwrap())
                .unwrap()
        })
        .collect();
    let frac_len = next(4);
    let frac: String = (0..frac_len)
        .map(|_| {
            "015"
                .chars()
                .nth(usize::try_from(next(3)).unwrap())
                .unwrap()
        })
        .collect();
    let exp = i32::try_from(next(13)).unwrap() - 6;
    let mut token = String::new();
    if negative {
        token.push('-');
    }
    token.push_str(&whole);
    if frac_len > 0 {
        token.push('.');
        token.push_str(&frac);
    }
    if next(3) != 0 {
        token.push('e');
        token.push_str(&exp.to_string());
    } else {
        // No exponent: the same as e0.
        return Spelling {
            scaled: scaled(negative, &whole, &frac, 0),
            token,
        };
    }
    Spelling {
        scaled: scaled(negative, &whole, &frac, exp),
        token,
    }
}

fn scaled(negative: bool, whole: &str, frac: &str, exp: i32) -> i128 {
    let digits: i128 = format!("{whole}{frac}").parse().unwrap();
    let power = exp - i32::try_from(frac.len()).unwrap() + 12;
    let value = digits * 10_i128.pow(u32::try_from(power).unwrap());
    if negative { -value } else { value }
}

#[test]
fn the_key_is_equal_exactly_when_the_numbers_are() {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut equal = 0;
    for _ in 0..40_000 {
        let (a, b) = (spelling(&mut seed), spelling(&mut seed));
        let same = a.scaled == b.scaled;
        equal += usize::from(same);
        assert_eq!(
            value_key(&a.token) == value_key(&b.token),
            same,
            "{} {}",
            a.token,
            b.token
        );
    }
    assert!(equal > 100, "the generator makes equal pairs ({equal})");
}

#[test]
fn every_respelling_of_one_number_has_the_key_of_it() {
    let mut seed = 0x1234_5678_9ABC_DEF1_u64;
    for _ in 0..5_000 {
        let a = spelling(&mut seed);
        // Padding zeros at either end of the digits and an explicit plus in the exponent.
        let (sign, body) = a
            .token
            .strip_prefix('-')
            .map_or(("", a.token.as_str()), |r| ("-", r));
        let (mantissa, exp) = body
            .split_once('e')
            .map_or((body, None), |(m, e)| (m, Some(e)));
        let padded = if mantissa.contains('.') {
            format!("00{mantissa}00")
        } else {
            format!("00{mantissa}.00")
        };
        let respelt = match exp {
            Some(e) if !e.starts_with('-') => format!("{sign}{padded}E+{e}"),
            Some(e) => format!("{sign}{padded}E{e}"),
            None => format!("{sign}{padded}"),
        };
        assert_eq!(
            value_key(&a.token),
            value_key(&respelt),
            "{} {respelt}",
            a.token
        );
    }
}

#[test]
fn exponents_of_any_size_are_exact() {
    for (a, b, same) in [
        ("1e9223372036854775807", "10e9223372036854775807", false),
        ("1e9223372036854775807", "100e9223372036854775807", false),
        ("1e-9223372036854775808", "0.1e-9223372036854775808", false),
        ("1e99999999999999999999", "-1e99999999999999999999", false),
        ("1e99999999999999999999", "10e99999999999999999998", true),
        ("1.0e99999999999999999999", "1e99999999999999999999", true),
        ("0e99999999999999999999", "0", true),
        ("-0e99999999999999999999", "0e-99999999999999999999", true),
        (
            "1e99999999999999999999999999999999999999999999999999",
            "1e99999999999999999999999999999999999999999999999998",
            false,
        ),
        (
            "123e100000000000000000000",
            "1.23e100000000000000000002",
            true,
        ),
    ] {
        assert_eq!(value_key(a) == value_key(b), same, "{a} {b}");
    }
}

#[test]
fn text_that_is_not_a_number_has_no_key() {
    for t in [
        "", "-", "1.", ".5", "1e", "1e+", "e5", "0x10", "1_0", "NaN", "--1", "1.5.2",
    ] {
        assert_eq!(value_key(t), None, "{t:?}");
    }
}

#[test]
fn compare_orders_numbers_exactly_whatever_their_size() {
    use core::cmp::Ordering::{Equal, Greater, Less};
    use parley_vous_core::number::compare;
    let mut seed = 0xDEAD_BEEF_1234_5678_u64;
    for _ in 0..20_000 {
        let (a, b) = (spelling(&mut seed), spelling(&mut seed));
        assert_eq!(
            compare(&a.token, &b.token),
            Some(a.scaled.cmp(&b.scaled)),
            "{} {}",
            a.token,
            b.token
        );
    }
    for (a, b, want) in [
        ("1e9223372036854775807", "10e9223372036854775807", Less),
        ("-1e99999999999999999999", "1e-99999999999999999999", Less),
        ("1e99999999999999999999", "1e99999999999999999998", Greater),
        ("-1e99999999999999999999", "-1e99999999999999999998", Less),
        ("0e99999999999999999999", "-0", Equal),
        ("9007199254740993", "9007199254740992", Greater),
        ("9007199254740993.0", "9.007199254740993e15", Equal),
        ("0.1", "0.10000000000000001", Less),
        ("-0.1", "-0.10000000000000001", Greater),
    ] {
        assert_eq!(compare(a, b), Some(want), "{a} {b}");
    }
    assert_eq!(compare("x", "1"), None);
}

#[test]
fn whole_numbers_and_multiples_are_decided_exactly() {
    use parley_vous_core::number::{is_integer, is_multiple_of};
    for (t, whole) in [
        ("5.0", true),
        ("1e3", true),
        ("1e400", true),
        ("0.5", false),
        ("1e-400", false),
        ("-0", true),
        ("0e-9", true),
        ("120e-1", true),
        ("125e-2", false),
    ] {
        assert_eq!(is_integer(t), Some(whole), "{t}");
    }
    for (v, d, want) in [
        ("9007199254740993", "2", Some(false)),
        ("9007199254740994", "2", Some(true)),
        ("9007199254740993", "0.5", Some(true)),
        ("1.5", "0.5", Some(true)),
        ("0.25", "0.5", Some(false)),
        ("1e400", "8", Some(true)),
        ("1e400", "3", Some(false)),
        ("0", "7", Some(true)),
        ("5", "0", None),
        ("6e-1", "3e-1", Some(true)),
        (
            "7",
            "0.0000000000000000000000000000000000000000000001",
            Some(true),
        ),
    ] {
        assert_eq!(is_multiple_of(v, d), want, "{v} {d}");
    }
}

#[test]
fn multiples_of_a_divisor_at_the_supported_limit_never_overflow() {
    use parley_vous_core::number::is_multiple_of;
    // Divisors past u128::MAX / 10, where `remainder * 10 + digit` overflowed a u128.
    for divisor in [
        "50000000000000000000000000000000000001",
        "99999999999999999999999999999999999999",
        "34028236692093846346337460743176821145",
        "10000000000000000000000000000000000001",
    ] {
        let d: u128 = divisor.parse().unwrap();
        for k in [1_u128, 2, 3, 9] {
            if let Some(v) = d.checked_mul(k) {
                assert_eq!(
                    is_multiple_of(&v.to_string(), divisor),
                    Some(true),
                    "{k} x {divisor}"
                );
                assert_eq!(
                    is_multiple_of(&(v + 1).to_string(), divisor),
                    Some(false),
                    "{k} x {divisor} + 1"
                );
            }
        }
        // Past u128 itself: the product with a power of ten is still decided, not wrapped.
        assert_eq!(
            is_multiple_of(&format!("9{}", "0".repeat(60)), "9"),
            Some(true)
        );
        assert_eq!(
            is_multiple_of(&format!("{divisor}00000000000000000000"), divisor),
            Some(true)
        );
        assert_eq!(
            is_multiple_of(&format!("{divisor}00000000000000000001"), divisor),
            Some(false)
        );
    }
    // Just over the digit limit is undecided, never wrong.
    assert_eq!(is_multiple_of("7", &"9".repeat(39)), None);
}

#[test]
fn the_remainder_times_ten_would_overflow_a_u128_here_and_is_decided() {
    use parley_vous_core::number::is_multiple_of;
    // 9 x 50000000000000000000000000000000000001: the remainder of a 38-digit prefix is 4.5e37,
    // and times ten it is 4.5e38, past u128::MAX (3.4e38).
    let divisor = "50000000000000000000000000000000000001";
    assert_eq!(
        is_multiple_of("450000000000000000000000000000000000009", divisor),
        Some(true)
    );
    assert_eq!(
        is_multiple_of("450000000000000000000000000000000000010", divisor),
        Some(false)
    );
    assert_eq!(
        is_multiple_of("-450000000000000000000000000000000000009", divisor),
        Some(true)
    );
    let nines = "99999999999999999999999999999999999999";
    assert_eq!(
        is_multiple_of(
            "9999999999999999999999999999999999999800000000000000000000000000000000000001",
            nines
        ),
        Some(false)
    );
    assert_eq!(
        is_multiple_of(
            "99999999999999999999999999999999999999999999999999999999999999999999999999998",
            nines
        ),
        Some(false)
    );
    assert_eq!(
        is_multiple_of(
            "9999999999999999999999999999999999999800000000000000000000000000000000000001"
                .get(..0)
                .unwrap_or("0"),
            nines
        ),
        Some(true)
    );
}

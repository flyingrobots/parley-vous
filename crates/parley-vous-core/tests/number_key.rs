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

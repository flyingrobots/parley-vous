//! The reader's rule on a non-integral number (flyingrobots/parley-vous#173), with literal-text
//! fixtures on both sides of it: rows RD-120f and RD-122 of the TypeScript reader's plan
//! (`docs/topics/parley-read/test-plan.md`), the numeric corpus (`conformance/numbers`), and the
//! owner's ruling of 2026-11-24.
//!
//! The rule: a non-integral number is a double's own value, and so can be handed over as a
//! double, only when its decimal value is the decimal value of that double's standard JSON
//! serialisation. Every other one is a decimal no double states. The core never rounds either: a
//! record keeps the digits as written and two numbers are compared by exact decimal value, so
//! `0.1` and `0.10000000000000001`, one double and two decimals, are two values. What the reader
//! adds is the report of which numbers of a record no double states
//! ([`Record::unrepresentable_numbers`]), so an API that hands a value over as a double knows
//! when it must not.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::unreadable_literal,
    clippy::assert_is_empty,
    clippy::match_wildcard_for_single_variants,
    reason = "test code fails loudly"
)]

use parley_vous_core::read::{LineOutcome, Record, scan_line, values_agree};
use serde_json::Value;

const RUN: &str = "01HF7YAT00T393CV33RPQKDHQ0";

/// A result line holding `value` as the literal text `token`, read as a record.
fn record(token: &str) -> Record {
    let line = format!(
        r#"{{"event":"result","t":1,"seq":2,"run":"{RUN}","value":{token},"_schema":{{"id":"x.result","version":"1.0.0"}}}}"#
    );
    match scan_line("r.jsonl", 1, line.as_bytes()) {
        LineOutcome::Record(record) => *record,
        other => panic!("{token}: not a record: {other:?}"),
    }
}

fn held(token: &str) -> Vec<String> {
    record(token).unrepresentable_numbers()
}

fn value_of(record: &Record) -> &Value {
    record.value.get("value").expect("value")
}

#[test]
fn golden_a_double_and_a_longer_decimal_of_the_same_double() {
    // Equal as spellings of one decimal; and the longer one is one no double states.
    assert!(held("0.1").is_empty());
    assert!(held("0.10").is_empty());
    assert_eq!(held("0.10000000000000001"), ["0.10000000000000001"]);
    // They are two values, though one double: never folded together.
    assert!(!values_agree(
        value_of(&record("0.1")),
        value_of(&record("0.10000000000000001"))
    ));
    assert!(values_agree(
        value_of(&record("0.1")),
        value_of(&record("1e-1"))
    ));
}

#[test]
fn spellings_of_a_doubles_own_decimal_are_not_held() {
    for token in [
        "0.1",
        "0.10",
        "1e-1",
        "1.0e-1",
        "0.1000",
        "-2.50",
        "25e-1",
        "1.5",
        "-0.5",
        "123.456",
        "5e-324",
        "2.2250738585072014e-308",
        "1.7976931348623157e308",
        "0.000001",
        "1e-7",
        "1e21",
        "1.5e300",
    ] {
        assert!(held(token).is_empty(), "{token}");
    }
}

#[test]
fn a_decimal_no_double_states_is_held_with_its_digits_as_written() {
    for token in [
        "0.1000000000000000055",
        "0.1000000000000000055511151231257827",
        "0.30000000000000004441",
        "-0.30000000000000004999",
        "1.00000000000000000001",
        "1e-400",
        "4.9e-324",
        "9007199254740993.5",
        "1e5000",
        "0.10000000000000001",
    ] {
        assert_eq!(held(token), [token], "{token}");
    }
    // A 200-digit fraction, and 400 nines followed by `.5`.
    let fraction = format!("0.{}", "1".repeat(200));
    assert_eq!(held(&fraction), std::slice::from_ref(&fraction));
    let nines = format!("{}.5", "9".repeat(400));
    assert_eq!(held(&nines), std::slice::from_ref(&nines));
}

#[test]
fn a_held_number_is_still_the_decimal_the_record_states() {
    // Never a rounded value returned as an ordinary one: the record keeps the digits.
    for token in ["0.1000000000000000055", "1e-400", "0.10000000000000001"] {
        let r = record(token);
        assert!(r.raw.contains(token));
        let kept = value_of(&r).to_string();
        assert_eq!(
            kept.replace('E', "e").replace("e+", "e"),
            token.replace("e+", "e")
        );
    }
    assert!(!values_agree(
        value_of(&record("0.1000000000000000055")),
        value_of(&record("0.1000000000000000056"))
    ));
}

#[test]
fn integers_are_not_this_rule() {
    for token in [
        "5",
        "5.0",
        "1e3",
        "9007199254740993",
        "9007199254740993.0",
        "18446744073709551615",
        "-0",
        "0e400",
        "1e400",
    ] {
        assert!(held(token).is_empty(), "{token}");
    }
    // Beyond what the core builds, an integer is still past its cap.
    assert_eq!(held(&"9".repeat(4097)).len(), 1);
    assert!(held(&"9".repeat(4096)).is_empty());
}

#[test]
fn numbers_are_found_at_any_depth_and_in_document_order_and_never_in_strings() {
    let line = format!(
        r#"{{"event":"result","t":1,"seq":2,"run":"{RUN}","value":{{"a":[0.1,0.10000000000000001,{{"b":1e-400}}],"c":"0.1000000000000000055"}},"_schema":{{"id":"x.result","version":"1.0.0"}}}}"#
    );
    let LineOutcome::Record(r) = scan_line("r.jsonl", 1, line.as_bytes()) else {
        panic!()
    };
    assert_eq!(
        r.unrepresentable_numbers(),
        ["0.10000000000000001", "1e-400"]
    );
}

/// The decimal value of a token as sign, significant digits and power of ten, worked out by hand:
/// the oracle for the generated cases, which does not use the core's.
fn normalise(token: &str) -> (bool, String, i64) {
    let (negative, body) = token
        .strip_prefix('-')
        .map_or((false, token), |t| (true, t));
    let (mantissa, exponent) = body.split_once(['e', 'E']).unwrap_or((body, "0"));
    let exponent: i64 = exponent.parse().unwrap();
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mut digits = format!("{whole}{fraction}");
    let mut power = exponent - i64::try_from(fraction.len()).unwrap();
    let lead = digits.len() - digits.trim_start_matches('0').len();
    digits.drain(..lead);
    while digits.ends_with('0') {
        digits.pop();
        power += 1;
    }
    (negative, digits, power)
}

/// Whether the decimal `token` is the decimal its double's ECMAScript form states (`Number::toString`):
/// of the decimals of the shortest digit count that read back as the double, the one closest to its
/// exact value, the even one on a tie. Worked out by brute force, from the double's exact expansion
/// and by reading every candidate back, so it shares no rounding or shortcut with the core.
fn doubles_own(token: &str) -> bool {
    let double: f64 = token.parse().unwrap();
    if double == 0.0 || !double.is_finite() {
        return false;
    }
    let exact = format!("{:.800e}", double.abs());
    let (mantissa, exponent) = exact.split_once('e').unwrap();
    let exponent: i64 = exponent.parse().unwrap();
    let all: Vec<u8> = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect();
    let reads_back = |digits: &str, power: i64| -> bool {
        format!("{digits}e{power}")
            .parse::<f64>()
            .is_ok_and(|read| read.to_bits() == double.abs().to_bits())
    };
    for count in 1..=17_usize {
        // Every integer of `count` digits within 2 of the truncation: the two that bracket the value and a margin.
        let head: u128 = all[..count].iter().fold(0, |n, d| n * 10 + u128::from(*d));
        let power = exponent - i64::try_from(count).unwrap() + 1;
        let mut found: Vec<(u128, std::cmp::Ordering)> = Vec::new();
        for candidate in head.saturating_sub(2)..=head + 3 {
            if candidate == 0 || !reads_back(&candidate.to_string(), power) {
                continue;
            }
            // Distance from the exact value, as ordering against the truncation: below, at, or above it, and how far.
            found.push((candidate, candidate.cmp(&head)));
        }
        if found.is_empty() {
            continue;
        }
        // The remainder past `count` digits, as a fraction of one unit in the last place, compared to a half.
        let rest = &all[count..];
        let half = rest.first().copied().unwrap_or(0);
        let beyond = rest.iter().skip(1).any(|d| *d != 0);
        // Candidate `head + j` is |j - r| from the exact value, r in [0, 1) being the remainder past
        // `count` digits in units of the last place. Of two candidates the closer is decided by
        // comparing r with the midpoint (ja + jb) / 2, exactly.
        let zero = rest.iter().all(|d| *d == 0);
        let r_against_half_of = |m: i128| -> std::cmp::Ordering {
            match m {
                m if m < 0 => std::cmp::Ordering::Greater,
                0 if zero => std::cmp::Ordering::Equal,
                0 => std::cmp::Ordering::Greater,
                1 => match half.cmp(&5) {
                    std::cmp::Ordering::Equal if !beyond => std::cmp::Ordering::Equal,
                    std::cmp::Ordering::Equal => std::cmp::Ordering::Greater,
                    other => other,
                },
                _ => std::cmp::Ordering::Less,
            }
        };
        let closer = |a: u128, b: u128| -> std::cmp::Ordering {
            let at = |c: u128| i128::try_from(c).unwrap() - i128::try_from(head).unwrap();
            let (ja, jb) = (at(a), at(b));
            let ord = r_against_half_of(ja + jb);
            // r below the midpoint favours the lower candidate.
            if ja < jb { ord } else { ord.reverse() }
        };
        let mut best = found[0].0;
        for (candidate, _) in &found[1..] {
            match closer(*candidate, best) {
                std::cmp::Ordering::Less => best = *candidate,
                std::cmp::Ordering::Equal if candidate % 2 == 0 => best = *candidate,
                _ => {}
            }
        }
        let rendered = format!("{}{best}e{power}", if double < 0.0 { "-" } else { "" });
        return normalise(token) == normalise(&rendered);
    }
    false
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
}

#[test]
fn generated_decimals_of_15_16_and_17_digits_agree_with_an_independent_normaliser() {
    let mut rng = Lcg(173);
    let mut held_seen = 0;
    for digits in [15_usize, 16, 17] {
        for _ in 0..4000 {
            let mut text = String::new();
            text.push(char::from(b'1' + u8::try_from(rng.next() % 9).unwrap()));
            for _ in 1..digits {
                text.push(char::from(b'0' + u8::try_from(rng.next() % 10).unwrap()));
            }
            let point = 1 + usize::try_from(rng.next()).unwrap() % (digits - 1);
            let sign = if rng.next().is_multiple_of(2) {
                "-"
            } else {
                ""
            };
            let token = format!(
                "{sign}{}.{}",
                text.get(..point).unwrap(),
                text.get(point..).unwrap()
            );
            if normalise(&token).2 >= 0 {
                continue; // an integer: the integer rule's, not this one's
            }
            let expected_held = !doubles_own(&token);
            assert_eq!(
                !held(&token).is_empty(),
                expected_held,
                "{token}: the core holds it back: {}",
                !held(&token).is_empty()
            );
            if digits == 15 {
                assert!(!expected_held, "{token}: 15 digits always round-trip");
            }
            held_seen += usize::from(expected_held);
        }
    }
    assert!(
        held_seen > 1000,
        "the 16 and 17 digit cases exercise both sides: {held_seen}"
    );
}

#[test]
fn twenty_thousand_numbers_of_at_most_fifteen_digits_are_never_held() {
    let mut rng = Lcg(120);
    for _ in 0..20_000 {
        let digits = 1 + usize::try_from(rng.next() % 15).unwrap();
        let mut text = String::new();
        text.push(char::from(b'1' + u8::try_from(rng.next() % 9).unwrap()));
        for _ in 1..digits {
            text.push(char::from(b'0' + u8::try_from(rng.next() % 10).unwrap()));
        }
        let point = usize::try_from(rng.next()).unwrap() % (digits + 1);
        let sign = if rng.next().is_multiple_of(2) {
            "-"
        } else {
            ""
        };
        let token = if point == 0 {
            format!("{sign}0.{text}")
        } else if point == digits {
            format!("{sign}{text}")
        } else {
            format!(
                "{sign}{}.{}",
                text.get(..point).unwrap(),
                text.get(point..).unwrap()
            )
        };
        assert!(held(&token).is_empty(), "{token}");
    }
}

#[test]
fn a_decimal_tie_is_the_even_spelling_as_ecmascript_prints_it() {
    // 1000000000000000.25 is a double, exactly. `.2` and `.3` both round to it; ECMAScript's
    // `Number::toString` picks the even significand, `.2`, so `.3` is the one no double states.
    assert!(held("1000000000000000.2").is_empty());
    assert_eq!(held("1000000000000000.3"), ["1000000000000000.3"]);
    // And the same for the generated ties: n + 0.25 prints `.2`, n + 0.75 prints `.8`.
    for n in 1_000_000_000_000_000_u64..1_000_000_000_000_200 {
        assert!(held(&format!("{n}.2")).is_empty(), "{n}.2");
        assert_eq!(held(&format!("{n}.3")), [format!("{n}.3")], "{n}.3");
        assert_eq!(held(&format!("{n}.7")), [format!("{n}.7")], "{n}.7");
        assert!(held(&format!("{n}.8")).is_empty(), "{n}.8");
    }
}

#[test]
fn the_shortest_form_may_not_be_the_correctly_rounded_one_at_a_power_of_two() {
    // 2^-44 is 5.68434188608080148...e-14 and the double below it is twice as close as the one
    // above, so the decimals that read back as it are not centred on it: ECMAScript prints
    // 5.684341886080802e-14 (JSON.stringify), though rounding the exact value to 16 digits gives
    // ...801e-14, which is the double below's own spelling and reads back as that double.
    assert!(held("5.684341886080802e-14").is_empty());
    assert!(
        held("5.684341886080801e-14").is_empty(),
        "the lower neighbour's own digits"
    );
    // Both round to 2^-44, so for it neither the exact value nor a longer spelling is its own.
    assert_eq!(held("5.68434188608080149e-14"), ["5.68434188608080149e-14"]);
    assert_eq!(held("5.6843418860808015e-14"), ["5.6843418860808015e-14"]);
}

/// Decimals around the doubles that matter most: each power of two, whose lower neighbour is
/// closer, with the doubles on either side, over every exponent including the subnormals.
#[test]
fn powers_of_two_their_neighbours_and_the_subnormals_agree_with_the_oracle() {
    let mut checked = 0;
    for exponent in (-1074..=1023)
        .step_by(7)
        .chain([-44, -1022, -1023, -1074, 52, 53, 1023])
    {
        let power = 2.0_f64.powi(exponent);
        let power = if exponent < -1022 {
            f64::from_bits(1_u64 << (exponent + 1074))
        } else {
            power
        };
        for double in [
            f64::from_bits(power.to_bits() - 1),
            power,
            f64::from_bits(power.to_bits() + 1),
        ] {
            if double == 0.0 || !double.is_finite() {
                continue;
            }
            // The decimals a person or a formatter might write for it: shortest, 17 digits, and 16 to 18 either side.
            for digits in 12..=19 {
                let token = format!("{:.*e}", digits - 1, double);
                if normalise(&token).2 >= 0 {
                    continue; // an integer: the integer rule's
                }
                let expected_held = !doubles_own(&token);
                assert_eq!(!held(&token).is_empty(), expected_held, "{token}");
                checked += 1;
            }
            let shortest = format!("{double:e}");
            if normalise(&shortest).2 >= 0 {
                continue;
            }
            assert!(
                held(&shortest).is_empty() == doubles_own(&shortest),
                "{shortest}"
            );
            // The shortest form is by definition the double's own: the check is not vacuous.
            assert!(doubles_own(&shortest), "{shortest}");
        }
    }
    assert!(checked > 1000);
}

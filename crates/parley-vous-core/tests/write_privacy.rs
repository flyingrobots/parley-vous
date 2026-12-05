//! What a refusal may say, and what a secret may be spelt as (spec §5.3): a diagnostic never
//! carries a declared secret, and a declared secret that is a number is found whatever way the
//! record spells it.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::memory::{MemoryClock, MemoryRandomness};
use parley_vous_core::port::{MonotonicNanos, UnixMillis};
use parley_vous_core::write::{
    LineWriter, PLACEHOLDER_RUN_ID, Record, Refusal, RunId, Scrub, SecretSet,
};
use serde_json::{Map, Value, json};

fn writer(secrets: &[&str]) -> (LineWriter, MemoryClock) {
    let mut now = MemoryClock::new(UnixMillis::new(1_700_000_000_000), MonotonicNanos::new(0));
    let run = RunId::generate(&mut now, &mut MemoryRandomness::from_seed(5));
    let mut w = LineWriter::new(run, SecretSet::new(secrets.iter().copied()));
    let first = r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#;
    w.line(
        &mut now,
        &Record::parse(first).expect("record"),
        &Scrub::Writer { verbatim: &[] },
    )
    .expect("the first line");
    (w, now)
}

fn body(members: &str) -> Record {
    Record::parse(&format!(
        r#"{{"event":"result",{members},"_schema":{{"id":"x.y","version":"alpha"}}}}"#
    ))
    .expect("record")
}

fn tool_line(secrets: &[&str], members: &str) -> Result<String, Refusal> {
    let (mut w, mut now) = writer(secrets);
    w.line(&mut now, &body(members), &Scrub::Tool)
        .map(|l| l.text().to_owned())
}

// --- a secret that is a number, spelt any way ---

#[test]
fn a_secret_that_is_a_number_is_found_in_whatever_spelling_the_record_holds_it() {
    for (secret, written) in [
        ("1.50", "1.50"),
        ("1.50", "1.5"),
        ("1.5", "1.50"),
        ("1.0", "1.0"),
        ("1.0", "1"),
        ("1", "1.0"),
        ("1e2", "1e2"),
        ("1e2", "100"),
        ("100", "1E+2"),
        ("-0", "-0"),
        ("-0", "0"),
        ("0", "-0.0"),
        ("0.5", "5e-1"),
    ] {
        let line = tool_line(&[secret], &format!(r#""pin":{written}"#)).expect(secret);
        assert!(
            line.contains(r#""pin":"[redacted]""#),
            "secret {secret}, written {written}: {line}"
        );
    }
    let line = tool_line(&["1.50"], r#""pin":1.51"#).expect("ok");
    assert!(line.contains(r#""pin":1.51"#), "{line}");
}

#[test]
fn a_secret_number_the_writer_cannot_hold_is_replaced_not_refused() {
    // 0.10000000000000001 cannot be written exactly; as a secret it is not written at all.
    let line = tool_line(
        &["0.10000000000000001"],
        r#""pin":0.10000000000000001,"n":1"#,
    )
    .expect("ok");
    assert!(
        line.contains(r#""pin":"[redacted]""#) && !line.contains("0.1000"),
        "{line}"
    );
    let digits = "7".repeat(4_100);
    let line = tool_line(&[digits.as_str()], &format!(r#""pin":{digits}"#)).expect("ok");
    assert!(
        line.contains(r#""pin":"[redacted]""#) && !line.contains("7777"),
        "{line}"
    );
}

// --- a refusal never carries a declared secret ---

#[test]
fn a_refusal_that_names_numbers_leaves_out_any_that_is_a_secret() {
    // A writer-built record is not scrubbed of scalars, so a secret number reaches the render and
    // is refused there; the refusal must not name it.
    let (mut w, mut now) = writer(&["0.10000000000000001", "1e-400"]);
    let record = body(r#""a":0.10000000000000001,"b":1e-400,"c":2.5e-400"#);
    let refused = w
        .line(&mut now, &record, &Scrub::Writer { verbatim: &[] })
        .unwrap_err();
    let Refusal::Unrepresentable { tokens, withheld } = &refused else {
        panic!("{refused:?}");
    };
    assert_eq!(tokens, &vec!["2.5e-400".to_owned()]);
    assert_eq!(*withheld, 2);
    for secret in ["0.10000000000000001", "1e-400"] {
        assert!(
            !format!("{refused} {refused:?}").contains(secret),
            "{secret}"
        );
    }
}

#[test]
fn a_token_that_contains_a_secret_is_not_named_either() {
    let (mut w, mut now) = writer(&["0000001"]);
    let record = body(r#""a":0.10000000000000001,"b":1e-4000000001"#);
    let refused = w.line(&mut now, &record, &Scrub::Tool).unwrap_err();
    assert!(!format!("{refused:?}").contains("0000001"), "{refused:?}");
}

#[test]
fn no_refusal_of_any_kind_carries_a_declared_secret() {
    const SECRET: &str = "hunter2-s3cr3t";
    let secrets = [SECRET];
    let mut shown: Vec<(String, String)> = Vec::new();
    let mut note = |what: &str, r: &Refusal| shown.push((what.to_owned(), format!("{r} | {r:?}")));

    let (mut w, mut now) = writer(&secrets);
    let stamp = r#""_schema":{"id":"x.y","version":"1.0.0"}"#;
    // Unrepresentable, with the secret around it.
    let r = w
        .line(
            &mut now,
            &body(&format!(r#""s":"{SECRET}","n":1e-400"#)),
            &Scrub::Tool,
        )
        .unwrap_err();
    note("unrepresentable", &r);
    // An integer field and a forbidden null, with the secret in the same record.
    let end = format!(
        r#"{{"event":"end","status":300,"receipt":"/{SECRET}","redacted":false,"{SECRET}":1,"_schema":{{"id":"parley-vous.end","version":"1.0.0"}}}}"#
    );
    note(
        "integer",
        &w.line(
            &mut now,
            &Record::parse(&end).expect("record"),
            &Scrub::Tool,
        )
        .unwrap_err(),
    );
    let error = format!(
        r#"{{"event":"error","code":"a.b","problem":"{SECRET}","remedy":null,"_schema":{{"id":"parley-vous.error","version":"1.0.0"}}}}"#
    );
    note(
        "null",
        &w.line(
            &mut now,
            &Record::parse(&error).expect("record"),
            &Scrub::Tool,
        )
        .unwrap_err(),
    );
    // Two names that come out as one: the secret is a key and so is its twin.
    let twin = format!(r#"{{"event":"result","{SECRET}":1,"[redacted]":2,{stamp}}}"#);
    note(
        "repeated name",
        &w.line(
            &mut now,
            &Record::parse(&twin).expect("record"),
            &Scrub::Tool,
        )
        .unwrap_err(),
    );
    // An event named by the secret.
    let event = format!(r#"{{"event":"x-{SECRET}",{stamp}}}"#);
    note(
        "event",
        &w.line(
            &mut now,
            &Record::parse(&event).expect("record"),
            &Scrub::Tool,
        )
        .unwrap_err(),
    );
    // A record nested too deep, built as a value.
    let mut deep = Value::String(SECRET.into());
    for _ in 0..200 {
        deep = Value::Array(vec![deep]);
    }
    let mut map = Map::new();
    map.insert("event".into(), json!("x"));
    map.insert("_schema".into(), json!({"id": "x.y", "version": "1.0.0"}));
    map.insert("deep".into(), deep);
    note("too deep", &Record::from_map(map).unwrap_err());
    // The clock.
    now.set_wall(UnixMillis::new(-1));
    note(
        "clock",
        &w.line(&mut now, &body(&format!(r#""s":"{SECRET}""#)), &Scrub::Tool)
            .unwrap_err(),
    );
    assert!(shown.len() >= 7);
    for (what, text) in shown {
        assert!(!text.contains(SECRET), "{what}: {text}");
        assert!(!text.contains("s3cr3t"), "{what}: {text}");
    }
}

#[test]
fn a_record_that_is_not_accepted_says_nothing_of_what_it_held() {
    const SECRET: &str = "hunter2-s3cr3t";
    let stamp = r#""_schema":{"id":"x.y","version":"1.0.0"}"#;
    for (what, text) in [
        ("unreadable", format!(r#"{{"a":"{SECRET}""#)),
        ("escape", format!(r#"{{"a":"\{SECRET}"}}"#)),
        ("repeated", format!(r#"{{"{SECRET}":1,"{SECRET}":2}}"#)),
        (
            "owned",
            format!(r#"{{"event":"x","t":1,"a":"{SECRET}",{stamp}}}"#),
        ),
        ("no event", format!(r#"{{"a":"{SECRET}",{stamp}}}"#)),
        ("no schema", format!(r#"{{"event":"x","a":"{SECRET}"}}"#)),
    ] {
        let refused = Record::parse(&text).unwrap_err();
        let shown = format!("{refused} | {refused:?}");
        assert!(!shown.contains("s3cr3t"), "{what}: {shown}");
    }
}

// --- the core's halves of PE-36a, PE-38a and PE-39a ---

#[test]
fn a_member_named_proto_and_the_line_separators_are_data_with_and_without_a_secret() {
    // PE-36a/38a: a record with a secret, and the same without, read the same apart from the
    // replacement; `__proto__` is an ordinary name; U+2028, U+2029 and DEL are written as
    // themselves, which JSON allows.
    let members = r#""__proto__":{"x":"hunter2"},"s":"a b c\u007fd hunter2""#;
    let plain = tool_line(&[], members).expect("ok");
    let scrubbed = tool_line(&["hunter2"], members).expect("ok");
    assert!(plain.contains(r#""__proto__":{"x":"hunter2"}"#), "{plain}");
    assert!(
        scrubbed.contains(r#""__proto__":{"x":"[redacted]"}"#),
        "{scrubbed}"
    );
    for text in [&plain, &scrubbed] {
        assert!(text.contains("a\u{2028}b\u{2029}c\u{7f}d"), "{text}");
    }
    assert_eq!(
        plain.replace("hunter2", "[redacted]"),
        scrubbed.replace("hunter2", "[redacted]")
    );
}

#[test]
fn a_secret_holding_a_quote_a_newline_or_a_backslash_is_found_as_the_record_holds_it() {
    // PE-39a: the secret is found raw, and as JSON spells it inside text the writer encoded.
    for secret in ["a\"b", "a\nb", "a\\b", "line1\r\nline2"] {
        let escaped = serde_json::to_string(secret).expect("json");
        let escaped = escaped.trim_matches('"');
        let members = format!(
            r#""raw":{},"encoded":"x{escaped}y""#,
            serde_json::to_string(&format!("p {secret} q")).expect("json")
        );
        let line = tool_line(&[secret], &members).expect("ok");
        let back: Value = serde_json::from_str(&line).expect("one JSON line");
        assert_eq!(back["raw"], "p [redacted] q", "{secret:?}");
        assert_eq!(back["encoded"], "x[redacted]y", "{secret:?}");
        assert!(!line.contains('\n'), "{secret:?}");
    }
}

#[test]
fn every_line_names_a_run_that_is_a_strict_ulid() {
    // PE-39a: 26 Crockford characters, the first 0 to 7, whatever the clock read.
    for reading in [
        0_i64,
        1,
        (1 << 48) - 1,
        1 << 48,
        (1 << 53) - 1,
        -1,
        i64::MIN,
        i64::MAX,
    ] {
        let mut now = MemoryClock::new(UnixMillis::new(reading), MonotonicNanos::new(0));
        let id = RunId::generate(&mut now, &mut MemoryRandomness::from_seed(3));
        let text = id.as_str();
        assert_eq!(text.len(), 26, "{reading}");
        assert!(
            text.bytes()
                .all(|b| b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(&b)),
            "{text}"
        );
        assert!(
            matches!(text.as_bytes().first(), Some(b'0'..=b'7')),
            "{text}"
        );
    }
}

#[test]
fn a_run_id_parses_exactly_what_generate_gives() {
    // Every id `generate` gives parses back to itself, whatever the clock read, and so does the
    // placeholder; `parse` is the shape check for a run id that names a file (flyingrobots/parley-vous#309).
    for (reading, seed) in [
        (0_i64, 1),
        ((1 << 48) - 1, 2),
        (1 << 53, 3),
        (-1, 4),
        (i64::MAX, 5),
    ] {
        let mut now = MemoryClock::new(UnixMillis::new(reading), MonotonicNanos::new(0));
        let id = RunId::generate(&mut now, &mut MemoryRandomness::from_seed(seed));
        assert_eq!(
            RunId::parse(id.as_str()),
            Some(id.clone()),
            "{}",
            id.as_str()
        );
    }
    // The placeholder is no run's id: it is not a run id at all (flyingrobots/parley-vous#362).
    assert_eq!(RunId::parse(PLACEHOLDER_RUN_ID), None);
    for text in [
        "",
        "01ARZ3NDEKTSV4RRFFQ69G5FA",
        "01ARZ3NDEKTSV4RRFFQ69G5FAVX",
        "01arz3ndektsv4rrffq69g5fav",
        "01ARZ3NDEKTSV4RRFFQ69G5FAU",
        "81ARZ3NDEKTSV4RRFFQ69G5FAV",
        "01ARZ3NDEKTSV4RRFFQ69G5F/V",
        "../../../../../../../etc/x",
        "01ARZ3NDEKTSV4RRFFQ69G5FA\0",
        "01ARZ3NDEKTSV4RRFFQ69G5FÀ",
    ] {
        assert_eq!(RunId::parse(text), None, "{text:?}");
    }
}

// --- a secret number the writer cannot hold, however the record spells it ---

/// Where the secret is spelt one way and the record another: the same value, to the digit.
const SAME_VALUE: [(&str, &str); 9] = [
    ("0.10000000000000001", "1.0000000000000001e-1"),
    ("0.10000000000000001", "1.0000000000000001E-1"),
    ("0.10000000000000001", "10000000000000001e-17"),
    ("0.10000000000000001", "0.0100000000000000010e1"),
    ("1e-400", "10e-401"),
    ("1e-400", "0.1e-399"),
    ("1e-400", "1.0e-400"),
    ("1e5000", "10e4999"),
    ("1e5000", "1.0e5000"),
];

/// What a run does with `member` holding a number, with `secret` declared, in each mode and from
/// text and from a value: the line written, or the refusal, as text. Nothing may carry the secret.
fn outcomes(secret: &str, spelling: &str) -> Vec<String> {
    let text = format!(
        r#"{{"event":"result","pin":{spelling},"other":2.5e-400,"_schema":{{"id":"x.y","version":"alpha"}}}}"#
    );
    let mut shown = Vec::new();
    for how in [Scrub::Tool, Scrub::Writer { verbatim: &[] }] {
        let from_text = Record::parse(&text).expect("record");
        let map: Map<String, Value> = parley_vous_core::messages::from_line(&text).expect("JSON");
        let from_value = Record::from_map(map).expect("record");
        for record in [from_text, from_value] {
            let (mut w, mut now) = writer(&[secret]);
            shown.push(match w.line(&mut now, &record, &how) {
                Ok(line) => line.text().to_owned(),
                Err(refusal) => format!("{refusal} | {refusal:?}"),
            });
        }
    }
    shown
}

#[test]
fn a_secret_number_the_writer_cannot_hold_is_never_named_in_another_spelling() {
    for (secret, spelling) in SAME_VALUE {
        let shown = outcomes(secret, spelling);
        for text in &shown {
            assert!(!text.contains(spelling), "{secret} as {spelling}: {text}");
            assert!(!text.contains(secret), "{secret} as {spelling}: {text}");
        }
        // A tool's record is scrubbed, so the secret is replaced and only the other number is
        // refused; a writer-built record is not scrubbed of scalars, so the secret is counted.
        for text in &shown[..2] {
            assert!(
                text.contains("withheld: 0") && text.contains("2.5e-400"),
                "{text}"
            );
        }
        for text in &shown[2..] {
            assert!(
                text.contains("withheld: 1") && text.contains("2.5e-400"),
                "{text}"
            );
        }
    }
}

/// A spelling of the value `digits` times ten to the `exponent`, chosen by `pick`: the point
/// moved, zeros added at either end, `e` or `E`, an explicit `+`.
fn respell(digits: &str, exponent: i128, mut pick: impl FnMut(u64) -> u64) -> String {
    let trailing = usize::try_from(pick(3)).expect("small");
    let leading = usize::try_from(pick(3)).expect("small");
    let all = format!("{}{digits}{}", "0".repeat(leading), "0".repeat(trailing));
    // The value is `all` times ten to `exponent - trailing`.
    let exponent = exponent - i128::try_from(trailing).expect("small");
    let point = usize::try_from(pick(u64::try_from(all.len()).expect("small") + 1)).expect("small");
    let (whole, fraction) = all.split_at(point);
    let exponent = exponent + i128::try_from(fraction.len()).expect("small");
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    let mantissa = if fraction.is_empty() {
        whole.to_owned()
    } else {
        format!("{whole}.{fraction}")
    };
    let e = if pick(2) == 0 { "e" } else { "E" };
    let sign = if exponent >= 0 && pick(2) == 0 {
        "+"
    } else {
        ""
    };
    format!("{mantissa}{e}{sign}{exponent}")
}

#[test]
fn a_secret_number_is_never_named_however_it_is_spelt_a_property_over_random_spellings() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = move |bound: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % bound
    };
    for _ in 0..60 {
        let length = usize::try_from(next(20) + 1).expect("small");
        let mut digits = String::new();
        for i in 0..length {
            let digit = if i == 0 { next(9) + 1 } else { next(10) };
            digits.push(char::from(b'0' + u8::try_from(digit).expect("a digit")));
        }
        // Far enough below the smallest double that no spelling can be held, or far above 4096 digits.
        let exponent = if next(2) == 0 {
            -(401 + i128::from(next(900)))
        } else {
            5_000 + i128::from(next(900))
        };
        let secret = respell(&digits, exponent, &mut next);
        let spelling = respell(&digits, exponent, &mut next);
        for shown in outcomes(&secret, &spelling) {
            assert!(
                !shown.contains(&spelling) && !shown.contains(&secret),
                "{secret} as {spelling}: {shown}"
            );
        }
        // A different value is not withheld: the refusal still names it, as written.
        let other = respell(&format!("{digits}1"), exponent, &mut next);
        let writer_text = outcomes(&secret, &other).swap_remove(2);
        assert!(writer_text.contains(&other), "{other}: {writer_text}");
    }
}

/// The checker's pairs beyond 2^40 (1,099,511,627,776), where the exponent used to be held at a
/// limit before the point and the trailing zeros were taken into account.
const BEYOND_THE_LIMIT: [(&str, &str); 8] = [
    ("1e1099511627777", "10e1099511627776"),
    ("1e1099511627777", "0.1e1099511627778"),
    ("1.5e1099511627800", "15e1099511627799"),
    ("1e99999999999999999999", "10e99999999999999999998"),
    ("1e-1099511627777", "0.1e-1099511627776"),
    ("1e-1099511627777", "10e-1099511627778"),
    ("1e-99999999999999999999", "0.1e-99999999999999999998"),
    ("1e1099511627776", "100e1099511627774"),
];

#[test]
fn a_secret_number_beyond_the_exponent_limit_is_never_named_in_another_spelling() {
    for (secret, spelling) in BEYOND_THE_LIMIT {
        for (a, b) in [(secret, spelling), (spelling, secret)] {
            let shown = outcomes(a, b);
            for text in &shown {
                assert!(!text.contains(b) && !text.contains(a), "{a} as {b}: {text}");
            }
            for text in &shown[2..] {
                assert!(text.contains("withheld: 1"), "{a} as {b}: {text}");
            }
        }
    }
}

#[test]
fn a_secret_number_is_never_named_however_far_its_exponent_a_property_near_and_past_the_limit() {
    let mut state = 0xD1B5_4A32_D192_ED03_u64;
    let mut next = move |bound: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % bound
    };
    let limit: i128 = 1 << 40;
    for round in 0..120_u64 {
        let digits: String = (0..=next(12))
            .map(|i| {
                char::from(
                    b'0' + u8::try_from(if i == 0 { next(9) + 1 } else { next(10) })
                        .expect("a digit"),
                )
            })
            .collect();
        // Around the limit, a little past it, and far past it, in both directions.
        let near = limit + i128::from(next(40)) - 20;
        let far = 10_i128.pow(u32::try_from(12 + next(20)).expect("small")) + i128::from(next(50));
        let magnitude = if round % 2 == 0 { near } else { far };
        let exponent = if next(2) == 0 { magnitude } else { -magnitude };
        let secret = respell(&digits, exponent, &mut next);
        let spelling = respell(&digits, exponent, &mut next);
        for text in outcomes(&secret, &spelling) {
            assert!(
                !text.contains(&spelling) && !text.contains(&secret),
                "{secret} as {spelling}: {text}"
            );
        }
    }
}

// --- no threshold anywhere in what a number is: the exact value, of any size ---

#[test]
fn the_checkers_pairs_either_side_of_a_thirty_six_digit_exponent_are_one_value() {
    for (secret, spelling) in [
        (
            "1e1000000000000000000000000000000000000",
            "10e999999999999999999999999999999999999",
        ),
        (
            "1e-1000000000000000000000000000000000000",
            "0.1e-999999999999999999999999999999999999",
        ),
        (
            "1e1000000000000000000000000000000000001",
            "0.1e1000000000000000000000000000000000002",
        ),
        (
            "1e999999999999999999999999999999999999",
            "0.1e1000000000000000000000000000000000000",
        ),
    ] {
        for (a, b) in [(secret, spelling), (spelling, secret)] {
            let shown = outcomes(a, b);
            for text in &shown {
                assert!(!text.contains(b) && !text.contains(a), "{a} as {b}: {text}");
            }
            for text in &shown[2..] {
                assert!(text.contains("withheld: 1"), "{a} as {b}: {text}");
            }
        }
    }
}

/// A value: `digits` times ten to the exponent, which is `sign` times `high` followed by `low` (a
/// decimal exponent of any length: `high` as written, then `width` digits that hold `c`).
struct Value10 {
    digits: String,
    negative: bool,
    high: u64,
    width: usize,
    c: i64,
}

impl Value10 {
    /// The written exponent magnitude for the exponent `high * 10^width + (c + shift)`; it never
    /// borrows from `high` unless the low part would go negative, and then it does, exactly.
    fn exponent_text(&self, shift: i64) -> String {
        let d = self.c + shift;
        let (high, low) = if d >= 0 {
            (self.high, format!("{}{:03}", "0".repeat(self.width - 3), d))
        } else {
            (
                self.high - 1,
                format!("{}{:03}", "9".repeat(self.width - 3), 999 - (-d - 1)),
            )
        };
        format!("{high}{low}")
    }

    /// One spelling: the point put somewhere, zeros added at the end of the digits, an `e` or an
    /// `E`, an explicit `+`, zeros before the exponent.
    fn spell(&self, pick: &mut impl FnMut(u64) -> u64) -> String {
        let trailing = usize::try_from(pick(4)).expect("small");
        let mantissa = format!("{}{}", self.digits, "0".repeat(trailing));
        let fraction = usize::try_from(pick(u64::try_from(mantissa.len()).expect("small") + 1))
            .expect("small");
        let shift =
            i64::try_from(fraction).expect("small") - i64::try_from(trailing).expect("small");
        // The value is the digits times ten to X; written as mantissa times ten to W, with
        // W = X + fraction - trailing, X = sign * (high 10^width + c).
        let magnitude_shift = if self.negative { -shift } else { shift };
        let (whole, fractional) = mantissa.split_at(mantissa.len() - fraction);
        let whole = whole.trim_start_matches('0');
        let whole = if whole.is_empty() { "0" } else { whole };
        let text = if fractional.is_empty() {
            whole.to_owned()
        } else {
            format!("{whole}.{fractional}")
        };
        let e = if pick(2) == 0 { "e" } else { "E" };
        let sign = if self.negative {
            "-"
        } else if pick(2) == 0 {
            "+"
        } else {
            ""
        };
        let zeros = "0".repeat(usize::try_from(pick(3)).expect("small"));
        format!(
            "{text}{e}{sign}{zeros}{}",
            self.exponent_text(magnitude_shift)
        )
    }
}

#[test]
fn every_spelling_of_a_value_matches_and_no_other_value_does_a_property_over_exponents_of_any_length()
 {
    let mut state = 0xA076_1D64_78BD_642F_u64;
    let mut next = move |bound: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % bound
    };
    for _ in 0..80 {
        let digits: String = (0..=next(14))
            .map(|i| {
                char::from(
                    b'0' + u8::try_from(if i == 0 { next(9) + 1 } else { next(10) })
                        .expect("a digit"),
                )
            })
            .collect();
        // Exponents from a few digits to well past 60, either sign, and the edges of 36 digits.
        let width = usize::try_from(3 + next(70)).expect("small");
        let value = Value10 {
            digits: digits.clone(),
            negative: next(2) == 0,
            high: 1 + next(900),
            width,
            c: i64::try_from(next(400)).expect("small") - 200,
        };
        let other = Value10 {
            digits: format!("{digits}1"),
            ..Value10 {
                digits: String::new(),
                negative: value.negative,
                high: value.high,
                width,
                c: value.c,
            }
        };
        let secret = value.spell(&mut next);
        for _ in 0..3 {
            let same = value.spell(&mut next);
            for text in outcomes(&secret, &same) {
                assert!(
                    !text.contains(&same) && !text.contains(&secret),
                    "{secret} as {same}: {text}"
                );
            }
        }
        // A different value, spelt as any one of its spellings, is still named when refused.
        let different = other.spell(&mut next);
        let writer_text = outcomes(&secret, &different).swap_remove(2);
        assert!(
            writer_text.contains(&different),
            "{secret} vs {different}: {writer_text}"
        );
        // So is the same digits at a different exponent.
        let moved = Value10 {
            c: value.c + 1,
            digits: digits.clone(),
            ..Value10 {
                digits: String::new(),
                negative: value.negative,
                high: value.high,
                width,
                c: 0,
            }
        };
        let moved = moved.spell(&mut next);
        let writer_text = outcomes(&secret, &moved).swap_remove(2);
        assert!(
            writer_text.contains(&moved),
            "{secret} vs {moved}: {writer_text}"
        );
    }
}

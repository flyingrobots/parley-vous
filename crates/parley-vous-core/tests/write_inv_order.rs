//! The member order of `inv`'s preimage (spec §2.2; flyingrobots/parley-vous#339): property names
//! in unsigned UTF-16 code-unit order (RFC 8785 §3.2.3 property ordering), in every object,
//! nested ones and those inside arrays, with array order kept. The cases are
//! `conformance/inv/key-order.jsonl`, which the TypeScript writer runs too; each pins the
//! preimage's UTF-8 text, written by hand from the owner's ruling, and its SHA-256.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]

use parley_vous_core::digest::sha256_hex;
use parley_vous_core::write::{Question, SecretSet};
use serde_json::{Map, Value};

/// The vector the issue fixes, `𐀀` (U+10000) and `～` (U+FF5E): UTF-16 puts the first before the
/// second (0xD800 < 0xFF5E), UTF-8 and code points the other way round.
const FIXED_TEXT: &str =
    r#"{"command":"run","inputs":[],"resolved":{"𐀀":1,"～":2},"tool":"key-order-test","v":"1.0.0"}"#;
const FIXED_SHA256: &str = "060e0f97a04547a9eed33d5b6fe16ea175fb9fab1997105d81224debb8cd44de";

fn cases() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conformance/inv/key-order.jsonl"
    );
    std::fs::read_to_string(path)
        .expect("the vectors file")
        .lines()
        .map(|l| serde_json::from_str(l).expect("a case"))
        .collect()
}

fn field<'a>(case: &'a Value, name: &str) -> &'a str {
    case[name].as_str().unwrap()
}

fn inv_of(case: &Value) -> Option<String> {
    let resolved: Map<String, Value> = serde_json::from_str(field(case, "resolved")).unwrap();
    Question {
        tool: field(case, "tool"),
        version: field(case, "v"),
        command: field(case, "command"),
        resolved: &resolved,
    }
    .inv(&SecretSet::none(), &[])
    .unwrap()
}

#[test]
fn the_fixed_vector_is_in_the_file_with_its_text_and_digest() {
    let cases = cases();
    let fixed = cases
        .iter()
        .find(|c| c["name"] == "the-fixed-vector")
        .expect("the fixed vector");
    assert_eq!(field(fixed, "preimage"), FIXED_TEXT);
    assert_eq!(field(fixed, "inv"), FIXED_SHA256);
    // Oracle: the SHA-256 of the literal UTF-8 bytes, no trailing newline.
    assert_eq!(sha256_hex(FIXED_TEXT.as_bytes()), FIXED_SHA256);
}

#[test]
fn every_case_states_the_digest_of_its_own_preimage_bytes() {
    let cases = cases();
    assert!(cases.len() >= 12);
    for case in &cases {
        assert_eq!(
            sha256_hex(field(case, "preimage").as_bytes()),
            field(case, "inv"),
            "{}",
            case["name"]
        );
    }
}

#[test]
fn the_core_gives_every_case_the_inv_the_file_pins() {
    let cases = cases();
    let wrong: Vec<&str> = cases
        .iter()
        .filter(|case| inv_of(case).as_deref() != Some(field(case, "inv")))
        .map(|case| field(case, "name"))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of {} cases differ: {wrong:?}",
        wrong.len(),
        cases.len()
    );
}

#[test]
fn array_order_stays_significant() {
    let cases = cases();
    let by_name = |name: &str| {
        cases
            .iter()
            .find(|c| c["name"] == name)
            .map(inv_of)
            .unwrap()
    };
    assert_ne!(by_name("array-order-1-2"), by_name("array-order-2-1"));
}

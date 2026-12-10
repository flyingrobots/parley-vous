//! The recovery anchor (RFC 0001 contracts, Table 5e and "The recovery anchor"; task T11b,
//! flyingrobots/parley-vous#575): the decoder over anchor files.
//!
//! The files are in the crate's `tests/fixtures/anchor/`: an anchor that decodes, one of an unknown version, a
//! legacy lock (the content today's writers give `.retention.lock`, the receipt file name alone),
//! a truncated anchor and one that does not validate. The oracle is the contract: an anchor of a
//! version this program does not know, or one that does not decode or validate, is never an empty
//! anchor and never read as the known version; a legacy lock is a legacy lock and not an anchor.
//! Arbitrary bytes give one of the decoder's results and never a panic.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{
    ANCHOR_VERSION, AnchorFault, DecodedAnchor, MAX_ANCHOR_BYTES, MAX_PASS_BYTES,
    MAX_V1_ANCHOR_BYTES, ReceiptCustody, RecoveryAnchor, decode_anchor,
};
use crate::write::RunId;

const RUN: &str = "01M81P0Q7R3T5W8Y9Z2B4D6F8H";
const DECODES: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/anchor/decodes.anchor"
));
const UNKNOWN_VERSION: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/anchor/unknown-version.anchor"
));
const LEGACY: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/anchor/legacy.lock"
));
const TRUNCATED: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/anchor/truncated.anchor"
));
const DOES_NOT_VALIDATE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/anchor/does-not-validate.anchor"
));

fn run() -> RunId {
    RunId::parse(RUN).unwrap()
}

fn golden() -> RecoveryAnchor {
    RecoveryAnchor::new(run(), ReceiptCustody::Repository, &format!("{RUN}-1")).unwrap()
}

fn undecodable(bytes: &[u8]) -> AnchorFault {
    match decode_anchor(bytes) {
        DecodedAnchor::Undecodable(fault) => fault,
        other => panic!("expected an anchor that does not decode, got {other:?}"),
    }
}

// Golden.

#[test]
fn an_anchor_that_decodes_carries_its_pass_token() {
    let DecodedAnchor::Anchor(anchor) = decode_anchor(DECODES) else {
        panic!(
            "the golden anchor does not decode: {:?}",
            decode_anchor(DECODES)
        );
    };
    assert_eq!(anchor.pass(), format!("{RUN}-1"));
    assert_eq!(anchor.run().as_str(), RUN);
    assert_eq!(anchor.receipt_custody(), ReceiptCustody::Repository);
    assert_eq!(anchor.receipt_custody().token(), "repository-receipts");
    assert_eq!(anchor.receipt_file(), format!("{RUN}.jsonl"));
    assert_eq!(anchor, golden());
}

#[test]
fn the_encoding_is_the_golden_file_byte_for_byte_and_round_trips() {
    assert_eq!(ANCHOR_VERSION, 1);
    assert_eq!(golden().encode(), DECODES);
    assert_eq!(
        decode_anchor(&golden().encode()),
        DecodedAnchor::Anchor(golden())
    );
    let state = RecoveryAnchor::new(run(), ReceiptCustody::State, "p").unwrap();
    assert_eq!(state.receipt_custody().token(), "state-receipts");
    assert_eq!(decode_anchor(&state.encode()), DecodedAnchor::Anchor(state));
}

#[test]
fn a_pass_token_that_needs_escaping_round_trips() {
    let anchor = RecoveryAnchor::new(run(), ReceiptCustody::State, r#"a"b\c"#).unwrap();
    assert_eq!(
        decode_anchor(&anchor.encode()),
        DecodedAnchor::Anchor(anchor)
    );
}

// Edges.

#[test]
fn an_anchor_of_an_unknown_version_is_not_decoded_as_the_known_one() {
    assert_eq!(
        decode_anchor(UNKNOWN_VERSION),
        DecodedAnchor::UnknownVersion {
            version: String::from("2")
        }
    );
    // Version 0, and a version past any integer this program holds, are unknown too.
    let zero = String::from_utf8(DECODES.to_vec()).unwrap().replacen(
        r#""version":1"#,
        r#""version":0"#,
        1,
    );
    assert_eq!(
        decode_anchor(zero.as_bytes()),
        DecodedAnchor::UnknownVersion {
            version: String::from("0")
        }
    );
    let huge = String::from_utf8(DECODES.to_vec()).unwrap().replacen(
        r#""version":1"#,
        r#""version":123456789012345678901234567890"#,
        1,
    );
    assert_eq!(
        decode_anchor(huge.as_bytes()),
        DecodedAnchor::UnknownVersion {
            version: String::from("123456789012345678901234567890")
        }
    );
    // An unknown version is not validated by version 1's rules: its members are its own.
    assert_eq!(
        decode_anchor(b"{\"version\":7}\n"),
        DecodedAnchor::UnknownVersion {
            version: String::from("7")
        }
    );
}

#[test]
fn a_legacy_lock_is_recognized_and_is_not_an_anchor() {
    let DecodedAnchor::Legacy(lock) = decode_anchor(LEGACY) else {
        panic!(
            "the legacy lock is not recognized: {:?}",
            decode_anchor(LEGACY)
        );
    };
    assert_eq!(lock.receipt_file(), format!("{RUN}.jsonl"));
    assert_eq!(lock.run().as_str(), RUN);
}

#[test]
fn only_the_exact_legacy_content_is_a_legacy_lock() {
    // Without its newline, with a CR, twice, or naming no run: not a legacy lock, and not an
    // anchor either.
    for bytes in [
        format!("{RUN}.jsonl").into_bytes(),
        format!("{RUN}.jsonl\r\n").into_bytes(),
        format!("{RUN}.jsonl\n{RUN}.jsonl\n").into_bytes(),
        b"00000000000000000000000000.jsonl\n".to_vec(),
        b"not-a-run.jsonl\n".to_vec(),
        format!("{RUN}\n").into_bytes(),
    ] {
        undecodable(&bytes);
    }
}

#[test]
fn a_truncated_anchor_does_not_decode() {
    assert_eq!(undecodable(TRUNCATED), AnchorFault::NotOneLine);
    // Every proper prefix of the golden anchor, the empty file included, does not decode: an
    // anchor not written whole is never an anchor, never a legacy lock and never absent.
    for end in 0..DECODES.len() {
        undecodable(DECODES.get(..end).unwrap());
    }
}

#[test]
fn an_anchor_is_ended_by_its_only_newline() {
    // A second newline after it, a CR before it, or a newline before the line: not one line.
    let golden = DECODES.strip_suffix(b"\n").unwrap();
    for bytes in [
        [golden, b"\n\n"].concat(),
        [golden, b"\r\n"].concat(),
        [b"\n", golden, b"\n"].concat(),
    ] {
        assert_eq!(
            undecodable(&bytes),
            AnchorFault::NotOneLine,
            "{}",
            String::from_utf8_lossy(&bytes)
        );
    }
}

#[test]
fn an_anchor_that_does_not_validate_does_not_decode() {
    assert_eq!(undecodable(DOES_NOT_VALIDATE), AnchorFault::Invalid("run"));
}

// Known failure modes.

#[test]
fn an_undecodable_anchor_is_never_reported_as_absent() {
    // The decoder has no "absent" result: an empty file, whitespace and `null` do not decode.
    assert_eq!(undecodable(b""), AnchorFault::NotOneLine);
    assert_eq!(undecodable(b"\n"), AnchorFault::NotJson);
    assert_eq!(undecodable(b"null\n"), AnchorFault::NotAnObject);
    assert_eq!(undecodable(b"{}\n"), AnchorFault::NoVersion);
}

#[test]
fn version_one_is_closed() {
    let text = String::from_utf8(DECODES.to_vec()).unwrap();
    let cases: [(String, AnchorFault); 9] = [
        (
            text.replacen(r#""version":1"#, r#""version":"1""#, 1),
            AnchorFault::VersionNotInteger,
        ),
        (
            text.replacen(r#""version":1"#, r#""version":1.0"#, 1),
            AnchorFault::VersionNotInteger,
        ),
        (
            text.replacen(r#""version":1"#, r#""version":-1"#, 1),
            AnchorFault::VersionNotInteger,
        ),
        (
            text.replacen(r#""version":1,"#, r#""version":1,"version":1,"#, 1),
            AnchorFault::DuplicateMember,
        ),
        (
            text.replacen('}', r#"},"extra":true"#, 1),
            AnchorFault::UnknownMember(String::from("extra")),
        ),
        (
            text.replacen(&format!(r#","pass":"{RUN}-1""#), "", 1),
            AnchorFault::Missing("pass"),
        ),
        (
            text.replacen("repository-receipts", "history", 1),
            AnchorFault::Invalid("receipt.custody"),
        ),
        (
            text.replacen(
                &format!(r#""file":"{RUN}.jsonl""#),
                r#""file":"other.jsonl""#,
                1,
            ),
            AnchorFault::Invalid("receipt.file"),
        ),
        (
            text.replacen(&format!(r#""pass":"{RUN}-1""#), r#""pass":"""#, 1),
            AnchorFault::Invalid("pass"),
        ),
    ];
    for (bytes, fault) in cases {
        assert_eq!(undecodable(bytes.as_bytes()), fault, "{bytes}");
    }
    // A member of the receipt that version 1 does not know.
    let extra = text.replacen(r#".jsonl""#, r#".jsonl","more":1"#, 1);
    assert_eq!(
        undecodable(extra.as_bytes()),
        AnchorFault::UnknownMember(String::from("receipt.more"))
    );
}

#[test]
fn the_validator_refuses_a_pass_token_out_of_its_rules() {
    assert_eq!(
        RecoveryAnchor::new(run(), ReceiptCustody::Repository, ""),
        Err(AnchorFault::Invalid("pass"))
    );
    assert_eq!(
        RecoveryAnchor::new(run(), ReceiptCustody::Repository, "a b"),
        Err(AnchorFault::Invalid("pass"))
    );
    assert_eq!(
        RecoveryAnchor::new(run(), ReceiptCustody::Repository, "é"),
        Err(AnchorFault::Invalid("pass"))
    );
    let longest = "p".repeat(MAX_PASS_BYTES);
    assert!(RecoveryAnchor::new(run(), ReceiptCustody::Repository, &longest).is_ok());
    assert_eq!(
        RecoveryAnchor::new(run(), ReceiptCustody::Repository, &format!("{longest}p")),
        Err(AnchorFault::Invalid("pass"))
    );
}

#[test]
fn an_anchor_longer_than_the_bound_is_not_read() {
    let mut long = vec![b' '; MAX_ANCHOR_BYTES];
    long.extend_from_slice(DECODES);
    assert_eq!(undecodable(&long), AnchorFault::TooLong);
}

#[test]
fn the_longest_anchor_is_within_the_stated_maximum_and_the_bound() {
    // The longest pass token is every byte a quote, each written as two.
    let longest = RecoveryAnchor::new(
        run(),
        ReceiptCustody::Repository,
        &"\"".repeat(MAX_PASS_BYTES),
    )
    .unwrap()
    .encode();
    assert_eq!(longest.len(), MAX_V1_ANCHOR_BYTES);
    const { assert!(MAX_V1_ANCHOR_BYTES <= MAX_ANCHOR_BYTES) };
    assert!(matches!(decode_anchor(&longest), DecodedAnchor::Anchor(_)));
}

// Fuzz and stress.

/// A small deterministic generator (xorshift64*), so a failure reproduces.
struct Gen(u64);

impl Gen {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
    }
}

/// What every result must satisfy, whatever the bytes.
fn check(bytes: &[u8]) {
    match decode_anchor(bytes) {
        // An anchor that decodes is a valid one, and its encoding decodes to itself.
        DecodedAnchor::Anchor(anchor) => {
            // Its first newline is its last byte, so it has one, at its end.
            assert_eq!(
                bytes.iter().position(|b| *b == b'\n'),
                bytes.len().checked_sub(1)
            );
            assert_eq!(
                decode_anchor(&anchor.encode()),
                DecodedAnchor::Anchor(anchor)
            );
        }
        // A legacy lock is exactly a receipt name and its newline.
        DecodedAnchor::Legacy(lock) => {
            assert_eq!(bytes, format!("{}\n", lock.receipt_file()).as_bytes());
        }
        // An unknown version is an integer and never the known one.
        DecodedAnchor::UnknownVersion { version } => {
            assert_ne!(version, "1");
            assert!(version.bytes().all(|b| b.is_ascii_digit()), "{version}");
        }
        DecodedAnchor::Undecodable(_) => {}
    }
}

#[test]
fn arbitrary_bytes_give_one_result_and_never_a_panic() {
    let mut g = Gen(0x9E37_79B9_7F4A_7C15);
    let alphabet: &[u8] = b"{}[]\":,0123456789.-+eE \n\r\tabcdefnrstuvwxyz\\version\x00\xff\xc3";
    for _ in 0..20_000 {
        let len = g.below(200);
        let bytes: Vec<u8> = (0..len)
            .map(|_| {
                if g.below(4) == 0 {
                    u8::try_from(g.below(256)).unwrap()
                } else {
                    *alphabet.get(g.below(alphabet.len())).unwrap()
                }
            })
            .collect();
        check(&bytes);
    }
}

#[test]
fn every_mutation_of_the_golden_anchor_gives_one_result_and_never_a_panic() {
    let mut g = Gen(0xD1B5_4A32_D192_ED03);
    // Each byte of the golden anchor deleted, and replaced by each of a set of bytes.
    for at in 0..DECODES.len() {
        let mut deleted = DECODES.to_vec();
        deleted.remove(at);
        check(&deleted);
        for b in [b'"', b'{', b'}', b'\\', b'\n', b'0', b'2', 0x00, 0xff] {
            let mut replaced = DECODES.to_vec();
            *replaced.get_mut(at).unwrap() = b;
            check(&replaced);
        }
    }
    // And random multi-byte mutations of the golden, the unknown-version and the legacy files.
    for source in [DECODES, UNKNOWN_VERSION, LEGACY] {
        for _ in 0..5_000 {
            let mut bytes = source.to_vec();
            for _ in 0..=g.below(4) {
                let at = g.below(bytes.len() + 1);
                match g.below(3) {
                    0 if at < bytes.len() => {
                        bytes.remove(at);
                    }
                    1 if at < bytes.len() => {
                        *bytes.get_mut(at).unwrap() = u8::try_from(g.below(256)).unwrap();
                    }
                    _ => bytes.insert(at, u8::try_from(g.below(256)).unwrap()),
                }
            }
            check(&bytes);
        }
    }
}

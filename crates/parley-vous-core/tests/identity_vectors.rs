//! Conformance tests for the three evidence identity domains (`receipt-bytes/1`,
//! `artifact-bytes/1`, `evidence-set/1`) against every vector in `conformance/identity/`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::as_conversions,
    reason = "integration test asserts vector values directly"
)]

use std::fs;
use std::path::Path;

use parley_vous_core::digest::sha256_hex;
use parley_vous_core::identity::{
    DOMAIN_ARTIFACT_BYTES_1, DOMAIN_EVIDENCE_SET_1, DOMAIN_RECEIPT_BYTES_1, Framing, FramingLimits,
    ManifestArtifactCopy, ManifestDefectCode, ManifestEntry, ManifestId, ManifestInput,
    ManifestInventory, ManifestInventoryUnit, ManifestRefusal, ManifestSource, ManifestStable,
    ManifestUnit, UndecidedReason, artifact_identity_hex, build_manifest, domain_sha256_hex,
    frame_receipt,
};
use serde_json::Value;

fn corpus_dir() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conformance/identity"
    ))
}

fn decode_hex(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0, "hex string must have even length: {hex}");
    let bytes = hex.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let (chunks, remainder) = bytes.as_chunks::<2>();
    assert!(remainder.is_empty(), "hex string must have even length");
    for pair in chunks {
        let s = std::str::from_utf8(pair).expect("hex ascii");
        out.push(u8::from_str_radix(s, 16).expect("valid hex byte"));
    }
    out
}

fn parse_unit(obj: &Value) -> ManifestUnit {
    if let Some(s) = obj.get("unit").and_then(Value::as_str) {
        return ManifestUnit::Utf8(String::from(s));
    }
    if let Some(hex) = obj.get("unit_hex").and_then(Value::as_str) {
        return ManifestUnit::RawBytes(decode_hex(hex));
    }
    if let Some(arr) = obj.get("unit_code_units").and_then(Value::as_array) {
        let units = arr
            .iter()
            .map(|v| u16::try_from(v.as_u64().expect("u64 code unit")).expect("u16 code unit"))
            .collect();
        return ManifestUnit::Utf16CodeUnits(units);
    }
    match obj.get("unit_state").and_then(Value::as_str) {
        Some("missing") => ManifestUnit::Missing,
        Some("empty") => ManifestUnit::Utf8(String::new()),
        Some("not_string") => ManifestUnit::NotString,
        other => panic!("unexpected unit representation: {other:?} in {obj}"),
    }
}

fn parse_id(obj: &Value) -> ManifestId {
    ManifestId {
        over: String::from(obj["over"].as_str().expect("id.over")),
        alg: String::from(obj["alg"].as_str().expect("id.alg")),
        hex: String::from(obj["hex"].as_str().expect("id.hex")),
    }
}

fn parse_manifest_input(input: &Value) -> ManifestInput {
    let sources = input["sources"]
        .as_array()
        .expect("sources array")
        .iter()
        .map(|s| ManifestSource {
            key: String::from(s["key"].as_str().expect("source.key")),
            kind: String::from(s["kind"].as_str().expect("source.kind")),
            location: String::from(s["location"].as_str().expect("source.location")),
        })
        .collect();

    let inventory = match input["inventory"].as_str().expect("inventory") {
        "established" => ManifestInventory::Established,
        "unknown" => ManifestInventory::Unknown,
        other => panic!("unexpected inventory: {other}"),
    };

    let stable = match input["stable"].as_str().expect("stable") {
        "stable" => ManifestStable::Stable,
        "unstable" => ManifestStable::Unstable,
        "unknown" => ManifestStable::Unknown,
        other => panic!("unexpected stable: {other}"),
    };

    let inventory_units = input["inventory_units"]
        .as_array()
        .expect("inventory_units array")
        .iter()
        .map(|u| ManifestInventoryUnit {
            source: String::from(u["source"].as_str().expect("inventory_unit.source")),
            unit: parse_unit(u),
        })
        .collect();

    let entries = input["entries"]
        .as_array()
        .expect("entries array")
        .iter()
        .map(|e| {
            let source = String::from(e["source"].as_str().expect("entry.source"));
            let receipt_unit = e
                .get("receipt_unit")
                .and_then(Value::as_str)
                .map(|s| ManifestUnit::Utf8(String::from(s)));
            let unit = parse_unit(e);
            match e["kind"].as_str().expect("entry.kind") {
                "receipt" => ManifestEntry::Receipt {
                    source,
                    receipt_unit,
                    unit,
                    id: parse_id(&e["id"]),
                },
                "artifact" => {
                    let copy = match e["copy"].as_str().expect("artifact.copy") {
                        "incomplete" => ManifestArtifactCopy::Incomplete,
                        "segment" => ManifestArtifactCopy::Segment,
                        "projected" => ManifestArtifactCopy::Projected,
                        other => panic!("unexpected copy: {other}"),
                    };
                    ManifestEntry::Artifact {
                        source,
                        receipt_unit,
                        unit,
                        copy,
                        id: parse_id(&e["id"]),
                    }
                }
                "defect" => {
                    let origin_is_sidecar = match e["origin"].as_str().expect("defect.origin") {
                        "sidecar" => true,
                        "inventory" => false,
                        other => panic!("unexpected origin: {other}"),
                    };
                    let code = match e["code"].as_str().expect("defect.code") {
                        "unavailable" => ManifestDefectCode::Unavailable,
                        "invalid" => ManifestDefectCode::Invalid,
                        other => panic!("unexpected defect code: {other}"),
                    };
                    ManifestEntry::Defect {
                        source,
                        origin_is_sidecar,
                        receipt_unit,
                        unit,
                        code,
                    }
                }
                other => panic!("unexpected entry kind: {other}"),
            }
        })
        .collect();

    ManifestInput {
        sources,
        inventory,
        stable,
        inventory_units,
        entries,
    }
}

#[test]
fn every_receipt_vector_matches_the_reference_encoder() {
    let corpus = corpus_dir();
    let text = fs::read_to_string(corpus.join("receipt-vectors.jsonl"))
        .expect("read receipt-vectors.jsonl");

    let mut count = 0usize;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let vec: Value = serde_json::from_str(line).expect("parse receipt vector");
        let name = vec["name"].as_str().expect("vector name");
        let file = vec["file"].as_str().expect("vector file");
        let bytes = fs::read(corpus.join(file)).unwrap_or_else(|e| panic!("{name}: {file}: {e}"));

        assert_eq!(
            bytes.len() as u64,
            vec["bytes"].as_u64().expect("bytes"),
            "{name}: byte length"
        );
        assert_eq!(
            sha256_hex(&bytes),
            vec["raw_sha256"].as_str().expect("raw_sha256"),
            "{name}: raw_sha256"
        );
        assert_eq!(
            artifact_identity_hex(&bytes),
            vec["artifact_bytes_1"].as_str().expect("artifact_bytes_1"),
            "{name}: artifact-bytes/1"
        );
        assert_eq!(
            domain_sha256_hex(DOMAIN_ARTIFACT_BYTES_1, &bytes),
            artifact_identity_hex(&bytes),
            "{name}: artifact domain helper matches"
        );

        let framing = frame_receipt(&bytes, &FramingLimits::unbounded());
        match vec["framing"].as_str().expect("framing") {
            "framed" => {
                let expected_hex = vec["receipt_bytes_1"]
                    .as_str()
                    .expect("expected receipt_bytes_1");
                assert_eq!(
                    framing,
                    Framing::Framed {
                        receipt_bytes_1: String::from(expected_hex),
                    },
                    "{name}: expected framed"
                );
                assert_eq!(
                    domain_sha256_hex(DOMAIN_RECEIPT_BYTES_1, &bytes),
                    expected_hex,
                    "{name}: receipt domain hash"
                );
            }
            "not_framed" => {
                let expected_step =
                    u8::try_from(vec["failed_step"].as_u64().expect("failed_step")).unwrap();
                assert_eq!(
                    framing,
                    Framing::NotFramed {
                        failed_step: expected_step,
                    },
                    "{name}: expected not_framed at step {expected_step}"
                );
            }
            other => panic!("{name}: unexpected framing {other}"),
        }
        count += 1;
    }

    assert_eq!(count, 40, "expected all 40 receipt vectors");
}

#[test]
fn limit_bound_encoder_reports_undecided_never_not_framed() {
    let corpus = corpus_dir();

    // 200-deep nesting under a 127 depth limit.
    let nested = fs::read(corpus.join("files/bytes-nested-200.jsonl")).unwrap();
    let limits = FramingLimits {
        max_depth: Some(127),
        allow_unbounded_numbers: true,
        allow_lone_surrogates: true,
    };
    assert_eq!(
        frame_receipt(&nested, &limits),
        Framing::Undecided(UndecidedReason::DepthLimit)
    );

    // 1e400 under a finite-double number limit.
    let big_num = fs::read(corpus.join("files/bytes-1e400.jsonl")).unwrap();
    let limits = FramingLimits {
        max_depth: None,
        allow_unbounded_numbers: false,
        allow_lone_surrogates: true,
    };
    assert_eq!(
        frame_receipt(&big_num, &limits),
        Framing::Undecided(UndecidedReason::NumberRange)
    );

    // Unpaired surrogate escape under a scalar-only string limit.
    let surrogate = fs::read(corpus.join("files/bytes-unpaired-surrogate-run.jsonl")).unwrap();
    let limits = FramingLimits {
        max_depth: None,
        allow_unbounded_numbers: true,
        allow_lone_surrogates: false,
    };
    assert_eq!(
        frame_receipt(&surrogate, &limits),
        Framing::Undecided(UndecidedReason::LoneSurrogate)
    );
}

#[test]
fn every_manifest_vector_matches_the_reference_encoder() {
    let corpus = corpus_dir();
    let text = fs::read_to_string(corpus.join("manifest-vectors.jsonl"))
        .expect("read manifest-vectors.jsonl");

    let mut count = 0usize;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let vec: Value = serde_json::from_str(line).expect("parse manifest vector");
        let name = vec["name"].as_str().expect("vector name");
        let input = parse_manifest_input(&vec["input"]);
        let expected = &vec["expected"];
        let result = build_manifest(&input);

        if expected["built"].as_bool().expect("expected.built") {
            let built = result.unwrap_or_else(|r| panic!("{name}: expected built, got {r:?}"));
            let exp_bytes = expected["manifest_bytes"]
                .as_str()
                .expect("expected.manifest_bytes");
            let exp_hex = expected["evidence_set_1_hex"]
                .as_str()
                .expect("expected.evidence_set_1_hex");
            assert_eq!(built.bytes, exp_bytes, "{name}: manifest bytes");
            assert_eq!(
                built.evidence_set_1_hex, exp_hex,
                "{name}: evidence-set/1 hex"
            );
            assert_eq!(
                domain_sha256_hex(DOMAIN_EVIDENCE_SET_1, built.bytes.as_bytes()),
                exp_hex,
                "{name}: domain hash over manifest bytes"
            );
        } else {
            let refusal =
                result.expect_err(&format!("{name}: expected refusal, got built manifest"));
            let exp_reason = expected["reason"].as_str().expect("expected.reason");
            assert_eq!(
                refusal.as_reason_str(),
                exp_reason,
                "{name}: refusal reason"
            );
        }

        // Verify receipt identity preservation for vectors that carry one.
        if let Some(ri) = expected.get("receipt_identity") {
            let rfile = ri["file"].as_str().expect("receipt_identity.file");
            let rbytes = fs::read(corpus.join(rfile)).unwrap();
            assert_eq!(
                frame_receipt(&rbytes, &FramingLimits::unbounded()),
                Framing::Framed {
                    receipt_bytes_1: String::from(
                        ri["hex"].as_str().expect("receipt_identity.hex")
                    ),
                },
                "{name}: receipt identity preserved"
            );
        }

        count += 1;
    }

    assert_eq!(count, 26, "expected all 26 manifest vectors");
}

#[test]
fn sidecar_refusal_reasons_cover_all_variants() {
    let reasons = [
        ManifestRefusal::UnpairedSurrogate,
        ManifestRefusal::DuplicateEntryBytes,
        ManifestRefusal::UnitNotUtf8,
        ManifestRefusal::InventoryUnitUnopened,
        ManifestRefusal::InventoryEntryForbidsReceiptUnit,
        ManifestRefusal::SidecarPathEscapes,
        ManifestRefusal::SidecarPathMissing,
        ManifestRefusal::SidecarPathEmpty,
        ManifestRefusal::SidecarPathNotString,
        ManifestRefusal::EmptySources,
        ManifestRefusal::DuplicateSourceKey,
        ManifestRefusal::InvalidSidecarDefect,
    ];
    for r in reasons {
        assert_ne!(r.as_reason_str(), "");
    }
}

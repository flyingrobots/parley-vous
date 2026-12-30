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
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use parley_vous_core::digest::sha256_hex;
use parley_vous_core::identity::{
    DOMAIN_ARTIFACT_BYTES_1, DOMAIN_EVIDENCE_SET_1, DOMAIN_RECEIPT_BYTES_1, Framing, FramingLimits,
    ManifestArtifactCopy, ManifestDefectCode, ManifestEntry, ManifestId, ManifestInput,
    ManifestInventory, ManifestInventoryUnit, ManifestRefusal, ManifestSource, ManifestStable,
    ManifestUnit, UndecidedReason, artifact_identity_hex, build_manifest, domain_sha256_hex,
    frame_receipt,
};
use serde_json::{Value, json};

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
        ManifestRefusal::UnlistedInventoryUnit,
        ManifestRefusal::InventoryEntryForbidsReceiptUnit,
        ManifestRefusal::SidecarPathEscapes,
        ManifestRefusal::SidecarPathMissing,
        ManifestRefusal::SidecarPathEmpty,
        ManifestRefusal::SidecarPathNotString,
        ManifestRefusal::EmptySources,
        ManifestRefusal::InvalidSource,
        ManifestRefusal::DuplicateSourceKey,
        ManifestRefusal::InvalidInventoryUnit,
        ManifestRefusal::InvalidDefect,
        ManifestRefusal::InvalidCommitment,
        ManifestRefusal::InvalidArtifact,
        ManifestRefusal::InvalidSidecarDefect,
        ManifestRefusal::UnknownSidecarReceipt,
    ];
    for r in reasons {
        assert_ne!(r.as_reason_str(), "");
    }
}

const VALID_RECEIPT_HEX: &str = "c013d5660c9b7a750a9bf2555cddc8f859add026cc51cedbada0bbc8b4362bfb";
const VALID_ARTIFACT_HEX: &str = "130cc1726975df0a8d105369bbe63dbbe67bee31368f7c1d08921c0dbeb46353";

struct NegativeManifestCase {
    name: &'static str,
    input: Value,
    rust_reason: &'static str,
    py_reason: &'static str,
    ts_reason: &'static str,
}

impl NegativeManifestCase {
    fn agreed(name: &'static str, input: Value, reason: &'static str) -> Self {
        Self {
            name,
            input,
            rust_reason: reason,
            py_reason: reason,
            ts_reason: reason,
        }
    }
}

fn default_sources() -> Value {
    json!([{
        "key": "repository",
        "kind": "receipts",
        "location": "repository"
    }])
}

fn valid_receipt_entry(source: &str, unit: &str) -> Value {
    json!({
        "kind": "receipt",
        "origin": "inventory",
        "source": source,
        "unit": unit,
        "id": {
            "over": "receipt-bytes/1",
            "alg": "sha256",
            "hex": VALID_RECEIPT_HEX
        }
    })
}

fn valid_artifact_entry(source: &str, unit: &str) -> Value {
    json!({
        "kind": "artifact",
        "origin": "inventory",
        "source": source,
        "unit": unit,
        "copy": "incomplete",
        "id": {
            "over": "artifact-bytes/1",
            "alg": "sha256",
            "hex": VALID_ARTIFACT_HEX
        }
    })
}

fn manifest_json(sources: Value, inventory_units: Value, entries: Value) -> Value {
    let mut map = serde_json::Map::new();
    map.insert(String::from("sources"), sources);
    map.insert(String::from("inventory"), Value::from("established"));
    map.insert(String::from("stable"), Value::from("unknown"));
    map.insert(String::from("inventory_units"), inventory_units);
    map.insert(String::from("entries"), entries);
    Value::Object(map)
}

fn sidecar_path_case(name: &'static str, sidecar_path: &str) -> NegativeManifestCase {
    NegativeManifestCase::agreed(
        name,
        manifest_json(
            default_sources(),
            json!([{"source": "repository", "unit": "r1.jsonl"}]),
            json!([
                valid_receipt_entry("repository", "r1.jsonl"),
                {
                    "kind": "defect",
                    "origin": "sidecar",
                    "source": "repository",
                    "receipt_unit": "r1.jsonl",
                    "unit": sidecar_path,
                    "code": "invalid"
                }
            ]),
        ),
        "sidecar_path_escapes",
    )
}

fn sidecar_receipt_unit_case(name: &'static str, receipt_unit: &str) -> NegativeManifestCase {
    NegativeManifestCase::agreed(
        name,
        manifest_json(
            default_sources(),
            json!([{"source": "repository", "unit": "r1.jsonl"}]),
            json!([
                valid_receipt_entry("repository", "r1.jsonl"),
                {
                    "kind": "defect",
                    "origin": "sidecar",
                    "source": "repository",
                    "receipt_unit": receipt_unit,
                    "unit": "sub/payload.json",
                    "code": "unavailable"
                }
            ]),
        ),
        "unknown_sidecar_receipt",
    )
}

fn inventory_unit_path_case(name: &'static str, unit: &str) -> NegativeManifestCase {
    NegativeManifestCase::agreed(
        name,
        manifest_json(
            default_sources(),
            json!([{"source": "repository", "unit": unit}]),
            json!([{
                "kind": "defect",
                "origin": "inventory",
                "source": "repository",
                "unit": unit,
                "code": "unavailable"
            }]),
        ),
        "invalid_inventory_unit",
    )
}

#[allow(
    clippy::too_many_lines,
    reason = "exhaustive spec §2.5 negative manifest corpus table"
)]
fn negative_manifest_corpus() -> Vec<NegativeManifestCase> {
    vec![
        // 1. Undeclared source keys on inventory_units and entries.
        NegativeManifestCase::agreed(
            "undeclared-source-on-inventory-unit",
            manifest_json(
                default_sources(),
                json!([{"source": "unknown", "unit": "r1.jsonl"}]),
                json!([valid_receipt_entry("unknown", "r1.jsonl")]),
            ),
            "invalid_inventory_unit",
        ),
        NegativeManifestCase::agreed(
            "undeclared-source-on-receipt-entry",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    valid_receipt_entry("unknown", "r2.jsonl")
                ]),
            ),
            "invalid_defect",
        ),
        NegativeManifestCase::agreed(
            "undeclared-source-on-artifact-entry",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    valid_artifact_entry("unknown", "r2.jsonl")
                ]),
            ),
            "invalid_defect",
        ),
        NegativeManifestCase::agreed(
            "undeclared-source-on-inventory-defect",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    {
                        "kind": "defect",
                        "origin": "inventory",
                        "source": "unknown",
                        "unit": "r2.jsonl",
                        "code": "unavailable"
                    }
                ]),
            ),
            "invalid_defect",
        ),
        NegativeManifestCase::agreed(
            "undeclared-source-on-sidecar-defect",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    {
                        "kind": "defect",
                        "origin": "sidecar",
                        "source": "unknown",
                        "receipt_unit": "r1.jsonl",
                        "unit": "sub/2.json",
                        "code": "unavailable"
                    }
                ]),
            ),
            "invalid_sidecar_defect",
        ),
        // 2. Empty source fields (key, kind, location).
        NegativeManifestCase {
            name: "source-empty-key",
            input: manifest_json(
                json!([{"key": "", "kind": "receipts", "location": "repository"}]),
                json!([]),
                json!([]),
            ),
            rust_reason: "invalid_source",
            py_reason: "empty_sources",
            ts_reason: "invalid_source",
        },
        NegativeManifestCase {
            name: "source-empty-kind",
            input: manifest_json(
                json!([{"key": "repository", "kind": "", "location": "repository"}]),
                json!([]),
                json!([]),
            ),
            rust_reason: "invalid_source",
            py_reason: "empty_sources",
            ts_reason: "invalid_source",
        },
        NegativeManifestCase {
            name: "source-empty-location",
            input: manifest_json(
                json!([{"key": "repository", "kind": "receipts", "location": ""}]),
                json!([]),
                json!([]),
            ),
            rust_reason: "invalid_source",
            py_reason: "empty_sources",
            ts_reason: "invalid_source",
        },
        // 3. Orphan sidecar defects (unknown_sidecar_receipt) and empty receipt_unit.
        NegativeManifestCase::agreed(
            "orphan-sidecar-no-matching-receipt",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    {
                        "kind": "defect",
                        "origin": "sidecar",
                        "source": "repository",
                        "receipt_unit": "missing.jsonl",
                        "unit": "sub/2.json",
                        "code": "unavailable"
                    }
                ]),
            ),
            "unknown_sidecar_receipt",
        ),
        NegativeManifestCase::agreed(
            "orphan-sidecar-points-to-artifact",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1-cut.jsonl"}]),
                json!([
                    valid_artifact_entry("repository", "r1-cut.jsonl"),
                    {
                        "kind": "defect",
                        "origin": "sidecar",
                        "source": "repository",
                        "receipt_unit": "r1-cut.jsonl",
                        "unit": "sub/2.json",
                        "code": "unavailable"
                    }
                ]),
            ),
            "unknown_sidecar_receipt",
        ),
        NegativeManifestCase::agreed(
            "orphan-sidecar-points-to-inventory-defect",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "broken.jsonl"}]),
                json!([
                    {
                        "kind": "defect",
                        "origin": "inventory",
                        "source": "repository",
                        "unit": "broken.jsonl",
                        "code": "unavailable"
                    },
                    {
                        "kind": "defect",
                        "origin": "sidecar",
                        "source": "repository",
                        "receipt_unit": "broken.jsonl",
                        "unit": "sub/2.json",
                        "code": "unavailable"
                    }
                ]),
            ),
            "unknown_sidecar_receipt",
        ),
        NegativeManifestCase::agreed(
            "orphan-sidecar-wrong-source-for-receipt",
            manifest_json(
                json!([
                    {"key": "repository", "kind": "receipts", "location": "repository"},
                    {"key": "state", "kind": "receipts", "location": "state"}
                ]),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    {
                        "kind": "defect",
                        "origin": "sidecar",
                        "source": "state",
                        "receipt_unit": "r1.jsonl",
                        "unit": "sub/2.json",
                        "code": "unavailable"
                    }
                ]),
            ),
            "unknown_sidecar_receipt",
        ),
        NegativeManifestCase::agreed(
            "sidecar-empty-receipt-unit",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    {
                        "kind": "defect",
                        "origin": "sidecar",
                        "source": "repository",
                        "receipt_unit": "",
                        "unit": "sub/2.json",
                        "code": "unavailable"
                    }
                ]),
            ),
            "invalid_sidecar_defect",
        ),
        // 4. Malformed ManifestId (over / alg / hex) on receipt and artifact entries.
        NegativeManifestCase::agreed(
            "receipt-id-wrong-over",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([{
                    "kind": "receipt",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "r1.jsonl",
                    "id": {"over": "artifact-bytes/1", "alg": "sha256", "hex": VALID_RECEIPT_HEX}
                }]),
            ),
            "invalid_commitment",
        ),
        NegativeManifestCase::agreed(
            "receipt-id-wrong-alg",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([{
                    "kind": "receipt",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "r1.jsonl",
                    "id": {"over": "receipt-bytes/1", "alg": "sha512", "hex": VALID_RECEIPT_HEX}
                }]),
            ),
            "invalid_commitment",
        ),
        NegativeManifestCase::agreed(
            "receipt-id-uppercase-hex",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([{
                    "kind": "receipt",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "r1.jsonl",
                    "id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": VALID_RECEIPT_HEX.to_ascii_uppercase()}
                }]),
            ),
            "invalid_commitment",
        ),
        NegativeManifestCase::agreed(
            "receipt-id-short-hex",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([{
                    "kind": "receipt",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "r1.jsonl",
                    "id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": "0".repeat(63)}
                }]),
            ),
            "invalid_commitment",
        ),
        NegativeManifestCase::agreed(
            "receipt-id-long-hex",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([{
                    "kind": "receipt",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "r1.jsonl",
                    "id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": "0".repeat(65)}
                }]),
            ),
            "invalid_commitment",
        ),
        NegativeManifestCase::agreed(
            "receipt-id-non-hex",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([{
                    "kind": "receipt",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "r1.jsonl",
                    "id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": format!("{}g", "0".repeat(63))}
                }]),
            ),
            "invalid_commitment",
        ),
        NegativeManifestCase::agreed(
            "artifact-id-wrong-over",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "a1.jsonl"}]),
                json!([{
                    "kind": "artifact",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "a1.jsonl",
                    "copy": "incomplete",
                    "id": {"over": "receipt-bytes/1", "alg": "sha256", "hex": VALID_ARTIFACT_HEX}
                }]),
            ),
            "invalid_artifact",
        ),
        NegativeManifestCase::agreed(
            "artifact-id-wrong-alg",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "a1.jsonl"}]),
                json!([{
                    "kind": "artifact",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "a1.jsonl",
                    "copy": "segment",
                    "id": {"over": "artifact-bytes/1", "alg": "sha512", "hex": VALID_ARTIFACT_HEX}
                }]),
            ),
            "invalid_artifact",
        ),
        NegativeManifestCase::agreed(
            "artifact-id-uppercase-hex",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "a1.jsonl"}]),
                json!([{
                    "kind": "artifact",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "a1.jsonl",
                    "copy": "projected",
                    "id": {"over": "artifact-bytes/1", "alg": "sha256", "hex": VALID_ARTIFACT_HEX.to_ascii_uppercase()}
                }]),
            ),
            "invalid_artifact",
        ),
        NegativeManifestCase::agreed(
            "artifact-id-short-hex",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "a1.jsonl"}]),
                json!([{
                    "kind": "artifact",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "a1.jsonl",
                    "copy": "incomplete",
                    "id": {"over": "artifact-bytes/1", "alg": "sha256", "hex": "a".repeat(63)}
                }]),
            ),
            "invalid_artifact",
        ),
        NegativeManifestCase::agreed(
            "artifact-id-non-hex",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "a1.jsonl"}]),
                json!([{
                    "kind": "artifact",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "a1.jsonl",
                    "copy": "incomplete",
                    "id": {"over": "artifact-bytes/1", "alg": "sha256", "hex": format!("{}z", "a".repeat(63))}
                }]),
            ),
            "invalid_artifact",
        ),
        // 5. Absolute, traversal, or malformed paths on non-sidecar units.
        inventory_unit_path_case("inventory-unit-absolute-unix", "/etc/passwd"),
        inventory_unit_path_case(
            "inventory-unit-windows-drive-backslash",
            r"C:\secret\r1.jsonl",
        ),
        inventory_unit_path_case("inventory-unit-windows-drive-slash", "C:/secret/r1.jsonl"),
        inventory_unit_path_case("inventory-unit-parent-traversal", "../escape.jsonl"),
        inventory_unit_path_case("inventory-unit-mid-parent-traversal", "a/../b.jsonl"),
        inventory_unit_path_case("inventory-unit-bare-dotdot", ".."),
        inventory_unit_path_case("inventory-unit-bare-dot", "."),
        inventory_unit_path_case("inventory-unit-leading-dot", "./r1.jsonl"),
        inventory_unit_path_case("inventory-unit-mid-dot", "a/./b.jsonl"),
        inventory_unit_path_case("inventory-unit-double-slash", "a//b.jsonl"),
        inventory_unit_path_case("inventory-unit-trailing-slash", "dir/"),
        NegativeManifestCase {
            name: "inventory-unit-empty",
            input: manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": ""}]),
                json!([{
                    "kind": "defect",
                    "origin": "inventory",
                    "source": "repository",
                    "unit": "",
                    "code": "unavailable"
                }]),
            ),
            rust_reason: "invalid_inventory_unit",
            py_reason: "invalid_defect",
            ts_reason: "invalid_inventory_unit",
        },
        NegativeManifestCase::agreed(
            "entry-unit-absolute-unix",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    valid_receipt_entry("repository", "/etc/passwd")
                ]),
            ),
            "invalid_inventory_unit",
        ),
        NegativeManifestCase::agreed(
            "entry-unit-parent-traversal",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    valid_artifact_entry("repository", "../escape.jsonl")
                ]),
            ),
            "invalid_inventory_unit",
        ),
        NegativeManifestCase::agreed(
            "entry-unit-mid-dot",
            manifest_json(
                default_sources(),
                json!([{"source": "repository", "unit": "r1.jsonl"}]),
                json!([
                    valid_receipt_entry("repository", "r1.jsonl"),
                    {
                        "kind": "defect",
                        "origin": "inventory",
                        "source": "repository",
                        "unit": "a/./b.jsonl",
                        "code": "unavailable"
                    }
                ]),
            ),
            "invalid_inventory_unit",
        ),
        // 6. Absolute or traversal paths on sidecar receipt_unit.
        sidecar_receipt_unit_case("sidecar-receipt-unit-absolute-unix", "/etc/passwd"),
        sidecar_receipt_unit_case("sidecar-receipt-unit-parent-traversal", "../escape.jsonl"),
        sidecar_receipt_unit_case("sidecar-receipt-unit-windows-drive", r"C:\secret\r1.jsonl"),
        sidecar_receipt_unit_case("sidecar-receipt-unit-mid-dot", "a/./r1.jsonl"),
        sidecar_receipt_unit_case("sidecar-receipt-unit-double-slash", "a//r1.jsonl"),
        sidecar_receipt_unit_case("sidecar-receipt-unit-trailing-slash", "a/"),
        // 7. Missing sidecar_path_escapes checks (U+0001..U+001F, ., //, trailing /, /, ..).
        sidecar_path_case("sidecar-path-control-u0001", "sub/\u{0001}.json"),
        sidecar_path_case("sidecar-path-control-tab", "sub/\t.json"),
        sidecar_path_case("sidecar-path-control-lf", "sub/\n.json"),
        sidecar_path_case("sidecar-path-control-cr", "sub/\r.json"),
        sidecar_path_case("sidecar-path-control-u001f", "sub/\u{001f}.json"),
        sidecar_path_case("sidecar-path-bare-dot", "."),
        sidecar_path_case("sidecar-path-leading-dot", "./payload.json"),
        sidecar_path_case("sidecar-path-mid-dot", "a/./payload.json"),
        sidecar_path_case("sidecar-path-trailing-dot", "a/."),
        sidecar_path_case("sidecar-path-double-slash", "a//b.json"),
        sidecar_path_case("sidecar-path-trailing-slash", "a/b/"),
        sidecar_path_case("sidecar-path-absolute-unix", "/etc/passwd"),
        sidecar_path_case("sidecar-path-mid-parent-traversal", "a/../b.json"),
    ]
}

struct TempCorpusDir {
    path: PathBuf,
}

impl TempCorpusDir {
    fn new(tag: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "parley-vous-identity-{tag}-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp corpus dir");
        Self { path }
    }
}

impl Drop for TempCorpusDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run_oracle_manifests(program: &str, args: &[&str], corpus_dir: &Path) -> Option<Vec<Value>> {
    let output = match Command::new(program)
        .args(args)
        .arg("manifests")
        .arg("--corpus")
        .arg(corpus_dir)
        .output()
    {
        Ok(out) => out,
        Err(err) if err.kind() == ErrorKind::NotFound => return None,
        Err(err) => panic!("failed to spawn {program}: {err}"),
    };
    assert!(
        output.status.success(),
        "{program} {args:?} failed ({}):\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("oracle stdout utf-8");
    let rows = stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str::<Value>(line).expect("oracle json line"))
        .collect();
    Some(rows)
}

#[test]
fn build_manifest_refuses_undeclared_source_keys() {
    let cases = negative_manifest_corpus()
        .into_iter()
        .filter(|c| c.name.starts_with("undeclared-source-"))
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), 5);
    for case in cases {
        let input = parse_manifest_input(&case.input);
        let refusal = build_manifest(&input).expect_err(&format!(
            "{}: expected refusal, got built manifest",
            case.name
        ));
        assert_eq!(
            refusal.as_reason_str(),
            case.rust_reason,
            "{}: refusal reason",
            case.name
        );
    }
}

#[test]
fn build_manifest_refuses_empty_source_fields() {
    let cases = negative_manifest_corpus()
        .into_iter()
        .filter(|c| c.name.starts_with("source-empty-"))
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), 3);
    for case in cases {
        let input = parse_manifest_input(&case.input);
        let refusal = build_manifest(&input).expect_err(&format!(
            "{}: expected refusal, got built manifest",
            case.name
        ));
        assert_eq!(
            refusal.as_reason_str(),
            case.rust_reason,
            "{}: refusal reason",
            case.name
        );
    }
}

#[test]
fn build_manifest_refuses_orphan_sidecar_defects() {
    let cases = negative_manifest_corpus()
        .into_iter()
        .filter(|c| c.name.starts_with("orphan-sidecar-") || c.name == "sidecar-empty-receipt-unit")
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), 5);
    for case in cases {
        let input = parse_manifest_input(&case.input);
        let refusal = build_manifest(&input).expect_err(&format!(
            "{}: expected refusal, got built manifest",
            case.name
        ));
        assert_eq!(
            refusal.as_reason_str(),
            case.rust_reason,
            "{}: refusal reason",
            case.name
        );
    }
}

#[test]
fn build_manifest_refuses_malformed_manifest_ids() {
    let cases = negative_manifest_corpus()
        .into_iter()
        .filter(|c| c.name.starts_with("receipt-id-") || c.name.starts_with("artifact-id-"))
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), 11);
    for case in cases {
        let input = parse_manifest_input(&case.input);
        let refusal = build_manifest(&input).expect_err(&format!(
            "{}: expected refusal, got built manifest",
            case.name
        ));
        assert_eq!(
            refusal.as_reason_str(),
            case.rust_reason,
            "{}: refusal reason",
            case.name
        );
    }
}

#[test]
fn build_manifest_refuses_non_relative_inventory_units_and_receipt_units() {
    let cases = negative_manifest_corpus()
        .into_iter()
        .filter(|c| {
            c.name.starts_with("inventory-unit-")
                || c.name.starts_with("entry-unit-")
                || c.name.starts_with("sidecar-receipt-unit-")
        })
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), 21);
    for case in cases {
        let input = parse_manifest_input(&case.input);
        let refusal = build_manifest(&input).expect_err(&format!(
            "{}: expected refusal, got built manifest",
            case.name
        ));
        assert_eq!(
            refusal.as_reason_str(),
            case.rust_reason,
            "{}: refusal reason",
            case.name
        );
    }
}

#[test]
fn build_manifest_refuses_all_control_chars_and_dot_or_empty_segments_in_sidecar_paths() {
    // Spec §4.7 parley-vous-relative-path forbids every U+0000..=U+001F control char.
    for byte in 0x00_u8..=0x1f_u8 {
        let ch = char::from(byte);
        let path = format!("sub/a{ch}b.json");
        let input = parse_manifest_input(&sidecar_path_case("ctrl", &path).input);
        assert_eq!(
            build_manifest(&input),
            Err(ManifestRefusal::SidecarPathEscapes),
            "control char U+{byte:04X} must be refused"
        );
    }

    // Spec §4.7 `parley-vous-relative-path` segment and absolute-path refusals.
    for bad_path in [
        ".",
        "./payload.json",
        "a/./payload.json",
        "a/.",
        "..",
        "../payload.json",
        "a/../payload.json",
        "a/..",
        "a//b.json",
        "a/b/",
        "/etc/passwd",
    ] {
        let input = parse_manifest_input(&sidecar_path_case("bad", bad_path).input);
        assert_eq!(
            build_manifest(&input),
            Err(ManifestRefusal::SidecarPathEscapes),
            "sidecar path {bad_path:?} must be refused"
        );
    }
}

const POSITIVE_SIDECAR_PATHS: [(&str, &str); 10] = [
    ("sidecar-backslash-dot", r"a\.\b.json"),
    ("sidecar-backslash-plain", r"a\b.json"),
    ("sidecar-colon-posix", "a:b.json"),
    ("sidecar-windows-drive-rel", "C:rel.json"),
    ("sidecar-windows-drive-bs", r"C:\abs.json"),
    ("sidecar-windows-drive-slash", "C:/abs.json"),
    ("sidecar-leading-backslash", r"\abs.json"),
    ("sidecar-backslash-dotdot-lead", r"..\escape.json"),
    ("sidecar-backslash-dotdot-mid", r"a\..\b.json"),
    ("sidecar-backslash-dotdot-tail", r"a\.."),
];

#[test]
fn positive_backslash_dot_sidecar_agrees_across_rust_python_and_typescript_oracles() {
    let cases = POSITIVE_SIDECAR_PATHS;

    let temp = TempCorpusDir::new("pos-backslash-sidecar");
    let mut jsonl = String::new();
    let mut inputs = Vec::with_capacity(cases.len());
    for (name, path) in cases {
        let input_json = manifest_json(
            default_sources(),
            json!([{"source": "repository", "unit": "r1.jsonl"}]),
            json!([
                valid_receipt_entry("repository", "r1.jsonl"),
                {
                    "kind": "defect",
                    "origin": "sidecar",
                    "source": "repository",
                    "receipt_unit": "r1.jsonl",
                    "unit": path,
                    "code": "unavailable"
                }
            ]),
        );
        let row = json!({
            "name": name,
            "cases": ["OG-25"],
            "about": name,
            "because": "spec §4.7 splits logical relative paths only at '/' and permits backslashes",
            "input": input_json,
            "expected": {
                "built": true
            }
        });
        jsonl.push_str(&serde_json::to_string(&row).expect("serialize vector row"));
        jsonl.push('\n');
        inputs.push((name, input_json));
    }
    fs::write(temp.path.join("manifest-vectors.jsonl"), &jsonl)
        .expect("write temp manifest-vectors.jsonl");

    let rust_built = inputs
        .iter()
        .map(|(name, input_json)| {
            let input = parse_manifest_input(input_json);
            let built = build_manifest(&input)
                .unwrap_or_else(|r| panic!("rust: {name}: expected built, got {r:?}"));
            (*name, built)
        })
        .collect::<Vec<_>>();

    let py_oracle = corpus_dir().join("oracles/oracle.py");
    let py_oracle_str = py_oracle.to_str().expect("py oracle utf-8 path");
    let py_rows = run_oracle_manifests("python3", &[py_oracle_str], &temp.path)
        .expect("python3 must be available to cross-check oracle.py");
    assert_eq!(py_rows.len(), rust_built.len(), "oracle.py row count");
    for ((name, built), row) in rust_built.iter().zip(&py_rows) {
        assert_eq!(row["name"].as_str(), Some(*name), "oracle.py name");
        assert_eq!(row["built"].as_bool(), Some(true), "oracle.py: {name}");
        assert_eq!(
            row["manifest_bytes"].as_str(),
            Some(built.bytes.as_str()),
            "oracle.py: {name}: manifest_bytes"
        );
        assert_eq!(
            row["evidence_set_1_hex"].as_str(),
            Some(built.evidence_set_1_hex.as_str()),
            "oracle.py: {name}: evidence_set_1_hex"
        );
    }

    let ts_oracle = corpus_dir().join("oracles/oracle.ts");
    let ts_oracle_str = ts_oracle.to_str().expect("ts oracle utf-8 path");
    match run_oracle_manifests("bun", &["run", ts_oracle_str], &temp.path) {
        Some(ts_rows) => {
            assert_eq!(ts_rows.len(), rust_built.len(), "oracle.ts row count");
            for ((name, built), row) in rust_built.iter().zip(&ts_rows) {
                assert_eq!(row["name"].as_str(), Some(*name), "oracle.ts name");
                assert_eq!(row["built"].as_bool(), Some(true), "oracle.ts: {name}");
                assert_eq!(
                    row["manifest_bytes"].as_str(),
                    Some(built.bytes.as_str()),
                    "oracle.ts: {name}: manifest_bytes"
                );
                assert_eq!(
                    row["evidence_set_1_hex"].as_str(),
                    Some(built.evidence_set_1_hex.as_str()),
                    "oracle.ts: {name}: evidence_set_1_hex"
                );
            }
        }
        None => {
            assert!(
                std::env::var_os("PARLEY_VOUS_REQUIRE_TS_ORACLE").is_none(),
                "PARLEY_VOUS_REQUIRE_TS_ORACLE is set, but `bun` was not found on PATH"
            );
        }
    }
}

#[test]
fn build_manifest_accepts_dot_prefixed_relative_names_and_valid_sidecars() {
    let input = parse_manifest_input(&manifest_json(
        default_sources(),
        json!([{"source": "repository", "unit": "sub/.hidden-..run.jsonl"}]),
        json!([
            valid_receipt_entry("repository", "sub/.hidden-..run.jsonl"),
            {
                "kind": "defect",
                "origin": "sidecar",
                "source": "repository",
                "receipt_unit": "sub/.hidden-..run.jsonl",
                "unit": "sub/.hidden/..payload.json",
                "code": "unavailable"
            }
        ]),
    ));
    let built = build_manifest(&input).expect("dot-prefixed non-traversal names must be accepted");
    assert!(built.bytes.contains("sub/.hidden/..payload.json"));
}

#[test]
fn negative_manifest_corpus_agrees_across_rust_python_and_typescript_oracles() {
    let cases = negative_manifest_corpus();
    assert_eq!(cases.len(), 58, "expected all 58 negative manifest cases");

    let temp = TempCorpusDir::new("neg-corpus");
    let mut jsonl = String::new();
    for case in &cases {
        let row = json!({
            "name": case.name,
            "cases": ["OG-25"],
            "about": case.name,
            "because": "spec §2.5 negative manifest refusal parity",
            "input": case.input,
            "expected": {
                "built": false,
                "reason": case.rust_reason
            }
        });
        jsonl.push_str(&serde_json::to_string(&row).expect("serialize vector row"));
        jsonl.push('\n');
    }
    fs::write(temp.path.join("manifest-vectors.jsonl"), &jsonl)
        .expect("write temp manifest-vectors.jsonl");

    // 1. Rust reference encoder.
    for case in &cases {
        let input = parse_manifest_input(&case.input);
        let refusal =
            build_manifest(&input).expect_err(&format!("rust: {}: expected refusal", case.name));
        assert_eq!(
            refusal.as_reason_str(),
            case.rust_reason,
            "rust: {}: refusal reason",
            case.name
        );
    }

    // 2. Python clean-room oracle (always required; python3 is present locally and in CI).
    let py_oracle = corpus_dir().join("oracles/oracle.py");
    let py_oracle_str = py_oracle.to_str().expect("py oracle utf-8 path");
    let py_rows = run_oracle_manifests("python3", &[py_oracle_str], &temp.path)
        .expect("python3 must be available to cross-check oracle.py");
    assert_eq!(py_rows.len(), cases.len(), "oracle.py row count");
    for (case, row) in cases.iter().zip(&py_rows) {
        assert_eq!(row["name"].as_str(), Some(case.name), "oracle.py name");
        assert_eq!(
            row["built"].as_bool(),
            Some(false),
            "oracle.py: {}: expected built=false, got {row}",
            case.name
        );
        assert_eq!(
            row["reason"].as_str(),
            Some(case.py_reason),
            "oracle.py: {}: reason",
            case.name
        );
    }

    // 3. TypeScript oracle (verified whenever bun is available, or required when
    //    PARLEY_VOUS_REQUIRE_TS_ORACLE=1 is set).
    let ts_oracle = corpus_dir().join("oracles/oracle.ts");
    let ts_oracle_str = ts_oracle.to_str().expect("ts oracle utf-8 path");
    match run_oracle_manifests("bun", &["run", ts_oracle_str], &temp.path) {
        Some(ts_rows) => {
            assert_eq!(ts_rows.len(), cases.len(), "oracle.ts row count");
            for (case, row) in cases.iter().zip(&ts_rows) {
                assert_eq!(row["name"].as_str(), Some(case.name), "oracle.ts name");
                assert_eq!(
                    row["built"].as_bool(),
                    Some(false),
                    "oracle.ts: {}: expected built=false, got {row}",
                    case.name
                );
                assert_eq!(
                    row["reason"].as_str(),
                    Some(case.ts_reason),
                    "oracle.ts: {}: reason",
                    case.name
                );
            }
        }
        None => {
            assert!(
                std::env::var_os("PARLEY_VOUS_REQUIRE_TS_ORACLE").is_none(),
                "PARLEY_VOUS_REQUIRE_TS_ORACLE is set, but `bun` was not found on PATH"
            );
        }
    }
}

//! Integration tests for evidence manifest construction over admitted sources (OG-31, OG-60;
//! RFC 0001 C2, C9; contracts Table 2, Table 8, Table 9; flyingrobots/parley-vous#583).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "integration test asserts fixture values directly"
)]

use std::fs;
use std::path::Path;

use parley_vous_core::identity::{
    Framing, FramingLimits, ManifestDefectCode, ManifestEntry, ManifestId, ManifestInput,
    ManifestInventory, ManifestInventoryUnit, ManifestRefusal, ManifestSource, ManifestStable,
    ManifestUnit, frame_receipt,
};
use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::messages::{LensEvidenceIdentity, LensEvidenceStable};
use parley_vous_core::port::{Access, Filesystem, MonotonicNanos, UnixMillis, UnixNanos};
use parley_vous_core::read::{
    AskerRequest, AuthoritySelection, BudgetRequest, HostAuthorityState, HostPolicyConfig,
    IdentityMode, LoadOptions, LocateOptions, QueryOptions, QueryOutcome, QueryRequest,
    SourceSelection, WindowRequest, build_evidence, build_load_evidence, fix_sources,
    load_receipts_authorized, query_receipts_authorized,
};

const CWD: &str = "/work";
const REPO_RECEIPTS: &str = "/work/.parley-vous/receipts";
const BUILDABLE_MANIFEST_HEX: &str =
    "98497ab56230dd38f0fda36f20dfc253e0725e4bd2f71dfbf7e54f7306014837";
const BUILDABLE_RECEIPT_HEX: &str =
    "09cc1e5fbf2e171b7ebc1de8eb76437b6e956c7d492f39ac8167d2c6fe83e360";
const UNBUILDABLE_RECEIPT_HEX: &str =
    "cf433562f6ade22097c911acd7b48051cab0e6e6e86d463da7234781f1ff7a7d";

fn og_path(rel: &str) -> std::path::PathBuf {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/og")).join(rel)
}

fn read_fixture(rel: &str) -> Vec<u8> {
    fs::read(og_path(rel)).unwrap_or_else(|e| panic!("failed to read fixture {rel}: {e}"))
}

fn store_with_receipt(bytes: &[u8]) -> (MemoryFilesystem, MemoryEnvironment) {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all(REPO_RECEIPTS, Access::Default)
        .expect("create receipts");
    fs.create_new(
        &format!("{REPO_RECEIPTS}/run-a.jsonl"),
        bytes,
        Access::Default,
    )
    .expect("write run-a.jsonl");
    let mut env = MemoryEnvironment::new(CWD);
    env.set_var("XDG_STATE_HOME", "/state");
    (fs, env)
}

fn local_user_host(sources: Vec<String>) -> HostAuthorityState {
    HostAuthorityState::Established(HostPolicyConfig {
        sources,
        allow_env_vars: Vec::new(),
        allow_builtin_discovery: false,
    })
}

fn query_request(records: i64) -> QueryRequest {
    QueryRequest {
        asker: Some(AskerRequest {
            tool: Some(String::from("test-asker")),
            cwd: Some(String::from(CWD)),
            task: None,
            ..AskerRequest::default()
        }),
        view: Some(String::from("what-ran")),
        window: Some(WindowRequest {
            from: Some(serde_json::json!(0)),
            to: Some(serde_json::json!(10_000)),
            ..WindowRequest::default()
        }),
        budget: Some(BudgetRequest {
            records: Some(serde_json::json!(records)),
            bytes: None,
            ms: None,
        }),
        fold: None,
        note: None,
    }
}

#[test]
fn og60_buildable_store_matches_independent_vector_under_disclosing_policy() {
    let bytes = read_fixture("OG-60/stores/buildable/run-a.jsonl");
    assert_eq!(
        frame_receipt(&bytes, &FramingLimits::unbounded()),
        Framing::Framed {
            receipt_bytes_1: String::from(BUILDABLE_RECEIPT_HEX),
        }
    );

    let (mut fs, env) = store_with_receipt(&bytes);
    let mut clock = MemoryClock::new(UnixMillis::new(2000), MonotonicNanos::new(0));
    let mut rng = MemoryRandomness::from_seed(42);
    let mut streams = MemoryStreams::new();
    let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
    let selection = AuthoritySelection::local_user();
    let sources = SourceSelection::none();

    let outcome = query_receipts_authorized(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &query_request(100),
        &QueryOptions::default(),
        &selection,
        &host,
        &sources,
    )
    .expect("authorized")
    .expect("query succeeds");

    let QueryOutcome::Answered(answer) = outcome else {
        panic!("expected answered query, got {outcome:?}");
    };
    let ev = &answer.digest.evidence;
    assert_eq!(ev.identity, LensEvidenceIdentity::Identified);
    assert_eq!(ev.stable, LensEvidenceStable::Unknown);
    let id = ev.id.as_ref().expect("evidence.id present when identified");
    assert_eq!(id.over, "evidence-set/1");
    assert_eq!(id.alg, "sha256");
    assert_eq!(id.hex, BUILDABLE_MANIFEST_HEX);

    // Sources carry logical keys only — never paths or host names.
    assert_eq!(ev.sources.len(), 1);
    assert_eq!(ev.sources[0].key, "repository");
    assert_eq!(ev.sources[0].kind, "receipts");
    assert_eq!(ev.sources[0].location, "repository");
    assert!(!ev.sources[0].key.contains('/'));
    assert!(!ev.sources[0].location.contains('/'));
}

#[test]
fn og60_unbuildable_store_missing_sidecar_path_is_unidentified_and_keeps_receipt_identity() {
    let bytes = read_fixture("OG-60/stores/unbuildable/run-a.jsonl");
    // The receipt itself still carries its own receipt-bytes/1 identity.
    assert_eq!(
        frame_receipt(&bytes, &FramingLimits::unbounded()),
        Framing::Framed {
            receipt_bytes_1: String::from(UNBUILDABLE_RECEIPT_HEX),
        }
    );

    let (mut fs, env) = store_with_receipt(&bytes);
    let mut clock = MemoryClock::new(UnixMillis::new(2000), MonotonicNanos::new(0));
    let mut rng = MemoryRandomness::from_seed(7);
    let mut streams = MemoryStreams::new();
    let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
    let selection = AuthoritySelection::local_user();
    let sources = SourceSelection::none();

    let outcome = query_receipts_authorized(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &query_request(100),
        &QueryOptions::default(),
        &selection,
        &host,
        &sources,
    )
    .expect("authorized")
    .expect("query succeeds");

    let QueryOutcome::Answered(answer) = outcome else {
        panic!("expected answered query, got {outcome:?}");
    };
    let ev = &answer.digest.evidence;
    assert_eq!(ev.identity, LensEvidenceIdentity::Unidentified);
    assert!(ev.id.is_none());

    // Direct load evidence confirms the exact refusal code.
    let admitted = fix_sources(&env, &selection, &host, &sources).expect("admitted");
    let load = load_receipts_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(String::from(CWD)),
                history: Vec::new(),
            },
            sidecars: true,
            validate: true,
        },
    )
    .expect("authorized")
    .expect("load succeeds");
    let ev_outcome = build_load_evidence(&load, &admitted, IdentityMode::Disclose, None);
    assert_eq!(
        ev_outcome.manifest,
        Err(ManifestRefusal::SidecarPathMissing)
    );
    assert_eq!(
        ev_outcome.evidence.identity,
        LensEvidenceIdentity::Unidentified
    );
    assert!(ev_outcome.evidence.id.is_none());
}

#[test]
fn og60_withholding_mode_always_reports_withheld_without_id() {
    let buildable = read_fixture("OG-60/stores/buildable/run-a.jsonl");
    let unbuildable = read_fixture("OG-60/stores/unbuildable/run-a.jsonl");
    for bytes in [buildable, unbuildable] {
        let (fs, env) = store_with_receipt(&bytes);
        let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
        let selection = AuthoritySelection::local_user();
        let sources = SourceSelection::none();
        let admitted = fix_sources(&env, &selection, &host, &sources).expect("admitted");
        let load = load_receipts_authorized(
            &fs,
            &env,
            &selection,
            &host,
            &sources,
            &LoadOptions {
                locate: LocateOptions {
                    cwd: Some(String::from(CWD)),
                    history: Vec::new(),
                },
                sidecars: true,
                validate: true,
            },
        )
        .expect("authorized")
        .expect("load succeeds");
        let outcome = build_load_evidence(&load, &admitted, IdentityMode::Withhold, None);
        assert_eq!(outcome.evidence.identity, LensEvidenceIdentity::Withheld);
        assert!(outcome.evidence.id.is_none());
    }
}

#[test]
fn og60_sidecar_empty_non_string_and_escaping_paths_build_no_manifest() {
    let cases = [
        (
            r#"{"_schema":{"id":"parley-vous.sidecar","version":"0.2.0"},"bytes":10,"event":"sidecar","path":"","run":"run-a","seq":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000","source":99,"t":1005}"#,
            ManifestRefusal::SidecarPathEmpty,
        ),
        (
            r#"{"_schema":{"id":"parley-vous.sidecar","version":"0.2.0"},"bytes":10,"event":"sidecar","path":123,"run":"run-a","seq":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000","source":99,"t":1005}"#,
            ManifestRefusal::SidecarPathNotString,
        ),
        (
            r#"{"_schema":{"id":"parley-vous.sidecar","version":"0.2.0"},"bytes":10,"event":"sidecar","path":"../secret","run":"run-a","seq":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000","source":99,"t":1005}"#,
            ManifestRefusal::SidecarPathEscapes,
        ),
    ];

    for (sidecar_line, expected_refusal) in cases {
        let receipt = format!(
            "{{\"_schema\":{{\"id\":\"parley-vous.receipt.head\",\"version\":\"0.3.0\"}},\"argv\":[\"demo\"],\"event\":\"receipt.head\",\"run\":\"run-a\",\"seq\":0,\"t\":1000,\"tool\":\"demo\",\"v\":\"1.0.0\"}}\n{sidecar_line}\n{{\"_schema\":{{\"id\":\"parley-vous.end\",\"version\":\"0.3.0\"}},\"event\":\"end\",\"run\":\"run-a\",\"seq\":2,\"status\":0,\"t\":1010}}\n"
        );
        // Receipt itself stays framed and identified under receipt-bytes/1.
        assert!(matches!(
            frame_receipt(receipt.as_bytes(), &FramingLimits::unbounded()),
            Framing::Framed { .. }
        ));

        let (fs, env) = store_with_receipt(receipt.as_bytes());
        let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
        let selection = AuthoritySelection::local_user();
        let sources = SourceSelection::none();
        let admitted = fix_sources(&env, &selection, &host, &sources).expect("admitted");
        let load = load_receipts_authorized(
            &fs,
            &env,
            &selection,
            &host,
            &sources,
            &LoadOptions {
                locate: LocateOptions {
                    cwd: Some(String::from(CWD)),
                    history: Vec::new(),
                },
                sidecars: true,
                validate: true,
            },
        )
        .expect("authorized")
        .expect("load succeeds");

        let outcome = build_load_evidence(&load, &admitted, IdentityMode::Disclose, None);
        assert_eq!(
            outcome.manifest,
            Err(expected_refusal),
            "sidecar line: {sidecar_line}"
        );
        assert_eq!(
            outcome.evidence.identity,
            LensEvidenceIdentity::Unidentified
        );
        assert!(outcome.evidence.id.is_none());
    }
}

#[test]
fn og31_same_evidence_under_changed_budget_shares_evidence_id() {
    let bytes = read_fixture("OG-60/stores/buildable/run-a.jsonl");
    let mut ids = Vec::new();
    for budget_records in [100, 1] {
        let (mut fs, env) = store_with_receipt(&bytes);
        let mut clock = MemoryClock::new(UnixMillis::new(2000), MonotonicNanos::new(0));
        let mut rng = MemoryRandomness::from_seed(99);
        let mut streams = MemoryStreams::new();
        let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
        let selection = AuthoritySelection::local_user();
        let sources = SourceSelection::none();

        let outcome = query_receipts_authorized(
            &mut fs,
            &env,
            &mut clock,
            &mut rng,
            &mut streams,
            &query_request(budget_records),
            &QueryOptions::default(),
            &selection,
            &host,
            &sources,
        )
        .expect("authorized")
        .expect("query succeeds");

        let QueryOutcome::Answered(answer) = outcome else {
            panic!("expected answered query, got {outcome:?}");
        };
        assert_eq!(answer.digest.budget.records, budget_records);
        assert_eq!(
            answer.digest.evidence.identity,
            LensEvidenceIdentity::Identified
        );
        ids.push(
            answer
                .digest
                .evidence
                .id
                .as_ref()
                .expect("evidence.id")
                .hex
                .clone(),
        );
    }
    assert_eq!(ids[0], BUILDABLE_MANIFEST_HEX);
    assert_eq!(ids[1], BUILDABLE_MANIFEST_HEX);
    assert_eq!(ids[0], ids[1]);
}

#[test]
fn og60_unattempted_unit_and_non_utf8_unit_build_no_manifest() {
    let source = ManifestSource {
        key: String::from("repository"),
        kind: String::from("receipts"),
        location: String::from("repository"),
    };

    // Unattempted inventory unit.
    let unopened = ManifestInput {
        sources: vec![source.clone()],
        inventory: ManifestInventory::Established,
        stable: ManifestStable::Unknown,
        inventory_units: vec![
            ManifestInventoryUnit {
                source: String::from("repository"),
                unit: ManifestUnit::Utf8(String::from("run-a.jsonl")),
            },
            ManifestInventoryUnit {
                source: String::from("repository"),
                unit: ManifestUnit::Utf8(String::from("run-b.jsonl")),
            },
        ],
        entries: vec![ManifestEntry::Receipt {
            source: String::from("repository"),
            receipt_unit: None,
            unit: ManifestUnit::Utf8(String::from("run-a.jsonl")),
            id: ManifestId {
                over: String::from("receipt-bytes/1"),
                alg: String::from("sha256"),
                hex: String::from(BUILDABLE_RECEIPT_HEX),
            },
        }],
    };
    let out = build_evidence(&unopened, IdentityMode::Disclose);
    assert_eq!(out.manifest, Err(ManifestRefusal::InventoryUnitUnopened));
    assert_eq!(out.evidence.identity, LensEvidenceIdentity::Unidentified);
    assert!(out.evidence.id.is_none());

    // Non-UTF-8 unit name.
    let non_utf8 = ManifestInput {
        sources: vec![source],
        inventory: ManifestInventory::Established,
        stable: ManifestStable::Unknown,
        inventory_units: vec![ManifestInventoryUnit {
            source: String::from("repository"),
            unit: ManifestUnit::RawBytes(vec![0xff, 0xfe]),
        }],
        entries: vec![ManifestEntry::Defect {
            source: String::from("repository"),
            origin_is_sidecar: false,
            receipt_unit: None,
            unit: ManifestUnit::RawBytes(vec![0xff, 0xfe]),
            code: ManifestDefectCode::Unavailable,
        }],
    };
    let out = build_evidence(&non_utf8, IdentityMode::Disclose);
    assert_eq!(out.manifest, Err(ManifestRefusal::UnitNotUtf8));
    assert_eq!(out.evidence.identity, LensEvidenceIdentity::Unidentified);
    assert!(out.evidence.id.is_none());
}

#[test]
fn incomplete_receipt_with_missing_sidecar_stays_identified_as_artifact_without_orphan_defect() {
    // An incomplete receipt (missing `end`) is recorded as `ManifestEntry::Artifact`, not
    // `ManifestEntry::Receipt`. `collect_sidecar_defects` must not emit a sidecar defect for
    // that artifact or `build_manifest` would fail with `UnknownSidecarReceipt` and degrade
    // the entire store to `Unidentified`.
    let incomplete_receipt = concat!(
        r#"{"_schema":{"id":"parley-vous.receipt.head","version":"0.3.0"},"argv":["demo"],"event":"receipt.head","run":"run-inc","seq":0,"t":1000,"tool":"demo","v":"1.0.0"}"#,
        "\n",
        r#"{"_schema":{"id":"parley-vous.sidecar","version":"0.2.0"},"bytes":10,"event":"sidecar","path":"sub/2.json","run":"run-inc","seq":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000","source":99,"t":1005}"#,
        "\n",
    );
    let (fs, env) = store_with_receipt(incomplete_receipt.as_bytes());
    let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
    let selection = AuthoritySelection::local_user();
    let sources = SourceSelection::none();
    let admitted = fix_sources(&env, &selection, &host, &sources).expect("admitted");
    let load = load_receipts_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(String::from(CWD)),
                history: Vec::new(),
            },
            sidecars: true,
            validate: true,
        },
    )
    .expect("authorized")
    .expect("load succeeds");

    let outcome = build_load_evidence(&load, &admitted, IdentityMode::Disclose, None);
    assert!(
        outcome.manifest.is_ok(),
        "incomplete receipt with missing sidecar must still build a manifest, got {:?}",
        outcome.manifest
    );
    assert_eq!(outcome.evidence.identity, LensEvidenceIdentity::Identified);
    assert!(outcome.evidence.id.is_some());
}

#[test]
fn valid_posix_colon_sidecar_path_stays_identified_end_to_end() {
    // Spec §4.7 allows colons/backslashes in relative paths; `build_load_evidence` must agree
    // with `read/bundle.rs` and the conformance oracles instead of refusing with SidecarPathEscapes.
    let receipt = concat!(
        r#"{"_schema":{"id":"parley-vous.receipt.head","version":"0.3.0"},"argv":["demo"],"event":"receipt.head","run":"run-c","seq":0,"t":1000,"tool":"demo","v":"1.0.0"}"#,
        "\n",
        r#"{"_schema":{"id":"parley-vous.sidecar","version":"0.2.0"},"bytes":10,"event":"sidecar","path":"a:1.json","run":"run-c","seq":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000","source":99,"t":1005}"#,
        "\n",
        r#"{"_schema":{"id":"parley-vous.end","version":"0.3.0"},"event":"end","run":"run-c","seq":2,"status":0,"t":1010}"#,
        "\n",
    );
    let (fs, env) = store_with_receipt(receipt.as_bytes());
    let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
    let selection = AuthoritySelection::local_user();
    let sources = SourceSelection::none();
    let admitted = fix_sources(&env, &selection, &host, &sources).expect("admitted");
    let load = load_receipts_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(String::from(CWD)),
                history: Vec::new(),
            },
            sidecars: true,
            validate: true,
        },
    )
    .expect("authorized")
    .expect("load succeeds");

    let outcome = build_load_evidence(&load, &admitted, IdentityMode::Disclose, None);
    assert!(
        outcome.manifest.is_ok(),
        "valid §4.7 sidecar path a:1.json must build a manifest, got {:?}",
        outcome.manifest
    );
    assert_eq!(outcome.evidence.identity, LensEvidenceIdentity::Identified);
}

#[test]
fn earlier_incomplete_receipt_does_not_mask_complete_receipt_escaping_sidecar() {
    // An earlier-read incomplete receipt (`Artifact`) and a later-read complete framed receipt
    // (`Receipt`) sharing the same `(run, seq)` sidecar must never mask the framed receipt's
    // escaping sidecar refusal (spec §2.5).
    let head = r#"{"_schema":{"id":"parley-vous.receipt.head","version":"0.3.0"},"argv":["demo"],"event":"receipt.head","run":"run-dup","seq":0,"t":1000,"tool":"demo","v":"1.0.0"}"#;
    let sidecar = r#"{"_schema":{"id":"parley-vous.sidecar","version":"0.2.0"},"bytes":10,"event":"sidecar","path":"../escape.json","run":"run-dup","seq":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000","source":99,"t":1005}"#;
    let end = r#"{"_schema":{"id":"parley-vous.end","version":"0.3.0"},"event":"end","run":"run-dup","seq":2,"status":0,"t":1010}"#;

    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all(REPO_RECEIPTS, Access::Default)
        .expect("create receipts");
    fs.create_new(
        &format!("{REPO_RECEIPTS}/aaa-incomplete.jsonl"),
        format!("{head}\n{sidecar}\n").as_bytes(),
        Access::Default,
    )
    .expect("write incomplete receipt");
    fs.create_new(
        &format!("{REPO_RECEIPTS}/zzz-complete.jsonl"),
        format!("{head}\n{sidecar}\n{end}\n").as_bytes(),
        Access::Default,
    )
    .expect("write complete receipt");
    let mut env = MemoryEnvironment::new(CWD);
    env.set_var("XDG_STATE_HOME", "/state");

    let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
    let selection = AuthoritySelection::local_user();
    let sources = SourceSelection::none();
    let admitted = fix_sources(&env, &selection, &host, &sources).expect("admitted");
    let load = load_receipts_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(String::from(CWD)),
                history: Vec::new(),
            },
            sidecars: true,
            validate: true,
        },
    )
    .expect("authorized")
    .expect("load succeeds");

    let outcome = build_load_evidence(&load, &admitted, IdentityMode::Disclose, None);
    assert_eq!(outcome.manifest, Err(ManifestRefusal::SidecarPathEscapes));
    assert_eq!(
        outcome.evidence.identity,
        LensEvidenceIdentity::Unidentified
    );
    assert!(outcome.evidence.id.is_none());
}

#[test]
fn earlier_incomplete_receipt_does_not_mask_complete_receipt_missing_sidecar_defect() {
    // When an earlier-read incomplete receipt (`Artifact`) and a later-read complete framed
    // receipt (`Receipt`) share a missing sidecar, the framed receipt's sidecar defect must still
    // enter the canonical manifest attributed to `zzz-complete.jsonl`.
    let head = r#"{"_schema":{"id":"parley-vous.receipt.head","version":"0.3.0"},"argv":["demo"],"event":"receipt.head","run":"run-dup","seq":0,"t":1000,"tool":"demo","v":"1.0.0"}"#;
    let sidecar = r#"{"_schema":{"id":"parley-vous.sidecar","version":"0.2.0"},"bytes":10,"event":"sidecar","path":"sub/2.json","run":"run-dup","seq":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000","source":99,"t":1005}"#;
    let end = r#"{"_schema":{"id":"parley-vous.end","version":"0.3.0"},"event":"end","run":"run-dup","seq":2,"status":0,"t":1010}"#;

    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all(REPO_RECEIPTS, Access::Default)
        .expect("create receipts");
    fs.create_new(
        &format!("{REPO_RECEIPTS}/aaa-incomplete.jsonl"),
        format!("{head}\n{sidecar}\n").as_bytes(),
        Access::Default,
    )
    .expect("write incomplete receipt");
    fs.create_new(
        &format!("{REPO_RECEIPTS}/zzz-complete.jsonl"),
        format!("{head}\n{sidecar}\n{end}\n").as_bytes(),
        Access::Default,
    )
    .expect("write complete receipt");
    let mut env = MemoryEnvironment::new(CWD);
    env.set_var("XDG_STATE_HOME", "/state");

    let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
    let selection = AuthoritySelection::local_user();
    let sources = SourceSelection::none();
    let admitted = fix_sources(&env, &selection, &host, &sources).expect("admitted");
    let load = load_receipts_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(String::from(CWD)),
                history: Vec::new(),
            },
            sidecars: true,
            validate: true,
        },
    )
    .expect("authorized")
    .expect("load succeeds");

    let outcome = build_load_evidence(&load, &admitted, IdentityMode::Disclose, None);
    let built = outcome
        .manifest
        .expect("manifest must build with sidecar defect entry");
    let manifest_str = built.bytes.as_str();
    assert!(
        manifest_str.contains(r#""receipt_unit":"zzz-complete.jsonl""#),
        "manifest must attribute missing sidecar defect to zzz-complete.jsonl: {manifest_str}"
    );
    assert!(
        manifest_str.contains(r#""unit":"sub/2.json""#),
        "manifest must include missing sidecar path sub/2.json: {manifest_str}"
    );
}

#[test]
fn symlink_sidecar_escaping_receipt_directory_refuses_manifest() {
    // Spec §2.5: a lexically valid relative sidecar path that resolves via symlink outside the
    // receipt's directory (`sidecar.escapes_bundle`) must refuse manifest construction.
    let receipt = concat!(
        r#"{"_schema":{"id":"parley-vous.receipt.head","version":"0.3.0"},"argv":["demo"],"event":"receipt.head","run":"run-sym","seq":0,"t":1000,"tool":"demo","v":"1.0.0"}"#,
        "\n",
        r#"{"_schema":{"id":"parley-vous.sidecar","version":"0.2.0"},"bytes":10,"event":"sidecar","path":"sub/escape-link.json","run":"run-sym","seq":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000","source":99,"t":1005}"#,
        "\n",
        r#"{"_schema":{"id":"parley-vous.end","version":"0.3.0"},"event":"end","run":"run-sym","seq":2,"status":0,"t":1010}"#,
        "\n",
    );
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/outside", Access::Default)
        .expect("create outside");
    fs.create_new("/outside/secret.json", b"secret-bytes", Access::Default)
        .expect("write outside secret");
    fs.create_dir_all(&format!("{REPO_RECEIPTS}/sub"), Access::Default)
        .expect("create sub");
    fs.symlink(
        &format!("{REPO_RECEIPTS}/sub/escape-link.json"),
        "/outside/secret.json",
    )
    .expect("create escaping symlink");
    fs.create_new(
        &format!("{REPO_RECEIPTS}/run-sym.jsonl"),
        receipt.as_bytes(),
        Access::Default,
    )
    .expect("write receipt");
    let mut env = MemoryEnvironment::new(CWD);
    env.set_var("XDG_STATE_HOME", "/state");

    let host = local_user_host(vec![String::from(REPO_RECEIPTS)]);
    let selection = AuthoritySelection::local_user();
    let sources = SourceSelection::none();
    let admitted = fix_sources(&env, &selection, &host, &sources).expect("admitted");
    let load = load_receipts_authorized(
        &fs,
        &env,
        &selection,
        &host,
        &sources,
        &LoadOptions {
            locate: LocateOptions {
                cwd: Some(String::from(CWD)),
                history: Vec::new(),
            },
            sidecars: true,
            validate: true,
        },
    )
    .expect("authorized")
    .expect("load succeeds");

    let disclosed = build_load_evidence(&load, &admitted, IdentityMode::Disclose, None);
    assert_eq!(disclosed.manifest, Err(ManifestRefusal::SidecarPathEscapes));
    assert_eq!(
        disclosed.evidence.identity,
        LensEvidenceIdentity::Unidentified
    );
    assert!(disclosed.evidence.id.is_none());

    let withheld = build_load_evidence(&load, &admitted, IdentityMode::Withhold, None);
    assert_eq!(withheld.manifest, Err(ManifestRefusal::SidecarPathEscapes));
    assert_eq!(withheld.evidence.identity, LensEvidenceIdentity::Withheld);
    assert!(withheld.evidence.id.is_none());
}

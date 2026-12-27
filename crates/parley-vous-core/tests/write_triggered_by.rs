//! Conformance tests for `triggered_by` transport, secret check, exclusion from `inv`, and
//! agreement between bootstrap line and receipt head (`flyingrobots/parley-vous#573`, OG-55).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use std::collections::BTreeMap;

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::messages::{HeadEffects, RecordId};
use parley_vous_core::port::{Access, Filesystem, MonotonicNanos, UnixMillis, UnixNanos};
use parley_vous_core::write::{
    DeclaredSecrets, HeadInput, INV_DERIVATION, Question, Refusal, Run, SecretSet, StartConfig,
    StartError, StartupCode, Supplied, TRIGGERED_BY_ENV, TriggeredByEnvUpdate,
    apply_triggered_by_env, build_head, child_triggered_by_env, collect_secret_values,
    decode_triggered_by, encode_triggered_by, read_triggered_by_env, reserve_run,
};
use serde_json::{Map, Value};

const CWD: &str = "/work";
const STATE: &str = "/state";

struct Harness {
    fs: MemoryFilesystem,
    env: MemoryEnvironment,
    clock: MemoryClock,
    rng: MemoryRandomness,
    streams: MemoryStreams,
}

impl Harness {
    fn new(seed: u64, env_vars: &[(&str, &str)]) -> Self {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all(CWD, Access::Default).unwrap();
        fs.create_dir_all(STATE, Access::Default).unwrap();
        let mut env = MemoryEnvironment::new(CWD);
        env.set_var("XDG_STATE_HOME", STATE);
        for (k, v) in env_vars {
            env.set_var(k, v);
        }
        Self {
            fs,
            env,
            clock: MemoryClock::new(UnixMillis::new(1_766_091_600_000), MonotonicNanos::new(0)),
            rng: MemoryRandomness::from_seed(seed),
            streams: MemoryStreams::new(),
        }
    }
}

fn record_id(run: &str, seq: i64) -> RecordId {
    RecordId {
        run: String::from(run),
        seq,
        extra: Map::new(),
    }
}

fn empty_secrets() -> (DeclaredSecrets, Supplied) {
    let declared = DeclaredSecrets::classify(core::iter::empty::<&str>());
    let env = MemoryEnvironment::new(CWD);
    let supplied = collect_secret_values(&[], &declared, &env).unwrap();
    (declared, supplied)
}

fn empty_effects() -> HeadEffects {
    HeadEffects {
        reads: Some(vec![]),
        writes: Some(vec![]),
        network: Some(false),
        idempotent: Some(true),
        extra: Map::new(),
    }
}

fn start_config(inv: Option<&str>, secrets: SecretSet) -> StartConfig<'_> {
    StartConfig {
        tool: "pv-test",
        version: "1.0.0",
        session: None,
        inv,
        dry_run: false,
        secrets,
        early_failure: None,
    }
}

fn run_once(
    seed: u64,
    inv: Option<&str>,
    triggered_by: Option<&RecordId>,
    head_triggered_by: Option<&RecordId>,
) -> (Value, Value, String) {
    let mut h = Harness::new(seed, &[]);
    let (declared, supplied) = empty_secrets();
    let cfg = start_config(inv, supplied.values().clone());
    let reserved = reserve_run(
        &mut h.fs,
        &h.env,
        &mut h.clock,
        &mut h.rng,
        &mut h.streams,
        &cfg,
    )
    .unwrap();
    let started = reserved
        .bootstrap_triggered_by(&mut h.fs, &mut h.clock, &mut h.streams, &cfg, triggered_by)
        .unwrap();
    let receipt_path = started.place.path.clone();
    let bootstrap_json: Value = serde_json::from_str(started.bootstrap.text()).unwrap();
    let mut run = Run::new(started);
    let resolved = Map::new();
    let mut head = build_head(
        &HeadInput {
            tool: "pv-test",
            version: "1.0.0",
            inv,
            session: None,
            argv: &[],
            resolved: &resolved,
            inputs: &[],
            effects: empty_effects(),
            dry_run: false,
        },
        &declared,
        &supplied,
    )
    .unwrap();
    if let Some(link) = head_triggered_by {
        head = head.with_triggered_by(link).unwrap();
    }
    run.write_head(&mut h.fs, &mut h.clock, &mut h.streams, &head, &supplied)
        .unwrap();
    let bytes = h.fs.read(&receipt_path).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    let head_line = text.lines().next().unwrap();
    let head_json: Value = serde_json::from_str(head_line).unwrap();
    (bootstrap_json, head_json, receipt_path)
}

#[test]
fn og55_scenarios_jsonl_is_well_formed() {
    let raw = include_str!("../../../conformance/og/OG-55/scenarios.jsonl");
    let lines: Vec<Value> = raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid JSON line"))
        .collect();
    assert_eq!(lines.len(), 7);
}

#[test]
fn explicit_request_writes_identical_triggered_by_on_bootstrap_and_head() {
    let req = record_id("01MA7A0000000000000000000P", 2);
    let (bootstrap, head, _) = run_once(1, None, Some(&req), Some(&req));
    let expected = serde_json::json!({
        "run": "01MA7A0000000000000000000P",
        "seq": 2
    });
    assert_eq!(bootstrap.get("triggered_by"), Some(&expected));
    assert_eq!(head.get("triggered_by"), Some(&expected));
}

#[test]
fn bootstrap_triggered_by_is_mirrored_onto_head_when_head_omits_it() {
    let req = record_id("01MA7A0000000000000000000P", 5);
    let (bootstrap, head, _) = run_once(2, None, Some(&req), None);
    let expected = serde_json::json!({
        "run": "01MA7A0000000000000000000P",
        "seq": 5
    });
    assert_eq!(bootstrap.get("triggered_by"), Some(&expected));
    assert_eq!(head.get("triggered_by"), Some(&expected));
}

#[test]
fn omitted_triggered_by_is_absent_on_bootstrap_and_head() {
    let (bootstrap, head, _) = run_once(3, None, None, None);
    assert!(bootstrap.get("triggered_by").is_none());
    assert!(head.get("triggered_by").is_none());
}

#[test]
fn three_level_process_tree_clears_link_for_grandchild_without_request() {
    let secrets = SecretSet::none();
    let parent_req = record_id("01MA7A0000000000000000000P", 2);

    // Parent -> child (explicit request), overwriting any stale value already in env.
    let mut child_env = BTreeMap::new();
    child_env.insert(
        String::from(TRIGGERED_BY_ENV),
        String::from(r#"{"run":"01MA7A0000000000000000STAL","seq":9}"#),
    );
    let to_child = child_triggered_by_env(Some(&parent_req), &secrets).unwrap();
    apply_triggered_by_env(&mut child_env, &to_child);
    let child_seen = decode_triggered_by(child_env.get(TRIGGERED_BY_ENV).unwrap()).unwrap();
    assert_eq!(child_seen.run, parent_req.run);
    assert_eq!(child_seen.seq, parent_req.seq);

    let (child_boot, child_head, _) = run_once(10, None, Some(&child_seen), None);
    assert_eq!(
        child_boot.get("triggered_by"),
        child_head.get("triggered_by")
    );
    assert_eq!(
        child_boot.get("triggered_by"),
        Some(&serde_json::json!({"run": "01MA7A0000000000000000000P", "seq": 2}))
    );

    // Child -> grandchild (no new initiating request: link MUST be cleared).
    let mut grandchild_env = child_env;
    let to_grandchild = child_triggered_by_env(None, &secrets).unwrap();
    assert_eq!(to_grandchild, TriggeredByEnvUpdate::Clear);
    apply_triggered_by_env(&mut grandchild_env, &to_grandchild);
    assert!(!grandchild_env.contains_key(TRIGGERED_BY_ENV));

    let mut mem_env = MemoryEnvironment::new(CWD);
    if let Some(v) = grandchild_env.get(TRIGGERED_BY_ENV) {
        mem_env.set_var(TRIGGERED_BY_ENV, v);
    }
    assert!(read_triggered_by_env(&mem_env).is_none());

    let (gc_boot, gc_head, _) = run_once(11, None, None, None);
    assert!(gc_boot.get("triggered_by").is_none());
    assert!(gc_head.get("triggered_by").is_none());
}

#[test]
fn three_level_process_tree_replaces_link_for_grandchild_with_new_request() {
    let secrets = SecretSet::none();
    let parent_req = record_id("01MA7A0000000000000000000P", 2);
    let grandchild_req = record_id("01MA7A0000000000000000000C", 4);

    let mut env = BTreeMap::new();
    apply_triggered_by_env(
        &mut env,
        &child_triggered_by_env(Some(&parent_req), &secrets).unwrap(),
    );
    apply_triggered_by_env(
        &mut env,
        &child_triggered_by_env(Some(&grandchild_req), &secrets).unwrap(),
    );
    let seen = decode_triggered_by(env.get(TRIGGERED_BY_ENV).unwrap()).unwrap();
    assert_eq!(seen.run, grandchild_req.run);
    assert_eq!(seen.seq, grandchild_req.seq);
}

#[test]
fn stale_env_is_cleared_and_malformed_values_ignored() {
    let secrets = SecretSet::none();
    let mut env = BTreeMap::new();
    env.insert(
        String::from(TRIGGERED_BY_ENV),
        encode_triggered_by(&record_id("01MA7A0000000000000000STAL", 9)).unwrap(),
    );
    let clear = child_triggered_by_env(None, &secrets).unwrap();
    apply_triggered_by_env(&mut env, &clear);
    assert!(!env.contains_key(TRIGGERED_BY_ENV));

    for bad in [
        "",
        "not-json",
        r#"{"run":"","seq":0}"#,
        r#"{"run":"abc","seq":-1}"#,
        r#"{"run":"abc","seq":9007199254740992}"#,
        r#"{"run":"abc","seq":0,"extra":1}"#,
    ] {
        assert!(decode_triggered_by(bad).is_none(), "should reject {bad:?}");
    }
}

#[test]
fn triggered_by_is_outside_inv() {
    let resolved = Map::new();
    let question = Question {
        tool: "pv-test",
        version: "1.0.0",
        command: "build",
        resolved: &resolved,
    };
    let secrets = SecretSet::none();
    let inv = question.inv(&secrets, &[]).unwrap().unwrap();

    let first = record_id("01MA7A00000000000000000001", 1);
    let second = record_id("01MA7A00000000000000000002", 7);

    let (boot1, head1, _) = run_once(20, Some(&inv), Some(&first), Some(&first));
    let (boot2, head2, _) = run_once(21, Some(&inv), Some(&second), Some(&second));

    assert_eq!(boot1["inv"], boot2["inv"]);
    assert_eq!(head1["inv"], head2["inv"]);
    assert_eq!(
        boot1["inv_derivation"],
        Value::String(INV_DERIVATION.into())
    );
    assert_eq!(
        head1["inv_derivation"],
        Value::String(INV_DERIVATION.into())
    );
    assert_eq!(boot1["inv_derivation"], boot2["inv_derivation"]);
    assert_eq!(head1["inv_derivation"], head2["inv_derivation"]);
    assert_ne!(boot1["triggered_by"], boot2["triggered_by"]);
    assert_ne!(head1["triggered_by"], head2["triggered_by"]);
}

#[test]
fn secret_in_triggered_by_is_refused_everywhere() {
    let secret = "super-secret-run-token";
    let link = record_id(secret, 1);
    let secret_set = SecretSet::new([secret]);

    // 1. Child environment update refuses secret.
    assert_eq!(
        child_triggered_by_env(Some(&link), &secret_set),
        Err(Refusal::TriggeredByCarriesSecret)
    );

    // 2. Bootstrap refuses secret with StartupCode::SecretInIdentity and writes no secret.
    let mut h = Harness::new(30, &[]);
    let cfg = start_config(None, secret_set);
    let reserved = reserve_run(
        &mut h.fs,
        &h.env,
        &mut h.clock,
        &mut h.rng,
        &mut h.streams,
        &cfg,
    )
    .unwrap();
    let err = reserved
        .bootstrap_triggered_by(&mut h.fs, &mut h.clock, &mut h.streams, &cfg, Some(&link))
        .unwrap_err();
    match err {
        StartError::Failed(failed) => {
            assert_eq!(failed.failure.code, StartupCode::SecretInIdentity);
            let stderr = failed.line.unwrap();
            assert!(!stderr.text().contains(secret));
        }
        other @ StartError::Refused { .. } => {
            panic!("expected StartError::Failed, got {other:?}")
        }
    }

    // 3. Head::with_triggered_by refuses secret.
    let declared_with_flag = DeclaredSecrets::classify(["--token"]);
    let env = MemoryEnvironment::new(CWD);
    let argv = vec![String::from("--token"), String::from(secret)];
    let supplied_with_secret = collect_secret_values(&argv, &declared_with_flag, &env).unwrap();
    let resolved = Map::new();
    let head_with_secret = build_head(
        &HeadInput {
            tool: "pv-test",
            version: "1.0.0",
            inv: None,
            session: None,
            argv: &argv,
            resolved: &resolved,
            inputs: &[],
            effects: empty_effects(),
            dry_run: false,
        },
        &declared_with_flag,
        &supplied_with_secret,
    )
    .unwrap();
    assert!(matches!(
        head_with_secret.with_triggered_by(&link),
        Err(Refusal::TriggeredByCarriesSecret)
    ));
}

#[test]
fn bootstrap_and_head_disagreement_is_refused() {
    let first = record_id("01MA7A00000000000000000001", 1);
    let second = record_id("01MA7A00000000000000000002", 2);

    // Mismatch: bootstrap has `first`, head has `second`.
    {
        let mut h = Harness::new(40, &[]);
        let (declared, supplied) = empty_secrets();
        let cfg = start_config(None, supplied.values().clone());
        let reserved = reserve_run(
            &mut h.fs,
            &h.env,
            &mut h.clock,
            &mut h.rng,
            &mut h.streams,
            &cfg,
        )
        .unwrap();
        let started = reserved
            .bootstrap_triggered_by(&mut h.fs, &mut h.clock, &mut h.streams, &cfg, Some(&first))
            .unwrap();
        let mut run = Run::new(started);
        let resolved = Map::new();
        let head = build_head(
            &HeadInput {
                tool: "pv-test",
                version: "1.0.0",
                inv: None,
                session: None,
                argv: &[],
                resolved: &resolved,
                inputs: &[],
                effects: empty_effects(),
                dry_run: false,
            },
            &declared,
            &supplied,
        )
        .unwrap()
        .with_triggered_by(&second)
        .unwrap();
        assert_eq!(
            run.write_head(&mut h.fs, &mut h.clock, &mut h.streams, &head, &supplied),
            Err(Refusal::TriggeredByMismatch)
        );
    }

    // Head-only: bootstrap has None, head has `first`.
    {
        let mut h = Harness::new(41, &[]);
        let (declared, supplied) = empty_secrets();
        let cfg = start_config(None, supplied.values().clone());
        let reserved = reserve_run(
            &mut h.fs,
            &h.env,
            &mut h.clock,
            &mut h.rng,
            &mut h.streams,
            &cfg,
        )
        .unwrap();
        let started = reserved
            .bootstrap(&mut h.fs, &mut h.clock, &mut h.streams, &cfg)
            .unwrap();
        let mut run = Run::new(started);
        let resolved = Map::new();
        let head = build_head(
            &HeadInput {
                tool: "pv-test",
                version: "1.0.0",
                inv: None,
                session: None,
                argv: &[],
                resolved: &resolved,
                inputs: &[],
                effects: empty_effects(),
                dry_run: false,
            },
            &declared,
            &supplied,
        )
        .unwrap()
        .with_triggered_by(&first)
        .unwrap();
        assert_eq!(
            run.write_head(&mut h.fs, &mut h.clock, &mut h.streams, &head, &supplied),
            Err(Refusal::TriggeredByMismatch)
        );
    }
}

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::too_many_lines,
    reason = "unit tests fail loudly and group multi-case fixtures"
)]

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use super::{
    DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE, FaultPlan, PassStatus, PassStep, StopPoint,
    Table5dError, WitnessedPassInput, WriteDisposition, derive_subject_outcome, is_not_retained,
    lookup_subjects, run_witnessed_pass, validate_table5d,
};
use crate::digest::sha256_hex as raw_sha256_hex;
use crate::memory::MemoryFilesystem;
use crate::messages::{
    Commitment, PolicyRef, ReceiptRetention, ReceiptRetentionPhase, RecordId, RetentionOutcome,
    RetentionOutcomeOutcome, RetentionPartOutcome, RetentionPartOutcomeOutcome, RetentionPolicy,
    RetentionSubject, SchemaRef,
};
use crate::port::{
    Access, ByteWindow, DirHandle, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata, UnixNanos,
};
use crate::write::RunId;
use crate::write::retain::LOCK_NAME;
use crate::write::retain::anchor::{DecodedAnchor, ReceiptCustody, decode_anchor};
use serde_json::Map;

const DIR: &str = "/work/.parley-vous/receipts";
const RUN_STR: &str = "01K1A000000000000000000001";
const TARGET_RUN: &str = "01K1A000000000000000000002";

fn run_id(raw: &str) -> RunId {
    RunId::parse(raw).expect("valid run id")
}

fn setup_fs() -> (MemoryFilesystem, DirHandle) {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all(DIR, Access::OwnerOnly).unwrap();
    let dir = fs.open_dir(DIR).unwrap();
    (fs, dir)
}

fn test_policy() -> RetentionPolicy {
    RetentionPolicy {
        policy: PolicyRef {
            id: String::from("test.keep-last"),
            version: String::from("1.0.0"),
            extra: Map::new(),
        },
        parameters: Map::new(),
        extra: Map::new(),
    }
}

fn receipt_subject(slot: &str, target: &str, commitment: Option<Commitment>) -> RetentionSubject {
    RetentionSubject {
        slot: String::from(slot),
        kind: String::from("receipt"),
        run: Some(String::from(target)),
        tool: Some(String::from("demo")),
        unit: None,
        id: commitment,
        extra: Map::new(),
    }
}

fn segment_subject(slot: &str, unit: &str, commitment: Option<Commitment>) -> RetentionSubject {
    RetentionSubject {
        slot: String::from(slot),
        kind: String::from("segment"),
        run: None,
        tool: None,
        unit: Some(String::from(unit)),
        id: commitment,
        extra: Map::new(),
    }
}

fn commitment(over: &str, alg: &str, hex: &str) -> Commitment {
    Commitment {
        over: String::from(over),
        alg: String::from(alg),
        hex: String::from(hex),
        extra: Map::new(),
    }
}

/// Independently constructs `SHA-256(ASCII("parley-vous:" + over) || 0x00 || bytes)` per spec §2.1.
fn domain_sha256_hex(over: &str, bytes: &[u8]) -> String {
    let mut prefixed = Vec::with_capacity(12 + over.len() + 1 + bytes.len());
    prefixed.extend_from_slice(b"parley-vous:");
    prefixed.extend_from_slice(over.as_bytes());
    prefixed.push(0);
    prefixed.extend_from_slice(bytes);
    raw_sha256_hex(&prefixed)
}

fn read_lock(fs: &MemoryFilesystem, dir: DirHandle) -> Option<Vec<u8>> {
    match fs.read_in(dir, LOCK_NAME) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == FsErrorKind::NotFound => None,
        Err(e) => panic!("unexpected lock read error: {e:?}"),
    }
}

fn default_input(
    pass_token: &str,
    subjects: Vec<RetentionSubject>,
    faults: FaultPlan,
) -> WitnessedPassInput<'_> {
    WitnessedPassInput {
        run: run_id(RUN_STR),
        custody: ReceiptCustody::Repository,
        dir_path: DIR,
        pass_token,
        policy: test_policy(),
        subjects,
        t: 1_796_181_228_333,
        intended_seq: 10,
        observed_seq: 11,
        faults,
    }
}

/// Wrapper around `MemoryFilesystem` that counts `list_dir_in` calls and can fail listings or reads.
struct CountingFs<'a> {
    inner: &'a mut MemoryFilesystem,
    listings: Cell<usize>,
    fail_listing: bool,
    fail_read_not_found: bool,
}

impl Filesystem for CountingFs<'_> {
    fn creates_anchored(&self) -> bool {
        self.inner.creates_anchored()
    }
    fn supports_rename_in(&self) -> bool {
        self.inner.supports_rename_in()
    }
    fn supports_remove_dir_all_in(&self) -> bool {
        self.inner.supports_remove_dir_all_in()
    }
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.inner.open_dir(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.inner.close_dir(dir);
    }
    fn list_dir_in(&self, dir: DirHandle, name: &str) -> Result<Vec<String>, FsError> {
        self.listings.set(self.listings.get() + 1);
        if self.fail_listing {
            return Err(FsError::new(
                FsErrorKind::Other,
                String::from("injected listing failure"),
            ));
        }
        self.inner.list_dir_in(dir, name)
    }
    fn metadata_in(&self, dir: DirHandle, name: &str) -> Result<Metadata, FsError> {
        self.inner.metadata_in(dir, name)
    }
    fn read_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        if self.fail_read_not_found {
            return Err(FsError::new(
                FsErrorKind::NotFound,
                String::from("disappeared"),
            ));
        }
        self.inner.read_in(dir, relative)
    }
    fn read_at_in(
        &self,
        dir: DirHandle,
        relative: &str,
        window: ByteWindow,
    ) -> Result<Vec<u8>, FsError> {
        self.inner.read_at_in(dir, relative, window)
    }
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        name: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        self.inner.create_new_in(dir, name, bytes, access)
    }
    fn append_in(&mut self, dir: DirHandle, name: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.inner.append_in(dir, name, bytes)
    }
    fn remove_in(&mut self, dir: DirHandle, name: &str) -> Result<(), FsError> {
        self.inner.remove_in(dir, name)
    }
    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        self.inner.rename_in(dir, from, to)
    }
    fn remove_dir_all_in(&mut self, dir: DirHandle, name: &str) -> Result<(), FsError> {
        self.inner.remove_dir_all_in(dir, name)
    }
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.inner.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.inner.read_at(path, window)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.inner.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.inner.create_new(path, bytes, access)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.inner.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.inner.hard_link(existing, new)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.inner.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir(path)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_dir_all(path)
    }
}

#[test]
fn eligibility_gate_starts_disabled() {
    const {
        assert!(!DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE);
    }
}

#[test]
fn golden_pass_runs_all_six_steps_in_contract_order() {
    let (mut fs, dir) = setup_fs();
    let target_file = alloc::format!("{TARGET_RUN}.jsonl");
    fs.create_new_in(
        dir,
        &target_file,
        b"{\"event\":\"end\"}\n",
        Access::OwnerOnly,
    )
    .unwrap();
    fs.create_dir_all(&alloc::format!("{DIR}/{TARGET_RUN}"), Access::OwnerOnly)
        .unwrap();

    let mut used = BTreeSet::new();
    let events = RefCell::new(Vec::new());
    let report = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "pass-1",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan::default(),
        ),
        |fs, dir| {
            // Anchor must already exist and decode as version 1 before any transition!
            let lock = read_lock(fs, dir).expect("anchor must exist during step 3");
            assert!(matches!(decode_anchor(&lock), DecodedAnchor::Anchor(_)));
            events.borrow_mut().push("transition");
            fs.remove_in(dir, &target_file).unwrap();
            fs.remove_dir_all_in(dir, TARGET_RUN).unwrap();
        },
        |intent| {
            events.borrow_mut().push("intent");
            assert_eq!(intent.phase, ReceiptRetentionPhase::Intended);
            assert_eq!(intent.pass.as_deref(), Some("pass-1"));
            assert_eq!(intent.persisted.as_deref(), Some("written"));
            WriteDisposition::Succeeded
        },
        |observed| {
            events.borrow_mut().push("observed");
            assert_eq!(observed.phase, ReceiptRetentionPhase::Observed);
            assert_eq!(observed.of.as_ref().map(|r| r.seq), Some(10));
            let outcomes = observed.outcomes.as_ref().unwrap();
            assert_eq!(outcomes.len(), 1);
            assert_eq!(outcomes[0].outcome, RetentionOutcomeOutcome::ObservedAbsent);
            WriteDisposition::Succeeded
        },
    );

    assert_eq!(report.status, PassStatus::Completed);
    assert_eq!(report.exit_status, Some(0));
    assert_eq!(
        report.steps,
        vec![
            PassStep::AnchorCreated,
            PassStep::IntendedAppended,
            PassStep::TransitionMade,
            PassStep::LookedByPart,
            PassStep::ObservedAppended,
            PassStep::AnchorRemoved,
        ]
    );
    assert_eq!(*events.borrow(), vec!["intent", "transition", "observed"]);
    assert!(!report.anchor_left);
    assert!(report.settled);
    assert_eq!(report.step4_listings, 1);
    assert!(read_lock(&fs, dir).is_none());
}

#[test]
fn invariant_1_anchor_written_whole_first_and_never_replaced() {
    let (mut fs, dir) = setup_fs();
    let existing_anchor = b"{\"version\":1,\"run\":\"01K1A000000000000000000009\",\"receipt\":{\"custody\":\"repository-receipts\",\"file\":\"01K1A000000000000000000009.jsonl\"},\"pass\":\"prior\"}\n";
    fs.create_new_in(dir, LOCK_NAME, existing_anchor, Access::OwnerOnly)
        .unwrap();

    let mut used = BTreeSet::new();
    let report = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "pass-new",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan::default(),
        ),
        |_, _| panic!("must not transition when lock is already held"),
        |_| panic!("must not append intent when lock is already held"),
        |_| panic!("must not append observed when lock is already held"),
    );

    assert_eq!(report.status, PassStatus::Locked);
    assert!(report.anchor_left);
    assert!(!report.transition_ran);
    assert_eq!(
        read_lock(&fs, dir).as_deref(),
        Some(existing_anchor.as_slice())
    );
}

#[test]
fn og53_table5c_stop_points() {
    for (stop, expect_anchor, expect_intent, expect_transition, expect_settled, expect_exit) in [
        (
            StopPoint::BeforeAnchorComplete,
            false,
            false,
            false,
            false,
            Some(4),
        ),
        (
            StopPoint::AfterAnchorBeforeIntended,
            true,
            false,
            false,
            false,
            Some(4),
        ),
        (
            StopPoint::AfterIntendedBeforeTransition,
            true,
            true,
            false,
            false,
            None,
        ),
        (
            StopPoint::AfterTransitionBeforeLook,
            true,
            true,
            true,
            false,
            None,
        ),
        (
            StopPoint::AfterLookBeforeObserved,
            true,
            true,
            true,
            false,
            Some(4),
        ),
        (
            StopPoint::AfterObservedBeforeAnchorRemoval,
            true,
            true,
            true,
            true,
            Some(0),
        ),
    ] {
        let (mut fs, dir) = setup_fs();
        let mut used = BTreeSet::new();
        let report = run_witnessed_pass(
            &mut fs,
            dir,
            &mut used,
            default_input(
                "pass-stop",
                vec![receipt_subject("s1", TARGET_RUN, None)],
                FaultPlan {
                    stop_at: Some(stop),
                    ..FaultPlan::default()
                },
            ),
            |_, _| {},
            |_| WriteDisposition::Succeeded,
            |_| WriteDisposition::Succeeded,
        );

        assert_eq!(report.status, PassStatus::Stopped(stop));
        assert_eq!(report.anchor_left, expect_anchor, "stop={stop:?}");
        assert_eq!(report.intent_held, expect_intent, "stop={stop:?}");
        assert_eq!(report.transition_ran, expect_transition, "stop={stop:?}");
        assert_eq!(report.settled, expect_settled, "stop={stop:?}");
        assert_eq!(report.exit_status, expect_exit, "stop={stop:?}");
    }
}

#[test]
fn og64_write_failures_stop_and_report_status_4() {
    // Failed anchor write before bytes leaves no anchor and stops before step 3.
    let (mut fs, dir) = setup_fs();
    let mut used = BTreeSet::new();
    let r = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "p0",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan {
                anchor_write: Some(WriteDisposition::FailedBeforeBytes),
                ..FaultPlan::default()
            },
        ),
        |_, _| panic!("must not transition"),
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(
        r.status,
        PassStatus::AnchorWriteFailed(WriteDisposition::FailedBeforeBytes)
    );
    assert!(!r.anchor_left);
    assert!(!r.transition_ran);
    assert_eq!(r.exit_status, Some(4));

    // Uncertain intent append without a complete line leaves anchor and stops before step 3.
    let (mut fs, dir) = setup_fs();
    let mut used = BTreeSet::new();
    let r = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "p0b",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan {
                intent_append: Some(WriteDisposition::UncertainWithoutLine),
                ..FaultPlan::default()
            },
        ),
        |_, _| panic!("must not transition"),
        |_| WriteDisposition::UncertainWithoutLine,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(
        r.status,
        PassStatus::IntentAppendFailed(WriteDisposition::UncertainWithoutLine)
    );
    assert!(r.anchor_left);
    assert!(!r.intent_held);
    assert!(!r.transition_ran);
    assert_eq!(r.exit_status, Some(4));

    // Partial anchor write leaves an undecodable anchor (obstruction).
    let (mut fs, dir) = setup_fs();
    let mut used = BTreeSet::new();
    let r = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "p1",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan {
                anchor_write: Some(WriteDisposition::Partial),
                ..FaultPlan::default()
            },
        ),
        |_, _| panic!("must not transition"),
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(
        r.status,
        PassStatus::AnchorWriteFailed(WriteDisposition::Partial)
    );
    assert!(r.anchor_left);
    assert!(r.anchor_obstructed);
    assert_eq!(r.exit_status, Some(4));
    let raw = read_lock(&fs, dir).unwrap();
    assert!(matches!(decode_anchor(&raw), DecodedAnchor::Undecodable(_)));

    // Uncertain intent append with complete line: complete line counts, stops before step 3, status 4.
    let (mut fs, dir) = setup_fs();
    let mut used = BTreeSet::new();
    let r = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "p2",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan {
                intent_append: Some(WriteDisposition::UncertainWithCompleteLine),
                ..FaultPlan::default()
            },
        ),
        |_, _| panic!("must not transition on uncertain intent"),
        |_| WriteDisposition::UncertainWithCompleteLine,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(
        r.status,
        PassStatus::IntentAppendFailed(WriteDisposition::UncertainWithCompleteLine)
    );
    assert!(r.anchor_left);
    assert!(r.intent_held);
    assert!(!r.transition_ran);
    assert_eq!(r.exit_status, Some(4));

    // Uncertain observed append with complete line: anchor left, status 4, settled = true.
    let (mut fs, dir) = setup_fs();
    let mut used = BTreeSet::new();
    let r = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "p3",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan {
                observed_append: Some(WriteDisposition::UncertainWithCompleteLine),
                ..FaultPlan::default()
            },
        ),
        |_, _| {},
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::UncertainWithCompleteLine,
    );
    assert_eq!(
        r.status,
        PassStatus::ObservedAppendFailed {
            disposition: WriteDisposition::UncertainWithCompleteLine,
            settled: true
        }
    );
    assert!(r.anchor_left);
    assert!(r.settled);
    assert_eq!(r.exit_status, Some(4));

    // Anchor removal failure leaves anchor and reports lock_left.
    let (mut fs, dir) = setup_fs();
    let mut used = BTreeSet::new();
    let r = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "p4",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan {
                fail_anchor_remove: true,
                ..FaultPlan::default()
            },
        ),
        |_, _| {},
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(r.status, PassStatus::Completed);
    assert!(r.anchor_left);
    assert!(r.lock_left.is_some());
    assert!(read_lock(&fs, dir).is_some());
}

#[test]
fn og62_per_part_lookup_uses_single_listing() {
    // 1. Receipt gone, sidecars directory present -> observed_present.
    let (mut fs, dir) = setup_fs();
    fs.create_dir_all(&alloc::format!("{DIR}/{TARGET_RUN}"), Access::OwnerOnly)
        .unwrap();
    let counting = CountingFs {
        inner: &mut fs,
        listings: Cell::new(0),
        fail_listing: false,
        fail_read_not_found: false,
    };
    let (outcomes, count) =
        lookup_subjects(&counting, dir, &[receipt_subject("s1", TARGET_RUN, None)]);
    assert_eq!(count, 1);
    assert_eq!(counting.listings.get(), 1);
    assert_eq!(
        outcomes[0].outcome,
        RetentionOutcomeOutcome::ObservedPresent
    );
    assert_eq!(
        outcomes[0].parts[0].outcome,
        RetentionPartOutcomeOutcome::ObservedAbsent
    );
    assert_eq!(
        outcomes[0].parts[1].outcome,
        RetentionPartOutcomeOutcome::ObservedPresent
    );

    // 2. Segment under quarantine name with domain-prefixed commitment -> observed_present.
    let (mut fs, dir) = setup_fs();
    let seg_bytes = b"seg-bytes";
    let seg_hex = domain_sha256_hex("artifact-bytes/1", seg_bytes);
    let raw_seg_hex = raw_sha256_hex(seg_bytes);
    assert_ne!(seg_hex, raw_seg_hex);
    fs.create_new_in(
        dir,
        ".history-000102030405060708090a0b0c0d0e0f-2026-01-01.jsonl.held",
        seg_bytes,
        Access::OwnerOnly,
    )
    .unwrap();
    let (outcomes, count) = lookup_subjects(
        &fs,
        dir,
        &[segment_subject(
            "s1",
            "2026-01-01.jsonl",
            Some(commitment("artifact-bytes/1", "sha256", &seg_hex)),
        )],
    );
    assert_eq!(count, 1);
    assert_eq!(
        outcomes[0].outcome,
        RetentionOutcomeOutcome::ObservedPresent
    );
    // Raw (unprefixed) SHA-256 must NOT match the domain-prefixed commitment check.
    let (outcomes, _) = lookup_subjects(
        &fs,
        dir,
        &[segment_subject(
            "s1",
            "2026-01-01.jsonl",
            Some(commitment("artifact-bytes/1", "sha256", &raw_seg_hex)),
        )],
    );
    assert_eq!(outcomes[0].outcome, RetentionOutcomeOutcome::Unknown);

    // 3. One matching + one differing copy -> unknown.
    let (mut fs, dir) = setup_fs();
    let orig = b"orig";
    let orig_hex = domain_sha256_hex("receipt-bytes/1", orig);
    fs.create_new_in(
        dir,
        &alloc::format!("{TARGET_RUN}.jsonl"),
        orig,
        Access::OwnerOnly,
    )
    .unwrap();
    fs.create_new_in(
        dir,
        &alloc::format!(".retention-000102030405060708090a0b0c0d0e0f-{TARGET_RUN}.held"),
        b"grown",
        Access::OwnerOnly,
    )
    .unwrap();
    let (outcomes, _) = lookup_subjects(
        &fs,
        dir,
        &[receipt_subject(
            "s1",
            TARGET_RUN,
            Some(commitment("receipt-bytes/1", "sha256", &orig_hex)),
        )],
    );
    assert_eq!(outcomes[0].outcome, RetentionOutcomeOutcome::Unknown);
    assert_eq!(
        outcomes[0].parts[0].outcome,
        RetentionPartOutcomeOutcome::Unknown
    );

    // 4. Uncheckable commitment when absent -> unknown.
    let (fs, dir) = setup_fs();
    let (outcomes, _) = lookup_subjects(
        &fs,
        dir,
        &[receipt_subject(
            "s1",
            TARGET_RUN,
            Some(commitment("receipt-bytes/1", "blake3", "00")),
        )],
    );
    assert_eq!(outcomes[0].outcome, RetentionOutcomeOutcome::Unknown);
    assert_eq!(
        outcomes[0].parts[0].outcome,
        RetentionPartOutcomeOutcome::Unknown
    );

    // 5. Listing failure -> all parts unknown.
    let (mut fs, dir) = setup_fs();
    let counting = CountingFs {
        inner: &mut fs,
        listings: Cell::new(0),
        fail_listing: true,
        fail_read_not_found: false,
    };
    let (outcomes, _) = lookup_subjects(&counting, dir, &[receipt_subject("s1", TARGET_RUN, None)]);
    assert_eq!(counting.listings.get(), 1);
    assert_eq!(outcomes[0].outcome, RetentionOutcomeOutcome::Unknown);
    assert_eq!(
        outcomes[0].parts[0].outcome,
        RetentionPartOutcomeOutcome::Unknown
    );
    assert_eq!(
        outcomes[0].parts[1].outcome,
        RetentionPartOutcomeOutcome::Unknown
    );

    // 6. Regular file under a sidecar name (original or quarantined) -> observed_present.
    for sidecar_name in [
        TARGET_RUN,
        &alloc::format!(
            ".retention-000102030405060708090a0b0c0d0e0f-{TARGET_RUN}-0123456789abcdef.sidecars"
        ),
    ] {
        let (mut fs, dir) = setup_fs();
        fs.create_new_in(dir, sidecar_name, b"not-a-dir", Access::OwnerOnly)
            .unwrap();
        let (outcomes, _) = lookup_subjects(&fs, dir, &[receipt_subject("s1", TARGET_RUN, None)]);
        assert_eq!(
            outcomes[0].outcome,
            RetentionOutcomeOutcome::ObservedPresent,
            "sidecar_name={sidecar_name}"
        );
        assert_eq!(
            outcomes[0].parts[1].outcome,
            RetentionPartOutcomeOutcome::ObservedPresent,
            "sidecar_name={sidecar_name}"
        );
    }

    // 7. Listed copy disappears (NotFound) between listing and commitment read -> unknown.
    let (mut fs, dir) = setup_fs();
    let bytes = b"vanishing-receipt";
    let hex = domain_sha256_hex("receipt-bytes/1", bytes);
    fs.create_new_in(
        dir,
        &alloc::format!("{TARGET_RUN}.jsonl"),
        bytes,
        Access::OwnerOnly,
    )
    .unwrap();
    let disappearing = CountingFs {
        inner: &mut fs,
        listings: Cell::new(0),
        fail_listing: false,
        fail_read_not_found: true,
    };
    let (outcomes, _) = lookup_subjects(
        &disappearing,
        dir,
        &[receipt_subject(
            "s1",
            TARGET_RUN,
            Some(commitment("receipt-bytes/1", "sha256", &hex)),
        )],
    );
    assert_eq!(outcomes[0].outcome, RetentionOutcomeOutcome::Unknown);
    assert_eq!(
        outcomes[0].parts[0].outcome,
        RetentionPartOutcomeOutcome::Unknown
    );
}

#[test]
fn second_pass_requires_unique_pass_token() {
    let (mut fs, dir) = setup_fs();
    let mut used = BTreeSet::new();

    let first = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "pass-1",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan::default(),
        ),
        |_, _| {},
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(first.status, PassStatus::Completed);

    // Reusing pass-1 within the same run is refused.
    let dup = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "pass-1",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan::default(),
        ),
        |_, _| panic!("duplicate pass must not transition"),
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(dup.status, PassStatus::DuplicatePass);

    // A second pass with a distinct pass token succeeds.
    let second = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input(
            "pass-2",
            vec![receipt_subject("s1", TARGET_RUN, None)],
            FaultPlan::default(),
        ),
        |_, _| {},
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(second.status, PassStatus::Completed);
}

#[test]
fn og10_not_retained_requires_observed_receipt_absent() {
    let matching_intent = ReceiptRetention {
        event: String::from("receipt.retention"),
        t: 1,
        seq: 1,
        run: String::from(RUN_STR),
        phase: ReceiptRetentionPhase::Intended,
        pass: Some(String::from("p1")),
        policy: Some(test_policy()),
        custody: Some(String::from("repository-receipts")),
        subjects: Some(vec![receipt_subject("s1", TARGET_RUN, None)]),
        subject_count: None,
        persisted: Some(String::from("written")),
        of: None,
        outcomes: None,
        absent_count: None,
        present_count: None,
        unknown_count: None,
        schema: SchemaRef {
            id: String::from(ReceiptRetention::SCHEMA_ID),
            version: String::from(ReceiptRetention::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    let observed_absent = ReceiptRetention {
        event: String::from("receipt.retention"),
        t: 1,
        seq: 2,
        run: String::from(RUN_STR),
        phase: ReceiptRetentionPhase::Observed,
        pass: None,
        policy: None,
        custody: None,
        subjects: None,
        subject_count: None,
        persisted: None,
        of: Some(RecordId {
            run: String::from(RUN_STR),
            seq: 1,
            extra: Map::new(),
        }),
        outcomes: Some(vec![RetentionOutcome {
            slot: String::from("s1"),
            outcome: RetentionOutcomeOutcome::ObservedPresent,
            parts: vec![
                RetentionPartOutcome {
                    part: String::from("receipt"),
                    outcome: RetentionPartOutcomeOutcome::ObservedAbsent,
                    extra: Map::new(),
                },
                RetentionPartOutcome {
                    part: String::from("sidecars"),
                    outcome: RetentionPartOutcomeOutcome::ObservedPresent,
                    extra: Map::new(),
                },
            ],
            extra: Map::new(),
        }]),
        absent_count: None,
        present_count: None,
        unknown_count: None,
        schema: SchemaRef {
            id: String::from(ReceiptRetention::SCHEMA_ID),
            version: String::from(ReceiptRetention::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    // Empty records -> false.
    assert!(!is_not_retained("s1", &[]));
    // Observation without a held matching intent must be rejected.
    assert!(!is_not_retained(
        "s1",
        core::slice::from_ref(&observed_absent)
    ));
    // Mismatched `of` seq -> false.
    let mut wrong_seq_intent = matching_intent.clone();
    wrong_seq_intent.seq = 99;
    assert!(!is_not_retained(
        "s1",
        &[wrong_seq_intent, observed_absent.clone()]
    ));
    // Wrong custody (`history`) / subject kind (`segment`) -> false.
    let mut history_intent = matching_intent.clone();
    history_intent.custody = Some(String::from("history"));
    history_intent.subjects = Some(vec![segment_subject("s1", "2026-01-01.jsonl", None)]);
    assert!(!is_not_retained(
        "s1",
        &[history_intent, observed_absent.clone()]
    ));
    // Valid matching held intent + observed receipt_absent -> true.
    assert!(is_not_retained("s1", &[matching_intent, observed_absent]));
    assert_eq!(
        derive_subject_outcome(&[RetentionPartOutcome {
            part: String::from("receipt"),
            outcome: RetentionPartOutcomeOutcome::Unknown,
            extra: Map::new(),
        }]),
        RetentionOutcomeOutcome::Unknown
    );
}

#[test]
fn empty_subjects_refused_before_anchor() {
    let (mut fs, dir) = setup_fs();
    let mut used = BTreeSet::new();
    let report = run_witnessed_pass(
        &mut fs,
        dir,
        &mut used,
        default_input("pass-empty", Vec::new(), FaultPlan::default()),
        |_, _| panic!("must not transition for empty subjects"),
        |_| panic!("must not append intent for empty subjects"),
        |_| panic!("must not append observed for empty subjects"),
    );
    assert_eq!(
        report.status,
        PassStatus::Table5dInvalid(Table5dError::EmptySubjects)
    );
    assert!(!report.anchor_left);
    assert!(!report.intent_held);
    assert!(!report.transition_ran);
    assert!(!report.settled);
    assert_eq!(report.steps, Vec::new());
    assert!(read_lock(&fs, dir).is_none());
    assert!(!used.contains("pass-empty"));
}

#[test]
fn table5d_member_checks_reject_invalid_combinations() {
    let mut bad_intent = ReceiptRetention {
        event: String::from("receipt.retention"),
        t: 1,
        seq: 1,
        run: String::from(RUN_STR),
        phase: ReceiptRetentionPhase::Intended,
        pass: Some(String::from("p1")),
        policy: Some(test_policy()),
        custody: Some(String::from("history")),
        subjects: Some(vec![receipt_subject("s1", TARGET_RUN, None)]),
        subject_count: None,
        persisted: Some(String::from("written")),
        of: None,
        outcomes: None,
        absent_count: None,
        present_count: None,
        unknown_count: None,
        schema: SchemaRef {
            id: String::from(ReceiptRetention::SCHEMA_ID),
            version: String::from(ReceiptRetention::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    assert_eq!(
        validate_table5d(&bad_intent, None),
        Err(Table5dError::CustodyKindMismatch)
    );

    bad_intent.custody = Some(String::from("repository-receipts"));
    bad_intent.persisted = None;
    assert_eq!(
        validate_table5d(&bad_intent, None),
        Err(Table5dError::IntendedMissingRequired("persisted"))
    );

    bad_intent.persisted = Some(String::from("written"));
    bad_intent.subjects = Some(vec![
        receipt_subject("s1", TARGET_RUN, None),
        receipt_subject("s1", TARGET_RUN, None),
    ]);
    assert_eq!(
        validate_table5d(&bad_intent, None),
        Err(Table5dError::DuplicateSlot)
    );

    let mut bad_segment = segment_subject("s1", "2026-01-01.jsonl", None);
    bad_segment.unit = None;
    bad_intent.custody = Some(String::from("history"));
    bad_intent.subjects = Some(vec![bad_segment]);
    assert_eq!(
        validate_table5d(&bad_intent, None),
        Err(Table5dError::SubjectMissingKindMember("unit"))
    );

    // Counts-only observed sum mismatch.
    let counts_intent = ReceiptRetention {
        event: String::from("receipt.retention"),
        t: 1,
        seq: 1,
        run: String::from(RUN_STR),
        phase: ReceiptRetentionPhase::Intended,
        pass: Some(String::from("p1")),
        policy: Some(test_policy()),
        custody: Some(String::from("repository-receipts")),
        subjects: None,
        subject_count: Some(3),
        persisted: Some(String::from("written")),
        of: None,
        outcomes: None,
        absent_count: None,
        present_count: None,
        unknown_count: None,
        schema: SchemaRef {
            id: String::from(ReceiptRetention::SCHEMA_ID),
            version: String::from(ReceiptRetention::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    assert_eq!(validate_table5d(&counts_intent, None), Ok(()));

    let bad_counts_observed = ReceiptRetention {
        event: String::from("receipt.retention"),
        t: 1,
        seq: 2,
        run: String::from(RUN_STR),
        phase: ReceiptRetentionPhase::Observed,
        pass: None,
        policy: None,
        custody: None,
        subjects: None,
        subject_count: None,
        persisted: None,
        of: Some(RecordId {
            run: String::from(RUN_STR),
            seq: 1,
            extra: Map::new(),
        }),
        outcomes: None,
        absent_count: Some(1),
        present_count: Some(1),
        unknown_count: Some(0),
        schema: SchemaRef {
            id: String::from(ReceiptRetention::SCHEMA_ID),
            version: String::from(ReceiptRetention::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    assert_eq!(
        validate_table5d(&bad_counts_observed, Some(&counts_intent)),
        Err(Table5dError::ObservedCountSumMismatch)
    );
}

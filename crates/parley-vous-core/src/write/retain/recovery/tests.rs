#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::too_many_lines,
    reason = "unit tests fail loudly and group multi-case fixtures"
)]

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;

use serde_json::Map;

use super::{
    AbandonError, ObstructionKind, RecoveryFaultPlan, RecoveryInput, RecoveryStatus, RecoveryStep,
    RecoveryStopPoint, RetainReason, abandoned_anchor_name, is_abandoned_anchor_name,
    move_abandoned_anchor, recover_custody,
};
use crate::memory::MemoryFilesystem;
use crate::messages::{
    PolicyRef, ReceiptRetention, ReceiptRetentionPhase, RecordId, RetentionOutcome,
    RetentionOutcomeOutcome, RetentionPartOutcome, RetentionPartOutcomeOutcome, RetentionPolicy,
    RetentionSubject, SchemaRef,
};
use crate::port::{
    Access, ByteWindow, DirHandle, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata, UnixNanos,
};
use crate::write::RunId;
use crate::write::retain::LOCK_NAME;
use crate::write::retain::anchor::{ReceiptCustody, RecoveryAnchor};
use crate::write::retain::witnessed::{
    DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE, PERSISTED_WRITTEN, WriteDisposition,
};

const DIR: &str = "/work/.parley-vous/receipts";
const RUN_A: &str = "01K1A000000000000000000001";
const RUN_B: &str = "01K1A000000000000000000002";
const RUN_RECOVER: &str = "01K1A000000000000000000009";
const TARGET_RUN: &str = "01K1A000000000000000000003";
const UNRELATED_RUN: &str = "01K1A000000000000000000004";

/// Filesystem wrapper recording every read and every mutation for invariants 8 and 10.
struct TracingFs {
    inner: MemoryFilesystem,
    reads: RefCell<Vec<String>>,
    mutations: RefCell<Vec<String>>,
    fail_reads: BTreeSet<String>,
    fail_remove: BTreeSet<String>,
}

impl TracingFs {
    fn new(inner: MemoryFilesystem) -> Self {
        Self {
            inner,
            reads: RefCell::new(Vec::new()),
            mutations: RefCell::new(Vec::new()),
            fail_reads: BTreeSet::new(),
            fail_remove: BTreeSet::new(),
        }
    }

    fn clear_trace(&self) {
        self.reads.borrow_mut().clear();
        self.mutations.borrow_mut().clear();
    }

    fn reads(&self) -> Vec<String> {
        self.reads.borrow().clone()
    }

    fn mutations(&self) -> Vec<String> {
        self.mutations.borrow().clone()
    }
}

impl Filesystem for TracingFs {
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.inner.open_dir(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.inner.close_dir(dir);
    }
    fn list_dir_in(&self, dir: DirHandle, name: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir_in(dir, name)
    }
    fn metadata_in(&self, dir: DirHandle, name: &str) -> Result<Metadata, FsError> {
        self.inner.metadata_in(dir, name)
    }
    fn read_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        self.reads.borrow_mut().push(String::from(relative));
        if self.fail_reads.contains(relative) {
            return Err(FsError::new(
                FsErrorKind::Other,
                String::from("injected read failure"),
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
        self.reads.borrow_mut().push(String::from(relative));
        self.inner.read_at_in(dir, relative, window)
    }
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        name: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        self.mutations
            .borrow_mut()
            .push(format!("create_new_in:{name}"));
        self.inner.create_new_in(dir, name, bytes, access)
    }
    fn append_in(&mut self, dir: DirHandle, name: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.mutations
            .borrow_mut()
            .push(format!("append_in:{name}"));
        self.inner.append_in(dir, name, bytes)
    }
    fn remove_in(&mut self, dir: DirHandle, name: &str) -> Result<(), FsError> {
        self.mutations
            .borrow_mut()
            .push(format!("remove_in:{name}"));
        if self.fail_remove.contains(name) {
            return Err(FsError::new(
                FsErrorKind::Other,
                String::from("injected remove failure"),
            ));
        }
        self.inner.remove_in(dir, name)
    }
    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        self.mutations
            .borrow_mut()
            .push(format!("rename_in:{from}->{to}"));
        self.inner.rename_in(dir, from, to)
    }
    fn remove_dir_all_in(&mut self, dir: DirHandle, name: &str) -> Result<(), FsError> {
        self.mutations
            .borrow_mut()
            .push(format!("remove_dir_all_in:{name}"));
        self.inner.remove_dir_all_in(dir, name)
    }
    fn supports_rename_in(&self) -> bool {
        self.inner.supports_rename_in()
    }
    fn supports_remove_dir_all_in(&self) -> bool {
        self.inner.supports_remove_dir_all_in()
    }
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.reads.borrow_mut().push(String::from(path));
        if self.fail_reads.contains(path) {
            return Err(FsError::new(
                FsErrorKind::Other,
                String::from("injected read failure"),
            ));
        }
        self.inner.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.reads.borrow_mut().push(String::from(path));
        self.inner.read_at(path, window)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.mutations
            .borrow_mut()
            .push(format!("create_dir_all:{path}"));
        self.inner.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.mutations
            .borrow_mut()
            .push(format!("create_new:{path}"));
        self.inner.create_new(path, bytes, access)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.mutations.borrow_mut().push(format!("append:{path}"));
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
        self.mutations
            .borrow_mut()
            .push(format!("remove_file:{path}"));
        self.inner.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.mutations
            .borrow_mut()
            .push(format!("remove_dir_all:{path}"));
        self.inner.remove_dir_all(path)
    }
}

fn run_id(raw: &str) -> RunId {
    RunId::parse(raw).expect("valid run id")
}

fn setup_fs() -> (TracingFs, DirHandle) {
    let mut inner = MemoryFilesystem::new(UnixNanos::new(0));
    inner.create_dir_all(DIR, Access::OwnerOnly).unwrap();
    let dir = inner.open_dir(DIR).unwrap();
    (TracingFs::new(inner), dir)
}

fn anchor_for(run: &str, pass: &str) -> RecoveryAnchor {
    RecoveryAnchor::new(run_id(run), ReceiptCustody::Repository, pass).unwrap()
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

fn receipt_subject(slot: &str, target: &str) -> RetentionSubject {
    RetentionSubject {
        slot: String::from(slot),
        kind: String::from("receipt"),
        run: Some(String::from(target)),
        tool: Some(String::from("demo")),
        unit: None,
        id: None,
        extra: Map::new(),
    }
}

fn intended_record(
    run: &str,
    seq: i64,
    pass: &str,
    subjects: Vec<RetentionSubject>,
) -> ReceiptRetention {
    ReceiptRetention {
        event: String::from("receipt.retention"),
        t: 1_796_181_228_000,
        seq,
        run: String::from(run),
        phase: ReceiptRetentionPhase::Intended,
        pass: Some(String::from(pass)),
        policy: Some(test_policy()),
        custody: Some(String::from("repository-receipts")),
        subjects: Some(subjects),
        subject_count: None,
        persisted: Some(String::from(PERSISTED_WRITTEN)),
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
    }
}

fn counts_intended_record(run: &str, seq: i64, pass: &str, count: i64) -> ReceiptRetention {
    let mut rec = intended_record(run, seq, pass, Vec::new());
    rec.subjects = None;
    rec.subject_count = Some(count);
    rec
}

fn observed_record(
    run: &str,
    seq: i64,
    of_run: &str,
    of_seq: i64,
    slot: &str,
    part_outcome: RetentionPartOutcomeOutcome,
) -> ReceiptRetention {
    let derived = match part_outcome {
        RetentionPartOutcomeOutcome::ObservedAbsent => RetentionOutcomeOutcome::ObservedAbsent,
        RetentionPartOutcomeOutcome::ObservedPresent => RetentionOutcomeOutcome::ObservedPresent,
        RetentionPartOutcomeOutcome::Unknown => RetentionOutcomeOutcome::Unknown,
    };
    ReceiptRetention {
        event: String::from("receipt.retention"),
        t: 1_796_181_228_100,
        seq,
        run: String::from(run),
        phase: ReceiptRetentionPhase::Observed,
        pass: None,
        policy: None,
        custody: None,
        subjects: None,
        subject_count: None,
        persisted: None,
        of: Some(RecordId {
            run: String::from(of_run),
            seq: of_seq,
            extra: Map::new(),
        }),
        outcomes: Some(vec![RetentionOutcome {
            slot: String::from(slot),
            outcome: derived,
            parts: vec![
                RetentionPartOutcome {
                    part: String::from("receipt"),
                    outcome: part_outcome,
                    extra: Map::new(),
                },
                RetentionPartOutcome {
                    part: String::from("sidecars"),
                    outcome: part_outcome,
                    extra: Map::new(),
                },
            ],
            extra: Map::default(),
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
    }
}

fn jsonl(records: &[ReceiptRetention]) -> Vec<u8> {
    let mut out = Vec::new();
    for rec in records {
        let mut line = serde_json::to_vec(rec).unwrap();
        line.push(b'\n');
        out.extend_from_slice(&line);
    }
    out
}

fn default_recovery_input(pass_token: &str, faults: RecoveryFaultPlan) -> RecoveryInput<'_> {
    RecoveryInput {
        run: run_id(RUN_RECOVER),
        custody: ReceiptCustody::Repository,
        dir_path: DIR,
        pass_token,
        t: 1_796_181_229_000,
        first_seq: 50,
        faults,
    }
}

fn exists_in(fs: &TracingFs, dir: DirHandle, name: &str) -> bool {
    fs.inner.metadata_in(dir, name).is_ok()
}

#[test]
fn destructive_managed_retention_stays_disabled_until_t11f() {
    const {
        assert!(!DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE);
    }
}

#[test]
fn invariant_1_operator_move_uses_no_replace_rename_and_never_overwrites_anchor() {
    let (mut fs, dir) = setup_fs();
    let anchor = anchor_for(RUN_A, "pass/1");
    let target = abandoned_anchor_name(&anchor);
    assert!(is_abandoned_anchor_name(&target));
    assert!(!is_abandoned_anchor_name(LOCK_NAME));

    fs.create_new_in(dir, LOCK_NAME, &anchor.encode(), Access::OwnerOnly)
        .unwrap();
    // Moving to an invalid name refuses.
    assert_eq!(
        move_abandoned_anchor(&mut fs, dir, "not-abandoned"),
        Err(AbandonError::InvalidTargetName)
    );
    // Moving to an occupied target refuses without replacing.
    fs.create_new_in(dir, &target, b"existing", Access::OwnerOnly)
        .unwrap();
    assert_eq!(
        move_abandoned_anchor(&mut fs, dir, &target),
        Err(AbandonError::TargetExists)
    );
    assert_eq!(fs.inner.read_in(dir, &target).unwrap(), b"existing");
    assert_eq!(fs.inner.read_in(dir, LOCK_NAME).unwrap(), anchor.encode());

    // Moving to a fresh name succeeds via rename_in (no-replace).
    let fresh = abandoned_anchor_name(&anchor_for(RUN_A, "pass-2"));
    fs.clear_trace();
    assert_eq!(move_abandoned_anchor(&mut fs, dir, &fresh), Ok(()));
    assert_eq!(
        fs.mutations(),
        vec![format!("rename_in:{LOCK_NAME}->{fresh}")]
    );
    assert!(!exists_in(&fs, dir, LOCK_NAME));
    assert_eq!(fs.inner.read_in(dir, &fresh).unwrap(), anchor.encode());
}

#[test]
fn invariant_2_undecodable_unknown_version_missing_unreadable_and_malformed_evidence_obstruct() {
    // 1. Undecodable anchor.
    {
        let (mut fs, dir) = setup_fs();
        let ab = abandoned_anchor_name(&anchor_for(RUN_A, "bad"));
        fs.create_new_in(dir, &ab, b"{truncated", Access::OwnerOnly)
            .unwrap();
        let report = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
            |_| WriteDisposition::Succeeded,
        );
        assert!(matches!(
            report.status,
            RecoveryStatus::Obstructed(ObstructionKind::AnchorUndecodable { .. })
        ));
        assert!(exists_in(&fs, dir, &ab));
        assert_eq!(report.subject_mutations, 0);
        assert_eq!(report.exit_status, Some(4));
    }
    // 2. Unknown version anchor.
    {
        let (mut fs, dir) = setup_fs();
        let ab = abandoned_anchor_name(&anchor_for(RUN_A, "v99"));
        let bytes = br#"{"version":99,"future":true}
"#;
        fs.create_new_in(dir, &ab, bytes, Access::OwnerOnly)
            .unwrap();
        let report = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input("rec-2", RecoveryFaultPlan::default()),
            |_| WriteDisposition::Succeeded,
        );
        assert!(matches!(
            report.status,
            RecoveryStatus::Obstructed(ObstructionKind::AnchorUnknownVersion { ref version, .. })
            if version == "99"
        ));
        assert!(exists_in(&fs, dir, &ab));
    }
    // 3. Named receipt missing.
    {
        let (mut fs, dir) = setup_fs();
        let a = anchor_for(RUN_A, "p1");
        let ab = abandoned_anchor_name(&a);
        fs.create_new_in(dir, &ab, &a.encode(), Access::OwnerOnly)
            .unwrap();
        let report = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input("rec-3", RecoveryFaultPlan::default()),
            |_| WriteDisposition::Succeeded,
        );
        assert!(matches!(
            report.status,
            RecoveryStatus::Obstructed(ObstructionKind::ReceiptMissing { .. })
        ));
        assert!(exists_in(&fs, dir, &ab));
    }
    // 4. Named receipt unreadable.
    {
        let (mut fs, dir) = setup_fs();
        let a = anchor_for(RUN_A, "p1");
        let ab = abandoned_anchor_name(&a);
        let rcpt = a.receipt_file();
        fs.create_new_in(dir, &ab, &a.encode(), Access::OwnerOnly)
            .unwrap();
        fs.create_new_in(dir, &rcpt, b"", Access::OwnerOnly)
            .unwrap();
        fs.fail_reads.insert(rcpt);
        let report = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input("rec-4", RecoveryFaultPlan::default()),
            |_| WriteDisposition::Succeeded,
        );
        assert!(matches!(
            report.status,
            RecoveryStatus::Obstructed(ObstructionKind::ReceiptUnreadable { .. })
        ));
        assert!(exists_in(&fs, dir, &ab));
    }
    // 5. Named receipt malformed (complete line is not valid JSON).
    {
        let (mut fs, dir) = setup_fs();
        let a = anchor_for(RUN_A, "p1");
        let ab = abandoned_anchor_name(&a);
        let rcpt = a.receipt_file();
        fs.create_new_in(dir, &ab, &a.encode(), Access::OwnerOnly)
            .unwrap();
        fs.create_new_in(dir, &rcpt, b"{not json}\n", Access::OwnerOnly)
            .unwrap();
        let report = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input("rec-5", RecoveryFaultPlan::default()),
            |_| WriteDisposition::Succeeded,
        );
        assert!(matches!(
            report.status,
            RecoveryStatus::Obstructed(ObstructionKind::ReceiptMalformed { .. })
        ));
        assert!(exists_in(&fs, dir, &ab));
    }
}

#[test]
fn invariant_3_held_lock_of_any_age_stops_recovery_without_reading_anything() {
    let (mut fs, dir) = setup_fs();
    let held = anchor_for(RUN_A, "active");
    let ab = abandoned_anchor_name(&anchor_for(RUN_B, "old"));
    fs.create_new_in(dir, LOCK_NAME, &held.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(
        dir,
        &ab,
        &anchor_for(RUN_B, "old").encode(),
        Access::OwnerOnly,
    )
    .unwrap();
    fs.clear_trace();

    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
        |_| panic!("must not append when locked"),
    );

    assert_eq!(report.status, RecoveryStatus::Locked);
    assert!(fs.reads().is_empty(), "must not read any file when locked");
    assert!(exists_in(&fs, dir, LOCK_NAME));
    assert!(exists_in(&fs, dir, &ab));
    assert_eq!(report.lock_left, Some(format!("{DIR}/{LOCK_NAME}")));
}

#[test]
fn invariant_4_recovery_holds_retention_lock_before_reading_abandoned_anchor() {
    let (mut fs, dir) = setup_fs();
    let a = anchor_for(RUN_A, "p1");
    let ab = abandoned_anchor_name(&a);
    let rcpt = a.receipt_file();
    fs.create_new_in(dir, &ab, &a.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(dir, &rcpt, b"", Access::OwnerOnly)
        .unwrap();

    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
        |_| WriteDisposition::Succeeded,
    );

    assert_eq!(report.status, RecoveryStatus::Completed);
    assert_eq!(report.steps.first(), Some(&RecoveryStep::LockAcquired));
    let lock_pos = report
        .steps
        .iter()
        .position(|s| *s == RecoveryStep::LockAcquired)
        .unwrap();
    let decode_pos = report
        .steps
        .iter()
        .position(|s| matches!(s, RecoveryStep::AnchorDecoded { .. }))
        .unwrap();
    assert!(lock_pos < decode_pos);
    assert!(report.retired_anchors.contains(&ab));
    assert!(!exists_in(&fs, dir, LOCK_NAME));
}

#[test]
fn invariant_5_and_6_two_abandoned_anchors_one_settled_other_both_orders() {
    // Anchor A (RUN_A) has intent (RUN_A, seq=10).
    // Anchor B (RUN_B) has no intent of its own, and its receipt RUN_B.jsonl holds the
    // settlement of A's intent.
    for reverse in [false, true] {
        let (mut fs, dir) = setup_fs();
        let a = anchor_for(RUN_A, "pass-a");
        let b = anchor_for(RUN_B, "pass-b");
        let ab_a = abandoned_anchor_name(&a);
        let ab_b = abandoned_anchor_name(&b);

        let intent_a =
            intended_record(RUN_A, 10, "pass-a", vec![receipt_subject("s1", TARGET_RUN)]);
        let settled_a_in_b = observed_record(
            RUN_B,
            20,
            RUN_A,
            10,
            "s1",
            RetentionPartOutcomeOutcome::ObservedAbsent,
        );

        fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
            .unwrap();
        fs.create_new_in(dir, &ab_b, &b.encode(), Access::OwnerOnly)
            .unwrap();
        fs.create_new_in(
            dir,
            &a.receipt_file(),
            &jsonl(&[intent_a]),
            Access::OwnerOnly,
        )
        .unwrap();
        fs.create_new_in(
            dir,
            &b.receipt_file(),
            &jsonl(&[settled_a_in_b]),
            Access::OwnerOnly,
        )
        .unwrap();

        let order = if reverse {
            vec![ab_b.clone(), ab_a.clone()]
        } else {
            vec![ab_a.clone(), ab_b.clone()]
        };

        let mut appended = 0usize;
        let report1 = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input(
                "rec-1",
                RecoveryFaultPlan {
                    anchor_order: Some(order),
                    ..RecoveryFaultPlan::default()
                },
            ),
            |_| {
                appended += 1;
                WriteDisposition::Succeeded
            },
        );

        assert_eq!(report1.status, RecoveryStatus::Completed);
        assert_eq!(
            appended, 0,
            "must recognize existing settlement in both orders"
        );
        assert_eq!(report1.recognized_settlements.len(), 1);
        assert_eq!(report1.settled_intents, []);

        if reverse {
            // When B is considered before A, B locates A's settlement and MUST stay while A exists.
            assert!(
                report1
                    .retained_anchors
                    .contains(&(ab_b.clone(), RetainReason::SettlementLocator))
            );
            assert!(report1.retired_anchors.contains(&ab_a));
            assert!(exists_in(&fs, dir, &ab_b));
            assert!(!exists_in(&fs, dir, &ab_a));

            // Repeating recovery retires B now that A is gone.
            let report2 = recover_custody(
                &mut fs,
                dir,
                &default_recovery_input("rec-2", RecoveryFaultPlan::default()),
                |_| panic!("no new settlement expected"),
            );
            assert_eq!(report2.status, RecoveryStatus::Completed);
            assert!(report2.retired_anchors.contains(&ab_b));
            assert!(!exists_in(&fs, dir, &ab_b));
        } else {
            // When A is retired first, B has nothing left to locate and retires right after.
            assert!(report1.retired_anchors.contains(&ab_a));
            assert!(report1.retired_anchors.contains(&ab_b));
            assert!(!exists_in(&fs, dir, &ab_a));
            assert!(!exists_in(&fs, dir, &ab_b));
        }
    }
}

#[test]
fn invariant_5_and_6_anchor_removal_failure_without_crash_preserves_locator() {
    let (mut fs, dir) = setup_fs();
    let a = anchor_for(RUN_A, "pass-a");
    let b = anchor_for(RUN_B, "pass-b");
    let ab_a = abandoned_anchor_name(&a);
    let ab_b = abandoned_anchor_name(&b);

    let intent_a = intended_record(RUN_A, 10, "pass-a", vec![receipt_subject("s1", TARGET_RUN)]);
    let settled_a_in_b = observed_record(
        RUN_B,
        20,
        RUN_A,
        10,
        "s1",
        RetentionPartOutcomeOutcome::ObservedAbsent,
    );

    fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(dir, &ab_b, &b.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(
        dir,
        &a.receipt_file(),
        &jsonl(&[intent_a]),
        Access::OwnerOnly,
    )
    .unwrap();
    fs.create_new_in(
        dir,
        &b.receipt_file(),
        &jsonl(&[settled_a_in_b]),
        Access::OwnerOnly,
    )
    .unwrap();
    fs.fail_remove.insert(ab_a.clone());

    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input(
            "rec-1",
            RecoveryFaultPlan {
                anchor_order: Some(vec![ab_a.clone(), ab_b.clone()]),
                ..RecoveryFaultPlan::default()
            },
        ),
        |_| panic!("already settled"),
    );

    assert_eq!(report.status, RecoveryStatus::Completed);
    assert!(
        report
            .retained_anchors
            .contains(&(ab_a.clone(), RetainReason::RemoveFailed))
    );
    assert!(
        report
            .retained_anchors
            .contains(&(ab_b.clone(), RetainReason::SettlementLocator)),
        "B must stay because A could not be removed"
    );
    assert!(exists_in(&fs, dir, &ab_a));
    assert!(exists_in(&fs, dir, &ab_b));
}

#[test]
fn invariant_6_own_anchor_kept_when_needed_to_locate_written_settlement() {
    let (mut fs, dir) = setup_fs();
    let a = anchor_for(RUN_A, "pass-a");
    let ab_a = abandoned_anchor_name(&a);
    let intent_a = intended_record(RUN_A, 10, "pass-a", vec![receipt_subject("s1", TARGET_RUN)]);

    fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(
        dir,
        &a.receipt_file(),
        &jsonl(&[intent_a]),
        Access::OwnerOnly,
    )
    .unwrap();

    let mut written = Vec::new();
    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input(
            "rec-1",
            RecoveryFaultPlan {
                fail_retire: BTreeSet::from([ab_a.clone()]),
                ..RecoveryFaultPlan::default()
            },
        ),
        |obs| {
            written.push(obs.clone());
            WriteDisposition::Succeeded
        },
    );

    assert_eq!(report.status, RecoveryStatus::Completed);
    assert_eq!(written.len(), 1);
    assert!(exists_in(&fs, dir, &ab_a));
    assert!(
        exists_in(&fs, dir, LOCK_NAME),
        "own anchor must stay to locate settlement written for still-present abandoned anchor A"
    );
    assert!(
        report
            .retained_anchors
            .contains(&(String::from(LOCK_NAME), RetainReason::SettlementLocator))
    );
}

#[test]
fn invariant_8_and_9_recovery_only_looks_and_never_deletes_or_restores_subjects() {
    let (mut fs, dir) = setup_fs();
    let a = anchor_for(RUN_A, "pass-a");
    let ab_a = abandoned_anchor_name(&a);
    let intent_a = intended_record(RUN_A, 10, "pass-a", vec![receipt_subject("s1", TARGET_RUN)]);
    let quarantined = format!(".retention-0123456789abcdef0123456789abcdef-{TARGET_RUN}.held");

    fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(
        dir,
        &a.receipt_file(),
        &jsonl(&[intent_a]),
        Access::OwnerOnly,
    )
    .unwrap();
    fs.create_new_in(dir, &quarantined, b"leftover", Access::OwnerOnly)
        .unwrap();
    fs.clear_trace();

    let mut emitted = Vec::new();
    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
        |obs| {
            emitted.push(obs.clone());
            WriteDisposition::Succeeded
        },
    );

    assert_eq!(report.status, RecoveryStatus::Completed);
    assert_eq!(report.subject_mutations, 0);
    // Quarantined subject MUST remain untouched (neither deleted nor restored).
    assert!(exists_in(&fs, dir, &quarantined));
    assert!(!exists_in(&fs, dir, &format!("{TARGET_RUN}.jsonl")));
    // Only anchor-file create/remove mutations occurred.
    for m in fs.mutations() {
        assert!(
            m == format!("create_new_in:{LOCK_NAME}")
                || m == format!("remove_in:{ab_a}")
                || m == format!("remove_in:{LOCK_NAME}"),
            "unexpected mutation during recovery: {m}"
        );
    }
    // Invariant 9: settlement reports receipt part as observed_present (quarantined) and
    // sidecars part as observed_absent.
    let outcomes = emitted[0].outcomes.as_ref().unwrap();
    assert_eq!(outcomes.len(), 1);
    assert_eq!(
        outcomes[0].outcome,
        RetentionOutcomeOutcome::ObservedPresent
    );
    assert_eq!(
        outcomes[0]
            .parts
            .iter()
            .find(|p| p.part == "receipt")
            .unwrap()
            .outcome,
        RetentionPartOutcomeOutcome::ObservedPresent
    );
    assert_eq!(
        outcomes[0]
            .parts
            .iter()
            .find(|p| p.part == "sidecars")
            .unwrap()
            .outcome,
        RetentionPartOutcomeOutcome::ObservedAbsent
    );
}

#[test]
fn invariant_10_search_bounded_by_anchors_and_orphan_intent_not_opened() {
    let (mut fs, dir) = setup_fs();
    let a = anchor_for(RUN_A, "pass-a");
    let ab_a = abandoned_anchor_name(&a);
    let intent_a = intended_record(RUN_A, 10, "pass-a", vec![receipt_subject("s1", TARGET_RUN)]);
    let orphan_intent = intended_record(
        UNRELATED_RUN,
        99,
        "orphan-pass",
        vec![receipt_subject("s9", TARGET_RUN)],
    );
    let orphan_file = format!("{UNRELATED_RUN}.jsonl");

    fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(
        dir,
        &a.receipt_file(),
        &jsonl(&[intent_a]),
        Access::OwnerOnly,
    )
    .unwrap();
    fs.create_new_in(
        dir,
        &orphan_file,
        &jsonl(&[orphan_intent]),
        Access::OwnerOnly,
    )
    .unwrap();
    fs.clear_trace();

    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
        |_| WriteDisposition::Succeeded,
    );

    assert_eq!(report.status, RecoveryStatus::Completed);
    assert_eq!(report.receipts_opened, vec![a.receipt_file()]);
    assert!(
        !fs.reads().contains(&orphan_file),
        "recovery must never open receipts not named by an anchor"
    );
}

#[test]
fn invariant_11_counts_only_intent_recovers_as_all_unknown() {
    let (mut fs, dir) = setup_fs();
    let a = anchor_for(RUN_A, "counts-pass");
    let ab_a = abandoned_anchor_name(&a);
    let intent = counts_intended_record(RUN_A, 10, "counts-pass", 5);

    fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(dir, &a.receipt_file(), &jsonl(&[intent]), Access::OwnerOnly)
        .unwrap();

    let mut emitted = Vec::new();
    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
        |obs| {
            emitted.push(obs.clone());
            WriteDisposition::Succeeded
        },
    );

    assert_eq!(report.status, RecoveryStatus::Completed);
    assert_eq!(emitted.len(), 1);
    assert_eq!(emitted[0].outcomes, None);
    assert_eq!(emitted[0].absent_count, Some(0));
    assert_eq!(emitted[0].present_count, Some(0));
    assert_eq!(emitted[0].unknown_count, Some(5));
}

#[test]
fn legacy_lock_recognized_without_treating_as_anchor() {
    let (mut fs, dir) = setup_fs();
    let legacy_bytes = format!("{RUN_A}.jsonl\n").into_bytes();
    let ab = String::from(".retention.abandoned-legacy.lock");
    fs.create_new_in(dir, &ab, &legacy_bytes, Access::OwnerOnly)
        .unwrap();

    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
        |_| panic!("must not emit observed for legacy lock"),
    );

    assert!(
        matches!(report.status, RecoveryStatus::LegacyLock(ref l) if l.run().as_str() == RUN_A)
    );
    assert_eq!(report.legacy_locks.len(), 1);
    assert_eq!(report.subject_mutations, 0);
    assert!(exists_in(&fs, dir, &ab));
}

#[test]
fn golden_abandoned_anchor_recovers_to_settlement_and_is_idempotent_when_repeated() {
    let (mut fs, dir) = setup_fs();
    let a = anchor_for(RUN_A, "pass-1");
    let ab_a = abandoned_anchor_name(&a);
    let intent = intended_record(RUN_A, 10, "pass-1", vec![receipt_subject("s1", TARGET_RUN)]);

    fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(dir, &a.receipt_file(), &jsonl(&[intent]), Access::OwnerOnly)
        .unwrap();

    let mut settled = Vec::new();
    let report1 = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
        |obs| {
            settled.push(obs.clone());
            WriteDisposition::Succeeded
        },
    );
    assert_eq!(report1.status, RecoveryStatus::Completed);
    assert_eq!(settled.len(), 1);
    assert_eq!(report1.settled_intents.len(), 1);
    assert!(report1.retired_anchors.contains(&ab_a));
    assert!(!exists_in(&fs, dir, LOCK_NAME));

    // Repeat recovery: nothing left to settle or retire.
    let report2 = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-2", RecoveryFaultPlan::default()),
        |_| panic!("second recovery must not emit a second settlement"),
    );
    assert_eq!(report2.status, RecoveryStatus::Completed);
    assert_eq!(report2.abandoned_anchors_found, Vec::<String>::new());
    assert_eq!(report2.settled_intents, []);
}

#[test]
fn recovery_stopped_at_every_point_then_repeated_leaves_at_most_one_settlement() {
    let a = anchor_for(RUN_A, "pass-1");
    let ab_a = abandoned_anchor_name(&a);
    let intent_id = RecordId {
        run: String::from(RUN_A),
        seq: 10,
        extra: Map::new(),
    };
    let stops = [
        RecoveryStopPoint::AfterLockAcquired,
        RecoveryStopPoint::AfterListing,
        RecoveryStopPoint::AfterReadingAnchors,
        RecoveryStopPoint::AfterObservedAppend {
            intent: intent_id.clone(),
        },
        RecoveryStopPoint::BeforeAnchorRetire {
            anchor_file: ab_a.clone(),
        },
        RecoveryStopPoint::AfterAnchorRetire {
            anchor_file: ab_a.clone(),
        },
    ];

    for stop in stops {
        let (mut fs, dir) = setup_fs();
        let intent = intended_record(RUN_A, 10, "pass-1", vec![receipt_subject("s1", TARGET_RUN)]);
        fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
            .unwrap();
        fs.create_new_in(dir, &a.receipt_file(), &jsonl(&[intent]), Access::OwnerOnly)
            .unwrap();

        let rec_rcpt = format!("{RUN_RECOVER}.jsonl");
        let mut settlements_written = 0usize;
        let mut written_bytes = Vec::new();
        let report1 = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input(
                "rec-1",
                RecoveryFaultPlan {
                    stop_at: Some(stop.clone()),
                    ..RecoveryFaultPlan::default()
                },
            ),
            |obs| {
                settlements_written += 1;
                let mut line = serde_json::to_vec(obs).unwrap();
                line.push(b'\n');
                written_bytes.extend_from_slice(&line);
                WriteDisposition::Succeeded
            },
        );
        assert_eq!(report1.status, RecoveryStatus::Stopped(stop.clone()));
        assert!(exists_in(&fs, dir, LOCK_NAME));
        if !written_bytes.is_empty() {
            fs.inner
                .create_new_in(dir, &rec_rcpt, &written_bytes, Access::OwnerOnly)
                .unwrap();
        }

        // Simulate operator moving the stopped recovery's anchor aside before retrying.
        let rec_ab = abandoned_anchor_name(&anchor_for(RUN_RECOVER, "rec-1"));
        move_abandoned_anchor(&mut fs, dir, &rec_ab).unwrap();

        // Ensure recovering receipt exists if recovery wrote nothing to it yet.
        if fs.inner.metadata_in(dir, &rec_rcpt).is_err() {
            fs.inner
                .create_new_in(dir, &rec_rcpt, b"", Access::OwnerOnly)
                .unwrap();
        }

        let report2 = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input("rec-2", RecoveryFaultPlan::default()),
            |_| {
                settlements_written += 1;
                WriteDisposition::Succeeded
            },
        );
        assert_eq!(report2.status, RecoveryStatus::Completed);
        assert_eq!(
            settlements_written, 1,
            "stop point {stop:?} followed by retry must yield exactly one settlement"
        );
    }
}

#[test]
fn torn_final_line_in_receipt_ignored_per_table_5c() {
    let (mut fs, dir) = setup_fs();
    let a = anchor_for(RUN_A, "pass-1");
    let ab_a = abandoned_anchor_name(&a);
    let mut bytes = jsonl(&[intended_record(
        RUN_A,
        10,
        "pass-1",
        vec![receipt_subject("s1", TARGET_RUN)],
    )]);
    // Append a torn final line (no trailing newline).
    bytes.extend_from_slice(br#"{"event":"receipt.retention","phase":"obser"#);
    fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(dir, &a.receipt_file(), &bytes, Access::OwnerOnly)
        .unwrap();

    let mut emitted = 0usize;
    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
        |_| {
            emitted += 1;
            WriteDisposition::Succeeded
        },
    );

    assert_eq!(report.status, RecoveryStatus::Completed);
    assert_eq!(emitted, 1, "torn observed line is no record per Table 5c");
}

#[test]
fn settlement_reference_matches_by_run_and_seq_ignoring_extra_members() {
    let (mut fs, dir) = setup_fs();
    let a = anchor_for(RUN_A, "pass-1");
    let ab_a = abandoned_anchor_name(&a);
    let intent = intended_record(RUN_A, 10, "pass-1", vec![receipt_subject("s1", TARGET_RUN)]);
    let mut obs = observed_record(
        RUN_A,
        11,
        RUN_A,
        10,
        "s1",
        RetentionPartOutcomeOutcome::ObservedAbsent,
    );
    if let Some(ref mut of) = obs.of {
        of.extra
            .insert(String::from("note"), serde_json::json!("forward-compat"));
    }
    let bytes = jsonl(&[intent, obs]);
    fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(dir, &a.receipt_file(), &bytes, Access::OwnerOnly)
        .unwrap();

    let mut emitted = 0usize;
    let report = recover_custody(
        &mut fs,
        dir,
        &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
        |_| {
            emitted += 1;
            WriteDisposition::Succeeded
        },
    );

    assert_eq!(report.status, RecoveryStatus::Completed);
    assert_eq!(
        emitted, 0,
        "existing settlement with extra member on `of` must be recognized"
    );
    assert_eq!(report.recognized_settlements.len(), 1);
    assert_eq!(report.recognized_settlements[0].run, RUN_A);
    assert_eq!(report.recognized_settlements[0].seq, 10);
}

#[test]
fn unsupported_retention_schema_obstructs_recovery() {
    let cases = [
        ("parley-vous.other", "1.0.0"),
        (ReceiptRetention::SCHEMA_ID, "2.0.0"),
    ];
    for (id, version) in cases {
        let (mut fs, dir) = setup_fs();
        let a = anchor_for(RUN_A, "pass-1");
        let ab_a = abandoned_anchor_name(&a);
        let mut intent =
            intended_record(RUN_A, 10, "pass-1", vec![receipt_subject("s1", TARGET_RUN)]);
        intent.schema = SchemaRef {
            id: String::from(id),
            version: String::from(version),
        };
        let bytes = jsonl(&[intent]);
        fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
            .unwrap();
        fs.create_new_in(dir, &a.receipt_file(), &bytes, Access::OwnerOnly)
            .unwrap();

        let report = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
            |_| panic!("must not write settlement for unsupported schema"),
        );

        assert!(
            matches!(
                report.status,
                RecoveryStatus::Obstructed(ObstructionKind::ReceiptMalformed { .. })
            ),
            "expected ReceiptMalformed for schema ({id}, {version}), got {:?}",
            report.status
        );
        assert!(exists_in(&fs, dir, &ab_a), "abandoned anchor must remain");
    }
}

#[test]
fn abandoned_anchor_name_fits_component_limit_for_max_pass() {
    let max_pass_a = "a".repeat(crate::write::retain::anchor::MAX_PASS_BYTES);
    let max_pass_b = format!(
        "{}b",
        "a".repeat(crate::write::retain::anchor::MAX_PASS_BYTES - 1)
    );
    let anchor_a = anchor_for(RUN_A, &max_pass_a);
    let anchor_b = anchor_for(RUN_A, &max_pass_b);

    let name_a = abandoned_anchor_name(&anchor_a);
    let name_b = abandoned_anchor_name(&anchor_b);

    assert!(
        name_a.len() <= 255,
        "abandoned anchor name must fit 255-byte component limit, got {}",
        name_a.len()
    );
    assert!(is_abandoned_anchor_name(&name_a));
    assert_ne!(name_a, name_b);
}

#[test]
fn abandoned_anchor_name_rejects_directory_components() {
    let (mut fs, dir) = setup_fs();
    fs.create_new_in(dir, LOCK_NAME, b"held", Access::OwnerOnly)
        .unwrap();

    for bad in [
        ".retention.abandoned-sub/item.lock",
        ".retention.abandoned-sub\\item.lock",
        ".retention.abandoned-...lock",
        ".retention.abandoned-..lock",
        ".retention.abandoned-bad\0name.lock",
        ".",
        "..",
        "../.retention.abandoned-a.lock",
    ] {
        assert!(!is_abandoned_anchor_name(bad), "must reject {bad:?}");
        assert_eq!(
            move_abandoned_anchor(&mut fs, dir, bad),
            Err(AbandonError::InvalidTargetName),
            "move_abandoned_anchor must reject {bad:?}"
        );
    }
    assert!(exists_in(&fs, dir, LOCK_NAME));
}

#[test]
fn out_of_bounds_retention_counts_obstruct_recovery() {
    let mut bad_intent_neg = counts_intended_record(RUN_A, 10, "pass-1", -1);
    bad_intent_neg.subject_count = Some(-1);
    let bad_intent_zero = counts_intended_record(RUN_A, 10, "pass-1", 0);
    let mut bad_seq = counts_intended_record(RUN_A, 0, "pass-1", 1);
    bad_seq.seq = 0;

    let mut bad_observed = observed_record(
        RUN_A,
        11,
        RUN_A,
        10,
        "s1",
        RetentionPartOutcomeOutcome::Unknown,
    );
    bad_observed.outcomes = None;
    bad_observed.absent_count = Some(0);
    bad_observed.present_count = Some(0);
    bad_observed.unknown_count = Some(-1);

    let cases: [(&str, Vec<ReceiptRetention>); 4] = [
        ("negative subject_count", vec![bad_intent_neg]),
        ("zero subject_count", vec![bad_intent_zero]),
        ("zero seq", vec![bad_seq]),
        (
            "negative unknown_count",
            vec![counts_intended_record(RUN_A, 10, "pass-1", 1), bad_observed],
        ),
    ];

    for (label, records) in cases {
        let (mut fs, dir) = setup_fs();
        let a = anchor_for(RUN_A, "pass-1");
        let ab_a = abandoned_anchor_name(&a);
        let bytes = jsonl(&records);
        fs.create_new_in(dir, &ab_a, &a.encode(), Access::OwnerOnly)
            .unwrap();
        fs.create_new_in(dir, &a.receipt_file(), &bytes, Access::OwnerOnly)
            .unwrap();

        let report = recover_custody(
            &mut fs,
            dir,
            &default_recovery_input("rec-1", RecoveryFaultPlan::default()),
            |_| panic!("must not write settlement for out-of-bounds record ({label})"),
        );

        assert!(
            matches!(
                report.status,
                RecoveryStatus::Obstructed(ObstructionKind::ReceiptMalformed { .. })
            ),
            "expected ReceiptMalformed for {label}, got {:?}",
            report.status
        );
        assert!(
            exists_in(&fs, dir, &ab_a),
            "abandoned anchor must remain for {label}"
        );
    }
}

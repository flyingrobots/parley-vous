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
use core::cell::Cell;

use serde_json::Map;

use super::{
    AnchorObstructionReason, CROSS_CUSTODY_LOCK_NAME, Channel, ChannelDecision,
    CrossCustodyObstruction, CustodyDir, GuardedDeleteOutcome, HistoryCustodies, HistoryPassInput,
    HistoryPassStatus, ManagedCustody, ReceiptObstructionReason, ReceiptRef, RecordForm,
    check_channel_disclosure, check_cross_custody, guarded_delete_receipt, run_history_pass,
    run_history_pass_production,
};
use crate::memory::MemoryFilesystem;
use crate::messages::{PolicyRef, RetentionPolicy, RetentionSubject};
use crate::port::{Access, Filesystem, FsErrorKind, UnixNanos};
use crate::write::RunId;
use crate::write::retain::LOCK_NAME;
use crate::write::retain::anchor::{ReceiptCustody, RecoveryAnchor};
use crate::write::retain::witnessed::{
    DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE, FaultPlan, PassStep, StopPoint, WriteDisposition,
};

const REPO_DIR: &str = "/work/.parley-vous/receipts";
const STATE_DIR: &str = "/state/parley-vous/receipts";
const HISTORY_DIR: &str = "/work/.parley-vous/history";

const RUN_STR: &str = "01K1A000000000000000000001";
const OTHER_RUN_STR: &str = "01K1A000000000000000000002";
const THIRD_RUN_STR: &str = "01K1A000000000000000000003";

const VALID_RECEIPT_LINE: &[u8] =
    b"{\"event\":\"receipt.head\",\"t\":1,\"seq\":1,\"run\":\"01K1A000000000000000000001\"}\n";

fn run_id(raw: &str) -> RunId {
    RunId::parse(raw).expect("valid run id")
}

fn setup_custodies() -> (MemoryFilesystem, CustodyDir, CustodyDir, CustodyDir) {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    for path in [REPO_DIR, STATE_DIR, HISTORY_DIR] {
        fs.create_dir_all(path, Access::OwnerOnly).unwrap();
    }
    let repo = CustodyDir {
        custody: ManagedCustody::RepositoryReceipts,
        dir: fs.open_dir(REPO_DIR).unwrap(),
        path: String::from(REPO_DIR),
    };
    let state = CustodyDir {
        custody: ManagedCustody::StateReceipts,
        dir: fs.open_dir(STATE_DIR).unwrap(),
        path: String::from(STATE_DIR),
    };
    let history = CustodyDir {
        custody: ManagedCustody::History,
        dir: fs.open_dir(HISTORY_DIR).unwrap(),
        path: String::from(HISTORY_DIR),
    };
    (fs, repo, state, history)
}

fn test_policy() -> RetentionPolicy {
    RetentionPolicy {
        policy: PolicyRef {
            id: String::from("test.history-keep"),
            version: String::from("1.0.0"),
            extra: Map::new(),
        },
        parameters: Map::new(),
        extra: Map::new(),
    }
}

fn segment_subject(slot: &str, unit: &str) -> RetentionSubject {
    RetentionSubject {
        slot: String::from(slot),
        kind: String::from("segment"),
        run: None,
        tool: None,
        unit: Some(String::from(unit)),
        id: None,
        extra: Map::new(),
    }
}

fn default_history_input(pass_token: &str, faults: FaultPlan) -> HistoryPassInput<'_> {
    HistoryPassInput {
        run: run_id(RUN_STR),
        acting_receipt_custody: ReceiptCustody::Repository,
        pass_token,
        policy: test_policy(),
        subjects: vec![segment_subject("seg-0", "2026-12-01.jsonl")],
        channel: Channel::ActingReceipt,
        subject_disclosable: vec![true],
        t: 1_796_181_228_333,
        intended_seq: 10,
        observed_seq: 11,
        faults,
    }
}

#[test]
fn golden_history_pass_writes_segment_records_under_lock() {
    let (mut fs, repo, state, history) = setup_custodies();
    fs.create_new_in(
        history.dir,
        "2026-12-01.jsonl",
        b"{\"event\":\"line\"}\n",
        Access::OwnerOnly,
    )
    .unwrap();
    let custodies = vec![repo, state, history.clone()];
    let mut used = BTreeSet::new();

    let report = run_history_pass(
        &mut fs,
        HistoryCustodies {
            history: &history,
            managed: &custodies,
        },
        &mut used,
        default_history_input("hist-pass-1", FaultPlan::default()),
        |fs, dir| {
            fs.remove_in(dir, "2026-12-01.jsonl").unwrap();
        },
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );

    assert_eq!(report.status, HistoryPassStatus::Completed);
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
    assert!(!report.anchor_left);
    assert!(report.intent_held);
    assert!(report.transition_ran);
    assert!(report.settled);
    assert_eq!(report.exit_status, Some(0));
    assert_eq!(report.step4_listings, 1);

    let intended = report.intended.expect("intended recorded");
    assert_eq!(intended.custody.as_deref(), Some("history"));
    assert_eq!(
        intended.subjects.as_ref().unwrap()[0].kind.as_str(),
        "segment"
    );
    assert_eq!(
        fs.read_in(history.dir, LOCK_NAME).unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn og56_history_pass_interruption_points() {
    let stop_cases = [
        (
            StopPoint::BeforeAnchorComplete,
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
            Some(4),
        ),
        (
            StopPoint::AfterIntendedBeforeTransition,
            true,
            false,
            false,
            None,
        ),
        (
            StopPoint::AfterTransitionBeforeLook,
            true,
            true,
            false,
            None,
        ),
        (
            StopPoint::AfterLookBeforeObserved,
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
            Some(0),
        ),
    ];

    for (stop_at, expect_anchor, expect_transition, expect_settled, expect_exit) in stop_cases {
        let (mut fs, repo, state, history) = setup_custodies();
        let custodies = vec![repo, state, history.clone()];
        let mut used = BTreeSet::new();
        let faults = FaultPlan {
            stop_at: Some(stop_at),
            ..FaultPlan::default()
        };

        let report = run_history_pass(
            &mut fs,
            HistoryCustodies {
                history: &history,
                managed: &custodies,
            },
            &mut used,
            default_history_input("hist-stop", faults),
            |_, _| {},
            |_| WriteDisposition::Succeeded,
            |_| WriteDisposition::Succeeded,
        );

        assert_eq!(
            report.status,
            HistoryPassStatus::Stopped(stop_at),
            "stop_at={stop_at:?}"
        );
        assert_eq!(report.anchor_left, expect_anchor, "stop_at={stop_at:?}");
        assert_eq!(
            report.transition_ran, expect_transition,
            "stop_at={stop_at:?}"
        );
        assert_eq!(report.settled, expect_settled, "stop_at={stop_at:?}");
        assert_eq!(report.exit_status, expect_exit, "stop_at={stop_at:?}");
    }

    // Step 6: anchor removal failure leaves anchor and reports lock_left.
    let (mut fs, repo, state, history) = setup_custodies();
    let custodies = vec![repo, state, history.clone()];
    let mut used = BTreeSet::new();
    let faults = FaultPlan {
        fail_anchor_remove: true,
        ..FaultPlan::default()
    };
    let report = run_history_pass(
        &mut fs,
        HistoryCustodies {
            history: &history,
            managed: &custodies,
        },
        &mut used,
        default_history_input("hist-rm-fail", faults),
        |_, _| {},
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(report.status, HistoryPassStatus::Completed);
    assert!(report.anchor_left);
    assert!(report.settled);
    assert_eq!(
        report.lock_left.as_deref(),
        Some("/work/.parley-vous/history/.retention.lock")
    );
    assert_eq!(report.exit_status, Some(0));
}

#[test]
fn og48_channel_disclosure_blocks_names_and_counts_only() {
    assert_eq!(
        check_channel_disclosure(
            Channel::ActingReceipt,
            RecordForm::Naming,
            &[("s1", true), ("s2", true)],
        ),
        ChannelDecision::Allowed
    );
    assert!(matches!(
        check_channel_disclosure(Channel::SharedStream, RecordForm::Naming, &[("s1", false)],),
        ChannelDecision::Denied {
            channel: Channel::SharedStream,
            record_form: RecordForm::Naming,
            ..
        }
    ));
    // Counts-only does NOT widen which channels a record may reach.
    assert!(matches!(
        check_channel_disclosure(
            Channel::SharedStream,
            RecordForm::CountsOnly,
            &[("s1", false)],
        ),
        ChannelDecision::Denied {
            channel: Channel::SharedStream,
            record_form: RecordForm::CountsOnly,
            ..
        }
    ));
    assert!(matches!(
        check_channel_disclosure(
            Channel::ActingReceipt,
            RecordForm::CountsOnly,
            &[("s1", false)],
        ),
        ChannelDecision::Denied {
            channel: Channel::ActingReceipt,
            record_form: RecordForm::CountsOnly,
            ..
        }
    ));
    assert!(matches!(
        check_channel_disclosure(
            Channel::ActingReceipt,
            RecordForm::Naming,
            &[("s1", true), ("s2", false)],
        ),
        ChannelDecision::Denied { .. }
    ));

    // A history pass denied by OG-48 must not take a lock or run its transition.
    let (mut fs, repo, state, history) = setup_custodies();
    let custodies = vec![repo, state, history.clone()];
    let mut used = BTreeSet::new();
    let mut input = default_history_input("hist-denied", FaultPlan::default());
    input.subject_disclosable = vec![false];
    let report = run_history_pass(
        &mut fs,
        HistoryCustodies {
            history: &history,
            managed: &custodies,
        },
        &mut used,
        input,
        |_, _| panic!("transition must not run when OG-48 denies disclosure"),
        |_| panic!("intent must not be written when OG-48 denies disclosure"),
        |_| panic!("observed must not be written when OG-48 denies disclosure"),
    );
    assert!(matches!(
        report.status,
        HistoryPassStatus::BlockedByChannelDisclosure(ChannelDecision::Denied { .. })
    ));
    assert!(!report.anchor_left);
    assert!(!report.transition_ran);
    assert_eq!(
        fs.read_in(history.dir, LOCK_NAME).unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn invariant_7_history_anchor_protects_receipt_and_catches_mid_pass_anchor() {
    let (mut fs, repo, state, history) = setup_custodies();
    let receipt_file = format!("{RUN_STR}.jsonl");
    fs.create_new_in(
        repo.dir,
        &receipt_file,
        VALID_RECEIPT_LINE,
        Access::OwnerOnly,
    )
    .unwrap();
    let anchor = RecoveryAnchor::new(run_id(RUN_STR), ReceiptCustody::Repository, "h-pass-1")
        .expect("valid anchor");
    let custodies = vec![repo.clone(), state, history.clone()];
    let target = ReceiptRef {
        custody: ManagedCustody::RepositoryReceipts,
        file: receipt_file.clone(),
    };

    // Case (a): history anchor already present before receipts pass checks -> spared.
    fs.create_new_in(history.dir, LOCK_NAME, &anchor.encode(), Access::OwnerOnly)
        .unwrap();
    let deleted = Cell::new(false);
    let outcome_a =
        guarded_delete_receipt(&mut fs, &custodies, &target, |_| {}, |_| deleted.set(true));
    assert_eq!(outcome_a, GuardedDeleteOutcome::SparedProtected);
    assert!(!deleted.get());

    // Case (b): anchor written in history BETWEEN check and deletion -> caught by re-check.
    fs.remove_in(history.dir, LOCK_NAME).unwrap();
    let anchor_bytes = anchor.encode();
    let history_dir_handle = history.dir;
    let deleted_b = Cell::new(false);
    let outcome_b = guarded_delete_receipt(
        &mut fs,
        &custodies,
        &target,
        |fs| {
            fs.create_new_in(
                history_dir_handle,
                LOCK_NAME,
                &anchor_bytes,
                Access::OwnerOnly,
            )
            .unwrap();
        },
        |_| deleted_b.set(true),
    );
    assert_eq!(outcome_b, GuardedDeleteOutcome::SparedProtected);
    assert!(!deleted_b.get());
}

#[test]
fn invariant_2_cross_custody_unreadable_anchor_stops_all_custodies() {
    let (mut fs, repo, state, history) = setup_custodies();
    // Place a truncated / undecodable anchor in history custody.
    fs.create_new_in(
        history.dir,
        LOCK_NAME,
        b"{\"version\":1,\"ru",
        Access::OwnerOnly,
    )
    .unwrap();
    let custodies = vec![repo.clone(), state.clone(), history.clone()];

    let check = check_cross_custody(&fs, &custodies);
    assert!(!check.destructive_allowed());
    assert!(matches!(
        check.obstructions.as_slice(),
        [CrossCustodyObstruction::UnreadableAnchor {
            anchor_custody: ManagedCustody::History,
            reason: AnchorObstructionReason::Undecodable(_),
            ..
        }]
    ));

    // Destructive pass in history is blocked.
    let mut used = BTreeSet::new();
    let hist_report = run_history_pass(
        &mut fs,
        HistoryCustodies {
            history: &history,
            managed: &custodies,
        },
        &mut used,
        default_history_input("h-obs", FaultPlan::default()),
        |_, _| panic!("must not run transition under obstruction"),
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );
    assert!(matches!(
        hist_report.status,
        HistoryPassStatus::BlockedByObstruction(_)
    ));

    // Destructive pass in repository-receipts and state-receipts are both blocked.
    for target_custody in [
        ManagedCustody::RepositoryReceipts,
        ManagedCustody::StateReceipts,
    ] {
        let target = ReceiptRef {
            custody: target_custody,
            file: format!("{OTHER_RUN_STR}.jsonl"),
        };
        let outcome = guarded_delete_receipt(
            &mut fs,
            &custodies,
            &target,
            |_| {},
            |_| panic!("must not delete in {target_custody:?} under obstruction"),
        );
        assert!(matches!(
            outcome,
            GuardedDeleteOutcome::BlockedByObstruction(_)
        ));
    }
}

#[test]
fn invariant_2_cross_custody_unreadable_named_receipt_stops_all_custodies() {
    let (mut fs, repo, state, history) = setup_custodies();
    let anchor = RecoveryAnchor::new(run_id(RUN_STR), ReceiptCustody::State, "h-state-1")
        .expect("valid anchor");
    // Readable anchor in history naming a receipt in state-receipts that does not exist (unreadable).
    fs.create_new_in(history.dir, LOCK_NAME, &anchor.encode(), Access::OwnerOnly)
        .unwrap();
    let custodies = vec![repo.clone(), state.clone(), history.clone()];

    let check = check_cross_custody(&fs, &custodies);
    assert!(!check.destructive_allowed());
    assert!(matches!(
        check.obstructions.as_slice(),
        [CrossCustodyObstruction::UnreadableNamedReceipt {
            anchor_custody: ManagedCustody::History,
            receipt_custody: ManagedCustody::StateReceipts,
            reason: ReceiptObstructionReason::ReadError(FsErrorKind::NotFound),
            ..
        }]
    ));

    // Blocked in every managed custody.
    for target_custody in [
        ManagedCustody::RepositoryReceipts,
        ManagedCustody::StateReceipts,
    ] {
        let target = ReceiptRef {
            custody: target_custody,
            file: format!("{OTHER_RUN_STR}.jsonl"),
        };
        let outcome = guarded_delete_receipt(
            &mut fs,
            &custodies,
            &target,
            |_| {},
            |_| panic!("must not delete in {target_custody:?} under named-receipt obstruction"),
        );
        assert!(matches!(
            outcome,
            GuardedDeleteOutcome::BlockedByObstruction(_)
        ));
    }
}

#[test]
fn invariant_10_cross_custody_opens_only_anchor_named_receipts_and_never_scans_history() {
    let (mut fs, repo, state, history) = setup_custodies();
    let anchored_file = format!("{RUN_STR}.jsonl");
    let unanchored_a = format!("{OTHER_RUN_STR}.jsonl");
    let unanchored_b = format!("{THIRD_RUN_STR}.jsonl");

    fs.create_new_in(
        repo.dir,
        &anchored_file,
        VALID_RECEIPT_LINE,
        Access::OwnerOnly,
    )
    .unwrap();
    fs.create_new_in(repo.dir, &unanchored_a, b"not json", Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(state.dir, &unanchored_b, b"not json", Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(
        history.dir,
        "2026-12-01.jsonl",
        b"not json history segment",
        Access::OwnerOnly,
    )
    .unwrap();

    let anchor = RecoveryAnchor::new(run_id(RUN_STR), ReceiptCustody::Repository, "bound-1")
        .expect("valid anchor");
    fs.create_new_in(history.dir, LOCK_NAME, &anchor.encode(), Access::OwnerOnly)
        .unwrap();

    let custodies = vec![repo, state, history];
    let check = check_cross_custody(&fs, &custodies);

    // No obstruction even though unanchored receipts and history segments are malformed:
    // invariant 10 guarantees they were never opened or scanned.
    assert!(check.destructive_allowed());
    assert!(!check.history_scanned);
    assert_eq!(check.listings_performed, custodies.len());
    assert_eq!(
        check.receipts_opened,
        vec![ReceiptRef {
            custody: ManagedCustody::RepositoryReceipts,
            file: anchored_file,
        }]
    );
}

#[test]
fn production_history_pass_blocked_with_no_destructive_calls_while_unestablished() {
    const {
        assert!(!DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE);
    }
    let (mut fs, repo, state, history) = setup_custodies();
    fs.create_new_in(
        history.dir,
        "2026-12-01.jsonl",
        b"{\"event\":\"line\"}\n",
        Access::OwnerOnly,
    )
    .unwrap();
    let custodies = vec![repo, state, history.clone()];
    let mut used = BTreeSet::new();

    let report = run_history_pass_production(
        &mut fs,
        HistoryCustodies {
            history: &history,
            managed: &custodies,
        },
        &mut used,
        default_history_input("prod-blocked", FaultPlan::default()),
        |_, _| panic!("production history pass must not mutate while eligibility is unestablished"),
        |_| {
            panic!(
                "production history pass must not append intent while eligibility is unestablished"
            )
        },
        |_| {
            panic!(
                "production history pass must not append observed while eligibility is unestablished"
            )
        },
    );

    assert_eq!(report.status, HistoryPassStatus::BlockedByEligibilityGate);
    assert_eq!(report.steps, []);
    assert!(!report.transition_ran);
    assert!(!report.anchor_left);
    assert!(fs.read_in(history.dir, "2026-12-01.jsonl").is_ok());
    assert_eq!(
        fs.read_in(history.dir, LOCK_NAME).unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn invariant_2_malformed_or_invalid_later_record_in_named_receipt_obstructs() {
    let valid_retention = concat!(
        "{\"event\":\"receipt.retention\",\"t\":2,\"seq\":2,\"run\":\"01K1A000000000000000000001\",",
        "\"phase\":\"intended\",\"pass\":\"p1\",\"policy\":{\"policy\":{\"id\":\"test.keep\",\"version\":\"1.0.0\"},\"parameters\":{}},",
        "\"custody\":\"history\",\"subjects\":[{\"slot\":\"s0\",\"kind\":\"segment\",\"unit\":\"2026-12-01.jsonl\"}],",
        "\"persisted\":\"written\",",
        "\"_schema\":{\"id\":\"parley-vous.receipt.retention\",\"version\":\"1.0.0\"},",
        "\"producer\":{\"tool\":\"unknown\",\"v\":\"0.0.0\",\"hostname\":\"unknown\"}}\n",
    );
    let invalid_table5d_retention = concat!(
        "{\"event\":\"receipt.retention\",\"t\":2,\"seq\":2,\"run\":\"01K1A000000000000000000001\",",
        "\"phase\":\"intended\",\"policy\":{\"policy\":{\"id\":\"test.keep\",\"version\":\"1.0.0\"},\"parameters\":{}},",
        "\"custody\":\"history\",\"subjects\":[{\"slot\":\"s0\",\"kind\":\"segment\",\"unit\":\"2026-12-01.jsonl\"}],",
        "\"persisted\":\"written\",",
        "\"_schema\":{\"id\":\"parley-vous.receipt.retention\",\"version\":\"1.0.0\"},",
        "\"producer\":{\"tool\":\"unknown\",\"v\":\"0.0.0\",\"hostname\":\"unknown\"}}\n",
    );

    // 1. Valid first line + truncated JSON later line -> Malformed obstruction.
    let (mut fs, repo, state, history) = setup_custodies();
    let receipt_file = format!("{RUN_STR}.jsonl");
    let mut bad_bytes = VALID_RECEIPT_LINE.to_vec();
    bad_bytes.extend_from_slice(b"{\"event\":\"receipt.retention\",\"phase\":\"int");
    fs.create_new_in(repo.dir, &receipt_file, &bad_bytes, Access::OwnerOnly)
        .unwrap();
    let anchor = RecoveryAnchor::new(run_id(RUN_STR), ReceiptCustody::Repository, "h-bad-line")
        .expect("valid anchor");
    fs.create_new_in(history.dir, LOCK_NAME, &anchor.encode(), Access::OwnerOnly)
        .unwrap();
    let custodies = vec![repo.clone(), state.clone(), history.clone()];

    let check = check_cross_custody(&fs, &custodies);
    assert!(!check.destructive_allowed());
    assert!(matches!(
        check.obstructions.as_slice(),
        [CrossCustodyObstruction::UnreadableNamedReceipt {
            anchor_custody: ManagedCustody::History,
            receipt_custody: ManagedCustody::RepositoryReceipts,
            reason: ReceiptObstructionReason::Malformed,
            ..
        }]
    ));

    // 2. Valid first line + Table 5d-invalid receipt.retention (missing pass) -> InvalidRetentionRecord.
    let (mut fs, repo, state, history) = setup_custodies();
    let mut t5d_bad = VALID_RECEIPT_LINE.to_vec();
    t5d_bad.extend_from_slice(invalid_table5d_retention.as_bytes());
    fs.create_new_in(repo.dir, &receipt_file, &t5d_bad, Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(history.dir, LOCK_NAME, &anchor.encode(), Access::OwnerOnly)
        .unwrap();
    let custodies = vec![repo.clone(), state.clone(), history.clone()];

    let check = check_cross_custody(&fs, &custodies);
    assert!(!check.destructive_allowed());
    assert!(matches!(
        check.obstructions.as_slice(),
        [CrossCustodyObstruction::UnreadableNamedReceipt {
            anchor_custody: ManagedCustody::History,
            receipt_custody: ManagedCustody::RepositoryReceipts,
            reason: ReceiptObstructionReason::InvalidRetentionRecord(_),
            ..
        }]
    ));

    // 3. Valid first line + valid receipt.retention -> allowed.
    let (mut fs, repo, state, history) = setup_custodies();
    let mut good = VALID_RECEIPT_LINE.to_vec();
    good.extend_from_slice(valid_retention.as_bytes());
    fs.create_new_in(repo.dir, &receipt_file, &good, Access::OwnerOnly)
        .unwrap();
    fs.create_new_in(history.dir, LOCK_NAME, &anchor.encode(), Access::OwnerOnly)
        .unwrap();
    let custodies = vec![repo, state, history];

    let check = check_cross_custody(&fs, &custodies);
    assert!(check.destructive_allowed());
    assert!(check.is_receipt_protected(ManagedCustody::RepositoryReceipts, &receipt_file));
}

#[test]
fn invariant_7_barrier_serializes_concurrent_anchor_creation_with_guarded_delete() {
    let (mut fs, repo, state, history) = setup_custodies();
    let receipt_file = format!("{RUN_STR}.jsonl");
    fs.create_new_in(
        repo.dir,
        &receipt_file,
        VALID_RECEIPT_LINE,
        Access::OwnerOnly,
    )
    .unwrap();
    let custodies = vec![repo.clone(), state.clone(), history.clone()];
    let target = ReceiptRef {
        custody: ManagedCustody::RepositoryReceipts,
        file: receipt_file,
    };

    // While guarded_delete_receipt holds the barrier, a concurrent run_history_pass cannot create
    // an anchor naming target.
    let concurrent_blocked = Cell::new(false);
    let deleted = Cell::new(false);
    let outcome = guarded_delete_receipt(
        &mut fs,
        &custodies,
        &target,
        |fs| {
            let mut used = BTreeSet::new();
            let report = run_history_pass(
                fs,
                HistoryCustodies {
                    history: &history,
                    managed: &custodies,
                },
                &mut used,
                default_history_input("concurrent-anchor", FaultPlan::default()),
                |_, _| panic!("concurrent pass must not run while deletion holds barrier"),
                |_| WriteDisposition::Succeeded,
                |_| WriteDisposition::Succeeded,
            );
            assert!(matches!(
                report.status,
                HistoryPassStatus::BlockedByObstruction(ref obs)
                    if matches!(
                        obs.as_slice(),
                        [CrossCustodyObstruction::BarrierLockUnavailable {
                            custody: ManagedCustody::RepositoryReceipts,
                            kind: FsErrorKind::AlreadyExists,
                        }]
                    )
            ));
            assert!(!report.anchor_left);
            concurrent_blocked.set(true);
        },
        |_| deleted.set(true),
    );
    assert_eq!(outcome, GuardedDeleteOutcome::Deleted);
    assert!(concurrent_blocked.get());
    assert!(deleted.get());

    // After guarded_delete_receipt returns, barrier locks are released in every custody.
    for c in &custodies {
        assert_eq!(
            fs.read_in(c.dir, CROSS_CUSTODY_LOCK_NAME)
                .unwrap_err()
                .kind(),
            FsErrorKind::NotFound,
            "barrier lock leaked in {:?}",
            c.custody
        );
    }

    // A subsequent history pass now succeeds cleanly.
    let mut used = BTreeSet::new();
    let follow_up = run_history_pass(
        &mut fs,
        HistoryCustodies {
            history: &history,
            managed: &custodies,
        },
        &mut used,
        default_history_input("follow-up-pass", FaultPlan::default()),
        |_, _| {},
        |_| WriteDisposition::Succeeded,
        |_| WriteDisposition::Succeeded,
    );
    assert_eq!(follow_up.status, HistoryPassStatus::Completed);
}

#[test]
fn invariant_7_busy_barrier_blocks_delete_without_leaking_partial_locks() {
    let (mut fs, repo, state, history) = setup_custodies();
    let custodies = vec![repo.clone(), state.clone(), history.clone()];
    // Pre-hold the barrier lock in the last custody (History).
    fs.create_new_in(history.dir, CROSS_CUSTODY_LOCK_NAME, b"", Access::OwnerOnly)
        .unwrap();

    let target = ReceiptRef {
        custody: ManagedCustody::RepositoryReceipts,
        file: format!("{RUN_STR}.jsonl"),
    };
    let outcome = guarded_delete_receipt(
        &mut fs,
        &custodies,
        &target,
        |_| panic!("must not reach between_check_and_delete when barrier is busy"),
        |_| panic!("must not delete when barrier is busy"),
    );
    assert!(matches!(
        outcome,
        GuardedDeleteOutcome::BlockedByObstruction(ref obs)
            if matches!(
                obs.as_slice(),
                [CrossCustodyObstruction::BarrierLockUnavailable {
                    custody: ManagedCustody::History,
                    kind: FsErrorKind::AlreadyExists,
                }]
            )
    ));

    // Earlier custody barrier locks acquired before hitting History must have been released.
    for dir in [repo.dir, state.dir] {
        assert_eq!(
            fs.read_in(dir, CROSS_CUSTODY_LOCK_NAME).unwrap_err().kind(),
            FsErrorKind::NotFound
        );
    }
    // The pre-existing barrier lock in History must remain untouched.
    assert!(fs.read_in(history.dir, CROSS_CUSTODY_LOCK_NAME).is_ok());
}

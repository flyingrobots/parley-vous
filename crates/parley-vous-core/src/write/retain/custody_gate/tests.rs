#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "unit tests fail loudly"
)]

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::Cell;

use super::{
    CORE_CROSS_CUSTODY_EVIDENCE, CORE_INVARIANT_EVIDENCE, CrossCustodyEvidence, CustodyOutcome,
    EvidenceStatus, InvariantEvidence, ManagedCustody, RetentionInvariant,
    check_destructive_retention, core_custody_outcome, evaluate_custody, run_gated_destructive,
    run_gated_destructive_with_table,
};
use crate::memory::MemoryFilesystem;
use crate::port::{Access, Filesystem, UnixNanos};
use crate::write::retain::anchor::ReceiptCustody;

fn all_passing_invariants() -> [InvariantEvidence; 11] {
    RetentionInvariant::ALL.map(|invariant| InvariantEvidence {
        invariant,
        status: EvidenceStatus::Passing {
            test_name: "synthetic::passes",
            commit: "0744a38c",
        },
    })
}

fn all_passing_cross_custody() -> Vec<CrossCustodyEvidence> {
    CORE_CROSS_CUSTODY_EVIDENCE
        .iter()
        .map(|case| CrossCustodyEvidence {
            case_id: case.case_id,
            description: case.description,
            custodies: case.custodies,
            status: EvidenceStatus::Passing {
                test_name: "synthetic::cross_custody_passes",
                commit: "0744a38c",
            },
        })
        .collect()
}

#[test]
fn managed_custody_tokens_and_subject_kinds_match_table_5d() {
    assert_eq!(
        ManagedCustody::RepositoryReceipts.token(),
        "repository-receipts"
    );
    assert_eq!(ManagedCustody::RepositoryReceipts.subject_kind(), "receipt");
    assert_eq!(ManagedCustody::StateReceipts.token(), "state-receipts");
    assert_eq!(ManagedCustody::StateReceipts.subject_kind(), "receipt");
    assert_eq!(ManagedCustody::History.token(), "history");
    assert_eq!(ManagedCustody::History.subject_kind(), "segment");
    assert_eq!(
        ManagedCustody::from_receipt_custody(ReceiptCustody::Repository),
        ManagedCustody::RepositoryReceipts
    );
    assert_eq!(
        ManagedCustody::from_receipt_custody(ReceiptCustody::State),
        ManagedCustody::StateReceipts
    );
}

#[test]
fn all_eleven_invariants_are_numbered_sequentially_and_mapped_to_t11d_or_t11e() {
    let numbers: Vec<u8> = RetentionInvariant::ALL.iter().map(|i| i.number()).collect();
    assert_eq!(numbers, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    assert_eq!(CORE_INVARIANT_EVIDENCE.len(), 11);

    for (index, entry) in CORE_INVARIANT_EVIDENCE.iter().enumerate() {
        assert_eq!(entry.invariant, RetentionInvariant::ALL[index]);
        assert_ne!(entry.invariant.title(), "");
        assert!(!entry.status.is_passing());
        let owner = entry.invariant.evidence_issue();
        if entry.invariant == RetentionInvariant::RecoveryEvidenceNotRetainedAway {
            assert_eq!(owner, 578);
        } else {
            assert_eq!(owner, 577);
        }
    }
}

#[test]
fn all_three_custodies_are_disabled_until_evidence_lands() {
    for custody in ManagedCustody::ALL {
        let outcome = core_custody_outcome(custody);
        assert!(!outcome.is_enabled());
        match outcome {
            CustodyOutcome::Disabled {
                custody: got,
                missing_invariants,
                missing_cross_custody,
                commit_mismatch,
            } => {
                assert_eq!(got, custody);
                assert_eq!(missing_invariants.len(), 11);
                assert_eq!(missing_cross_custody.len(), 2);
                assert!(!commit_mismatch);
            }
            CustodyOutcome::Enabled => panic!("custody {custody:?} must be disabled"),
        }

        let refusal = check_destructive_retention(custody).unwrap_err();
        let message = format!("{refusal}");
        assert!(message.contains(custody.token()));
        assert!(message.contains("missing invariants: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11"));
        assert!(!message.ends_with('.'));
    }
}

#[test]
fn disabled_custody_performs_no_destructive_filesystem_call() {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    let dir_path = "/work/.parley-vous/receipts";
    let receipt_path = "/work/.parley-vous/receipts/01K1A000000000000000000001.jsonl";
    fs.create_dir_all(dir_path, Access::OwnerOnly).unwrap();
    fs.create_new(
        receipt_path,
        b"{\"ev\":\"receipt.head\"}\n",
        Access::OwnerOnly,
    )
    .unwrap();
    let dir = fs.open_dir(dir_path).unwrap();

    let destructive_calls = Cell::new(0usize);

    for custody in ManagedCustody::ALL {
        let result = run_gated_destructive(custody, || {
            destructive_calls.set(destructive_calls.get() + 1);
            let _ = fs.rename_in(dir, "01K1A000000000000000000001.jsonl", "quarantined.held");
            let _ = fs.remove_in(dir, "01K1A000000000000000000001.jsonl");
        });
        assert!(result.is_err());
    }

    assert_eq!(destructive_calls.get(), 0);
    assert!(fs.metadata(receipt_path).is_ok());
    assert!(
        fs.metadata("/work/.parley-vous/receipts/quarantined.held")
            .is_err()
    );
}

#[test]
fn skipped_invariant_keeps_custody_disabled() {
    let mut invariants = all_passing_invariants();
    invariants[0].status = EvidenceStatus::Skipped {
        test_name: "write::retain::tests::inv1_skipped",
    };
    let cross = all_passing_cross_custody();

    let outcome = evaluate_custody(ManagedCustody::RepositoryReceipts, &invariants, &cross);
    match outcome {
        CustodyOutcome::Disabled {
            missing_invariants,
            missing_cross_custody,
            ..
        } => {
            assert_eq!(
                missing_invariants,
                vec![RetentionInvariant::AnchorFirstNoReplace]
            );
            assert_eq!(missing_cross_custody, Vec::<&str>::new());
        }
        CustodyOutcome::Enabled => panic!("skipped invariant must not enable custody"),
    }
}

#[test]
fn failing_invariant_keeps_custody_disabled() {
    let mut invariants = all_passing_invariants();
    invariants[1].status = EvidenceStatus::Failing {
        test_name: "write::retain::tests::inv2_failing",
    };
    let cross = all_passing_cross_custody();

    let outcome = evaluate_custody(ManagedCustody::StateReceipts, &invariants, &cross);
    match outcome {
        CustodyOutcome::Disabled {
            missing_invariants,
            missing_cross_custody,
            ..
        } => {
            assert_eq!(
                missing_invariants,
                vec![RetentionInvariant::ObstructionNotAbsence]
            );
            assert_eq!(missing_cross_custody, Vec::<&str>::new());
        }
        CustodyOutcome::Enabled => panic!("failing invariant must not enable custody"),
    }
}

#[test]
fn missing_cross_custody_case_keeps_custody_disabled() {
    let invariants = all_passing_invariants();
    let mut cross = all_passing_cross_custody();
    cross[0].status = EvidenceStatus::Missing;

    let outcome = evaluate_custody(ManagedCustody::History, &invariants, &cross);
    match outcome {
        CustodyOutcome::Disabled {
            missing_invariants,
            missing_cross_custody,
            ..
        } => {
            assert_eq!(missing_invariants, Vec::<RetentionInvariant>::new());
            assert_eq!(
                missing_cross_custody,
                vec!["history-anchor-protects-receipt"]
            );
        }
        CustodyOutcome::Enabled => panic!("missing cross-custody case must not enable custody"),
    }
}

#[test]
fn passing_all_invariants_and_cross_custody_cases_enables_custody() {
    let invariants = all_passing_invariants();
    let cross = all_passing_cross_custody();

    for custody in ManagedCustody::ALL {
        let outcome = evaluate_custody(custody, &invariants, &cross);
        assert!(outcome.is_enabled());
        let ran = run_gated_destructive_with_table(custody, &invariants, &cross, || 42u32);
        assert_eq!(ran, Ok(42));
    }
}

#[test]
fn empty_evidence_table_denies_by_default() {
    let outcome = evaluate_custody(ManagedCustody::StateReceipts, &[], &[]);
    assert!(!outcome.is_enabled());
}

#[test]
fn omitted_cross_custody_cases_keep_custody_disabled() {
    let invariants = all_passing_invariants();

    let outcome = evaluate_custody(ManagedCustody::RepositoryReceipts, &invariants, &[]);
    match outcome {
        CustodyOutcome::Disabled {
            missing_invariants,
            missing_cross_custody,
            commit_mismatch,
            ..
        } => {
            assert_eq!(missing_invariants, Vec::<RetentionInvariant>::new());
            assert_eq!(
                missing_cross_custody,
                vec![
                    "history-anchor-protects-receipt",
                    "cross-custody-obstruction-blocks-destructive-retention",
                ]
            );
            assert!(!commit_mismatch);
        }
        CustodyOutcome::Enabled => panic!("empty cross-custody slice must not enable custody"),
    }

    let mut partial = all_passing_cross_custody();
    partial.truncate(1);
    let outcome = evaluate_custody(ManagedCustody::History, &invariants, &partial);
    match outcome {
        CustodyOutcome::Disabled {
            missing_invariants,
            missing_cross_custody,
            commit_mismatch,
            ..
        } => {
            assert_eq!(missing_invariants, Vec::<RetentionInvariant>::new());
            assert_eq!(
                missing_cross_custody,
                vec!["cross-custody-obstruction-blocks-destructive-retention"]
            );
            assert!(!commit_mismatch);
        }
        CustodyOutcome::Enabled => panic!("omitted cross-custody case must not enable custody"),
    }
}

#[test]
fn mixed_commit_passing_evidence_keeps_custody_disabled() {
    let mut invariants = all_passing_invariants();
    invariants[0].status = EvidenceStatus::Passing {
        test_name: "synthetic::passes_other_commit",
        commit: "deadbeef",
    };
    let cross = all_passing_cross_custody();

    let outcome = evaluate_custody(ManagedCustody::RepositoryReceipts, &invariants, &cross);
    match outcome {
        CustodyOutcome::Disabled {
            missing_invariants,
            missing_cross_custody,
            commit_mismatch,
            ..
        } => {
            assert_eq!(missing_invariants, Vec::<RetentionInvariant>::new());
            assert_eq!(missing_cross_custody, Vec::<&str>::new());
            assert!(commit_mismatch);
        }
        CustodyOutcome::Enabled => {
            panic!("mixed-commit invariant evidence must not enable custody")
        }
    }

    let ran = Cell::new(false);
    let refusal = run_gated_destructive_with_table(
        ManagedCustody::RepositoryReceipts,
        &invariants,
        &cross,
        || ran.set(true),
    )
    .unwrap_err();
    assert!(!ran.get());
    assert!(format!("{refusal}").contains("passing evidence spans multiple commits"));

    let invariants = all_passing_invariants();
    let mut cross = all_passing_cross_custody();
    cross[1].status = EvidenceStatus::Passing {
        test_name: "synthetic::cross_custody_other_commit",
        commit: "deadbeef",
    };
    let outcome = evaluate_custody(ManagedCustody::History, &invariants, &cross);
    match outcome {
        CustodyOutcome::Disabled {
            missing_invariants,
            missing_cross_custody,
            commit_mismatch,
            ..
        } => {
            assert_eq!(missing_invariants, Vec::<RetentionInvariant>::new());
            assert_eq!(missing_cross_custody, Vec::<&str>::new());
            assert!(commit_mismatch);
        }
        CustodyOutcome::Enabled => {
            panic!("mixed-commit cross-custody evidence must not enable custody")
        }
    }
}

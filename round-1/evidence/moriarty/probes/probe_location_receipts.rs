//! Case probe: location-stage receipt failures beyond the three maintained fixtures.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

mod read_common;

use parley_vous_core::memory::{Fault, MemoryEnvironment, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::{Access, Filesystem, FsErrorKind};
use parley_vous_core::read::{DefectCode, Load, LoadOptions, load_receipts};
use read_common::{RECEIPTS, RUN, RUN2, lines, put, rec, world};

fn world_with_home() -> (MemoryFilesystem, MemoryEnvironment) {
    let (fs, mut env) = world();
    env.set_home_dir(Some("/fixture-home"));
    (fs, env)
}

fn load(fs: &MemoryFilesystem, env: &MemoryEnvironment) -> Load {
    load_receipts(fs, env, &LoadOptions::default()).unwrap()
}

#[test]
fn probe_other_run_stays_foldable_when_a_named_receipt_cannot_be_inspected() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(&[rec(RUN, 1, 1, "")]));
    put(&mut fs, &format!("{RECEIPTS}/zz.jsonl"), &lines(&[rec(RUN, 3, 1, "")]));
    put(&mut fs, &format!("{RECEIPTS}/{RUN2}.jsonl"), &lines(&[rec(RUN2, 1, 1, "")]));
    fs.inject(Op::Metadata, Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")), Fault::Refuse(FsErrorKind::Other, "denied".to_owned()), 0, None).unwrap();
    let l = load(&fs, &env);
    let a = l.bundles.iter().find(|b| b.run == RUN).unwrap();
    let b = l.bundles.iter().find(|b| b.run == RUN2).unwrap();
    assert!(!a.foldable());
    assert!(a.defects.iter().any(|d| d.code == DefectCode::ReceiptUnreadable && d.run.as_deref() == Some(RUN)));
    assert!(b.foldable());
    assert!(b.defects.iter().all(|d| d.code != DefectCode::ReceiptUnreadable));
}

#[test]
fn probe_state_copy_names_the_run_when_repo_receipt_cannot_be_inspected() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(&[rec(RUN, 1, 1, "")]));
    let state = "/fixture-home/.local/state/parley-vous/0c9a453fad615c83/receipts";
    put(&mut fs, &format!("{state}/{RUN}.jsonl"), &lines(&[rec(RUN, 2, 1, "")]));
    fs.inject(Op::Metadata, Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")), Fault::Refuse(FsErrorKind::Other, "denied".to_owned()), 0, None).unwrap();
    let l = load(&fs, &env);
    let a = l.bundles.iter().find(|b| b.run == RUN).expect("state copy names the run");
    assert_eq!(a.records.iter().map(|r| r.seq).collect::<Vec<_>>(), vec![2]);
    assert!(!a.foldable());
    assert!(l.defects.iter().any(|d| d.code == DefectCode::ReceiptUnreadable && d.run.as_deref() == Some(RUN)));
}

#[test]
fn probe_inspect_failure_that_names_no_run_stays_load_only() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, &format!("{RECEIPTS}/.jsonl"), &lines(&[rec(RUN, 1, 1, "")]));
    put(&mut fs, &format!("{RECEIPTS}/{RUN2}.jsonl"), &lines(&[rec(RUN2, 1, 1, "")]));
    fs.inject(Op::Metadata, Paths::Exactly(&format!("{RECEIPTS}/.jsonl")), Fault::Refuse(FsErrorKind::Other, "denied".to_owned()), 0, None).unwrap();
    let l = load(&fs, &env);
    let unnamed: Vec<_> = l.defects.iter().filter(|d| d.code == DefectCode::ReceiptUnreadable).collect();
    assert_eq!(unnamed.len(), 1, "{:?}", l.defects);
    assert_eq!(unnamed[0].run, None);
    let b = l.bundles.iter().find(|b| b.run == RUN2).unwrap();
    assert!(b.foldable());
    assert!(l.bundles.iter().all(|b| b.run != RUN), "unread .jsonl supplies no records");
}

#[test]
fn probe_named_inspect_failure_does_not_enter_a_different_run() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(&[rec(RUN, 1, 1, "")]));
    put(&mut fs, &format!("{RECEIPTS}/{RUN2}.jsonl"), &lines(&[rec(RUN2, 1, 1, "")]));
    fs.inject(Op::Metadata, Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")), Fault::Refuse(FsErrorKind::Other, "denied".to_owned()), 0, None).unwrap();
    let l = load(&fs, &env);
    assert!(l.bundles.iter().all(|b| b.run != RUN));
    let b = l.bundles.iter().find(|b| b.run == RUN2).unwrap();
    assert!(b.foldable());
    assert!(l.defects.iter().any(|d| d.code == DefectCode::ReceiptUnreadable && d.run.as_deref() == Some(RUN)));
}

#[test]
fn probe_reuse_is_unavailable_when_named_location_failure_reaches_the_run() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(&[rec(RUN, 1, 1, "")]));
    put(&mut fs, &format!("{RECEIPTS}/zz.jsonl"), &lines(&[rec(RUN, 3, 1, "")]));
    fs.inject(Op::Metadata, Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")), Fault::Refuse(FsErrorKind::Other, "denied".to_owned()), 0, None).unwrap();
    let l = load(&fs, &env);
    let a = l.bundles.iter().find(|b| b.run == RUN).unwrap();
    assert!(a.reuse.unavailable, "{:?}", a.reuse);
}

#[test]
fn probe_uninspectable_receipt_is_absent_from_located_files() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(&[rec(RUN, 1, 1, "")]));
    put(&mut fs, &format!("{RECEIPTS}/zz.jsonl"), &lines(&[rec(RUN, 3, 1, "")]));
    fs.inject(Op::Metadata, Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")), Fault::Refuse(FsErrorKind::Other, "denied".to_owned()), 0, None).unwrap();
    let l = load(&fs, &env);
    let path = format!("{RECEIPTS}/{RUN}.jsonl");
    assert!(l.located.files.iter().all(|f| f.path != path), "{:?}", l.located.files);
    assert!(l.files.iter().all(|f| f.file != path), "{:?}", l.files);
}

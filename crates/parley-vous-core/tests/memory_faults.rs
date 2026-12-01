//! Failure injection in the in-memory filesystem: each fault shape, its scope and its count.
//! Oracle: the documentation of `MemoryFilesystem::inject` and `Fault` (src/memory/fault.rs,
//! src/memory/filesystem.rs). Baker Street W-R-3: these are what a core test uses to arrange
//! §3.2 startup failure, §5 and §5.2 fallbacks, §5.4 status 4 and §8's unwritable history.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{Fault, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::{Access, EntryKind, Filesystem, FsErrorKind, IfAbsent, UnixNanos};

/// A filesystem with the directory `/work`, whose time is the epoch.
fn with_work_dir() -> MemoryFilesystem {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    fs
}

fn denied() -> Fault {
    Fault::Refuse(FsErrorKind::Other, "permission denied".to_owned())
}

#[test]
fn refuse_fails_the_call_with_the_kind_and_message_given() {
    let mut fs = with_work_dir();
    fs.inject(Op::CreateNew, Paths::Exactly("/work/a"), denied(), 0, None)
        .unwrap();
    let err = fs.create_new("/work/a", b"x", Access::Default).unwrap_err();
    assert_eq!(
        (err.kind(), err.message()),
        (FsErrorKind::Other, "permission denied")
    );
}

#[test]
fn refuse_on_create_new_creates_nothing() {
    let mut fs = with_work_dir();
    fs.inject(Op::CreateNew, Paths::Under("/work"), denied(), 0, None)
        .unwrap();
    let _ = fs.create_new("/work/a", b"x", Access::Default);
    assert_eq!(
        fs.metadata("/work/a").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn refuse_on_a_read_fails_the_read() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"x", Access::Default).unwrap();
    fs.inject(Op::Read, Paths::Exactly("/work/a"), denied(), 0, None)
        .unwrap();
    assert_eq!(fs.read("/work/a").unwrap_err().kind(), FsErrorKind::Other);
}

#[test]
fn short_write_on_append_leaves_exactly_the_bytes_written() {
    let mut fs = with_work_dir();
    fs.create_new("/work/r.jsonl", b"one\n", Access::Default)
        .unwrap();
    fs.inject(
        Op::Append,
        Paths::Exactly("/work/r.jsonl"),
        Fault::ShortWrite { written: 3 },
        0,
        None,
    )
    .unwrap();
    let err = fs
        .append("/work/r.jsonl", b"{\"seq\":1}\n", IfAbsent::Fail)
        .unwrap_err();
    assert_eq!(
        (err.kind(), fs.read("/work/r.jsonl").unwrap()),
        (
            FsErrorKind::ShortWrite { written: 3 },
            b"one\n{\"s".to_vec()
        )
    );
}

#[test]
fn short_write_is_clamped_below_the_length_of_the_bytes() {
    let mut fs = with_work_dir();
    fs.create_new("/work/r.jsonl", b"", Access::Default)
        .unwrap();
    fs.inject(
        Op::Append,
        Paths::Exactly("/work/r.jsonl"),
        Fault::ShortWrite { written: 99 },
        0,
        None,
    )
    .unwrap();
    let err = fs
        .append("/work/r.jsonl", b"line\n", IfAbsent::Fail)
        .unwrap_err();
    assert_eq!(err.kind(), FsErrorKind::ShortWrite { written: 4 });
}

#[test]
fn fail_after_effect_on_append_leaves_every_byte_and_fails() {
    let mut fs = with_work_dir();
    fs.create_new("/work/r.jsonl", b"one\n", Access::Default)
        .unwrap();
    fs.inject(
        Op::Append,
        Paths::Exactly("/work/r.jsonl"),
        Fault::FailAfterEffect("close failed".to_owned()),
        0,
        None,
    )
    .unwrap();
    let err = fs
        .append("/work/r.jsonl", b"two\n", IfAbsent::Fail)
        .unwrap_err();
    assert_eq!(
        (err.kind(), fs.read("/work/r.jsonl").unwrap()),
        (FsErrorKind::Other, b"one\ntwo\n".to_vec())
    );
}

#[test]
fn fail_after_effect_on_create_new_creates_the_file_and_fails() {
    let mut fs = with_work_dir();
    fs.inject(
        Op::CreateNew,
        Paths::Exactly("/work/7.json"),
        Fault::FailAfterEffect("close failed".to_owned()),
        0,
        None,
    )
    .unwrap();
    let err = fs
        .create_new("/work/7.json", b"{}", Access::Default)
        .unwrap_err();
    assert_eq!(
        (err.kind(), fs.read("/work/7.json").unwrap()),
        (FsErrorKind::Other, b"{}".to_vec())
    );
}

#[test]
fn inject_refuses_a_short_write_on_an_operation_other_than_append() {
    let mut fs = with_work_dir();
    let err = fs
        .inject(
            Op::CreateNew,
            Paths::Under("/work"),
            Fault::ShortWrite { written: 1 },
            0,
            None,
        )
        .unwrap_err();
    assert_eq!(err.kind(), FsErrorKind::Other);
}

#[test]
fn inject_refuses_a_failure_after_the_effect_on_a_read() {
    let mut fs = with_work_dir();
    let err = fs
        .inject(
            Op::Read,
            Paths::Under("/work"),
            Fault::FailAfterEffect("x".to_owned()),
            0,
            None,
        )
        .unwrap_err();
    assert_eq!(err.kind(), FsErrorKind::Other);
}

#[test]
fn skip_lets_that_many_calls_through_before_the_fault_applies() {
    let mut fs = with_work_dir();
    fs.create_new("/work/r.jsonl", b"", Access::Default)
        .unwrap();
    fs.inject(
        Op::Append,
        Paths::Exactly("/work/r.jsonl"),
        denied(),
        2,
        None,
    )
    .unwrap();
    let results: Vec<bool> = (0..3)
        .map(|_| fs.append("/work/r.jsonl", b"x", IfAbsent::Fail).is_ok())
        .collect();
    assert_eq!(results, [true, true, false]);
}

#[test]
fn times_limits_how_many_calls_meet_the_fault() {
    let mut fs = with_work_dir();
    fs.create_new("/work/r.jsonl", b"", Access::Default)
        .unwrap();
    fs.inject(
        Op::Append,
        Paths::Exactly("/work/r.jsonl"),
        denied(),
        0,
        Some(1),
    )
    .unwrap();
    let results: Vec<bool> = (0..2)
        .map(|_| fs.append("/work/r.jsonl", b"x", IfAbsent::Fail).is_ok())
        .collect();
    assert_eq!(results, [false, true]);
}

#[test]
fn a_fault_on_one_path_leaves_another_alone() {
    let mut fs = with_work_dir();
    fs.inject(Op::CreateNew, Paths::Exactly("/work/a"), denied(), 0, None)
        .unwrap();
    fs.create_new("/work/b", b"x", Access::Default).unwrap();
    assert_eq!(fs.read("/work/b").unwrap(), b"x");
}

#[test]
fn under_covers_the_directory_and_everything_below_it_but_not_a_sibling_sharing_its_prefix() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d/e", Access::Default).unwrap();
    fs.create_dir_all("/work/dx", Access::Default).unwrap();
    fs.inject(Op::CreateNew, Paths::Under("/work/d"), denied(), 0, None)
        .unwrap();
    let results = [
        fs.create_new("/work/d/e/f", b"", Access::Default).is_ok(),
        fs.create_new("/work/dx/f", b"", Access::Default).is_ok(),
    ];
    assert_eq!(results, [false, true]);
}

#[test]
fn a_fault_matches_the_path_after_symbolic_links_are_resolved() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/real", Access::Default).unwrap();
    fs.symlink("/work/l", "/real").unwrap();
    fs.inject(Op::CreateNew, Paths::Under("/real"), denied(), 0, None)
        .unwrap();
    assert_eq!(
        fs.create_new("/work/l/a", b"", Access::Default)
            .unwrap_err()
            .kind(),
        FsErrorKind::Other
    );
}

#[test]
fn clear_fault_detaches_that_fault() {
    let mut fs = with_work_dir();
    let id = fs
        .inject(Op::CreateNew, Paths::Under("/work"), denied(), 0, None)
        .unwrap();
    fs.clear_fault(id);
    assert!(fs.create_new("/work/a", b"", Access::Default).is_ok());
}

#[test]
fn clear_faults_detaches_every_fault() {
    let mut fs = with_work_dir();
    fs.inject(Op::CreateNew, Paths::Under("/work"), denied(), 0, None)
        .unwrap();
    fs.make_read_only("/work");
    fs.clear_faults();
    assert!(fs.create_new("/work/a", b"", Access::Default).is_ok());
}

#[test]
fn make_read_only_refuses_every_change_under_the_directory() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    fs.create_new("/work/f", b"", Access::Default).unwrap();
    fs.make_read_only("/work");
    let kinds = [
        fs.create_dir_all("/work/new", Access::Default)
            .map_err(|e| e.kind()),
        fs.create_new("/work/g", b"", Access::Default)
            .map_err(|e| e.kind()),
        fs.append("/work/f", b"x", IfAbsent::Fail)
            .map_err(|e| e.kind()),
        fs.hard_link("/work/f", "/work/h").map_err(|e| e.kind()),
        fs.remove_file("/work/f").map_err(|e| e.kind()),
        fs.remove_dir_all("/work/d").map_err(|e| e.kind()),
    ];
    assert_eq!(kinds, [Err(FsErrorKind::Other); 6]);
}

#[test]
fn make_read_only_leaves_reads_alone() {
    let mut fs = with_work_dir();
    fs.create_new("/work/f", b"x", Access::Default).unwrap();
    fs.make_read_only("/work");
    assert_eq!(
        (
            fs.read("/work/f").unwrap(),
            fs.list_dir("/work").unwrap(),
            fs.metadata("/work/f").unwrap().kind()
        ),
        (b"x".to_vec(), vec!["f".to_owned()], EntryKind::File)
    );
}

#[test]
fn a_name_not_unicode_makes_list_dir_fail_with_not_unicode() {
    let mut fs = with_work_dir();
    fs.add_name_not_unicode("/work").unwrap();
    assert_eq!(
        fs.list_dir("/work").unwrap_err().kind(),
        FsErrorKind::NotUnicode
    );
}

#[test]
fn a_name_not_unicode_in_a_missing_directory_is_not_found() {
    let mut fs = with_work_dir();
    assert_eq!(
        fs.add_name_not_unicode("/work/absent").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn an_entry_of_another_kind_is_reported_as_other() {
    let mut fs = with_work_dir();
    fs.add_other("/work/fifo").unwrap();
    assert_eq!(fs.metadata("/work/fifo").unwrap().kind(), EntryKind::Other);
}

#[test]
fn an_entry_of_another_kind_cannot_be_read_as_a_file() {
    let mut fs = with_work_dir();
    fs.add_other("/work/fifo").unwrap();
    assert_eq!(
        fs.read("/work/fifo").unwrap_err().kind(),
        FsErrorKind::Other
    );
}

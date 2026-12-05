//! The in-memory filesystem against the filesystem port's contract, one operation at a time.
//! Oracle: the contract each `Filesystem` method's documentation states (src/port/filesystem.rs).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{Fault, MemoryFilesystem, Op, Owner, Paths, STICKY};
use parley_vous_core::port::{
    Access, ByteWindow, EntryKind, Filesystem, FsErrorKind, IfAbsent, Metadata, UnixNanos,
};

/// A filesystem with the directory `/work`, created with the default access, whose time is the
/// epoch.
fn with_work_dir() -> MemoryFilesystem {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    fs
}

#[test]
fn read_returns_the_bytes_the_file_was_created_with() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a.jsonl", b"{\"seq\":0}\n", Access::Default)
        .unwrap();
    assert_eq!(fs.read("/work/a.jsonl").unwrap(), b"{\"seq\":0}\n");
}

#[test]
fn read_of_a_missing_file_is_not_found() {
    let fs = with_work_dir();
    assert_eq!(
        fs.read("/work/absent").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn read_of_a_directory_is_refused() {
    let fs = with_work_dir();
    assert_eq!(fs.read("/work").unwrap_err().kind(), FsErrorKind::Other);
}

// A relative path is not normalised, so it is refused with InvalidPath (round 2, B-F-1); it was
// refused with Other before the contract named the kind.
#[test]
fn read_of_a_relative_path_is_refused() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"x", Access::Default).unwrap();
    assert_eq!(
        fs.read("work/a").unwrap_err().kind(),
        FsErrorKind::InvalidPath
    );
}

#[test]
fn read_at_returns_the_bytes_inside_the_window() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"0123456789", Access::Default)
        .unwrap();
    assert_eq!(
        fs.read_at("/work/a", ByteWindow::new(2, 3)).unwrap(),
        b"234"
    );
}

#[test]
fn read_at_stops_where_the_file_ends() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"0123456789", Access::Default)
        .unwrap();
    assert_eq!(
        fs.read_at("/work/a", ByteWindow::new(7, 100)).unwrap(),
        b"789"
    );
}

#[test]
fn read_at_past_the_end_returns_no_bytes() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"0123456789", Access::Default)
        .unwrap();
    assert_eq!(
        fs.read_at("/work/a", ByteWindow::new(u64::MAX, 4)).unwrap(),
        b""
    );
}

#[test]
fn metadata_reports_a_file_its_length_and_when_it_was_written() {
    let mut fs = with_work_dir();
    fs.set_time(UnixNanos::new(1_795_326_412_346_000_001));
    fs.create_new("/work/a", b"12345", Access::Default).unwrap();
    assert_eq!(
        fs.metadata("/work/a").unwrap(),
        Metadata::new(
            EntryKind::File,
            5,
            UnixNanos::new(1_795_326_412_346_000_001)
        )
    );
}

#[test]
fn metadata_reports_a_directory() {
    let fs = with_work_dir();
    assert_eq!(fs.metadata("/work").unwrap().kind(), EntryKind::Directory);
}

#[test]
fn metadata_of_a_missing_path_is_not_found() {
    let fs = with_work_dir();
    assert_eq!(
        fs.metadata("/work/absent").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn list_dir_names_each_entry_once_and_no_descendant() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/receipts/01J/deep", Access::Default)
        .unwrap();
    fs.create_new("/work/a.jsonl", b"", Access::Default)
        .unwrap();
    fs.create_new("/work/receipts/b.jsonl", b"", Access::Default)
        .unwrap();
    let mut names = fs.list_dir("/work").unwrap();
    names.sort();
    assert_eq!(names, ["a.jsonl", "receipts"]);
}

#[test]
fn list_dir_of_a_file_is_refused() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"", Access::Default).unwrap();
    assert_eq!(
        fs.list_dir("/work/a").unwrap_err().kind(),
        FsErrorKind::Other
    );
}

#[test]
fn list_dir_of_a_missing_directory_is_not_found() {
    let fs = with_work_dir();
    assert_eq!(
        fs.list_dir("/work/absent").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

// The path passed is normalised (round 2, B-F-1: the core never passes `.` or `..`); the `..`
// this test is about is in the link's target, which is where a real one can be.
#[test]
fn canonicalize_resolves_a_symbolic_link_whose_target_climbs_with_dot_dot() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/real/repo", Access::Default).unwrap();
    fs.symlink("/work/repo", "../real/repo").unwrap();
    assert_eq!(fs.canonicalize("/work/repo").unwrap(), "/real/repo");
}

#[test]
fn canonicalize_of_a_missing_path_is_not_found() {
    let fs = with_work_dir();
    assert_eq!(
        fs.canonicalize("/work/absent").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn create_dir_all_creates_every_missing_directory_with_the_access_asked() {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/state/parley-vous/history", Access::OwnerOnly)
        .unwrap();
    assert_eq!(
        [
            fs.access("/state"),
            fs.access("/state/parley-vous"),
            fs.access("/state/parley-vous/history")
        ],
        [Some(Access::OwnerOnly); 3]
    );
}

#[test]
fn create_dir_all_leaves_an_existing_directory_as_it_was() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work", Access::OwnerOnly).unwrap();
    assert_eq!(fs.access("/work"), Some(Access::Default));
}

#[test]
fn create_dir_all_through_a_file_is_refused() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"", Access::Default).unwrap();
    assert_eq!(
        fs.create_dir_all("/work/a/b", Access::Default)
            .unwrap_err()
            .kind(),
        FsErrorKind::Other
    );
}

#[test]
fn create_new_gives_the_file_the_access_asked() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"", Access::OwnerOnly).unwrap();
    assert_eq!(fs.access("/work/a"), Some(Access::OwnerOnly));
}

#[test]
fn create_new_refuses_a_path_that_exists_and_keeps_its_content() {
    let mut fs = with_work_dir();
    fs.create_new("/work/.gitignore", b"!receipts/\n", Access::Default)
        .unwrap();
    let err = fs
        .create_new("/work/.gitignore", b"*\n", Access::Default)
        .unwrap_err();
    assert_eq!(
        (err.kind(), fs.read("/work/.gitignore").unwrap()),
        (FsErrorKind::AlreadyExists, b"!receipts/\n".to_vec())
    );
}

#[test]
fn create_new_refuses_a_dangling_symbolic_link() {
    let mut fs = with_work_dir();
    fs.symlink("/work/a", "/nowhere").unwrap();
    assert_eq!(
        fs.create_new("/work/a", b"", Access::Default)
            .unwrap_err()
            .kind(),
        FsErrorKind::AlreadyExists
    );
}

#[test]
fn create_new_in_a_missing_directory_is_not_found() {
    let mut fs = with_work_dir();
    assert_eq!(
        fs.create_new("/work/absent/a", b"", Access::Default)
            .unwrap_err()
            .kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn append_adds_the_bytes_after_the_existing_content() {
    let mut fs = with_work_dir();
    fs.create_new("/work/r.jsonl", b"one\n", Access::Default)
        .unwrap();
    fs.append("/work/r.jsonl", b"two\n", IfAbsent::Fail)
        .unwrap();
    assert_eq!(fs.read("/work/r.jsonl").unwrap(), b"one\ntwo\n");
}

#[test]
fn append_stamps_the_time_of_the_change() {
    let mut fs = with_work_dir();
    fs.create_new("/work/r.jsonl", b"one\n", Access::Default)
        .unwrap();
    fs.set_time(UnixNanos::new(86_400_000_000_000));
    fs.append("/work/r.jsonl", b"two\n", IfAbsent::Fail)
        .unwrap();
    assert_eq!(
        fs.metadata("/work/r.jsonl").unwrap().modified(),
        UnixNanos::new(86_400_000_000_000)
    );
}

#[test]
fn append_under_if_absent_fail_does_not_create_the_file() {
    let mut fs = with_work_dir();
    let err = fs
        .append("/work/r.jsonl", b"line\n", IfAbsent::Fail)
        .unwrap_err();
    assert_eq!(
        (err.kind(), fs.metadata("/work/r.jsonl").unwrap_err().kind()),
        (FsErrorKind::NotFound, FsErrorKind::NotFound)
    );
}

#[test]
fn append_under_if_absent_create_creates_the_file_with_the_access_asked() {
    let mut fs = with_work_dir();
    fs.append(
        "/work/2026-11-30.jsonl",
        b"line\n",
        IfAbsent::Create(Access::OwnerOnly),
    )
    .unwrap();
    assert_eq!(
        (
            fs.read("/work/2026-11-30.jsonl").unwrap(),
            fs.access("/work/2026-11-30.jsonl")
        ),
        (b"line\n".to_vec(), Some(Access::OwnerOnly))
    );
}

#[test]
fn append_to_a_directory_is_refused() {
    let mut fs = with_work_dir();
    assert_eq!(
        fs.append("/work", b"x", IfAbsent::Fail).unwrap_err().kind(),
        FsErrorKind::Other
    );
}

#[test]
fn hard_link_makes_one_file_visible_under_a_second_name() {
    let mut fs = with_work_dir();
    fs.create_new("/work/.gitignore.01J.tmp", b"*\n", Access::Default)
        .unwrap();
    fs.hard_link("/work/.gitignore.01J.tmp", "/work/.gitignore")
        .unwrap();
    fs.append("/work/.gitignore.01J.tmp", b"x\n", IfAbsent::Fail)
        .unwrap();
    assert_eq!(fs.read("/work/.gitignore").unwrap(), b"*\nx\n");
}

#[test]
fn hard_link_refuses_a_name_that_exists_and_keeps_its_content() {
    let mut fs = with_work_dir();
    fs.create_new("/work/tmp", b"*\n", Access::Default).unwrap();
    fs.create_new("/work/.gitignore", b"user\n", Access::Default)
        .unwrap();
    let err = fs.hard_link("/work/tmp", "/work/.gitignore").unwrap_err();
    assert_eq!(
        (err.kind(), fs.read("/work/.gitignore").unwrap()),
        (FsErrorKind::AlreadyExists, b"user\n".to_vec())
    );
}

#[test]
fn hard_link_of_a_missing_file_is_not_found() {
    let mut fs = with_work_dir();
    assert_eq!(
        fs.hard_link("/work/absent", "/work/b").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn hard_link_of_a_directory_is_refused() {
    let mut fs = with_work_dir();
    assert_eq!(
        fs.hard_link("/work", "/w2").unwrap_err().kind(),
        FsErrorKind::Other
    );
}

#[test]
fn remove_file_removes_one_name_and_the_file_keeps_its_other() {
    let mut fs = with_work_dir();
    fs.create_new("/work/tmp", b"*\n", Access::Default).unwrap();
    fs.hard_link("/work/tmp", "/work/.gitignore").unwrap();
    fs.remove_file("/work/tmp").unwrap();
    assert_eq!(
        (
            fs.metadata("/work/tmp").unwrap_err().kind(),
            fs.read("/work/.gitignore").unwrap()
        ),
        (FsErrorKind::NotFound, b"*\n".to_vec())
    );
}

#[test]
fn remove_file_removes_a_symbolic_link_and_not_its_target() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"kept", Access::Default).unwrap();
    fs.symlink("/work/link", "/work/a").unwrap();
    fs.remove_file("/work/link").unwrap();
    assert_eq!(
        (fs.list_dir("/work").unwrap(), fs.read("/work/a").unwrap()),
        (vec!["a".to_owned()], b"kept".to_vec())
    );
}

#[test]
fn remove_file_of_a_missing_path_is_not_found() {
    let mut fs = with_work_dir();
    assert_eq!(
        fs.remove_file("/work/absent").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn remove_file_of_a_directory_is_refused() {
    let mut fs = with_work_dir();
    assert_eq!(
        fs.remove_file("/work").unwrap_err().kind(),
        FsErrorKind::Other
    );
}

#[test]
fn remove_dir_all_removes_the_directory_and_everything_under_it_and_nothing_else() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/01J/nested", Access::Default)
        .unwrap();
    fs.create_new("/work/01J/7.json", b"{}", Access::Default)
        .unwrap();
    fs.create_new("/work/01J/nested/8.json", b"{}", Access::Default)
        .unwrap();
    fs.create_new("/work/01J.jsonl", b"", Access::Default)
        .unwrap();
    fs.create_new("/work/01JX", b"", Access::Default).unwrap();
    fs.remove_dir_all("/work/01J").unwrap();
    let mut names = fs.list_dir("/work").unwrap();
    names.sort();
    assert_eq!(names, ["01J.jsonl", "01JX"]);
}

#[test]
fn remove_dir_all_of_a_missing_path_is_not_found() {
    let mut fs = with_work_dir();
    assert_eq!(
        fs.remove_dir_all("/work/absent").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn remove_dir_all_of_a_file_is_refused() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"", Access::Default).unwrap();
    assert_eq!(
        fs.remove_dir_all("/work/a").unwrap_err().kind(),
        FsErrorKind::Other
    );
}

// Baker Street W-R-4 (probes P1, P2, P12): nothing is created through a symbolic link that does
// not resolve to a directory. Oracle: the create_dir_all contract; Rust std and Bun refuse both
// (EEXIST or ENOENT) and create nothing, which is what sends a receipt to §5's fallback.

#[test]
fn create_dir_all_of_a_dangling_symbolic_link_is_refused_and_creates_nothing() {
    let mut fs = with_work_dir();
    fs.symlink("/work/l", "/nowhere").unwrap();
    let err = fs.create_dir_all("/work/l", Access::Default).unwrap_err();
    assert_eq!(
        (err.kind(), fs.metadata("/nowhere").unwrap_err().kind()),
        (FsErrorKind::Other, FsErrorKind::NotFound)
    );
}

#[test]
fn create_dir_all_through_a_dangling_symbolic_link_is_refused_and_creates_nothing() {
    let mut fs = with_work_dir();
    fs.symlink("/work/l", "/nowhere").unwrap();
    let err = fs
        .create_dir_all("/work/l/sub", Access::Default)
        .unwrap_err();
    assert_eq!(
        (err.kind(), fs.metadata("/nowhere").unwrap_err().kind()),
        (FsErrorKind::Other, FsErrorKind::NotFound)
    );
}

#[test]
fn create_dir_all_of_a_file_is_refused() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"", Access::Default).unwrap();
    assert_eq!(
        fs.create_dir_all("/work/a", Access::Default)
            .unwrap_err()
            .kind(),
        FsErrorKind::Other
    );
}

#[test]
fn create_dir_all_through_a_symbolic_link_to_a_directory_creates_inside_its_target() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/real", Access::Default).unwrap();
    fs.symlink("/work/l", "/real").unwrap();
    fs.create_dir_all("/work/l/sub", Access::Default).unwrap();
    assert_eq!(
        fs.metadata("/real/sub").unwrap().kind(),
        EntryKind::Directory
    );
}

// Baker Street W-R-2 (probes P7, P16): remove_dir_all removes a symbolic link and never follows
// one, so retention deletes nothing outside the bundle. Oracle: the remove_dir_all contract,
// which is what std::fs::remove_dir_all and rmSync do.

#[test]
fn remove_dir_all_of_a_symbolic_link_removes_the_link_and_not_its_target() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/real", Access::Default).unwrap();
    fs.create_new("/real/x", b"kept", Access::Default).unwrap();
    fs.symlink("/work/l", "/real").unwrap();
    fs.remove_dir_all("/work/l").unwrap();
    assert_eq!(
        (fs.list_dir("/work").unwrap(), fs.read("/real/x").unwrap()),
        (Vec::<String>::new(), b"kept".to_vec())
    );
}

#[test]
fn remove_dir_all_does_not_follow_a_symbolic_link_inside_the_directory() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/real", Access::Default).unwrap();
    fs.create_new("/real/x", b"kept", Access::Default).unwrap();
    fs.create_dir_all("/work/01J", Access::Default).unwrap();
    fs.symlink("/work/01J/out", "/real").unwrap();
    fs.remove_dir_all("/work/01J").unwrap();
    assert_eq!(fs.read("/real/x").unwrap(), b"kept");
}

// Baker Street W-R-5 (probe P9): the port promises no order, so the in-memory list_dir returns
// names in descending byte order, and a core that forgets to sort fails its tests.

#[test]
fn list_dir_returns_names_in_descending_byte_order() {
    let mut fs = with_work_dir();
    for name in ["/work/b", "/work/a", "/work/c"] {
        fs.create_new(name, b"", Access::Default).unwrap();
    }
    assert_eq!(fs.list_dir("/work").unwrap(), ["c", "b", "a"]);
}

#[test]
fn create_new_in_makes_missing_directories_and_never_follows_a_link_on_the_way() {
    let mut fs = with_work_dir();
    let work = fs.open_dir("/work").unwrap();
    fs.create_new_in(work, "run/1.json", b"a", Access::Default)
        .unwrap();
    assert_eq!(fs.read("/work/run/1.json").unwrap(), b"a");
    // A link at an ancestor, a middle component or the file's own directory is refused.
    fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    fs.symlink("/work/linked", "/elsewhere").unwrap();
    for relative in ["linked/1.json", "linked/deeper/1.json"] {
        assert_eq!(
            fs.create_new_in(work, relative, b"x", Access::Default)
                .unwrap_err()
                .kind(),
            FsErrorKind::Other,
            "{relative}"
        );
    }
    assert_eq!(fs.list_dir("/elsewhere").unwrap().len(), 0);
    // Names only.
    for relative in ["", "a//b", "../x", "./x", "a/"] {
        assert_eq!(
            fs.create_new_in(work, relative, b"x", Access::Default)
                .unwrap_err()
                .kind(),
            FsErrorKind::InvalidPath,
            "{relative:?}"
        );
    }
    // The file is created exclusively.
    assert_eq!(
        fs.create_new_in(work, "run/1.json", b"b", Access::Default)
            .unwrap_err()
            .kind(),
        FsErrorKind::AlreadyExists
    );
}

#[test]
fn a_handle_names_a_directory_not_a_path() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    let held = fs.open_dir("/work/d").unwrap();
    fs.create_new_in(held, "a", b"1", Access::Default).unwrap();
    // The directory is removed and another made at its path: a different directory.
    fs.remove_dir_all("/work/d").unwrap();
    assert_eq!(
        fs.create_new_in(held, "b", b"2", Access::Default)
            .unwrap_err()
            .kind(),
        FsErrorKind::NotFound
    );
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    // The replacement has a file of the same name: an append that reached it would succeed.
    fs.create_new("/work/d/a", b"theirs", Access::Default)
        .unwrap();
    assert!(fs.create_new_in(held, "b", b"2", Access::Default).is_err());
    assert!(fs.append_in(held, "a", b"x").is_err());
    assert_eq!(
        fs.read("/work/d/a").unwrap(),
        b"theirs",
        "the replacement is untouched"
    );
    assert_eq!(
        fs.list_dir("/work/d").unwrap(),
        ["a"],
        "the replacement was not written"
    );
    // Renamed, it is still itself.
    let again = fs.open_dir("/work/d").unwrap();
    fs.move_dir("/work/d", "/work/e").unwrap();
    fs.create_new_in(again, "c", b"3", Access::Default).unwrap();
    assert_eq!(fs.read("/work/e/c").unwrap(), b"3");
}

#[test]
fn remove_in_removes_beneath_the_handle_and_follows_no_link() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d/sub", Access::Default).unwrap();
    fs.create_new("/work/d/sub/f", b"x", Access::Default)
        .unwrap();
    let held = fs.open_dir("/work/d").unwrap();
    fs.move_dir("/work/d", "/work/e").unwrap();
    fs.remove_in(held, "sub/f").unwrap();
    assert!(fs.metadata("/work/e/sub/f").is_err());
    fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    fs.create_new("/elsewhere/g", b"x", Access::Default)
        .unwrap();
    fs.symlink("/work/e/link", "/elsewhere").unwrap();
    assert!(fs.remove_in(held, "link/g").is_err());
    assert_eq!(fs.read("/elsewhere/g").unwrap(), b"x");
}

#[test]
fn a_create_new_in_that_fails_partway_leaves_nothing_it_created() {
    let mut fs = with_work_dir();
    let work = fs.open_dir("/work").unwrap();
    fs.inject(
        Op::CreateNew,
        Paths::Exactly("/work/run/1.json"),
        Fault::PartialWrite {
            written: 1,
            message: "disk full".into(),
        },
        0,
        None,
    )
    .unwrap();
    assert!(
        fs.create_new_in(work, "run/1.json", b"abc", Access::Default)
            .is_err()
    );
    assert!(fs.metadata("/work/run/1.json").is_err(), "no partial file");
    // What was at a name before the call is not touched by a refused one.
    fs.symlink("/work/dangling", "/nowhere").unwrap();
    assert!(
        fs.create_new_in(work, "dangling", b"x", Access::Default)
            .is_err()
    );
    assert!(
        fs.list_dir("/work")
            .unwrap()
            .contains(&"dangling".to_owned())
    );
}

#[test]
fn an_anchored_walk_refuses_a_directory_another_user_could_write() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/untrusted", Access::Default)
        .unwrap();
    // A file is already there when the directory stops being one this user alone can write.
    fs.create_new("/work/untrusted/1.json", b"keep", Access::Default)
        .unwrap();
    fs.make_untrusted("/work/untrusted").unwrap();
    // As the root of a handle.
    assert!(fs.open_dir("/work/untrusted").is_err());
    // As a directory the walk passes through: each call fails on the trust check, not because
    // the file is missing, and the file and its bytes stay.
    let work = fs.open_dir("/work").unwrap();
    let refused = [
        fs.create_new_in(work, "untrusted/2.json", b"x", Access::Default)
            .unwrap_err(),
        fs.append_in(work, "untrusted/1.json", b"x").unwrap_err(),
        fs.remove_in(work, "untrusted/1.json").unwrap_err(),
    ];
    for error in &refused {
        assert_eq!(error.kind(), FsErrorKind::Other);
        assert!(
            error.message().contains("only this user can write"),
            "{error}"
        );
    }
    assert_eq!(fs.read("/work/untrusted/1.json").unwrap(), b"keep");
    assert_eq!(fs.list_dir("/work/untrusted").unwrap(), ["1.json"]);
    // A root that becomes untrusted after it was opened is refused on the next call.
    fs.create_dir_all("/work/later", Access::Default).unwrap();
    let later = fs.open_dir("/work/later").unwrap();
    fs.make_untrusted("/work/later").unwrap();
    assert!(fs.create_new_in(later, "x", b"x", Access::Default).is_err());
}

#[test]
fn metadata_in_finds_a_file_through_the_handle_whatever_the_directory_is_called() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d/sub", Access::Default).unwrap();
    fs.create_new("/work/d/sub/f", b"abc", Access::Default)
        .unwrap();
    let held = fs.open_dir("/work/d").unwrap();
    fs.move_dir("/work/d", "/work/e").unwrap();
    assert_eq!(fs.metadata_in(held, "sub/f").unwrap().byte_len(), 3);
    assert_eq!(
        fs.metadata_in(held, "sub/none").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
    assert_eq!(
        fs.metadata_in(held, "nodir/f").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
    // A link on the way is not followed.
    fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    fs.create_new("/elsewhere/f", b"x", Access::Default)
        .unwrap();
    fs.symlink("/work/e/link", "/elsewhere").unwrap();
    assert!(fs.metadata_in(held, "link/f").is_err());
    // A directory made untrusted is refused, whatever is in it, while a trusted path still works.
    fs.create_new("/work/e/g", b"12", Access::Default).unwrap();
    fs.make_untrusted("/work/e/sub").unwrap();
    let refused = fs.metadata_in(held, "sub/f").unwrap_err();
    assert_eq!(refused.kind(), FsErrorKind::Other);
    assert!(
        refused.message().contains("only this user can write"),
        "{refused}"
    );
    assert_eq!(fs.metadata_in(held, "g").unwrap().byte_len(), 2);
    // A link at the name itself is a name that exists: reported, not followed, never gone.
    fs.symlink("/work/e/out", "/elsewhere/f").unwrap();
    fs.symlink("/work/e/dangling", "/nowhere").unwrap();
    for name in ["out", "dangling"] {
        let link = fs.metadata_in(held, name).unwrap();
        assert_eq!(link.kind(), EntryKind::Other, "{name}");
        assert!(link.is_link(), "{name}");
    }
    // A device is `Other` too, and is not a link; nothing else is either.
    fs.add_other("/work/e/pipe").unwrap();
    assert!(!fs.metadata_in(held, "pipe").unwrap().is_link());
    assert!(!fs.metadata_in(held, "g").unwrap().is_link());
    assert!(!fs.metadata("/work/e/out").unwrap().is_link());
    fs.remove_dir_all("/work/e").unwrap();
    assert_eq!(
        fs.metadata_in(held, "sub/f").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn metadata_in_of_a_link_reports_the_links_own_time_and_meets_a_metadata_fault() {
    let mut fs = with_work_dir();
    let work = fs.open_dir("/work").unwrap();
    fs.set_time(UnixNanos::new(1_000));
    fs.symlink("/work/ln", "/nowhere").unwrap();
    fs.set_time(UnixNanos::new(9_000));
    // The time the link was made, not the time now.
    assert_eq!(
        fs.metadata_in(work, "ln").unwrap().modified(),
        UnixNanos::new(1_000)
    );
    // A refusal injected for the link's own path fires, once, and is then used up.
    fs.inject(
        Op::Metadata,
        Paths::Exactly("/work/ln"),
        Fault::Refuse(FsErrorKind::Other, "denied".into()),
        0,
        Some(1),
    )
    .unwrap();
    assert_eq!(
        fs.metadata_in(work, "ln").unwrap_err().kind(),
        FsErrorKind::Other
    );
    assert!(
        fs.metadata_in(work, "ln").is_ok(),
        "the one-shot fault was consumed"
    );
}

// Codex round 36: one rule for a path host and an anchored one

#[test]
fn a_path_create_or_append_checks_the_whole_chain_from_the_entrys_directory_up() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/loc/receipts", Access::Default)
        .unwrap();
    fs.create_new("/work/loc/receipts/r", b"a", Access::Default)
        .unwrap();
    fs.append("/work/loc/receipts/r", b"b", IfAbsent::Fail)
        .unwrap();
    // A group-writable directory anywhere above the entry is refused, the root's children too.
    fs.make_untrusted("/work").unwrap();
    assert!(
        fs.create_new("/work/loc/receipts/s", b"a", Access::Default)
            .is_err()
    );
    assert!(
        fs.append("/work/loc/receipts/r", b"c", IfAbsent::Fail)
            .is_err()
    );
}

#[test]
fn a_link_traversed_on_the_way_is_checked_in_the_directory_that_holds_it() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/loc", Access::Default).unwrap();
    fs.create_dir_all("/work/real", Access::Default).unwrap();
    fs.symlink("/work/loc/link", "/work/real").unwrap();
    // Another user who can write `/work/loc` can repoint the link.
    fs.make_untrusted("/work/loc").unwrap();
    assert!(
        fs.create_new("/work/loc/link/r", b"a", Access::Default)
            .is_err()
    );
    fs.create_new("/work/real/ok", b"a", Access::Default)
        .unwrap();
    assert!(
        fs.append("/work/loc/link/ok", b"b", IfAbsent::Fail)
            .is_err()
    );
}

#[test]
fn an_anchored_call_does_not_inherit_the_path_check_for_a_directory_above_the_held_one() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/held", Access::Default).unwrap();
    let held = fs.open_dir("/work/held").unwrap();
    fs.make_untrusted("/work").unwrap();
    fs.create_new_in(held, "r", b"a", Access::Default).unwrap();
    fs.append_in(held, "r", b"b").unwrap();
    assert_eq!(fs.read("/work/held/r").unwrap(), b"ab");
}

// Codex round 36 follow-up: the secure-path rule, walked from the entry's directory up to `/`

fn host_with(dirs: &[(&str, Owner, u32)]) -> MemoryFilesystem {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    for (path, owner, mode) in dirs {
        fs.create_dir_all(path, Access::Default).unwrap();
        fs.set_owner(path, *owner).unwrap();
        fs.set_mode(path, *mode).unwrap();
    }
    fs
}

#[test]
fn a_root_owned_home_and_a_users_own_directories_pass() {
    let mut fs = host_with(&[
        ("/home", Owner::Root, 0o755),
        ("/home/u", Owner::User, 0o755),
        ("/home/u/.parley-vous", Owner::User, 0o755),
    ]);
    fs.set_owner("/", Owner::Root).unwrap();
    fs.create_new("/home/u/.parley-vous/r", b"a", Access::Default)
        .unwrap();
    fs.append("/home/u/.parley-vous/r", b"b", IfAbsent::Fail)
        .unwrap();
    fs.open_dir("/home/u/.parley-vous").unwrap();
}

#[test]
fn a_group_writable_directory_above_the_entry_is_refused() {
    let mut fs = host_with(&[
        ("/home/u/.parley-vous/receipts", Owner::User, 0o755),
        ("/home/u/.parley-vous", Owner::User, 0o775),
    ]);
    assert!(
        fs.create_new("/home/u/.parley-vous/receipts/r", b"a", Access::Default)
            .is_err()
    );
    assert!(fs.open_dir("/home/u/.parley-vous/receipts").is_err());
}

#[test]
fn another_users_directory_in_the_chain_is_refused() {
    let mut fs = host_with(&[
        ("/home/u/.parley-vous", Owner::User, 0o755),
        ("/home/u", Owner::Other, 0o755),
    ]);
    assert!(
        fs.create_new("/home/u/.parley-vous/r", b"a", Access::Default)
            .is_err()
    );
}

#[test]
fn a_root_owned_sticky_directory_is_accepted_when_a_user_directory_is_below_it() {
    let mut fs = host_with(&[
        ("/tmp/u/receipts", Owner::User, 0o755),
        ("/tmp/u", Owner::User, 0o755),
        ("/tmp", Owner::Root, 0o777 | STICKY),
    ]);
    fs.create_new("/tmp/u/receipts/r", b"a", Access::Default)
        .unwrap();
    fs.open_dir("/tmp/u/receipts").unwrap();
}

#[test]
fn under_a_sticky_directory_another_owner_below_it_is_refused() {
    let mut fs = host_with(&[
        ("/tmp/o/receipts", Owner::User, 0o755),
        ("/tmp/o", Owner::Other, 0o755),
        ("/tmp", Owner::Root, 0o777 | STICKY),
    ]);
    assert!(
        fs.create_new("/tmp/o/receipts/r", b"a", Access::Default)
            .is_err()
    );
    // A root-owned directory directly below the sticky one is not this user's either.
    fs.set_owner("/tmp/o", Owner::Root).unwrap();
    assert!(
        fs.create_new("/tmp/o/receipts/r", b"a", Access::Default)
            .is_err()
    );
}

#[test]
fn a_directory_opened_to_read_lists_and_reads_beneath_it_whatever_it_is_called() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d/sub", Access::Default).unwrap();
    fs.create_new("/work/d/a", b"one", Access::Default).unwrap();
    fs.create_new("/work/d/sub/f", b"abc", Access::Default)
        .unwrap();
    // The declared root may be a link: it is followed to open.
    fs.symlink("/work/root-link", "/work/d").unwrap();
    let held = fs.open_dir_to_read("/work/root-link").unwrap();
    fs.move_dir("/work/d", "/work/e").unwrap();
    let mut names = fs.list_dir_in(held, "").unwrap();
    names.sort();
    assert_eq!(names, ["a", "sub"]);
    assert_eq!(fs.list_dir_in(held, "sub").unwrap(), ["f"]);
    assert_eq!(fs.read_in(held, "a").unwrap(), b"one");
    assert_eq!(fs.read_in(held, "sub/f").unwrap(), b"abc");
    assert_eq!(
        fs.metadata_in(held, "sub").unwrap().kind(),
        EntryKind::Directory
    );
    assert_eq!(
        fs.read_in(held, "none").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
    assert_eq!(
        fs.list_dir_in(held, "none").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
    assert_eq!(
        fs.read_in(held, "sub/../a").unwrap_err().kind(),
        FsErrorKind::InvalidPath
    );
    // Closed, the handle names nothing.
    fs.close_dir(held);
    assert!(fs.read_in(held, "a").is_err());
    assert!(fs.list_dir_in(held, "").is_err());
}

#[test]
fn a_directory_opened_to_read_follows_no_link_beneath_it() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    fs.create_new("/elsewhere/f", b"credential", Access::Default)
        .unwrap();
    fs.symlink("/work/d/file-link", "/elsewhere/f").unwrap();
    fs.symlink("/work/d/dir-link", "/elsewhere").unwrap();
    let held = fs.open_dir_to_read("/work/d").unwrap();
    for refused in [
        fs.read_in(held, "file-link").unwrap_err(),
        fs.read_in(held, "dir-link/f").unwrap_err(),
        fs.list_dir_in(held, "dir-link").unwrap_err(),
    ] {
        assert_eq!(refused.kind(), FsErrorKind::Other, "{refused}");
        assert!(refused.message().contains("link"), "{refused}");
    }
    // metadata_in reports the link itself.
    assert_eq!(
        fs.metadata_in(held, "file-link").unwrap().kind(),
        EntryKind::Other
    );
}

#[test]
fn a_directory_opened_to_read_skips_the_trust_rule_and_writes_nothing() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/shared/sub", Access::Default)
        .unwrap();
    fs.create_new("/work/shared/sub/f", b"x", Access::Default)
        .unwrap();
    fs.make_untrusted("/work/shared").unwrap();
    fs.make_untrusted("/work/shared/sub").unwrap();
    // A tree another user may write is still read.
    let held = fs.open_dir_to_read("/work/shared").unwrap();
    assert_eq!(fs.list_dir_in(held, "sub").unwrap(), ["f"]);
    assert_eq!(fs.read_in(held, "sub/f").unwrap(), b"x");
    assert_eq!(fs.metadata_in(held, "sub/f").unwrap().byte_len(), 1);
    // Nothing is written, appended or removed through it, even in a directory this user owns.
    fs.create_dir_all("/work/mine", Access::Default).unwrap();
    fs.create_new("/work/mine/f", b"keep", Access::Default)
        .unwrap();
    let mine = fs.open_dir_to_read("/work/mine").unwrap();
    assert!(fs.create_new_in(mine, "g", b"x", Access::Default).is_err());
    assert!(fs.append_in(mine, "f", b"x").is_err());
    assert!(fs.remove_in(mine, "f").is_err());
    assert_eq!(fs.read("/work/mine/f").unwrap(), b"keep");
    assert!(fs.metadata("/work/mine/g").is_err());
    // A path that is not a directory is not opened.
    assert_eq!(
        fs.open_dir_to_read("/work/mine/f").unwrap_err().kind(),
        FsErrorKind::Other
    );
    assert_eq!(
        fs.open_dir_to_read("/work/none").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn listing_a_write_handles_own_directory_meets_the_trust_rule() {
    // CodeRabbit on flyingrobots/parley-vous#293: every other operation through a write handle
    // checks the held directory first; listing it with an empty `relative` does too.
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/held", Access::Default).unwrap();
    fs.create_new("/work/held/f", b"x", Access::Default)
        .unwrap();
    let held = fs.open_dir("/work/held").unwrap();
    fs.make_untrusted("/work/held").unwrap();
    let refused = fs.list_dir_in(held, "").unwrap_err();
    assert_eq!(refused.kind(), FsErrorKind::Other);
    assert!(
        refused.message().contains("only this user can write"),
        "{refused}"
    );
    // A read handle keeps its exemption.
    let reader = fs.open_dir_to_read("/work/held").unwrap();
    assert_eq!(fs.list_dir_in(reader, "").unwrap(), ["f"]);
}

#[test]
fn rename_in_moves_beneath_the_handle_and_never_replaces() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"a", Access::Default).unwrap();
    fs.create_new("/work/b", b"b", Access::Default).unwrap();
    let work = fs.open_dir("/work").unwrap();
    let refused = fs.rename_in(work, "a", "b").unwrap_err();
    assert_eq!(refused.kind(), FsErrorKind::AlreadyExists);
    assert_eq!(
        (fs.read("/work/a").unwrap(), fs.read("/work/b").unwrap()),
        (b"a".to_vec(), b"b".to_vec())
    );
    fs.symlink("/work/dangling", "/nowhere").unwrap();
    let onto_link = fs.rename_in(work, "a", "dangling").unwrap_err();
    assert_eq!(onto_link.kind(), FsErrorKind::AlreadyExists);
    fs.rename_in(work, "a", "c").unwrap();
    assert_eq!(fs.read("/work/c").unwrap(), b"a");
    assert_eq!(
        fs.metadata("/work/a").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn rename_in_moves_a_link_itself_and_follows_none_on_the_way() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    fs.create_new("/elsewhere/g", b"g", Access::Default)
        .unwrap();
    fs.symlink("/work/link", "/elsewhere/g").unwrap();
    fs.symlink("/work/via", "/elsewhere").unwrap();
    let work = fs.open_dir("/work").unwrap();
    fs.rename_in(work, "link", "moved").unwrap();
    assert!(fs.metadata("/elsewhere/g").is_ok(), "the target stays");
    assert!(fs.metadata_in(work, "moved").unwrap().is_link());
    assert!(fs.rename_in(work, "via/g", "taken").is_err());
    assert!(fs.metadata("/elsewhere/g").is_ok());
    let reader = fs.open_dir_to_read("/work").unwrap();
    assert!(fs.rename_in(reader, "moved", "again").is_err());
}

#[test]
fn rename_in_on_a_read_only_directory_is_refused() {
    let mut fs = with_work_dir();
    fs.create_new("/work/a", b"a", Access::Default).unwrap();
    let work = fs.open_dir("/work").unwrap();
    fs.make_read_only("/work").unwrap();
    assert!(fs.rename_in(work, "a", "c").is_err());
    assert!(fs.metadata("/work/a").is_ok());
}

#[test]
fn rename_in_refuses_to_move_a_directory_beneath_itself() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/a/sub", Access::Default).unwrap();
    fs.create_new("/work/a/sub/f", b"f", Access::Default)
        .unwrap();
    let work = fs.open_dir("/work").unwrap();
    assert!(fs.rename_in(work, "a", "a/sub/new").is_err());
    assert!(fs.rename_in(work, "a", "a").is_err());
    assert_eq!(fs.read("/work/a/sub/f").unwrap(), b"f");
    assert_eq!(fs.list_dir("/work/a").unwrap(), ["sub"]);
    assert_eq!(fs.list_dir("/work").unwrap(), ["a"]);
}

#[test]
fn rename_in_out_of_a_read_only_directory_is_refused() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/ro", Access::Default).unwrap();
    fs.create_new("/work/ro/a", b"a", Access::Default).unwrap();
    let work = fs.open_dir("/work").unwrap();
    fs.make_read_only("/work/ro").unwrap();
    assert!(fs.rename_in(work, "ro/a", "out").is_err());
    assert_eq!(fs.read("/work/ro/a").unwrap(), b"a");
    assert!(fs.metadata("/work/out").is_err());
}

#[test]
fn rename_in_moves_a_name_that_is_not_unicode_with_its_directory() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/a", Access::Default).unwrap();
    fs.add_name_not_unicode("/work/a").unwrap();
    let work = fs.open_dir("/work").unwrap();
    fs.rename_in(work, "a", "b").unwrap();
    assert_eq!(
        fs.list_dir("/work/b").unwrap_err().kind(),
        FsErrorKind::NotUnicode
    );
    fs.create_dir_all("/work/a", Access::Default).unwrap();
    assert_eq!(fs.list_dir("/work/a").unwrap(), Vec::<String>::new());
}

// flyingrobots/parley-vous#301: the test double's own helpers and handle operations, against the
// port's contract.

#[test]
fn move_dir_refuses_a_file_a_destination_inside_the_source_and_the_root() {
    let mut fs = with_work_dir();
    fs.create_new("/work/f", b"x", Access::Default).unwrap();
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    assert_eq!(
        fs.move_dir("/work/f", "/work/g").unwrap_err().kind(),
        FsErrorKind::Other,
        "a file is not a directory"
    );
    assert!(
        fs.read("/work/f").is_ok(),
        "the refused source is untouched"
    );
    assert_eq!(
        fs.move_dir("/work/d", "/work/d/inner").unwrap_err().kind(),
        FsErrorKind::InvalidPath,
        "a directory cannot move inside itself"
    );
    assert_eq!(fs.list_dir("/work/d").unwrap(), Vec::<String>::new());
    assert_eq!(
        fs.move_dir("/", "/elsewhere").unwrap_err().kind(),
        FsErrorKind::InvalidPath,
        "the root does not move"
    );
}

#[test]
fn move_dir_takes_a_name_that_is_not_unicode_with_the_directory() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    fs.add_name_not_unicode("/work/d").unwrap();
    fs.move_dir("/work/d", "/work/e").unwrap();
    assert_eq!(
        fs.list_dir("/work/e").unwrap_err().kind(),
        FsErrorKind::NotUnicode
    );
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    assert_eq!(fs.list_dir("/work/d").unwrap(), Vec::<String>::new());
}

#[test]
fn open_dir_of_an_absent_path_is_not_found() {
    let mut fs = with_work_dir();
    assert_eq!(
        fs.open_dir("/work/absent").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn create_new_in_refuses_a_nul_before_it_makes_any_directory() {
    let mut fs = with_work_dir();
    let dir = fs.open_dir("/work").unwrap();
    for relative in ["a/b\0c/f", "a/b/f\0"] {
        assert_eq!(
            fs.create_new_in(dir, relative, b"x", Access::Default)
                .unwrap_err()
                .kind(),
            FsErrorKind::InvalidPath,
            "{relative:?}"
        );
        assert!(
            fs.metadata("/work/a").is_err(),
            "nothing was made: {relative:?}"
        );
    }
}

// flyingrobots/parley-vous#301: the secure-path trust rule as the double implements it (the port
// doc on `creates_anchored`). `/work/evil` is a directory another user owns and can write: a link
// it holds could be repointed by that user.

/// `/work/real` (a directory, with `file` in it) and `/work/evil`, which another user owns and
/// can write.
fn with_evil_dir() -> MemoryFilesystem {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/real", Access::Default).unwrap();
    fs.create_new("/work/real/file", b"x", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/evil", Access::Default).unwrap();
    fs.set_owner("/work/evil", Owner::Other).unwrap();
    fs.set_mode("/work/evil", 0o777).unwrap();
    fs
}

#[test]
fn a_link_reached_through_another_links_target_is_checked_where_it_is_held() {
    let mut fs = with_evil_dir();
    fs.symlink("/work/evil/l2", "/work/real").unwrap();
    fs.symlink("/work/l1", "/work/evil/l2").unwrap();
    assert!(
        fs.create_new("/work/l1/new", b"x", Access::Default)
            .is_err(),
        "created through a link another user can repoint"
    );
    assert!(fs.metadata("/work/real/new").is_err());
}

#[test]
fn a_final_link_an_append_follows_is_checked_where_it_is_held() {
    let mut fs = with_evil_dir();
    fs.symlink("/work/evil/link", "/work/real/file").unwrap();
    assert!(
        fs.append("/work/evil/link", b"y", IfAbsent::Fail).is_err(),
        "appended through a link another user can repoint"
    );
    assert_eq!(fs.read("/work/real/file").unwrap(), b"x");
}

#[test]
fn open_dir_checks_the_directory_holding_every_link_it_traverses() {
    let mut fs = with_evil_dir();
    fs.symlink("/work/evil/d", "/work/real").unwrap();
    assert!(
        fs.open_dir("/work/evil/d").is_err(),
        "opened through a link another user can repoint"
    );
}

#[test]
fn a_writable_sticky_directory_that_ends_the_chain_is_refused() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/shared", Access::Default).unwrap();
    fs.set_owner("/shared", Owner::Root).unwrap();
    fs.set_mode("/shared", 0o777 | STICKY).unwrap();
    assert!(
        fs.open_dir("/shared").is_err(),
        "no user-owned directory below it"
    );
    fs.create_dir_all("/shared/mine", Access::Default).unwrap();
    fs.set_mode("/shared/mine", 0o700).unwrap();
    assert!(fs.open_dir("/shared/mine").is_ok());
}

#[test]
fn a_held_root_owned_directory_is_refused_for_create_new_in_as_the_port_requires() {
    // The port's `create_new_in` obligation: every directory the walk passes through, the held
    // root included, is this process's user's, with no group or other write. The anchor rule
    // (this user or root) is for the directories above the held one, not the held one itself
    // (flyingrobots/parley-vous#301, Codex round 1 on #397).
    let mut fs = with_work_dir();
    fs.create_dir_all("/anchor", Access::Default).unwrap();
    fs.set_owner("/anchor", Owner::Root).unwrap();
    fs.set_mode("/anchor", 0o755).unwrap();
    let held = fs.open_dir("/anchor").unwrap();
    assert!(
        fs.create_new_in(held, "f", b"x", Access::Default).is_err(),
        "a held directory root owns is not this user's"
    );
    assert!(fs.metadata("/anchor/f").is_err());
}

#[test]
fn move_dir_refuses_a_destination_inside_the_source_through_a_link() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    fs.create_new("/work/d/f", b"x", Access::Default).unwrap();
    fs.symlink("/work/alias", "/work/d").unwrap();
    assert_eq!(
        fs.move_dir("/work/d", "/work/alias/child")
            .unwrap_err()
            .kind(),
        FsErrorKind::InvalidPath
    );
    assert_eq!(
        fs.read("/work/d/f").unwrap(),
        b"x",
        "the source is untouched"
    );
}

#[test]
fn move_dir_to_its_own_name_is_already_exists() {
    let mut fs = with_work_dir();
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    assert_eq!(
        fs.move_dir("/work/d", "/work/d").unwrap_err().kind(),
        FsErrorKind::AlreadyExists
    );
}

//! Paths in the in-memory filesystem: every operation refuses a path that is not normalised
//! before acting, creation never follows a final symbolic link, and the resolver's limits.
//! Oracle: the filesystem port's module documentation (src/port/filesystem.rs). Baker Street
//! round 2: B-F-1 (probe P2: a real `remove_dir_all("<link>/")` deletes through the link),
//! B-F-2 (probe P1), B-F-5, W-R-12.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use parley_vous_core::memory::MemoryFilesystem;
use parley_vous_core::port::{
    Access, ByteWindow, EntryKind, Filesystem, FsErrorKind, IfAbsent, UnixNanos,
};

/// `/work` holding the file `/work/f` and the directory `/work/d`, whose time is the epoch.
fn world() -> MemoryFilesystem {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work/d", Access::Default).unwrap();
    fs.create_new("/work/f", b"x", Access::Default).unwrap();
    fs
}

/// The error kind each of the eleven operations gives for `path`, `None` for success, in
/// `Filesystem`'s declaration order. `hard_link` is given `path` as its existing name.
fn every_operation(fs: &mut MemoryFilesystem, path: &str) -> Vec<Option<FsErrorKind>> {
    let kind = |r: Result<(), parley_vous_core::port::FsError>| r.err().map(|e| e.kind());
    vec![
        kind(fs.read(path).map(drop)),
        kind(fs.read_at(path, ByteWindow::new(0, 1)).map(drop)),
        kind(fs.metadata(path).map(drop)),
        kind(fs.list_dir(path).map(drop)),
        kind(fs.canonicalize(path).map(drop)),
        kind(fs.create_dir_all(path, Access::Default)),
        kind(fs.create_new(path, b"", Access::Default)),
        kind(fs.append(path, b"", IfAbsent::Create(Access::Default))),
        kind(fs.hard_link(path, "/work/fresh")),
        kind(fs.remove_file(path)),
        kind(fs.remove_dir_all(path)),
    ]
}

const REFUSED: [Option<FsErrorKind>; 11] = [Some(FsErrorKind::InvalidPath); 11];

#[test]
fn every_operation_refuses_a_trailing_slash() {
    let mut fs = world();
    assert_eq!(every_operation(&mut fs, "/work/d/"), REFUSED);
}

#[test]
fn every_operation_refuses_a_dot_component() {
    let mut fs = world();
    assert_eq!(every_operation(&mut fs, "/work/./d"), REFUSED);
}

#[test]
fn every_operation_refuses_a_dot_dot_component() {
    let mut fs = world();
    assert_eq!(every_operation(&mut fs, "/work/d/../f"), REFUSED);
}

#[test]
fn every_operation_refuses_an_empty_component() {
    let mut fs = world();
    assert_eq!(every_operation(&mut fs, "/work//f"), REFUSED);
}

#[test]
fn every_operation_refuses_a_relative_path() {
    let mut fs = world();
    assert_eq!(every_operation(&mut fs, "work/f"), REFUSED);
}

#[test]
fn every_operation_refuses_a_nul() {
    let mut fs = world();
    assert_eq!(every_operation(&mut fs, "/work/f\0x"), REFUSED);
}

#[test]
fn hard_link_refuses_a_new_name_that_is_not_normalised() {
    let mut fs = world();
    assert_eq!(
        fs.hard_link("/work/f", "/work/d/../g").unwrap_err().kind(),
        FsErrorKind::InvalidPath
    );
}

#[test]
fn a_refused_path_changes_nothing() {
    let mut fs = world();
    let _ = every_operation(&mut fs, "/work/new/");
    let _ = every_operation(&mut fs, "/work/missing/../g");
    let mut names = fs.list_dir("/work").unwrap();
    names.sort();
    assert_eq!(
        (names, fs.read("/work/f").unwrap()),
        (vec!["d".to_owned(), "f".to_owned()], b"x".to_vec())
    );
}

/// Probe P2: `/work/bundle/side` is a link to `/work/outside`. On a real host,
/// `remove_dir_all("…/side/")` deletes `outside`; the port refuses the path instead.
fn bundle_with_link_out() -> MemoryFilesystem {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work/outside", Access::Default).unwrap();
    fs.create_new("/work/outside/keep.txt", b"keep", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/bundle", Access::Default).unwrap();
    fs.symlink("/work/bundle/side", "/work/outside").unwrap();
    fs
}

#[test]
fn remove_dir_all_of_a_link_with_a_trailing_slash_is_refused_and_touches_nothing() {
    let mut fs = bundle_with_link_out();
    let err = fs.remove_dir_all("/work/bundle/side/").unwrap_err();
    assert_eq!(
        (
            err.kind(),
            fs.read("/work/outside/keep.txt").unwrap(),
            fs.list_dir("/work/bundle").unwrap()
        ),
        (
            FsErrorKind::InvalidPath,
            b"keep".to_vec(),
            vec!["side".to_owned()]
        )
    );
}

#[test]
fn remove_dir_all_of_a_link_followed_by_dot_is_refused_and_touches_nothing() {
    let mut fs = bundle_with_link_out();
    let err = fs.remove_dir_all("/work/bundle/side/.").unwrap_err();
    assert_eq!(
        (
            err.kind(),
            fs.read("/work/outside/keep.txt").unwrap(),
            fs.list_dir("/work/bundle").unwrap()
        ),
        (
            FsErrorKind::InvalidPath,
            b"keep".to_vec(),
            vec!["side".to_owned()]
        )
    );
}

#[test]
fn remove_file_of_a_link_with_a_trailing_slash_is_refused_and_keeps_the_link() {
    let mut fs = bundle_with_link_out();
    let err = fs.remove_file("/work/bundle/side/").unwrap_err();
    assert_eq!(
        (err.kind(), fs.list_dir("/work/bundle").unwrap()),
        (FsErrorKind::InvalidPath, vec!["side".to_owned()])
    );
}

// B-F-2 (probe P1): creation never follows a final symbolic link.

#[test]
fn append_under_create_through_a_dangling_symbolic_link_is_refused_and_creates_nothing() {
    let mut fs = world();
    fs.create_dir_all("/work/outside", Access::Default).unwrap();
    fs.symlink("/work/seg.jsonl", "/work/outside/target.jsonl")
        .unwrap();
    let err = fs
        .append(
            "/work/seg.jsonl",
            b"line\n",
            IfAbsent::Create(Access::OwnerOnly),
        )
        .unwrap_err();
    assert_eq!(
        (
            err.kind(),
            fs.metadata("/work/outside/target.jsonl")
                .unwrap_err()
                .kind()
        ),
        (FsErrorKind::AlreadyExists, FsErrorKind::NotFound)
    );
}

#[test]
fn append_through_a_symbolic_link_to_an_existing_file_appends_to_it() {
    let mut fs = world();
    fs.symlink("/work/l", "/work/f").unwrap();
    fs.append("/work/l", b"y", IfAbsent::Create(Access::Default))
        .unwrap();
    assert_eq!(fs.read("/work/f").unwrap(), b"xy");
}

// W-R-12: the resolver's limits, each pinned so the surviving mutants of round 1 are killed.

#[test]
fn a_symbolic_link_loop_is_refused_with_other() {
    let mut fs = world();
    fs.symlink("/work/x", "y").unwrap();
    fs.symlink("/work/y", "x").unwrap();
    let (sent, received) = mpsc::channel();
    // A resolver without a bound never returns; the test fails on the timeout instead of hanging.
    thread::spawn(move || sent.send(fs.read("/work/x").map_err(|e| e.kind())).unwrap());
    let outcome = received
        .recv_timeout(Duration::from_secs(10))
        .expect("resolution of a link loop did not finish");
    assert_eq!(outcome, Err(FsErrorKind::Other));
}

#[test]
fn a_path_through_a_regular_file_is_refused_with_other() {
    let fs = world();
    assert_eq!(fs.read("/work/f/x").unwrap_err().kind(), FsErrorKind::Other);
}

#[test]
fn remove_dir_all_of_the_root_is_refused_and_removes_nothing() {
    let mut fs = world();
    let err = fs.remove_dir_all("/").unwrap_err();
    assert_eq!(
        (err.kind(), fs.metadata("/work/d").unwrap().kind()),
        (FsErrorKind::Other, EntryKind::Directory)
    );
}

#[test]
fn a_relative_link_target_resolves_against_the_links_directory() {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/a/b", Access::Default).unwrap();
    fs.create_dir_all("/a/c", Access::Default).unwrap();
    fs.create_dir_all("/c", Access::Default).unwrap();
    fs.symlink("/a/b/l", "../c").unwrap();
    assert_eq!(fs.canonicalize("/a/b/l").unwrap(), "/a/c");
}

// Baker Street round 3, C-F-1 (the checker's residue probe, and APFS probes E1 and E2): `..` in
// a link target climbs out of a real directory only. Oracle: POSIX, ENOENT for `..` after a
// component that does not exist, ENOTDIR (Other) after a file.

#[test]
fn a_link_target_climbing_out_of_a_missing_component_is_not_found_and_removes_nothing() {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/w/bundle", Access::Default).unwrap();
    fs.create_dir_all("/w/outside/sub", Access::Default)
        .unwrap();
    fs.symlink("/w/bundle/l", "missing/../../outside").unwrap();
    let err = fs.remove_dir_all("/w/bundle/l/sub").unwrap_err();
    assert_eq!(
        (err.kind(), fs.metadata("/w/outside/sub").unwrap().kind()),
        (FsErrorKind::NotFound, EntryKind::Directory)
    );
}

#[test]
fn canonicalize_of_a_link_climbing_out_of_a_missing_component_is_not_found() {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/w/outside", Access::Default).unwrap();
    fs.symlink("/w/l", "missing/../outside").unwrap();
    assert_eq!(
        fs.canonicalize("/w/l").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
}

#[test]
fn a_link_target_climbing_out_of_a_file_is_refused_with_other() {
    let mut fs = world();
    fs.symlink("/work/l", "f/../d").unwrap();
    assert_eq!(
        fs.canonicalize("/work/l").unwrap_err().kind(),
        FsErrorKind::Other
    );
}

// Round 3, N-H-2: the link bound is 32 expansions, the smaller of Linux's 40 and macOS's
// MAXSYMLINKS of 32 (sys/param.h; a 33-link chain fails with ELOOP on APFS), so a chain the
// in-memory filesystem resolves resolves on both.

/// `/c/f` and a chain of `links` links ending at it; returns the name at the head of the chain.
fn chain(fs: &mut MemoryFilesystem, links: u32) -> String {
    fs.create_dir_all("/c", Access::Default).unwrap();
    fs.create_new("/c/f", b"x", Access::Default).unwrap();
    let mut previous = "f".to_owned();
    for i in 0..links {
        let name = format!("l{i}");
        fs.symlink(&format!("/c/{name}"), &previous).unwrap();
        previous = name;
    }
    format!("/c/{previous}")
}

#[test]
fn a_chain_of_32_links_resolves() {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    let head = chain(&mut fs, 32);
    assert_eq!(fs.read(&head).unwrap(), b"x");
}

#[test]
fn a_chain_of_33_links_is_refused_with_other() {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    let head = chain(&mut fs, 33);
    assert_eq!(fs.read(&head).unwrap_err().kind(), FsErrorKind::Other);
}

// Round 3, C-F-2: under IfAbsent::Create, a link to a directory is Other (EISDIR), not
// AlreadyExists, which is kept for a dangling link.

#[test]
fn append_under_create_through_a_symbolic_link_to_a_directory_is_refused_with_other() {
    let mut fs = world();
    fs.symlink("/work/ld", "/work/d").unwrap();
    assert_eq!(
        fs.append("/work/ld", b"x", IfAbsent::Create(Access::Default))
            .unwrap_err()
            .kind(),
        FsErrorKind::Other
    );
}

// Round 4, C-F-4: under IfAbsent::Create, a directory that is absent is NotFound, as the Errors
// section and the host recipe's step 1 say; the history directory is created only when the
// environment names it, so this is an ordinary state.
#[test]
fn append_under_create_in_a_missing_directory_is_not_found() {
    let mut fs = world();
    let err = fs
        .append(
            "/work/absent/2026-12-01.jsonl",
            b"x",
            IfAbsent::Create(Access::OwnerOnly),
        )
        .unwrap_err();
    assert_eq!(err.kind(), FsErrorKind::NotFound);
}

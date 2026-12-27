//! Every path the core passes to a port is normalised, and a relative path or a `..` is resolved
//! by the core first, against the stated working directory (cases from the Baker Street review
//! of flyingrobots/parley-vous#246: `read/lines.ts` `readFileLines`, `read/load.ts:811`). The
//! in-memory filesystem refuses a path that is not normalised, as a host must, so a read that
//! succeeds shows the core passed a normalised one.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]

mod read_common;

mod read_local_user;
use parley_vous_core::read::{PathError, ReadError, ReadOptions, normalise};
use read_common::{RUN, ok_end, put, world};
use read_local_user::read_receipt_file;

#[test]
fn normalise_resolves_relative_dot_and_dot_dot_against_the_base() {
    for (base, path, want) in [
        ("/work", "/a/b", "/a/b"),
        ("/work", "a/b", "/work/a/b"),
        ("/work", "./a", "/work/a"),
        ("/work", "../a", "/a"),
        ("/work/x/y", "../../a/./b", "/work/a/b"),
        ("/work", "a//b///c", "/work/a/b/c"),
        ("/work", "a/b/", "/work/a/b"),
        ("/work", "/a/../b", "/b"),
        ("/work", "../../../..", "/"),
        ("/work", "/..", "/"),
        ("/work", "", "/work"),
        ("/work", ".", "/work"),
        ("/", "a", "/a"),
        ("/work/", "a", "/work/a"),
        ("/work/../other", "a", "/other/a"),
    ] {
        assert_eq!(normalise(base, path).unwrap(), want, "{base} + {path}");
    }
}

#[test]
fn normalise_refuses_a_nul_and_a_relative_base() {
    assert_eq!(normalise("/work", "a\0b"), Err(PathError::Nul));
    assert_eq!(normalise("/wo\0rk", "a"), Err(PathError::Nul));
    assert_eq!(normalise("work", "a"), Err(PathError::BaseNotAbsolute));
    // An absolute path needs no base to be good.
    assert_eq!(normalise("work", "/a"), Ok("/a".to_owned()));
}

#[test]
fn a_relative_path_is_resolved_against_the_environments_working_directory() {
    let (mut fs, env) = world();
    put(
        &mut fs,
        "/work/r/f.jsonl",
        ok_end(RUN, 1)
            .as_bytes()
            .iter()
            .chain(b"\n")
            .copied()
            .collect::<Vec<_>>()
            .as_slice(),
    );
    let file = read_receipt_file(&fs, &env, "r/f.jsonl", &ReadOptions::default()).unwrap();
    assert_eq!(
        (file.path.as_str(), file.records.len()),
        ("/work/r/f.jsonl", 1)
    );
    let file = read_receipt_file(&fs, &env, "r/../r/./f.jsonl", &ReadOptions::default()).unwrap();
    assert_eq!(file.path, "/work/r/f.jsonl");
    let file = read_receipt_file(&fs, &env, "../work//r/f.jsonl", &ReadOptions::default()).unwrap();
    assert_eq!(file.path, "/work/r/f.jsonl");
}

#[test]
fn the_stated_cwd_wins_over_the_processs_working_directory() {
    let (mut fs, env) = world();
    let line = format!("{}\n", ok_end(RUN, 1));
    put(&mut fs, "/other/h.jsonl", line.as_bytes());
    put(&mut fs, "/work/h.jsonl", format!("{line}{line}").as_bytes());
    let opts = ReadOptions {
        cwd: Some("/other".to_owned()),
        ..ReadOptions::default()
    };
    let file = read_receipt_file(&fs, &env, "h.jsonl", &opts).unwrap();
    assert_eq!((file.path.as_str(), file.lines), ("/other/h.jsonl", 1));
    // An absolute path ignores both.
    let file = read_receipt_file(&fs, &env, "/work/h.jsonl", &opts).unwrap();
    assert_eq!(file.lines, 2);
}

#[test]
fn a_relative_cwd_is_itself_resolved_against_the_environment() {
    let (mut fs, env) = world();
    put(
        &mut fs,
        "/work/sub/h.jsonl",
        format!("{}\n", ok_end(RUN, 1)).as_bytes(),
    );
    let opts = ReadOptions {
        cwd: Some("sub".to_owned()),
        ..ReadOptions::default()
    };
    assert_eq!(
        read_receipt_file(&fs, &env, "h.jsonl", &opts).unwrap().path,
        "/work/sub/h.jsonl"
    );
}

#[test]
fn a_lost_working_directory_matters_only_to_a_path_that_needs_it() {
    let (mut fs, mut env) = world();
    put(
        &mut fs,
        "/work/f.jsonl",
        format!("{}\n", ok_end(RUN, 1)).as_bytes(),
    );
    env.lose_current_dir();
    assert!(matches!(
        read_receipt_file(&fs, &env, "f.jsonl", &ReadOptions::default()),
        Err(ReadError::NoCurrentDir(_))
    ));
    assert_eq!(
        read_receipt_file(&fs, &env, "/work/f.jsonl", &ReadOptions::default())
            .unwrap()
            .lines,
        1
    );
    let opts = ReadOptions {
        cwd: Some("/work".to_owned()),
        ..ReadOptions::default()
    };
    assert_eq!(
        read_receipt_file(&fs, &env, "f.jsonl", &opts)
            .unwrap()
            .lines,
        1
    );
}

#[test]
fn a_nul_in_a_path_is_refused_before_any_port_call() {
    let (fs, env) = world();
    assert_eq!(
        read_receipt_file(&fs, &env, "/work/a\0b", &ReadOptions::default()),
        Err(ReadError::Path(PathError::Nul))
    );
}

#[test]
fn a_relative_stated_cwd_does_not_stop_a_read_of_an_absolute_path() {
    // The environment has no working directory, the stated cwd is relative, and the path is
    // absolute: it needs no base, so the read must not ask for one (review of PR 258, M-F-7).
    let (mut fs, mut env) = world();
    put(
        &mut fs,
        "/work/f.jsonl",
        format!("{}\n", ok_end(RUN, 1)).as_bytes(),
    );
    env.lose_current_dir();
    let opts = ReadOptions {
        cwd: Some("rel".to_owned()),
        ..ReadOptions::default()
    };
    let file = read_receipt_file(&fs, &env, "/work/f.jsonl", &opts).unwrap();
    assert_eq!((file.path.as_str(), file.lines), ("/work/f.jsonl", 1));
    // A relative path still needs the base that cannot be had.
    assert!(matches!(
        read_receipt_file(&fs, &env, "f.jsonl", &opts),
        Err(ReadError::NoCurrentDir(_))
    ));
}

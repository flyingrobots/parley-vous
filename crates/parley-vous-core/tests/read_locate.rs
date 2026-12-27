//! Locating receipts (spec §5, §5.2), through the filesystem and environment ports. Oracle: the
//! spec text and the TypeScript reader's rows RD-1a to RD-1c, RD-2a to RD-2e, RD-15f, RD-23i and
//! RD-23k (`docs/topics/parley-read/test-plan.md`), with the state keys of the TypeScript
//! writer's own derivation as golden values.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_common;

mod read_local_user;
use parley_vous_core::memory::{Fault, MemoryEnvironment, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::{Access, Filesystem, FsErrorKind};
use parley_vous_core::read::{
    DefectCode, LocateError, LocateOptions, Presence, ReadError, Where, repo_receipt_dir,
    resolve_cwd, resolve_named, state_receipt_dir,
};
use read_common::{RUN, RUN2, ok_end, put, world};
use read_local_user::{locate_receipt_files, read_located, receipt_locations};

/// The state key of `/work`, `sha256("/work")[..16]`, and of a path that does not exist, as the
/// TypeScript writer's `stateReceiptDir` gives them.
const KEY_WORK: &str = "0c9a453fad615c83";
const KEY_NONEXISTENT_WORK: &str = "edadf54c5239963d";

fn world_with_home() -> (MemoryFilesystem, MemoryEnvironment) {
    let (fs, mut env) = world();
    env.set_home_dir(Some("/home/u"));
    (fs, env)
}

fn line(run: &str, seq: u32) -> Vec<u8> {
    format!("{}\n", ok_end(run, seq)).into_bytes()
}

fn names(files: &[parley_vous_core::read::LocatedFile]) -> Vec<(Where, &str)> {
    files.iter().map(|f| (f.kind, f.path.as_str())).collect()
}

// ---- the paths ---------------------------------------------------------------------------------

#[test]
fn the_repo_dir_is_under_the_working_directory_resolved_by_the_core() {
    let (_, env) = world();
    for (cwd, want) in [
        ("/work", "/work/.parley-vous/receipts"),
        ("/work/", "/work/.parley-vous/receipts"),
        ("/work/a/..", "/work/.parley-vous/receipts"),
        ("sub", "/work/sub/.parley-vous/receipts"),
        ("../x", "/x/.parley-vous/receipts"),
        ("/", "/.parley-vous/receipts"),
    ] {
        assert_eq!(repo_receipt_dir(&env, Some(cwd)).unwrap(), want, "{cwd}");
    }
}

#[test]
fn rd_1b_the_state_dir_is_keyed_as_the_writer_keys_it() {
    let (fs, env) = world_with_home();
    // `/work` exists, so its canonical path is itself.
    assert_eq!(
        state_receipt_dir(&fs, &env, Some("/work"))
            .unwrap()
            .as_deref(),
        Some(format!("/home/u/.local/state/parley-vous/{KEY_WORK}/receipts").as_str())
    );
    // A path that does not exist keeps its own text, as `realpath`'s failure does in the writer.
    assert_eq!(
        state_receipt_dir(&fs, &env, Some("/nonexistent/work"))
            .unwrap()
            .as_deref(),
        Some(format!("/home/u/.local/state/parley-vous/{KEY_NONEXISTENT_WORK}/receipts").as_str())
    );
}

#[test]
fn xdg_state_home_is_honoured_only_when_set_non_empty_and_absolute() {
    let want = |base: &str| {
        Some(format!(
            "{base}/parley-vous/{KEY_NONEXISTENT_WORK}/receipts"
        ))
    };
    for (xdg, base) in [
        (Some("/xdg"), "/xdg"),
        (Some("/xdg/"), "/xdg"),
        (Some("/a/../b"), "/b"),
        (Some("rel"), "/home/u/.local/state"),
        (Some(""), "/home/u/.local/state"),
        (None, "/home/u/.local/state"),
    ] {
        let (fs, mut env) = world_with_home();
        if let Some(x) = xdg {
            env.set_var("XDG_STATE_HOME", x);
        }
        let got = state_receipt_dir(&fs, &env, Some("/nonexistent/work")).unwrap();
        assert_eq!(got, want(base), "{xdg:?}");
    }
}

#[test]
fn with_no_state_base_there_is_no_state_location() {
    let (fs, env) = world(); // no home directory, no XDG_STATE_HOME
    assert_eq!(state_receipt_dir(&fs, &env, Some("/work")).unwrap(), None);
    let locations = receipt_locations(&fs, &env, Some("/work"))
        .unwrap()
        .locations;
    assert_eq!(
        locations.iter().map(|l| l.kind).collect::<Vec<_>>(),
        vec![Where::Repo]
    );
}

#[test]
fn the_environment_failing_is_an_error_not_a_missing_location() {
    let (fs, mut env) = world_with_home();
    env.set_var_not_unicode("XDG_STATE_HOME");
    assert!(matches!(
        state_receipt_dir(&fs, &env, Some("/work")),
        Err(LocateError::Env(_))
    ));
    let (fs, mut env) = world();
    env.set_home_dir_not_unicode();
    assert!(matches!(
        state_receipt_dir(&fs, &env, Some("/work")),
        Err(LocateError::Env(_))
    ));
    // A good XDG_STATE_HOME needs no home directory.
    env.set_var("XDG_STATE_HOME", "/xdg");
    assert!(
        state_receipt_dir(&fs, &env, Some("/work"))
            .unwrap()
            .is_some()
    );
}

#[test]
fn the_repo_hash_keys_the_worktree_root_found_by_walking_up_to_a_dot_git() {
    let (mut fs, env) = world_with_home();
    fs.create_dir_all("/work/site/.git", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/site/a/b", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/site/a/.git", Access::Default)
        .unwrap(); // nearest wins
    put(&mut fs, "/work/mod/.git", b"gitdir: x"); // a file, as in a worktree
    fs.create_dir_all("/work/mod/deep", Access::Default)
        .unwrap();
    let key = |cwd: &str| {
        state_receipt_dir(&fs, &env, Some(cwd))
            .unwrap()
            .unwrap()
            .split('/')
            .nth(6)
            .unwrap()
            .to_owned()
    };
    let hash = |p: &str| {
        parley_vous_core::digest::sha256_hex(p.as_bytes())
            .chars()
            .take(16)
            .collect::<String>()
    };
    assert_eq!(key("/work/site"), hash("/work/site"));
    assert_eq!(key("/work/site/a/b"), hash("/work/site/a"));
    assert_eq!(key("/work/mod/deep"), hash("/work/mod"));
    // Outside git: the canonical working directory itself.
    assert_eq!(key("/work"), hash("/work"));
    assert_eq!(key("/"), "8a5edab282632443");
}

#[test]
fn the_root_is_canonical_through_symlinks() {
    let (mut fs, env) = world_with_home();
    fs.create_dir_all("/work/real", Access::Default).unwrap();
    fs.symlink("/work/link", "/work/real").unwrap();
    let a = state_receipt_dir(&fs, &env, Some("/work/link")).unwrap();
    let b = state_receipt_dir(&fs, &env, Some("/work/real")).unwrap();
    assert_eq!(a, b);
}

#[test]
fn failures_probing_for_dot_git_or_canonicalizing_fall_back_as_the_writers_do() {
    let (mut fs, env) = world_with_home();
    fs.create_dir_all("/work/site/.git", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/site/sub", Access::Default)
        .unwrap();
    let clean = state_receipt_dir(&fs, &env, Some("/work/site/sub")).unwrap();
    // The writer treats an error probing `.git` as "not here"; so does the reader, to key alike.
    fs.inject(
        Op::Metadata,
        Paths::Exactly("/work/site/.git"),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let probed = state_receipt_dir(&fs, &env, Some("/work/site/sub")).unwrap();
    assert_ne!(probed, clean);
    fs.clear_faults();
    // A canonicalize that fails keeps the root as written: here the same, as nothing is linked.
    fs.inject(
        Op::Canonicalize,
        Paths::Under("/"),
        Fault::Refuse(FsErrorKind::Other, "x".to_owned()),
        0,
        None,
    )
    .unwrap();
    assert_eq!(
        state_receipt_dir(&fs, &env, Some("/work/site/sub")).unwrap(),
        clean
    );
}

// ---- the locations (RD-1) --------------------------------------------------------------------------

#[test]
fn rd_1a_a_working_directory_with_no_parley_vous_has_two_absent_locations_and_nothing_is_created() {
    let (fs, env) = world_with_home();
    let before = format!("{fs:?}");
    let locations = receipt_locations(&fs, &env, None).unwrap().locations;
    assert_eq!(
        locations
            .iter()
            .map(|l| (l.kind, l.dir.clone(), l.presence.clone()))
            .collect::<Vec<_>>(),
        vec![
            (
                Where::Repo,
                "/work/.parley-vous/receipts".to_owned(),
                Presence::Absent
            ),
            (
                Where::State,
                format!("/home/u/.local/state/parley-vous/{KEY_WORK}/receipts"),
                Presence::Absent
            ),
        ]
    );
    let located = locate_receipt_files(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!((located.files.len(), located.problems.len()), (0, 0));
    read_located(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(
        format!("{fs:?}"),
        before,
        "no directory, file or link was created or changed"
    );
}

#[test]
fn rd_1c_a_missing_location_is_absent_not_an_error_and_a_file_in_its_place_is_absent_too() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, "/work/.parley-vous/receipts", b"not a directory");
    let locations = receipt_locations(&fs, &env, None).unwrap().locations;
    assert_eq!(locations[0].presence, Presence::Absent);
}

#[test]
fn a_location_the_port_cannot_inspect_is_unknown_not_absent() {
    let (mut fs, env) = world_with_home();
    fs.create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    fs.inject(
        Op::Metadata,
        Paths::Exactly("/work/.parley-vous/receipts"),
        Fault::Refuse(FsErrorKind::Other, "permission denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let locations = receipt_locations(&fs, &env, None).unwrap().locations;
    match &locations[0].presence {
        Presence::Unknown(e) => assert_eq!(
            (e.kind(), e.message()),
            (FsErrorKind::Other, "permission denied")
        ),
        other => panic!("{other:?}"),
    }
    assert_eq!(locations[1].presence, Presence::Absent);
}

// ---- the files (RD-2) ----------------------------------------------------------------------------

#[test]
fn rd_2a_every_receipt_under_both_locations_is_found_repo_first_each_sorted_by_name() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        "/work/.parley-vous/receipts/b.jsonl",
        &line(RUN2, 1),
    );
    put(
        &mut fs,
        "/work/.parley-vous/receipts/a.jsonl",
        &line(RUN, 1),
    );
    let state = format!("/home/u/.local/state/parley-vous/{KEY_WORK}/receipts");
    put(
        &mut fs,
        &format!("{state}/c.jsonl"),
        &line("01M81NYC9E28S33150VJB00003", 1),
    );
    let located = locate_receipt_files(&fs, &env, &LocateOptions::default()).unwrap();
    let c = format!("{state}/c.jsonl");
    assert_eq!(
        names(&located.files),
        vec![
            (Where::Repo, "/work/.parley-vous/receipts/a.jsonl"),
            (Where::Repo, "/work/.parley-vous/receipts/b.jsonl"),
            (Where::State, c.as_str()),
        ]
    );
    assert_eq!(located.cwd, "/work");
    let loaded = read_located(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(
        loaded
            .reads
            .iter()
            .map(|(w, r)| (*w, r.records.len()))
            .collect::<Vec<_>>(),
        vec![(Where::Repo, 1), (Where::Repo, 1), (Where::State, 1)]
    );
}

#[test]
fn rd_2c_what_is_not_a_receipt_file_is_ignored() {
    let (mut fs, env) = world_with_home();
    let dir = "/work/.parley-vous/receipts";
    put(&mut fs, &format!("{dir}/a.jsonl"), &line(RUN, 1));
    put(&mut fs, &format!("{dir}/notes.txt"), b"hi");
    put(&mut fs, &format!("{dir}/a.jsonl.bak"), b"x");
    fs.create_dir_all(&format!("{dir}/dir.jsonl"), Access::Default)
        .unwrap();
    fs.add_other(&format!("{dir}/pipe.jsonl")).unwrap();
    fs.symlink(&format!("{dir}/link.jsonl"), &format!("{dir}/a.jsonl"))
        .unwrap();
    fs.symlink(&format!("{dir}/dangling.jsonl"), &format!("{dir}/nowhere"))
        .unwrap();
    let located = locate_receipt_files(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(
        located
            .files
            .iter()
            .map(|f| f.path.rsplit('/').next().unwrap())
            .collect::<Vec<_>>(),
        vec!["a.jsonl", "link.jsonl"]
    );
    assert_eq!(located.problems.len(), 0);
}

#[test]
fn rd_2d_an_empty_receipts_directory_is_present_with_no_files_and_no_defects() {
    let (mut fs, env) = world_with_home();
    fs.create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    let located = locate_receipt_files(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(located.locations[0].presence, Presence::Present);
    assert_eq!((located.files.len(), located.problems.len()), (0, 0));
}

#[test]
fn rd_2e_one_receipt_that_cannot_be_read_does_not_lose_the_others() {
    let (mut fs, env) = world_with_home();
    let dir = "/work/.parley-vous/receipts";
    put(&mut fs, &format!("{dir}/{RUN}.jsonl"), &line(RUN, 1));
    put(&mut fs, &format!("{dir}/{RUN2}.jsonl"), &line(RUN2, 1));
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&format!("{dir}/{RUN}.jsonl")),
        Fault::Refuse(FsErrorKind::Other, "permission denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let loaded = read_located(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(loaded.reads.len(), 1);
    assert_eq!(loaded.reads[0].1.runs, vec![RUN2.to_owned()]);
    let [(Where::Repo, ReadError::Unreadable { defect, source })] = loaded.unreadable.as_slice()
    else {
        panic!("{:?}", loaded.unreadable)
    };
    assert_eq!(
        (defect.code, defect.run.as_deref(), source.message()),
        (
            DefectCode::ReceiptUnreadable,
            Some(RUN),
            "permission denied"
        )
    );
}

#[test]
fn a_directory_that_cannot_be_listed_is_a_problem_and_the_other_location_is_still_read() {
    let (mut fs, env) = world_with_home();
    let state = format!("/home/u/.local/state/parley-vous/{KEY_WORK}/receipts");
    put(
        &mut fs,
        "/work/.parley-vous/receipts/a.jsonl",
        &line(RUN, 1),
    );
    put(&mut fs, &format!("{state}/b.jsonl"), &line(RUN2, 1));
    fs.inject(
        Op::ListDir,
        Paths::Exactly("/work/.parley-vous/receipts"),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let located = locate_receipt_files(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(names(&located.files).len(), 1);
    assert_eq!(located.files[0].kind, Where::State);
    let [problem] = located.problems.as_slice() else {
        panic!("{:?}", located.problems)
    };
    assert_eq!(
        (problem.code, problem.section, problem.file.as_str()),
        (
            DefectCode::LocationUnreadable,
            "§5",
            "/work/.parley-vous/receipts"
        )
    );
    assert!(!problem.code.is_quarantine() && !problem.code.is_held_back());
}

#[test]
fn a_name_that_is_not_unicode_makes_its_directory_a_problem_not_a_missing_one() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        "/work/.parley-vous/receipts/a.jsonl",
        &line(RUN, 1),
    );
    fs.add_name_not_unicode("/work/.parley-vous/receipts")
        .unwrap();
    let located = locate_receipt_files(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(located.problems.len(), 1);
}

#[test]
fn a_file_the_port_cannot_inspect_is_a_problem_naming_its_run() {
    let (mut fs, env) = world_with_home();
    let dir = "/work/.parley-vous/receipts";
    put(&mut fs, &format!("{dir}/{RUN}.jsonl"), &line(RUN, 1));
    put(&mut fs, &format!("{dir}/{RUN2}.jsonl"), &line(RUN2, 1));
    fs.inject(
        Op::Metadata,
        Paths::Exactly(&format!("{dir}/{RUN}.jsonl")),
        Fault::Refuse(FsErrorKind::Other, "x".to_owned()),
        0,
        None,
    )
    .unwrap();
    let located = locate_receipt_files(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(located.files.len(), 1);
    assert_eq!(
        (located.problems[0].code, located.problems[0].run.as_deref()),
        (DefectCode::ReceiptUnreadable, Some(RUN))
    );
}

// ---- the working directory (RD-15f, #246) ----------------------------------------------------------

#[test]
fn rd_15f_a_read_that_states_no_cwd_uses_and_reports_the_environments() {
    let (fs, env) = world_with_home();
    assert_eq!(resolve_cwd(&env, None).unwrap(), "/work");
    assert_eq!(
        locate_receipt_files(&fs, &env, &LocateOptions::default())
            .unwrap()
            .cwd,
        "/work"
    );
    assert_eq!(resolve_cwd(&env, Some("sub/../x")).unwrap(), "/work/x");
    assert_eq!(resolve_cwd(&env, Some("/a/./b")).unwrap(), "/a/b");
    let opts = LocateOptions {
        cwd: Some("../other".to_owned()),
        ..LocateOptions::default()
    };
    assert_eq!(
        locate_receipt_files(&fs, &env, &opts).unwrap().cwd,
        "/other"
    );
}

#[test]
fn a_lost_working_directory_matters_only_when_something_relative_needs_it() {
    let (fs, mut env) = world_with_home();
    env.lose_current_dir();
    assert!(matches!(
        resolve_cwd(&env, None),
        Err(LocateError::NoCurrentDir(_))
    ));
    assert!(matches!(
        resolve_cwd(&env, Some("rel")),
        Err(LocateError::NoCurrentDir(_))
    ));
    assert_eq!(resolve_cwd(&env, Some("/work")).unwrap(), "/work");
    let opts = LocateOptions {
        cwd: Some("/work".to_owned()),
        ..LocateOptions::default()
    };
    assert_eq!(
        locate_receipt_files(&fs, &env, &opts)
            .unwrap()
            .locations
            .len(),
        2
    );
    assert!(matches!(
        locate_receipt_files(&fs, &env, &LocateOptions::default()),
        Err(LocateError::NoCurrentDir(_))
    ));
}

#[test]
fn a_nul_in_the_cwd_is_refused() {
    let (_, env) = world();
    assert!(matches!(
        resolve_cwd(&env, Some("/a\0b")),
        Err(LocateError::Path(_))
    ));
}

// ---- history segments (RD-23i, RD-23k) -------------------------------------------------------------

#[test]
fn the_history_file_a_caller_names_is_resolved_against_the_stated_cwd_not_the_processs() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, "/other/h/2026-12-01.jsonl", &line(RUN, 1));
    put(&mut fs, "/work/h/2026-12-01.jsonl", &line(RUN2, 1));
    assert_eq!(
        resolve_named(&env, Some("/other"), "h/2026-12-01.jsonl").unwrap(),
        "/other/h/2026-12-01.jsonl"
    );
    assert_eq!(
        resolve_named(&env, None, "h/../h/2026-12-01.jsonl").unwrap(),
        "/work/h/2026-12-01.jsonl"
    );
    assert_eq!(
        resolve_named(&env, Some("/other"), "/work/h/2026-12-01.jsonl").unwrap(),
        "/work/h/2026-12-01.jsonl"
    );
    let opts = LocateOptions {
        cwd: Some("/other".to_owned()),
        history: vec!["h/2026-12-01.jsonl".to_owned()],
    };
    let loaded = read_located(&fs, &env, &opts).unwrap();
    let (kind, read) = loaded.reads.last().unwrap();
    assert_eq!(
        (*kind, read.path.as_str(), read.runs.clone()),
        (
            Where::History,
            "/other/h/2026-12-01.jsonl",
            vec![RUN.to_owned()]
        )
    );
}

#[test]
fn rd_23k_named_segments_are_read_after_the_receipts_in_the_order_named_with_no_run_in_their_name()
{
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        "/work/.parley-vous/receipts/a.jsonl",
        &line(RUN, 1),
    );
    put(&mut fs, "/work/h/b.jsonl", &line(RUN, 2));
    put(&mut fs, "/work/h/a.jsonl", &line(RUN2, 1));
    let opts = LocateOptions {
        history: vec!["h/b.jsonl".to_owned(), "h/a.jsonl".to_owned()],
        ..LocateOptions::default()
    };
    let located = locate_receipt_files(&fs, &env, &opts).unwrap();
    assert_eq!(
        names(&located.files),
        vec![
            (Where::Repo, "/work/.parley-vous/receipts/a.jsonl"),
            (Where::History, "/work/h/b.jsonl"),
            (Where::History, "/work/h/a.jsonl")
        ]
    );
    let loaded = read_located(&fs, &env, &opts).unwrap();
    assert_eq!(loaded.reads[1].1.run, None);
}

#[test]
fn rd_23i_a_segment_the_caller_names_and_the_reader_cannot_open_is_a_history_defect() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, "/work/h/a.jsonl", &line(RUN, 1));
    fs.inject(
        Op::ReadAt,
        Paths::Exactly("/work/h/a.jsonl"),
        Fault::Refuse(FsErrorKind::Other, "x".to_owned()),
        0,
        None,
    )
    .unwrap();
    let opts = LocateOptions {
        history: vec!["h/a.jsonl".to_owned(), "h/missing.jsonl".to_owned()],
        ..LocateOptions::default()
    };
    let loaded = read_located(&fs, &env, &opts).unwrap();
    assert_eq!(loaded.reads.len(), 0);
    let codes: Vec<_> = loaded
        .unreadable
        .iter()
        .map(|(_, e)| match e {
            ReadError::Unreadable { defect, .. } => {
                (defect.code, defect.section, defect.run.clone())
            }
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(codes, vec![(DefectCode::HistoryUnreadable, "§8", None); 2]);
}

#[test]
fn nothing_is_created_whatever_is_read() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        "/work/.parley-vous/receipts/a.jsonl",
        &line(RUN, 1),
    );
    put(&mut fs, "/work/h/a.jsonl", &line(RUN, 2));
    let before = format!("{fs:?}");
    let opts = LocateOptions {
        history: vec!["h/a.jsonl".to_owned(), "none".to_owned()],
        ..LocateOptions::default()
    };
    read_located(&fs, &env, &opts).unwrap();
    assert_eq!(format!("{fs:?}"), before);
}

// ---- review of PR 260 ----------------------------------------------------------------------------

#[test]
fn a_file_where_a_directory_of_the_path_would_be_makes_the_location_absent() {
    // Owner's ruling: the core asks for each component's metadata, and a component that is not a
    // directory means nothing is there, however deep it is.
    for blocker in ["/work/.parley-vous", "/work/.parley-vous/receipts"] {
        let (mut fs, env) = world_with_home();
        let dir = blocker.rsplit_once('/').unwrap().0;
        fs.create_dir_all(dir, Access::Default).unwrap();
        put(&mut fs, blocker, b"a file");
        let placed = receipt_locations(&fs, &env, None).unwrap();
        assert_eq!(placed.locations[0].presence, Presence::Absent, "{blocker}");
        assert_eq!(placed.problems.len(), 0, "{blocker}");
        let located = locate_receipt_files(&fs, &env, &LocateOptions::default()).unwrap();
        assert_eq!(
            (located.files.len(), located.problems.len()),
            (0, 0),
            "{blocker}"
        );
    }
    // The state side too: a file named `.local` in the home directory.
    let (mut fs, env) = world_with_home();
    put(&mut fs, "/home/u/.local", b"a file");
    assert_eq!(
        receipt_locations(&fs, &env, None).unwrap().locations[1].presence,
        Presence::Absent
    );
}

#[test]
fn a_component_the_port_cannot_inspect_is_still_unknown() {
    let (mut fs, env) = world_with_home();
    fs.inject(
        Op::Metadata,
        Paths::Exactly("/work/.parley-vous"),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let located = locate_receipt_files(&fs, &env, &LocateOptions::default()).unwrap();
    assert!(matches!(
        located.locations[0].presence,
        Presence::Unknown(_)
    ));
    // An Unknown location is also a problem, so an empty list is not read as an empty directory.
    let [problem] = located.problems.as_slice() else {
        panic!("{:?}", located.problems)
    };
    assert_eq!(
        (problem.code, problem.file.as_str()),
        (
            DefectCode::LocationUnreadable,
            "/work/.parley-vous/receipts"
        )
    );
}

#[test]
fn no_state_base_is_a_named_problem_and_the_repo_location_is_still_read() {
    let (mut fs, env) = world(); // no home directory, no XDG_STATE_HOME
    put(
        &mut fs,
        "/work/.parley-vous/receipts/a.jsonl",
        &line(RUN, 1),
    );
    let placed = receipt_locations(&fs, &env, None).unwrap();
    assert_eq!(
        placed.locations.iter().map(|l| l.kind).collect::<Vec<_>>(),
        vec![Where::Repo]
    );
    assert_eq!(
        placed.problems.iter().map(|p| p.code).collect::<Vec<_>>(),
        vec![DefectCode::StateBaseUnavailable]
    );
    let loaded = read_located(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(loaded.reads.len(), 1);
    assert_eq!(
        loaded.located.problems[0].code,
        DefectCode::StateBaseUnavailable
    );
    assert_eq!(loaded.located.problems[0].section, "§5");
}

#[test]
fn a_missing_state_base_says_xdg_state_home_is_unset_empty_or_not_absolute() {
    // Oracle: spec §5 takes XDG_STATE_HOME only when it is set, non-empty and absolute.
    // The problem is raised only when that setting is unusable and there is no home directory.
    for xdg in [None, Some(""), Some("relative")] {
        let (fs, mut env) = world(); // no home directory
        if let Some(value) = xdg {
            env.set_var("XDG_STATE_HOME", value);
        }
        let placed = receipt_locations(&fs, &env, Some("/work")).unwrap();
        let [problem] = placed.problems.as_slice() else {
            panic!("{xdg:?}: {:?}", placed.problems)
        };
        assert_eq!(problem.code, DefectCode::StateBaseUnavailable, "{xdg:?}");
        assert!(
            problem.problem.contains("not set, empty or not absolute"),
            "{xdg:?}: {}",
            problem.problem
        );
        assert!(
            !problem.problem.contains("empty or absolute"),
            "{xdg:?}: an absolute value is usable, so the diagnostic must not call it the reason: {}",
            problem.problem
        );
    }

    let (fs, mut env) = world();
    env.set_var("XDG_STATE_HOME", "/xdg");
    let placed = receipt_locations(&fs, &env, Some("/work")).unwrap();
    assert!(
        placed.problems.is_empty(),
        "an absolute XDG_STATE_HOME needs no home directory: {:?}",
        placed.problems
    );
    assert_eq!(
        placed.locations.iter().map(|l| l.kind).collect::<Vec<_>>(),
        vec![Where::Repo, Where::State]
    );

    let (fs, mut env) = world_with_home();
    env.set_var("XDG_STATE_HOME", "relative");
    let placed = receipt_locations(&fs, &env, Some("/work")).unwrap();
    assert!(
        placed.problems.is_empty(),
        "a relative value falls back to the home directory: {:?}",
        placed.problems
    );
}

#[test]
fn an_environment_that_cannot_give_the_state_base_loses_only_the_state_location() {
    for fault in ["xdg-not-unicode", "home-not-unicode", "home-relative"] {
        let (mut fs, mut env) = world();
        match fault {
            "xdg-not-unicode" => env.set_var_not_unicode("XDG_STATE_HOME"),
            "home-not-unicode" => env.set_home_dir_not_unicode(),
            _ => env.set_home_dir(Some("relative/home")),
        }
        put(
            &mut fs,
            "/work/.parley-vous/receipts/a.jsonl",
            &line(RUN, 1),
        );
        let loaded = read_located(&fs, &env, &LocateOptions::default()).unwrap();
        assert_eq!(loaded.reads.len(), 1, "{fault}");
        assert_eq!(loaded.located.locations.len(), 1, "{fault}");
        assert_eq!(
            loaded
                .located
                .problems
                .iter()
                .map(|p| p.code)
                .collect::<Vec<_>>(),
            vec![DefectCode::StateBaseUnavailable],
            "{fault}"
        );
    }
}

#[test]
fn a_history_name_that_cannot_be_resolved_is_a_problem_and_loses_no_other_file() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        "/work/.parley-vous/receipts/a.jsonl",
        &line(RUN, 1),
    );
    put(&mut fs, "/work/h/ok.jsonl", &line(RUN2, 1));
    let opts = LocateOptions {
        history: vec!["bad\0name".to_owned(), "h/ok.jsonl".to_owned()],
        ..LocateOptions::default()
    };
    let located = locate_receipt_files(&fs, &env, &opts).unwrap();
    assert_eq!(located.files.len(), 2);
    let [problem] = located.problems.as_slice() else {
        panic!("{:?}", located.problems)
    };
    assert_eq!(
        (problem.code, problem.section, problem.file.as_str()),
        (DefectCode::HistoryUnreadable, "§8", "bad\0name")
    );
    assert_eq!(read_located(&fs, &env, &opts).unwrap().reads.len(), 2);
}

#[test]
fn the_worktree_root_may_be_any_number_of_levels_up() {
    let (mut fs, env) = world_with_home();
    fs.create_dir_all("/work/site/.git", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/site/a/b/c", Access::Default)
        .unwrap();
    let hash = |p: &str| {
        parley_vous_core::digest::sha256_hex(p.as_bytes())
            .chars()
            .take(16)
            .collect::<String>()
    };
    let dir = state_receipt_dir(&fs, &env, Some("/work/site/a/b/c"))
        .unwrap()
        .unwrap();
    assert!(dir.contains(&hash("/work/site")), "{dir}");
}

#[test]
fn an_absolute_history_name_is_normalised_in_the_located_path() {
    let (fs, env) = world_with_home();
    let opts = LocateOptions {
        history: vec!["/work/h/../h/./x.jsonl/".to_owned()],
        ..LocateOptions::default()
    };
    let located = locate_receipt_files(&fs, &env, &opts).unwrap();
    assert_eq!(located.files[0].path, "/work/h/x.jsonl");
}

#[test]
fn a_bare_dot_jsonl_is_a_receipt_with_no_run_and_a_named_segment_may_repeat_a_receipt() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, "/work/.parley-vous/receipts/.jsonl", &line(RUN, 1));
    let opts = LocateOptions {
        history: vec![".parley-vous/receipts/.jsonl".to_owned()],
        ..LocateOptions::default()
    };
    let loaded = read_located(&fs, &env, &opts).unwrap();
    // The same path twice, once as a receipt and once as a segment: deduplicating `(run, seq)` is
    // the bundles' (slice 3), so the lists are not.
    assert_eq!(
        loaded
            .reads
            .iter()
            .map(|(w, r)| (*w, r.run.clone(), r.path.clone()))
            .collect::<Vec<_>>(),
        vec![
            (
                Where::Repo,
                None,
                "/work/.parley-vous/receipts/.jsonl".to_owned()
            ),
            (
                Where::History,
                None,
                "/work/.parley-vous/receipts/.jsonl".to_owned()
            ),
        ]
    );
}

#[test]
fn a_receipt_that_is_a_link_to_a_file_elsewhere_is_read_through_and_its_text_is_kept() {
    // The trust boundary, written down in core-locate.md: a link is followed, as the port says, so
    // a file the link names is read as a receipt and a line of it that is not a record is a defect
    // that holds its bytes. A later slice must not print those bytes without care.
    let (mut fs, env) = world_with_home();
    put(&mut fs, "/secret/key", b"NOT-A-RECORD-just-a-secret\n");
    fs.create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    fs.symlink("/work/.parley-vous/receipts/x.jsonl", "/secret/key")
        .unwrap();
    let loaded = read_located(&fs, &env, &LocateOptions::default()).unwrap();
    assert_eq!(
        loaded.reads[0].1.defects[0].raw.as_ref(),
        b"NOT-A-RECORD-just-a-secret"
    );
}

// ---- the two rules of spec §5 steps 1 and 2 that only a filesystem shows --------------------------

fn key_of(dir: &str) -> String {
    dir.split('/').nth(6).unwrap().to_owned()
}

fn hash16(path: &str) -> String {
    parley_vous_core::digest::sha256_hex(path.as_bytes())
        .chars()
        .take(16)
        .collect()
}

#[test]
fn a_symlink_in_the_working_directory_is_kept_for_the_walk_and_resolved_for_the_key() {
    // `/link` is a link to `/real/repo/sub`, and `/real/repo` holds the `.git`. Walking up by
    // name from `/link` meets `/link/.git` (not there, through the link) and `/.git` (not there),
    // so the root is `/link`; its canonical path is `/real/repo/sub`. Walking up the canonical
    // path would find `/real/repo` instead, and a different key.
    let (mut fs, env) = world_with_home();
    fs.create_dir_all("/real/repo/.git", Access::Default)
        .unwrap();
    fs.create_dir_all("/real/repo/sub", Access::Default)
        .unwrap();
    fs.symlink("/link", "/real/repo/sub").unwrap();
    let dir = state_receipt_dir(&fs, &env, Some("/link"))
        .unwrap()
        .unwrap();
    assert_eq!(key_of(&dir), hash16("/real/repo/sub"));
    // Through the real name the walk does find the root.
    let dir = state_receipt_dir(&fs, &env, Some("/real/repo/sub"))
        .unwrap()
        .unwrap();
    assert_eq!(key_of(&dir), hash16("/real/repo"));
}

#[test]
fn an_error_probing_for_dot_git_at_one_level_is_the_same_as_no_dot_git_there() {
    // The error is at a level between the working directory and the root: the walk goes on past
    // it, as it does when the entry is simply not there.
    let (mut fs, env) = world_with_home();
    fs.create_dir_all("/work/site/.git", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/site/a/b/c", Access::Default)
        .unwrap();
    fs.inject(
        Op::Metadata,
        Paths::Exactly("/work/site/a/.git"),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let dir = state_receipt_dir(&fs, &env, Some("/work/site/a/b/c"))
        .unwrap()
        .unwrap();
    assert_eq!(key_of(&dir), hash16("/work/site"));
}

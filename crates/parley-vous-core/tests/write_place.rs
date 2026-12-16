//! Where the receipt goes (spec §5, §5.2): the repository location when hygiene can be
//! established there, otherwise the state location, otherwise a startup failure. Every test runs
//! through the in-memory filesystem and environment, with failures injected.
//!
//! The TypeScript writer's rows (PE-6a to 6e, PE-8a and 8b, PE-14c and 14d, PE-20d), and the
//! cases the review of the TypeScript writer's port to the core left (a dangling link must not be
//! created through; every path normalised).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{Fault, MemoryEnvironment, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::{Access, Filesystem, FsErrorKind, UnixNanos};
use parley_vous_core::read::{Where, state_receipt_dir};
use parley_vous_core::write::{
    Place, RelocationCause, RunId, SecretSet, StartupCode, place_receipt,
};

const RUN: &str = "01M81NYC9E28S33150VJB00001";

fn world() -> (MemoryFilesystem, MemoryEnvironment) {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    env.set_home_dir(Some("/home/me"));
    (fs, env)
}

fn place(
    fs: &mut MemoryFilesystem,
    env: &MemoryEnvironment,
    secrets: &[&str],
) -> Result<Place, parley_vous_core::write::StartupFailure> {
    place_receipt(
        fs,
        env,
        &RunId::parse(RUN).unwrap(),
        &SecretSet::new(secrets.iter().copied()),
    )
}

fn state_dir(fs: &MemoryFilesystem, env: &MemoryEnvironment) -> String {
    state_receipt_dir(fs, env, None).unwrap().unwrap()
}

fn names(fs: &MemoryFilesystem, dir: &str) -> Vec<String> {
    let mut all = fs.list_dir(dir).unwrap_or_default();
    all.sort();
    all
}

fn exists(fs: &MemoryFilesystem, path: &str) -> bool {
    fs.metadata(path).is_ok()
}

#[test]
fn a_fresh_directory_gets_the_ignore_file_whole_and_the_receipt_beside_it() {
    // PE-6a, PE-20d, PE-3a (the receipt exists, empty, at the path the bootstrap line will name).
    let (mut fs, env) = world();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::Repo);
    assert_eq!(placed.dir, "/work/.parley-vous/receipts");
    assert_eq!(
        placed.path,
        format!("/work/.parley-vous/receipts/{RUN}.jsonl")
    );
    assert!(placed.relocated.is_none());
    assert_eq!(fs.read("/work/.parley-vous/.gitignore").unwrap(), b"*\n");
    assert_eq!(fs.read(&placed.path).unwrap(), b"");
    // No temporary file is left: the ignore file was linked into place whole.
    assert_eq!(names(&fs, "/work/.parley-vous"), [".gitignore", "receipts"]);
}

#[test]
fn an_ignore_file_with_a_star_is_never_overwritten() {
    // PE-6b.
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_new(
        "/work/.parley-vous/.gitignore",
        b"# mine\n*\nkeep\n",
        Access::Default,
    )
    .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::Repo);
    assert_eq!(
        fs.read("/work/.parley-vous/.gitignore").unwrap(),
        b"# mine\n*\nkeep\n"
    );
}

#[test]
fn a_users_ignore_file_without_a_star_sends_the_receipt_to_the_state_directory() {
    // PE-6c.
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_new("/work/.parley-vous/.gitignore", b"*.log\n", Access::Default)
        .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    assert_eq!(placed.dir, state_dir(&fs, &env));
    assert_eq!(placed.path, format!("{}/{RUN}.jsonl", placed.dir));
    let why = placed.relocated.expect("a warning says why");
    assert_eq!(why.code, "receipt.relocated");
    assert!(
        why.problem
            .contains("exists without a line consisting of *"),
        "{}",
        why.problem
    );
    assert!(
        why.problem.contains("a user's file and was left alone"),
        "{}",
        why.problem
    );
    assert_eq!(
        fs.read("/work/.parley-vous/.gitignore").unwrap(),
        b"*.log\n"
    );
    assert!(!exists(&fs, "/work/.parley-vous/receipts"));
}

#[test]
fn a_negation_that_can_re_include_receipts_sends_it_to_the_state_directory_naming_the_line() {
    // PE-6e, PE-6f: the whole vectors are in `write_ignore`; here the placement of two.
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_new(
        "/work/.parley-vous/.gitignore",
        b"*\n!rec*\n",
        Access::Default,
    )
    .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    let why = placed.relocated.unwrap();
    assert!(
        why.problem.contains("its negation !rec*"),
        "{}",
        why.problem
    );
    assert_eq!(
        fs.read("/work/.parley-vous/.gitignore").unwrap(),
        b"*\n!rec*\n"
    );

    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_new(
        "/work/.parley-vous/.gitignore",
        b"*\n!keep\n",
        Access::Default,
    )
    .unwrap();
    assert_eq!(place(&mut fs, &env, &[]).unwrap().kind, Where::Repo);
}

#[test]
fn runs_one_after_another_and_a_lost_race_end_with_the_ignore_file_in_place() {
    // PE-6d: eight runs in one directory get eight receipts and one ignore file.
    let (mut fs, env) = world();
    let mut paths = Vec::new();
    for i in 0..8 {
        let run = format!("01M81NYC9E28S33150VJB0000{i}");
        let placed = place_receipt(
            &mut fs,
            &env,
            &RunId::parse(&run).unwrap(),
            &SecretSet::none(),
        )
        .unwrap();
        assert_eq!(placed.kind, Where::Repo);
        paths.push(placed.path);
    }
    paths.sort();
    paths.dedup();
    assert_eq!(paths.len(), 8);
    assert_eq!(fs.read("/work/.parley-vous/.gitignore").unwrap(), b"*\n");
    // Two programs at once: the other one links the file in between our look and our link. The
    // look is made to say "not there" once, though it is, and the link says it is.
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_new("/work/.parley-vous/.gitignore", b"*\n", Access::Default)
        .unwrap();
    fs.inject(
        Op::Metadata,
        Paths::Exactly("/work/.parley-vous/.gitignore"),
        Fault::Refuse(FsErrorKind::NotFound, "raced".into()),
        0,
        Some(1),
    )
    .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::Repo);
    assert_eq!(fs.read("/work/.parley-vous/.gitignore").unwrap(), b"*\n");
    assert_eq!(names(&fs, "/work/.parley-vous"), [".gitignore", "receipts"]);
}

#[test]
fn a_read_only_working_directory_falls_back_and_says_why() {
    // PE-8a: the directory cannot be created. The TypeScript writer fell back without a word; the
    // owner ruled (2026-12-02) that every fallback is explained.
    let (mut fs, env) = world();
    fs.make_read_only("/work").unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    assert_eq!(
        placed.relocated.unwrap().cause,
        RelocationCause::ParleyVousUnusable
    );
    assert_eq!(fs.read(&placed.path).unwrap(), b"");
}

#[test]
fn no_writable_location_is_a_startup_failure_that_leaves_nothing() {
    // PE-8b.
    let (mut fs, env) = world();
    fs.make_read_only("/work").unwrap();
    fs.make_read_only("/state").unwrap();
    let failure = place(&mut fs, &env, &[]).unwrap_err();
    assert_eq!(failure.code, StartupCode::ReceiptUnwritable);
    assert_eq!(failure.code.as_str(), "startup.receipt_unwritable");
    assert!(
        failure.problem.contains("No writable receipt location"),
        "{}",
        failure.problem
    );
    assert!(
        failure.remedy.contains("XDG_STATE_HOME"),
        "{}",
        failure.remedy
    );
    assert!(!exists(&fs, "/work/.parley-vous/receipts"));
}

#[test]
fn a_secret_in_the_working_directorys_path_relocates_the_receipt() {
    // PE-14c: the repository path would print the secret, so the receipt goes to the state
    // directory, whose path does not carry it.
    let (mut fs, _) = world();
    fs.create_dir_all("/work/zq7project", Access::Default)
        .unwrap();
    let mut env = MemoryEnvironment::new("/work/zq7project");
    env.set_var("XDG_STATE_HOME", "/state");
    let placed = place(&mut fs, &env, &["zq7project"]).unwrap();
    assert_eq!(placed.kind, Where::State);
    let why = placed.relocated.unwrap();
    assert_eq!(why.code, "receipt.relocated");
    assert!(
        why.problem.contains("carrying a declared secret value"),
        "{}",
        why.problem
    );
    assert!(!why.problem.contains("zq7project") && !why.remedy.contains("zq7project"));
    assert!(!placed.path.contains("zq7project"));
    assert!(
        !exists(&fs, "/work/zq7project/.parley-vous"),
        "nothing was created where the secret is"
    );
}

#[test]
fn a_secret_every_location_would_carry_is_a_startup_failure_that_creates_nothing() {
    // PE-14d: `receipts` is in both paths.
    let (mut fs, env) = world();
    let failure = place(&mut fs, &env, &["receipts"]).unwrap_err();
    assert_eq!(failure.code, StartupCode::SecretInPath);
    assert_eq!(failure.code.as_str(), "startup.secret_in_path");
    assert!(!format!("{} {}", failure.problem, failure.remedy).contains("receipts"));
    assert!(!exists(&fs, "/work/.parley-vous"));
    assert!(!exists(&fs, "/state"));
}

#[test]
fn a_dangling_parley_vous_link_is_not_created_through() {
    // The review of the port: placement must not create through it, and falls back.
    let (mut fs, env) = world();
    fs.symlink("/work/.parley-vous", "/elsewhere/pv").unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    assert!(
        !exists(&fs, "/elsewhere"),
        "nothing was created at the link's target"
    );
    assert_eq!(
        placed.relocated.unwrap().cause,
        RelocationCause::ParleyVousUnusable
    );
}

#[test]
fn a_dangling_link_where_the_ignore_file_goes_is_not_created_through() {
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.symlink("/work/.parley-vous/.gitignore", "/elsewhere/ignore")
        .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    assert!(!exists(&fs, "/elsewhere"));
    assert_eq!(
        names(&fs, "/work/.parley-vous"),
        [".gitignore"],
        "no temporary file is left"
    );
}

#[test]
fn a_dangling_link_where_the_receipt_directory_or_the_receipt_goes_is_not_created_through() {
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.symlink("/work/.parley-vous/receipts", "/elsewhere/dir")
        .unwrap();
    assert_eq!(place(&mut fs, &env, &[]).unwrap().kind, Where::State);
    assert!(!exists(&fs, "/elsewhere"));

    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    fs.symlink(
        &format!("/work/.parley-vous/receipts/{RUN}.jsonl"),
        "/elsewhere/file",
    )
    .unwrap();
    // A link at the receipt's name holds the run id: refused, not created through, and no second
    // receipt of that id in the state directory (flyingrobots/parley-vous#362).
    assert_eq!(
        place(&mut fs, &env, &[]).unwrap_err().code,
        StartupCode::ReceiptUnwritable
    );
    assert!(!exists(&fs, "/elsewhere"));
    assert_eq!(names(&fs, &state_dir(&fs, &env)), Vec::<String>::new());
}

#[test]
fn a_link_to_a_directory_is_followed_and_the_path_announced_is_the_canonical_one() {
    // flyingrobots/parley-vous#302: the announced path names the directory placement opened.
    let (mut fs, env) = world();
    fs.create_dir_all("/real/pv", Access::Default).unwrap();
    fs.symlink("/work/.parley-vous", "/real/pv").unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::Repo);
    assert_eq!(placed.path, format!("/real/pv/receipts/{RUN}.jsonl"));
    assert!(exists(&fs, &format!("/real/pv/receipts/{RUN}.jsonl")));
}

#[test]
fn a_file_where_a_directory_should_be_falls_back() {
    let (mut fs, env) = world();
    fs.create_new("/work/.parley-vous", b"x", Access::Default)
        .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    assert_eq!(fs.read("/work/.parley-vous").unwrap(), b"x");
}

#[test]
fn the_ignore_file_is_never_visible_part_written() {
    // PE-20d: it is written to a temporary name and linked into place, so a write that fails
    // partway leaves no ignore file, and no temporary one.
    let (mut fs, env) = world();
    fs.inject(
        Op::CreateNew,
        Paths::Exactly(&format!("/work/.parley-vous/.gitignore.{RUN}.tmp")),
        Fault::PartialWrite {
            written: 1,
            message: "disk full".into(),
        },
        0,
        None,
    )
    .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(
        placed.kind,
        Where::State,
        "a run that could not make the file whole uses the fallback"
    );
    assert!(!exists(&fs, "/work/.parley-vous/.gitignore"));
    assert!(
        !names(&fs, "/work/.parley-vous")
            .iter()
            .any(|n| n.contains(".tmp"))
    );
}

#[test]
fn a_link_the_port_refuses_or_a_receipt_it_cannot_create_falls_back_and_cleans_up() {
    // A receipt that cannot be created retires its id instead (flyingrobots/parley-vous#362,
    // Codex round 6): see `a_failed_create_never_relocates_its_id`.
    for (op, path) in [
        (Op::HardLink, "/work/.parley-vous/.gitignore".to_owned()),
        (Op::CreateDirAll, "/work/.parley-vous/receipts".to_owned()),
    ] {
        let (mut fs, env) = world();
        fs.inject(
            op,
            Paths::Exactly(&path),
            Fault::Refuse(FsErrorKind::Other, "denied".into()),
            0,
            None,
        )
        .unwrap();
        let placed = place(&mut fs, &env, &[]).unwrap();
        assert_eq!(placed.kind, Where::State, "{op:?}");
        assert_eq!(fs.read(&placed.path).unwrap(), b"");
        assert!(
            !names(&fs, "/work/.parley-vous")
                .iter()
                .any(|n| n.contains(".tmp")),
            "{op:?}"
        );
    }
}

#[test]
fn a_state_directory_that_cannot_be_made_is_a_startup_failure() {
    let (mut fs, env) = world();
    fs.make_read_only("/work").unwrap();
    let id = fs
        .inject(
            Op::CreateNew,
            Paths::Under("/state"),
            Fault::Refuse(FsErrorKind::Other, "full".into()),
            0,
            None,
        )
        .unwrap();
    assert_eq!(
        place(&mut fs, &env, &[]).unwrap_err().code,
        StartupCode::ReceiptUnwritable
    );
    fs.clear_fault(id);
    assert_eq!(place(&mut fs, &env, &[]).unwrap().kind, Where::State);
}

#[test]
fn a_receipt_that_already_exists_is_never_taken_over() {
    // The run id is unique only with high probability, and a second creation of one path must
    // not truncate the first. The name taken holds the run id: placement refuses it rather than
    // put a second receipt of that id in the state directory (flyingrobots/parley-vous#362).
    let (mut fs, env) = world();
    let first = place(&mut fs, &env, &[]).unwrap();
    fs.append(&first.path, b"x\n", parley_vous_core::port::IfAbsent::Fail)
        .unwrap();
    let again = place(&mut fs, &env, &[]).unwrap_err();
    assert_eq!(again.code, StartupCode::ReceiptUnwritable);
    assert_eq!(fs.read(&first.path).unwrap(), b"x\n");
    assert_eq!(names(&fs, &state_dir(&fs, &env)), Vec::<String>::new());
}

#[test]
fn every_path_given_to_the_port_is_normalised_whatever_the_environment_holds() {
    // The memory filesystem refuses a path that is not (InvalidPath), so a placement that
    // succeeds with these environments never handed one over.
    for cwd in ["/work/./a/../", "/work//", "/work/sub/..", "/./work"] {
        let (mut fs, _) = world();
        let mut env = MemoryEnvironment::new(cwd);
        env.set_var("XDG_STATE_HOME", "/state//x/./");
        let placed = place(&mut fs, &env, &[]).unwrap();
        assert_eq!(
            placed.path,
            format!("/work/.parley-vous/receipts/{RUN}.jsonl"),
            "{cwd}"
        );
        assert_eq!(placed.dir, "/work/.parley-vous/receipts");
    }
    // A relative or empty XDG_STATE_HOME is ignored, as if unset; the home directory is used.
    for xdg in ["state", "", "./state"] {
        let (mut fs, _) = world();
        fs.make_read_only("/work").unwrap();
        let mut env = MemoryEnvironment::new("/work");
        env.set_var("XDG_STATE_HOME", xdg);
        env.set_home_dir(Some("/home//me/"));
        let placed = place(&mut fs, &env, &[]).unwrap();
        assert!(
            placed.dir.starts_with("/home/me/.local/state/parley-vous/"),
            "{xdg:?}: {}",
            placed.dir
        );
    }
    // Neither a usable XDG_STATE_HOME nor a home: no state directory, so the repository or nothing.
    let (mut fs, _) = world();
    fs.make_read_only("/work").unwrap();
    let env = MemoryEnvironment::new("/work");
    assert_eq!(
        place(&mut fs, &env, &[]).unwrap_err().code,
        StartupCode::ReceiptUnwritable
    );
}

#[test]
fn the_state_directory_is_keyed_by_the_worktree_root_and_the_reader_finds_it() {
    // A working directory below a `.git` shares the root's key; the reader's derivation is the
    // writer's, because the writer calls it.
    let (mut fs, _) = world();
    fs.create_dir_all("/work/repo/.git", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/repo/sub/deep", Access::Default)
        .unwrap();
    fs.make_read_only("/work/repo/sub/deep").unwrap();
    let mut env = MemoryEnvironment::new("/work/repo/sub/deep");
    env.set_var("XDG_STATE_HOME", "/state");
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    let mut at_root = MemoryEnvironment::new("/work/repo");
    at_root.set_var("XDG_STATE_HOME", "/state");
    assert_eq!(
        placed.dir,
        state_receipt_dir(&fs, &at_root, None).unwrap().unwrap()
    );
}

// --- the review of the first placement ---

#[test]
fn a_gitignore_that_is_a_symbolic_link_is_never_the_writers_own_because_git_does_not_read_one() {
    // Real git: "unable to access '.parley-vous/.gitignore': Too many levels of symbolic links", and
    // the receipt beside it is listed as untracked. The port has no lstat, so the link is found by
    // canonicalising: a file that is not at its own canonical name is a link.
    let (mut fs, env) = world();
    fs.create_new("/work/shared-ignore", b"*\n", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.symlink("/work/.parley-vous/.gitignore", "/work/shared-ignore")
        .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    let why = placed.relocated.unwrap();
    assert_eq!(why.cause, RelocationCause::IgnoreFileLink);
    assert!(why.problem.contains("symbolic link"), "{}", why.problem);
    assert_eq!(
        fs.read("/work/shared-ignore").unwrap(),
        b"*\n",
        "the target is untouched"
    );
}

#[test]
fn a_directory_that_is_a_link_is_followed_and_its_real_gitignore_is_the_writers_own() {
    // Intended (§5 says nothing against it and the port documents that a link to a directory is
    // followed): git tracks only the link, so receipts under the target are not staged either.
    let (mut fs, env) = world();
    fs.create_dir_all("/real/pv", Access::Default).unwrap();
    fs.symlink("/work/.parley-vous", "/real/pv").unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::Repo);
    assert_eq!(fs.read("/real/pv/.gitignore").unwrap(), b"*\n");
}

#[test]
fn a_receipt_the_host_reports_an_error_for_after_creating_it_is_not_left_behind() {
    // The port says a failed create "may exist and hold some or all of the bytes".
    for fault in [
        Fault::FailAfterEffect("close failed".into()),
        Fault::PartialWrite {
            written: 0,
            message: "short".into(),
        },
    ] {
        let repo = format!("/work/.parley-vous/receipts/{RUN}.jsonl");
        let (mut fs, env) = world();
        fs.inject(Op::CreateNew, Paths::Exactly(&repo), fault.clone(), 0, None)
            .unwrap();
        // A failed create retires the id: it is refused, never relocated (Codex round 6).
        assert_eq!(
            place(&mut fs, &env, &[]).unwrap_err().code,
            StartupCode::ReceiptUnwritable
        );
        assert!(
            !exists(&fs, &repo),
            "the stray repository receipt is removed: {fault:?}"
        );
        assert_eq!(names(&fs, &state_dir(&fs, &env)), Vec::<String>::new());
        // And a state receipt that fails the same way is a startup failure that leaves nothing.
        let (mut fs, env) = world();
        fs.make_read_only("/work").unwrap();
        let state = format!("{}/{RUN}.jsonl", state_dir(&fs, &env));
        fs.inject(
            Op::CreateNew,
            Paths::Exactly(&state),
            fault.clone(),
            0,
            None,
        )
        .unwrap();
        assert_eq!(
            place(&mut fs, &env, &[]).unwrap_err().code,
            StartupCode::ReceiptUnwritable
        );
        assert!(!exists(&fs, &state), "{fault:?}");
    }
}

#[test]
fn a_file_that_was_there_is_never_removed_on_a_failed_create() {
    // The name is taken by someone else's file: AlreadyExists, and nothing of ours to remove.
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    fs.create_new(
        &format!("/work/.parley-vous/receipts/{RUN}.jsonl"),
        b"theirs\n",
        Access::Default,
    )
    .unwrap();
    place(&mut fs, &env, &[]).unwrap_err();
    assert_eq!(
        fs.read(&format!("/work/.parley-vous/receipts/{RUN}.jsonl"))
            .unwrap(),
        b"theirs\n"
    );
}

#[test]
fn a_temporary_file_that_is_not_ours_is_left_alone_and_the_cause_is_named() {
    let tmp = format!("/work/.parley-vous/.gitignore.{RUN}.tmp");
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_new(&tmp, b"theirs\n", Access::Default).unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    let why = placed.relocated.unwrap();
    assert_eq!(why.cause, RelocationCause::IgnoreFileNotCreated);
    assert!(why.problem.contains("temporary"), "{}", why.problem);
    assert_eq!(
        fs.read(&tmp).unwrap(),
        b"theirs\n",
        "not ours, so not removed"
    );
}

#[test]
fn a_temporary_file_that_cannot_be_removed_is_reported_not_forgotten() {
    let tmp = format!("/work/.parley-vous/.gitignore.{RUN}.tmp");
    let (mut fs, env) = world();
    fs.inject(
        Op::RemoveFile,
        Paths::Exactly(&tmp),
        Fault::Refuse(FsErrorKind::Other, "denied".into()),
        0,
        None,
    )
    .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(
        placed.kind,
        Where::Repo,
        "the ignore file is in place all the same"
    );
    assert_eq!(placed.left_behind, [tmp]);
    let (mut fs, env) = world();
    assert_eq!(place(&mut fs, &env, &[]).unwrap().left_behind.len(), 0);
}

#[test]
fn a_secret_in_the_name_of_any_file_the_writer_creates_relocates_it() {
    // Not only the receipt's path: the ignore file and its temporary name are names on disk.
    for secret in ["gitignore", "tmp"] {
        let (mut fs, env) = world();
        let placed = place(&mut fs, &env, &[secret]).unwrap();
        assert_eq!(placed.kind, Where::State, "{secret}");
        assert_eq!(
            placed.relocated.unwrap().cause,
            RelocationCause::SecretInPath,
            "{secret}"
        );
        assert!(
            !exists(&fs, "/work/.parley-vous"),
            "{secret}: nothing was created"
        );
    }
}

#[test]
fn when_both_locations_fail_the_startup_failure_names_both_causes() {
    // A user's ignore file, and a state directory that cannot be made.
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_new("/work/.parley-vous/.gitignore", b"*.log\n", Access::Default)
        .unwrap();
    fs.make_read_only("/state").unwrap();
    let failure = place(&mut fs, &env, &[]).unwrap_err();
    assert_eq!(failure.code, StartupCode::ReceiptUnwritable);
    assert!(
        failure
            .problem
            .contains("exists without a line consisting of *"),
        "{}",
        failure.problem
    );
    assert!(
        failure.problem.contains("state directory"),
        "{}",
        failure.problem
    );
    assert!(
        failure.remedy.contains(".gitignore") && failure.remedy.contains("XDG_STATE_HOME"),
        "{}",
        failure.remedy
    );
    assert!(
        !failure.problem.contains("not usable"),
        "it does not say .parley-vous is unusable by default"
    );
    // No state base at all: the cause is the missing base, not an unwritable directory.
    let (mut fs, _) = world();
    fs.make_read_only("/work").unwrap();
    let env = MemoryEnvironment::new("/work");
    let failure = place(&mut fs, &env, &[]).unwrap_err();
    assert!(
        failure.problem.contains("no state directory"),
        "{}",
        failure.problem
    );
    assert!(failure.remedy.contains("HOME"), "{}", failure.remedy);
}

#[test]
fn an_error_probing_for_git_is_the_same_as_the_entry_not_being_there_and_a_root_at_the_top_works() {
    // Spec §5 step 2. A permission error on a lower `.git` does not stop the walk to the root above.
    let (mut fs, _) = world();
    fs.create_dir_all("/work/repo/.git", Access::Default)
        .unwrap();
    fs.create_dir_all("/work/repo/sub/deep", Access::Default)
        .unwrap();
    fs.inject(
        Op::Metadata,
        Paths::Exactly("/work/repo/sub/.git"),
        Fault::Refuse(FsErrorKind::Other, "denied".into()),
        0,
        None,
    )
    .unwrap();
    fs.make_read_only("/work/repo/sub/deep").unwrap();
    let mut env = MemoryEnvironment::new("/work/repo/sub/deep");
    env.set_var("XDG_STATE_HOME", "/state");
    let placed = place(&mut fs, &env, &[]).unwrap();
    let mut at_root = MemoryEnvironment::new("/work/repo");
    at_root.set_var("XDG_STATE_HOME", "/state");
    assert_eq!(
        placed.dir,
        state_receipt_dir(&fs, &at_root, None).unwrap().unwrap()
    );
    // A `.git` at `/` is the root for a directory below it with none of its own.
    let (mut fs, _) = world();
    fs.create_dir_all("/.git", Access::Default).unwrap();
    fs.make_read_only("/work").unwrap();
    let placed = place(&mut fs, &world().1, &[]).unwrap();
    assert!(placed.dir.contains("8a5edab282632443"), "{}", placed.dir);
}

#[test]
fn a_file_that_appears_at_the_temporary_name_after_the_look_is_never_removed() {
    // The precheck says the temporary name is free, and another program's file is there by the time
    // the exclusive create runs: the create refuses it, and what is there is not this run's.
    let tmp = format!("/work/.parley-vous/.gitignore.{RUN}.tmp");
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_new(&tmp, b"theirs\n", Access::Default).unwrap();
    // The look is blind to it once, as if the file arrived a moment later.
    fs.inject(
        Op::Metadata,
        Paths::Exactly(&tmp),
        Fault::Refuse(FsErrorKind::NotFound, "not yet".into()),
        0,
        Some(1),
    )
    .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::State);
    assert_eq!(
        placed.relocated.unwrap().cause,
        RelocationCause::IgnoreFileNotCreated
    );
    assert_eq!(
        fs.read(&tmp).unwrap(),
        b"theirs\n",
        "not this run's, so not removed"
    );
}

#[test]
fn a_failed_create_never_relocates_its_id() {
    // flyingrobots/parley-vous#362, Codex round 6: any create that does not succeed retires the
    // id. A given id is refused, and nothing of it is made in the state directory; a run started
    // with `reserve_run` places a fresh id (`write_run_id_reservation.rs`).
    let receipt = format!("/work/.parley-vous/receipts/{RUN}.jsonl");
    let (mut fs, env) = world();
    fs.inject(
        Op::CreateNew,
        Paths::Exactly(&receipt),
        Fault::Refuse(FsErrorKind::Other, "denied".into()),
        0,
        None,
    )
    .unwrap();
    let failure = place(&mut fs, &env, &[]).unwrap_err();
    assert_eq!(failure.code, StartupCode::ReceiptUnwritable);
    assert!(failure.problem.contains(RUN), "{}", failure.problem);
    assert_eq!(names(&fs, &state_dir(&fs, &env)), Vec::<String>::new());
}

#[test]
fn a_receipts_folder_reached_through_a_link_is_announced_by_its_canonical_path() {
    // flyingrobots/parley-vous#302: the announced path is the directory placement opened and
    // created the receipt in, not the alias it was given.
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_dir_all("/real/receipts", Access::Default)
        .unwrap();
    fs.symlink("/work/.parley-vous/receipts", "/real/receipts")
        .unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.path, format!("/real/receipts/{RUN}.jsonl"));
    assert_eq!(placed.dir, "/real/receipts");
    assert!(
        fs.metadata(&placed.path).is_ok(),
        "the receipt is where it is announced"
    );
}

#[test]
fn a_canonical_receipts_folder_whose_path_holds_a_secret_is_not_announced() {
    // flyingrobots/parley-vous#302: announcing the canonical path must not print a declared
    // secret that only the link's target carries.
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_dir_all("/hunter2/receipts", Access::Default)
        .unwrap();
    fs.symlink("/work/.parley-vous/receipts", "/hunter2/receipts")
        .unwrap();
    let placed = place(&mut fs, &env, &["hunter2"]);
    if let Ok(placed) = placed {
        assert!(!placed.path.contains("hunter2"), "{}", placed.path);
    }
}

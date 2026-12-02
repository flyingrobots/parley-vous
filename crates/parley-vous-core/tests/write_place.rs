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
use parley_vous_core::write::{Place, RelocationCause, SecretSet, StartupCode, place_receipt};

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
    place_receipt(fs, env, RUN, &SecretSet::new(secrets.iter().copied()))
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
        let placed = place_receipt(&mut fs, &env, &run, &SecretSet::none()).unwrap();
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
        why.problem.contains("would carry a declared secret value"),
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
    assert_eq!(place(&mut fs, &env, &[]).unwrap().kind, Where::State);
    assert!(!exists(&fs, "/elsewhere"));
}

#[test]
fn a_link_to_a_directory_is_followed_and_the_path_stays_the_one_under_the_working_directory() {
    let (mut fs, env) = world();
    fs.create_dir_all("/real/pv", Access::Default).unwrap();
    fs.symlink("/work/.parley-vous", "/real/pv").unwrap();
    let placed = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(placed.kind, Where::Repo);
    assert_eq!(
        placed.path,
        format!("/work/.parley-vous/receipts/{RUN}.jsonl")
    );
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
    for (op, path) in [
        (Op::HardLink, "/work/.parley-vous/.gitignore".to_owned()),
        (
            Op::CreateNew,
            format!("/work/.parley-vous/receipts/{RUN}.jsonl"),
        ),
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
    // The run id is unique, but a second creation of one path must not truncate the first.
    let (mut fs, env) = world();
    let first = place(&mut fs, &env, &[]).unwrap();
    fs.append(&first.path, b"x\n", parley_vous_core::port::IfAbsent::Fail)
        .unwrap();
    let again = place(&mut fs, &env, &[]).unwrap();
    assert_eq!(
        again.kind,
        Where::State,
        "the name is taken, so the next location is tried"
    );
    assert_eq!(fs.read(&first.path).unwrap(), b"x\n");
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

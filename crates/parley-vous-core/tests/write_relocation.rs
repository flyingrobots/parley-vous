//! Every fallback from the repository receipt directory to the state directory says why
//! (owner ruling, 2026-12-02): a `receipt.relocated` warning with a cause, the problem, the remedy
//! and the path the remedy applies to, in the existing `parley-vous.warning` message. The
//! TypeScript writer explained only a user's ignore file and a secret in the path.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::location::Where;
use parley_vous_core::memory::{
    Fault, MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, Op, Paths,
};
use parley_vous_core::messages::{Warning, from_line};
use parley_vous_core::port::{
    Access, Filesystem, FsErrorKind, MonotonicNanos, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    LineWriter, Place, Record, RelocationCause, RunId, Scrub, SecretSet, check_line, place_receipt,
};

const RUN: &str = "01M81NYC9E28S33150VJB00001";

fn world() -> (MemoryFilesystem, MemoryEnvironment) {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    (fs, env)
}

fn deny(op: Op, path: &str) -> Fault {
    let _ = (op, path);
    Fault::Refuse(FsErrorKind::Other, "denied".into())
}

fn relocated(fs: &mut MemoryFilesystem, env: &MemoryEnvironment, secrets: &[&str]) -> Place {
    let placed = place_receipt(
        fs,
        env,
        &RunId::parse(RUN).unwrap(),
        &SecretSet::new(secrets.iter().copied()),
    )
    .unwrap();
    assert_eq!(placed.kind, Where::State);
    placed
}

/// The fallback is explained with this cause, and with words and a remedy of its own.
fn explained(placed: &Place, want: RelocationCause, target: Option<&str>) -> String {
    let why = placed.relocated.clone().expect("a fallback is explained");
    assert_eq!(why.cause, want);
    assert_eq!(why.code, "receipt.relocated");
    assert!(
        !why.problem.is_empty() && !why.remedy.is_empty(),
        "{want:?}"
    );
    assert_eq!(why.remedy_target.as_deref(), target, "{want:?}");
    why.problem
}

const PV: &str = "/work/.parley-vous";
const FILE: &str = "/work/.parley-vous/.gitignore";

#[test]
fn the_ignore_file_rule_not_holding_is_explained_three_ways() {
    for (content, want) in [
        (&b"*.log\n"[..], RelocationCause::IgnoreFileNoStar),
        (b"*\n!rec*\n", RelocationCause::IgnoreFileNegation),
        (b"*\nx\0y\n", RelocationCause::IgnoreFileNul),
    ] {
        let (mut fs, env) = world();
        fs.create_dir_all(PV, Access::Default).unwrap();
        fs.create_new(FILE, content, Access::Default).unwrap();
        explained(&relocated(&mut fs, &env, &[]), want, Some(FILE));
    }
}

#[test]
fn an_ignore_file_that_cannot_be_read_or_made_is_explained() {
    let want = RelocationCause::IgnoreFileUnreadable;
    // A directory.
    let (mut fs, env) = world();
    fs.create_dir_all(FILE, Access::Default).unwrap();
    explained(&relocated(&mut fs, &env, &[]), want, Some(FILE));
    // A link that does not resolve: nothing is created through it.
    let (mut fs, env) = world();
    fs.create_dir_all(PV, Access::Default).unwrap();
    fs.symlink(FILE, "/elsewhere/ignore").unwrap();
    explained(&relocated(&mut fs, &env, &[]), want, Some(FILE));
    assert!(
        fs.metadata("/elsewhere").is_err(),
        "nothing created through the link"
    );
    // A read the host refuses.
    let (mut fs, env) = world();
    fs.create_dir_all(PV, Access::Default).unwrap();
    fs.create_new(FILE, b"*\n", Access::Default).unwrap();
    fs.inject(
        Op::Read,
        Paths::Exactly(FILE),
        deny(Op::Read, FILE),
        0,
        None,
    )
    .unwrap();
    explained(&relocated(&mut fs, &env, &[]), want, Some(FILE));
    // The file cannot be made, by the link or by the temporary file it is linked from.
    for (op, scope) in [
        (Op::HardLink, FILE.to_owned()),
        (Op::CreateNew, format!("{PV}/.gitignore.{RUN}.tmp")),
    ] {
        let (mut fs, env) = world();
        fs.inject(op, Paths::Exactly(&scope), deny(op, &scope), 0, None)
            .unwrap();
        explained(
            &relocated(&mut fs, &env, &[]),
            RelocationCause::IgnoreFileNotCreated,
            Some(FILE),
        );
    }
}

#[test]
fn a_directory_that_is_not_one_or_cannot_be_made_is_explained() {
    let (mut fs, env) = world();
    fs.create_new(PV, b"x", Access::Default).unwrap();
    explained(
        &relocated(&mut fs, &env, &[]),
        RelocationCause::ParleyVousNotADirectory,
        Some(PV),
    );
    let (mut fs, env) = world();
    fs.symlink(PV, "/elsewhere/pv").unwrap();
    explained(
        &relocated(&mut fs, &env, &[]),
        RelocationCause::ParleyVousUnusable,
        Some(PV),
    );
    assert!(fs.metadata("/elsewhere").is_err());
    let (mut fs, env) = world();
    fs.make_read_only("/work").unwrap();
    explained(
        &relocated(&mut fs, &env, &[]),
        RelocationCause::ParleyVousUnusable,
        Some(PV),
    );
    // `receipts`, and the receipt in it.
    let dir = format!("{PV}/receipts");
    let (mut fs, env) = world();
    fs.create_dir_all(PV, Access::Default).unwrap();
    fs.symlink(&dir, "/elsewhere/dir").unwrap();
    explained(
        &relocated(&mut fs, &env, &[]),
        RelocationCause::ReceiptDirUnusable,
        Some(&dir),
    );
    assert!(fs.metadata("/elsewhere").is_err());
    // A link at the receipt's own name holds the run id, like anything else there: placement
    // refuses that id instead of relocating (flyingrobots/parley-vous#362,
    // `write_run_id_reservation.rs`). A receipt that cannot be created for another reason is
    // still explained.
    // A receipt that cannot be created retires its id (Codex round 6): the run places a fresh
    // id in the state directory and explains it with `ReceiptNotCreated`, naming the receipt
    // directory (`write_run_id_reservation.rs`).
}

#[test]
fn a_secret_in_the_path_is_explained_without_naming_a_path_and_each_cause_has_its_own_words() {
    let (mut fs, _) = world();
    fs.create_dir_all("/work/zq7project", Access::Default)
        .unwrap();
    let mut env = MemoryEnvironment::new("/work/zq7project");
    env.set_var("XDG_STATE_HOME", "/state");
    let secret = explained(
        &relocated(&mut fs, &env, &["zq7project"]),
        RelocationCause::SecretInPath,
        None,
    );
    assert!(!secret.contains("zq7project"));
    // Two causes never share a problem text.
    let (mut fs, env) = world();
    fs.create_new(PV, b"x", Access::Default).unwrap();
    let file = explained(
        &relocated(&mut fs, &env, &[]),
        RelocationCause::ParleyVousNotADirectory,
        Some(PV),
    );
    assert_ne!(file, secret);
}

#[test]
fn a_placement_in_the_repository_is_not_a_fallback_and_says_nothing() {
    let (mut fs, env) = world();
    let placed = place_receipt(
        &mut fs,
        &env,
        &RunId::parse(RUN).unwrap(),
        &SecretSet::none(),
    )
    .unwrap();
    assert_eq!(placed.kind, Where::Repo);
    assert!(placed.relocated.is_none());
}

#[test]
fn whatever_happens_to_the_repository_location_a_state_placement_is_always_explained() {
    // A sweep: every single operation on the repository location refused in turn.
    let pv = "/work/.parley-vous";
    let scopes = [
        (Op::CreateDirAll, pv.to_owned()),
        (Op::CreateNew, format!("{pv}/.gitignore.{RUN}.tmp")),
        (Op::HardLink, format!("{pv}/.gitignore")),
        (Op::Metadata, format!("{pv}/.gitignore")),
        (Op::CreateDirAll, format!("{pv}/receipts")),
        // A receipt that cannot be created retires its id instead of relocating it
        // (flyingrobots/parley-vous#362, Codex round 6): `write_place.rs`,
        // `a_failed_create_never_relocates_its_id`.
    ];
    for (op, scope) in scopes {
        let (mut fs, env) = world();
        fs.inject(op, Paths::Exactly(&scope), deny(op, &scope), 0, None)
            .unwrap();
        let placed = place_receipt(
            &mut fs,
            &env,
            &RunId::parse(RUN).unwrap(),
            &SecretSet::none(),
        )
        .unwrap();
        assert_eq!(placed.kind, Where::State, "{op:?} {scope}");
        assert!(placed.relocated.is_some(), "{op:?} {scope}");
    }
}

#[test]
fn the_warning_is_a_parley_vous_warning_that_scrubs_what_it_quotes() {
    let (mut fs, env) = world();
    fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    fs.create_new(
        "/work/.parley-vous/.gitignore",
        b"*\n!hunter2/receipts\n",
        Access::Default,
    )
    .unwrap();
    // A negation the writer cannot rule out is quoted in the warning; the secret in it is not.
    let secrets = SecretSet::new(["hunter2"]);
    let placed = place_receipt(&mut fs, &env, &RunId::parse(RUN).unwrap(), &secrets).unwrap();
    let why = placed.relocated.unwrap();
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut writer = LineWriter::new(run, secrets);
    // The bootstrap line is `seq` 0; a warning is a later line.
    let first =
        Record::parse(r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#).unwrap();
    writer
        .line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    let line = writer
        .line(
            &mut clock,
            &why.to_record().unwrap(),
            &Scrub::Writer { verbatim: &[] },
        )
        .unwrap();
    assert_eq!(check_line(line.text()), Ok(()));
    assert!(!line.text().contains("hunter2"), "{}", line.text());
    let read: Warning = from_line(line.text()).unwrap();
    assert_eq!(
        (read.event.as_str(), read.code.as_str()),
        ("warning", "receipt.relocated")
    );
    assert_eq!(read.schema.id, "parley-vous.warning");
    assert!(read.problem.contains("negation !"), "{}", read.problem);
    assert!(read.remedy.is_some());
    assert!(line.text().contains("remedy_target"));
}

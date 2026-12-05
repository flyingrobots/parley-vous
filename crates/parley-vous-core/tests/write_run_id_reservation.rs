//! A run id that evidence in the receipt directory already holds is never used again
//! (flyingrobots/parley-vous#362, the retention threat model's SHOULD): a receipt `<run>.jsonl`, a
//! sidecar directory `<run>`, or one of retention's quarantine names for that stem
//! (`.retention-<token>-<run>.held`, `.retention-<token>-<run>-<owner>.sidecars`). Starting a run
//! picks a fresh run id instead, a bounded number of times; placing a receipt for a given id
//! refuses one that is held. The evidence is never touched. Through the in-memory ports.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{
    Fault, MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams, Op,
    Paths,
};
use parley_vous_core::port::{
    Access, Filesystem, FsErrorKind, MonotonicNanos, Randomness, UnixMillis, UnixNanos,
};
use parley_vous_core::read::{Where, state_receipt_dir};
use parley_vous_core::write::{
    RelocationCause, Reserved, SecretSet, StartConfig, StartError, StartupCode, place_receipt,
    reserve_run,
};

const REPO: &str = "/work/.parley-vous/receipts";
const TOKEN: &str = "0123456789abcdef0123456789abcdef";
const OWNER: &str = "fedcba9876543210";

fn world() -> (MemoryFilesystem, MemoryEnvironment) {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    (fs, env)
}

fn clock() -> MemoryClock {
    MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0))
}

fn config<'a>() -> StartConfig<'a> {
    StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::none(),
        early_failure: None,
    }
}

fn start<R: Randomness>(
    fs: &mut MemoryFilesystem,
    env: &MemoryEnvironment,
    rng: &mut R,
) -> Result<Reserved, StartError> {
    reserve_run(
        fs,
        env,
        &mut clock(),
        rng,
        &mut MemoryStreams::new(),
        &config(),
    )
}

/// The run id a fresh world's first start takes: the id every planted case below holds.
fn first_id() -> String {
    let (mut fs, env) = world();
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    reserved.writer().run().as_str().to_owned()
}

fn names(fs: &MemoryFilesystem, dir: &str) -> Vec<String> {
    let mut all = fs.list_dir(dir).unwrap_or_default();
    all.sort();
    all
}

/// Each kind of evidence for `run`, planted in `dir`: what it is called, and how to plant it.
fn evidence(run: &str) -> Vec<(&'static str, String, bool)> {
    vec![
        ("a receipt", format!("{run}.jsonl"), false),
        ("a sidecar directory", run.to_owned(), true),
        (
            "a quarantined receipt",
            format!(".retention-{TOKEN}-{run}.held"),
            false,
        ),
        (
            "a quarantined sidecar directory",
            format!(".retention-{TOKEN}-{run}-{OWNER}.sidecars"),
            true,
        ),
    ]
}

fn plant(fs: &mut MemoryFilesystem, dir: &str, name: &str, directory: bool) {
    fs.create_dir_all(dir, Access::Default).unwrap();
    let path = format!("{dir}/{name}");
    if directory {
        fs.create_dir_all(&path, Access::Default).unwrap();
        fs.create_new(&format!("{path}/7.json"), b"theirs", Access::Default)
            .unwrap();
    } else {
        fs.create_new(&path, b"theirs\n", Access::Default).unwrap();
    }
}

fn untouched(fs: &MemoryFilesystem, dir: &str, name: &str, directory: bool, kind: &str) {
    let path = format!("{dir}/{name}");
    if directory {
        assert_eq!(
            fs.read(&format!("{path}/7.json")).unwrap(),
            b"theirs",
            "{kind}"
        );
    } else {
        assert_eq!(fs.read(&path).unwrap(), b"theirs\n", "{kind}");
    }
}

#[test]
fn a_run_id_held_by_any_evidence_in_the_repository_directory_is_never_used_again() {
    let run = first_id();
    for (kind, name, directory) in evidence(&run) {
        let (mut fs, env) = world();
        plant(&mut fs, REPO, &name, directory);
        let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
        let got = reserved.writer().run().as_str();
        assert_ne!(got, run, "{kind}: the held id was used again");
        assert_eq!(
            reserved.place().kind,
            Where::Repo,
            "{kind}: a held id is not a reason to leave the repository"
        );
        assert!(reserved.place().relocated.is_none(), "{kind}");
        assert_eq!(
            reserved.place().path,
            format!("{REPO}/{got}.jsonl"),
            "{kind}"
        );
        untouched(&fs, REPO, &name, directory, kind);
        // Nothing for the held id was made, here or in the state directory.
        if kind != "a receipt" {
            assert!(
                fs.metadata(&format!("{REPO}/{run}.jsonl")).is_err(),
                "{kind}: the receipt made for the held id was not taken back"
            );
        }
        let state = state_receipt_dir(&fs, &env, None).unwrap().unwrap();
        assert_eq!(names(&fs, &state), Vec::<String>::new(), "{kind}");
    }
}

#[test]
fn a_run_id_held_by_any_evidence_in_the_state_directory_is_never_used_again() {
    let run = first_id();
    for (kind, name, directory) in evidence(&run) {
        let (mut fs, env) = world();
        let state = state_receipt_dir(&fs, &env, None).unwrap().unwrap();
        // The repository location cannot be used, so the receipt goes to the state directory.
        fs.make_read_only("/work").unwrap();
        plant(&mut fs, &state, &name, directory);
        let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
        let got = reserved.writer().run().as_str();
        assert_ne!(got, run, "{kind}: the held id was used again");
        assert_eq!(reserved.place().kind, Where::State, "{kind}");
        assert_eq!(
            reserved.place().path,
            format!("{state}/{got}.jsonl"),
            "{kind}"
        );
        untouched(&fs, &state, &name, directory, kind);
    }
}

#[test]
fn a_receipt_placed_for_a_held_run_id_is_refused_and_nothing_is_made_in_either_location() {
    let run = first_id();
    for (kind, name, directory) in evidence(&run) {
        let (mut fs, env) = world();
        plant(&mut fs, REPO, &name, directory);
        let before = names(&fs, REPO);
        let failure = place_receipt(&mut fs, &env, &run, &SecretSet::none()).unwrap_err();
        assert_eq!(failure.code, StartupCode::ReceiptUnwritable, "{kind}");
        assert!(
            failure.problem.contains(&run),
            "{kind}: the problem names the held id: {}",
            failure.problem
        );
        assert_eq!(names(&fs, REPO), before, "{kind}");
        untouched(&fs, REPO, &name, directory, kind);
        let state = state_receipt_dir(&fs, &env, None).unwrap().unwrap();
        assert_eq!(names(&fs, &state), Vec::<String>::new(), "{kind}");
    }
}

/// Randomness that gives the same bytes every time: with a clock that does not move, every
/// candidate is the same id.
struct Stuck {
    calls: usize,
}

impl Randomness for Stuck {
    fn fill(&mut self, dest: &mut [u8]) {
        self.calls += 1;
        dest.fill(9);
    }
}

#[test]
fn seventeen_candidates_are_tried_before_a_run_whose_id_is_always_held_is_given_up() {
    let run = {
        let (mut fs, env) = world();
        let reserved = start(&mut fs, &env, &mut Stuck { calls: 0 }).unwrap();
        reserved.writer().run().as_str().to_owned()
    };
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    let mut rng = Stuck { calls: 0 };
    let Err(StartError::Failed(failed)) = start(&mut fs, &env, &mut rng) else {
        panic!("a run whose every candidate is held must not start");
    };
    assert_eq!(failed.failure.code, StartupCode::ReceiptUnwritable);
    assert_eq!(rng.calls, 17, "the first candidate and sixteen more");
    // Nothing is left behind: the held evidence alone, and no receipt anywhere.
    assert_eq!(names(&fs, REPO), [run.as_str()]);
    untouched(&fs, REPO, &run, true, "a sidecar directory");
    let state = state_receipt_dir(&fs, &env, None).unwrap().unwrap();
    assert_eq!(names(&fs, &state), Vec::<String>::new());
}

#[test]
fn a_name_that_only_looks_like_a_quarantine_name_holds_nothing() {
    let run = first_id();
    for name in [
        // Not a 32-digit lowercase token.
        format!(".retention-0123-{run}.held"),
        format!(".retention-{}-{run}.held", TOKEN.to_uppercase()),
        // Another suffix, or another run.
        format!(".retention-{TOKEN}-{run}.kept"),
        format!(".retention-{TOKEN}-{}.held", "01M81NYC9E28S33150VJB00001"),
        // A sidecar name without its owner.
        format!(".retention-{TOKEN}-{run}.sidecars"),
        // The id inside another name.
        format!("{run}.txt"),
    ] {
        let (mut fs, env) = world();
        plant(&mut fs, REPO, &name, false);
        let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
        assert_eq!(reserved.writer().run().as_str(), run, "{name}");
    }
}

#[test]
fn a_receipt_directory_that_cannot_be_listed_is_not_trusted_to_be_free() {
    // The repository directory cannot be listed: the receipt goes to the state directory, says
    // why, and leaves nothing in the repository.
    let run = first_id();
    let (mut fs, env) = world();
    fs.create_dir_all(REPO, Access::Default).unwrap();
    fs.inject(
        Op::ListDir,
        Paths::Exactly(REPO),
        Fault::Refuse(FsErrorKind::Other, "denied".into()),
        0,
        None,
    )
    .unwrap();
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    assert_eq!(reserved.writer().run().as_str(), run);
    assert_eq!(reserved.place().kind, Where::State);
    let why = reserved.place().relocated.as_ref().unwrap();
    assert_eq!(why.cause, RelocationCause::ReceiptDirUnlisted);
    assert_eq!(why.remedy_target.as_deref(), Some(REPO));
    fs.clear_faults();
    assert_eq!(names(&fs, REPO), Vec::<String>::new());

    // Neither can be listed: a startup failure, and no receipt in either.
    let (mut fs, env) = world();
    let state = state_receipt_dir(&fs, &env, None).unwrap().unwrap();
    for dir in [REPO, state.as_str()] {
        fs.create_dir_all(dir, Access::Default).unwrap();
        fs.inject(
            Op::ListDir,
            Paths::Exactly(dir),
            Fault::Refuse(FsErrorKind::Other, "denied".into()),
            0,
            None,
        )
        .unwrap();
    }
    let Err(StartError::Failed(failed)) =
        start(&mut fs, &env, &mut MemoryRandomness::from_seed(11))
    else {
        panic!("no location can be shown free");
    };
    assert_eq!(failed.failure.code, StartupCode::ReceiptUnwritable);
    fs.clear_faults();
    assert_eq!(names(&fs, REPO), Vec::<String>::new());
    assert_eq!(names(&fs, &state), Vec::<String>::new());
}

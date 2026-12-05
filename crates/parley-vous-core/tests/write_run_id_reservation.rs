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
    Access, ByteWindow, DirHandle, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata,
    MonotonicNanos, Randomness, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::read::{Where, state_receipt_dir};
use parley_vous_core::write::{
    PLACEHOLDER_RUN_ID, RelocationCause, Reserved, RunId, SecretSet, StartConfig, StartError,
    StartupCode, StartupFailure, place_receipt, reserve_run,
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

fn start<F: Filesystem, R: Randomness>(
    fs: &mut F,
    env: &MemoryEnvironment,
    rng: &mut R,
) -> Result<Reserved, StartError> {
    start_on(fs, env, rng, &mut MemoryStreams::new())
}

fn start_on<F: Filesystem, R: Randomness>(
    fs: &mut F,
    env: &MemoryEnvironment,
    rng: &mut R,
    streams: &mut MemoryStreams,
) -> Result<Reserved, StartError> {
    reserve_run(fs, env, &mut clock(), rng, streams, &config())
}

fn start_at<R: Randomness>(
    fs: &mut MemoryFilesystem,
    env: &MemoryEnvironment,
    rng: &mut R,
    clock: &mut MemoryClock,
) -> Result<Reserved, StartError> {
    reserve_run(fs, env, clock, rng, &mut MemoryStreams::new(), &config())
}

/// The run id a fresh world's first start takes: the id every planted case below holds.
fn first_id() -> String {
    let (mut fs, env) = world();
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    reserved.writer().id().to_owned()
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
        let got = reserved.writer().id();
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
        let got = reserved.writer().id();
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
        let failure = place_receipt(
            &mut fs,
            &env,
            &RunId::parse(&run).unwrap(),
            &SecretSet::none(),
        )
        .unwrap_err();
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
        reserved.writer().id().to_owned()
    };
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    let mut rng = Stuck { calls: 0 };
    let mut streams = MemoryStreams::new();
    let Err(StartError::Failed(failed)) = start_on(&mut fs, &env, &mut rng, &mut streams) else {
        panic!("a run whose every candidate is held must not start");
    };
    assert_eq!(failed.failure.code, StartupCode::ReceiptUnwritable);
    assert_eq!(
        rng.calls, 18,
        "the first candidate and sixteen more, then one draw for the failure line's id"
    );
    // The one line on stderr is the line the result names, and its envelope is not the held
    // id's: `(run, 0)` would otherwise be the held run's bootstrap event (spec §1.3).
    let line = failed.line.as_ref().unwrap();
    let stderr = String::from_utf8(streams.written(StreamName::Stderr).to_vec()).unwrap();
    assert_eq!(stderr, format!("{}\n", line.text()));
    let envelope: serde_json::Value = serde_json::from_str(line.text()).unwrap();
    assert_eq!(envelope["event"], "startup.failed");
    assert_eq!(envelope["seq"], 0);
    assert_eq!(envelope["code"], "startup.receipt_unwritable");
    let named = envelope["run"].as_str().unwrap();
    assert_ne!(named, run, "the failure line names the held id");
    assert_ne!(
        named, PLACEHOLDER_RUN_ID,
        "the placeholder is for a secret alone"
    );
    assert!(RunId::parse(named).is_some(), "{named} is a run id");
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
        assert_eq!(reserved.writer().id(), run, "{name}");
    }
}

#[test]
fn a_receipt_directory_that_cannot_be_listed_is_not_trusted_to_be_free() {
    // The repository directory cannot be listed: the id cannot be shown free there, so it is
    // retired (Codex round 8), and a fresh id goes to the state directory, which says why. Nothing
    // is left in the repository.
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
    assert_ne!(reserved.writer().id(), run);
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

/// A host that does not hold directories open, over the in-memory filesystem. When `race` names a
/// path, a create there is beaten by another writer: that writer's receipt appears at the name,
/// and this create reports an ordinary error, as a create whose close failed does.
struct PathOnly {
    inner: MemoryFilesystem,
    race: Option<String>,
}

impl Filesystem for PathOnly {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.inner.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.inner.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.inner.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.inner.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        if self.race.as_deref() == Some(path) {
            self.race = None;
            self.inner.create_new(path, b"B\n", access).unwrap();
            return Err(FsError::new(
                FsErrorKind::Other,
                String::from("close failed"),
            ));
        }
        self.inner.create_new(path, bytes, access)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.inner.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.inner.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_dir_all(path)
    }
}

fn refuse(fs: &mut MemoryFilesystem, op: Op, path: &str) {
    fs.inject(
        op,
        Paths::Exactly(path),
        Fault::Refuse(FsErrorKind::Other, "denied".into()),
        0,
        None,
    )
    .unwrap();
}

#[test]
fn a_path_host_never_removes_a_receipt_another_writer_published_while_its_create_failed() {
    // Codex round 1, finding 1: A sees the name free, B creates it, A's create reports an error.
    // What is at the name may be B's, so A removes nothing, and does not use that id again.
    let run = first_id();
    let raced = format!("{REPO}/{run}.jsonl");
    let (inner, env) = world();
    let mut fs = PathOnly {
        inner,
        race: Some(raced.clone()),
    };
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    assert_eq!(
        fs.inner.read(&raced).unwrap(),
        b"B\n",
        "B's receipt is kept"
    );
    let got = reserved.writer().id();
    assert_ne!(got, run, "the id whose publication is uncertain is retired");
    // Round 6: the repository, where a create just failed, is not tried again.
    let state = state_receipt_dir(&fs.inner, &env, None).unwrap().unwrap();
    assert_eq!(reserved.place().path, format!("{state}/{got}.jsonl"));
    assert!(
        reserved.place().left_behind.contains(&raced),
        "what may be this run's is reported: {:?}",
        reserved.place().left_behind
    );
    assert_eq!(names(&fs.inner, &state), [format!("{got}.jsonl")]);
}

#[test]
fn a_repository_receipt_that_cannot_be_taken_back_is_never_followed_by_one_in_the_state_directory()
{
    // Codex round 1, finding 2: the listing fails and so does the removal of the empty receipt.
    let run = first_id();
    let stuck = format!("{REPO}/{run}.jsonl");
    let (mut fs, env) = world();
    fs.create_dir_all(REPO, Access::Default).unwrap();
    refuse(&mut fs, Op::ListDir, REPO);
    refuse(&mut fs, Op::RemoveFile, &stuck);
    let state = state_receipt_dir(&fs, &env, None).unwrap().unwrap();
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    let got = reserved.writer().id().to_owned();
    assert_ne!(
        got, run,
        "the id whose receipt may remain is not used elsewhere"
    );
    assert!(
        reserved.place().left_behind.contains(&stuck),
        "{:?}",
        reserved.place().left_behind
    );
    assert_eq!(reserved.place().path, format!("{state}/{got}.jsonl"));
    assert!(fs.metadata(&format!("{state}/{run}.jsonl")).is_err());
    // Codex round 7: the receipt WAS created; the listing failed and it could not be taken back,
    // so the explanation is the listing's, never that creating it failed.
    let why = reserved.place().relocated.as_ref().unwrap();
    assert_eq!(why.cause, RelocationCause::ReceiptDirUnlisted);

    // A given id: refused, the possible leftover named, nothing in the state directory.
    let (mut fs, env) = world();
    fs.create_dir_all(REPO, Access::Default).unwrap();
    refuse(&mut fs, Op::ListDir, REPO);
    refuse(&mut fs, Op::RemoveFile, &stuck);
    let failure = place_receipt(
        &mut fs,
        &env,
        &RunId::parse(&run).unwrap(),
        &SecretSet::none(),
    )
    .unwrap_err();
    assert_eq!(failure.code, StartupCode::ReceiptUnwritable);
    assert!(failure.problem.contains(&stuck), "{}", failure.problem);
    fs.clear_faults();
    assert_eq!(names(&fs, &state), Vec::<String>::new());
}

#[test]
fn a_receipt_whose_removal_and_look_both_fail_is_reported_as_possibly_left() {
    // Codex round 1, finding 4: only a removal that succeeds, or `NotFound`, proves absence.
    let run = first_id();
    let left = format!("{REPO}/{run}.jsonl");
    // Through the held directory.
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    refuse(&mut fs, Op::RemoveFile, &left);
    refuse(&mut fs, Op::Metadata, &left);
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    assert_ne!(reserved.writer().id(), run);
    assert!(
        reserved.place().left_behind.contains(&left),
        "anchored: {:?}",
        reserved.place().left_behind
    );
    // By path.
    let (mut inner, env) = world();
    plant(&mut inner, REPO, &run, true);
    refuse(&mut inner, Op::RemoveFile, &left);
    refuse(&mut inner, Op::Metadata, &left);
    let mut fs = PathOnly { inner, race: None };
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    assert_ne!(reserved.writer().id(), run);
    assert!(
        reserved.place().left_behind.contains(&left),
        "by path: {:?}",
        reserved.place().left_behind
    );
}

#[test]
fn a_possible_leftover_is_reported_when_the_run_fails_too() {
    // Codex round 1, finding 4: on a terminal failure, through `receipt_left`; for a given id, in
    // what the failure says.
    let run = {
        let (mut fs, env) = world();
        let reserved = start(&mut fs, &env, &mut Stuck { calls: 0 }).unwrap();
        reserved.writer().id().to_owned()
    };
    let left = format!("{REPO}/{run}.jsonl");
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    refuse(&mut fs, Op::RemoveFile, &left);
    let Err(StartError::Failed(failed)) = start(&mut fs, &env, &mut Stuck { calls: 0 }) else {
        panic!("a run whose every candidate is held must not start");
    };
    assert!(
        format!("{:?}", failed.receipt_left).contains(&left),
        "{:?}",
        failed.receipt_left
    );

    let run = first_id();
    let left = format!("{REPO}/{run}.jsonl");
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    refuse(&mut fs, Op::RemoveFile, &left);
    let failure = place_receipt(
        &mut fs,
        &env,
        &RunId::parse(&run).unwrap(),
        &SecretSet::none(),
    )
    .unwrap_err();
    assert!(fs.metadata(&left).is_ok(), "the receipt survived cleanup");
    assert!(failure.problem.contains(&left), "{}", failure.problem);
    assert!(
        !failure.problem.starts_with("No receipt"),
        "{}",
        failure.problem
    );
}

/// Randomness whose first two draws are the same: a repeated draw.
struct Repeat {
    calls: u8,
}

impl Randomness for Repeat {
    fn fill(&mut self, dest: &mut [u8]) {
        self.calls += 1;
        dest.fill(if self.calls <= 2 { 7 } else { self.calls });
    }
}

#[test]
fn a_repeated_draw_never_places_an_id_already_tried_elsewhere() {
    // Codex round 2, finding 1: the first id's receipt cannot be taken back; the draw repeats it,
    // and the repository then fails before its exclusive create, so a retry of that id would put
    // a second receipt of it in the state directory.
    let run = {
        let (mut fs, env) = world();
        let reserved = start(&mut fs, &env, &mut Repeat { calls: 0 }).unwrap();
        reserved.writer().id().to_owned()
    };
    let stuck = format!("{REPO}/{run}.jsonl");
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    refuse(&mut fs, Op::RemoveFile, &stuck);
    fs.inject(
        Op::Canonicalize,
        Paths::Exactly(REPO),
        Fault::Refuse(FsErrorKind::Other, "eio".into()),
        1,
        None,
    )
    .unwrap();
    let state = state_receipt_dir(&fs, &env, None).unwrap().unwrap();
    let reserved = start(&mut fs, &env, &mut Repeat { calls: 0 }).unwrap();
    let got = reserved.writer().id().to_owned();
    assert_ne!(got, run);
    assert_eq!(reserved.place().path, format!("{state}/{got}.jsonl"));
    fs.clear_faults();
    assert!(
        fs.metadata(&format!("{state}/{run}.jsonl")).is_err(),
        "a second receipt of the tried id"
    );
}

/// The failure line's run id, from the start's result.
fn failure_run(result: Result<Reserved, StartError>) -> String {
    let Err(StartError::Failed(failed)) = result else {
        panic!("a run whose every candidate is held must not start");
    };
    let envelope: serde_json::Value =
        serde_json::from_str(failed.line.as_ref().unwrap().text()).unwrap();
    envelope
        .get("run")
        .and_then(|run| run.as_str())
        .unwrap()
        .to_owned()
}

#[test]
fn the_failure_line_never_names_an_id_evidence_holds_even_the_drawn_ids_successor() {
    // Codex round 2, finding 2: receipts at the drawn id and at its ULID successor.
    let run = {
        let (mut fs, env) = world();
        let reserved = start(&mut fs, &env, &mut Stuck { calls: 0 }).unwrap();
        reserved.writer().id().to_owned()
    };
    // Stuck fills 9s: the random part ends in `9`, whose successor ends in `A`, then `B`.
    let stem = run.strip_suffix('9').unwrap();
    let next = format!("{stem}A");
    let after = format!("{stem}B");
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &format!("{run}.jsonl"), false);
    plant(&mut fs, REPO, &format!("{next}.jsonl"), false);
    let named = failure_run(start(&mut fs, &env, &mut Stuck { calls: 0 }));
    assert_ne!(named, run);
    assert_ne!(named, next, "the successor's receipt is there");
    assert_eq!(named, after, "the next id the listing shows free");
}

#[test]
fn a_successor_that_wraps_to_the_placeholder_is_never_a_failure_lines_id() {
    // Codex round 2, finding 4: time 0 and a random part of all `Z` wrap to twenty-six zeros.
    struct AllZ;
    impl Randomness for AllZ {
        fn fill(&mut self, dest: &mut [u8]) {
            dest.fill(31);
        }
    }
    let at_zero = || MemoryClock::new(UnixMillis::new(0), MonotonicNanos::new(0));
    let run = {
        let (mut fs, env) = world();
        let reserved = start_at(&mut fs, &env, &mut AllZ, &mut at_zero()).unwrap();
        reserved.writer().id().to_owned()
    };
    assert_eq!(run, "0000000000ZZZZZZZZZZZZZZZZ");
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    let Err(StartError::Failed(failed)) = start_at(&mut fs, &env, &mut AllZ, &mut at_zero()) else {
        panic!("a run whose every candidate is held must not start");
    };
    let envelope: serde_json::Value =
        serde_json::from_str(failed.line.as_ref().unwrap().text()).unwrap();
    let named = envelope["run"].as_str().unwrap();
    assert_ne!(named, PLACEHOLDER_RUN_ID);
    assert_ne!(named, run);
}

fn failure() -> StartupFailure {
    StartupFailure::arguments_invalid("bad")
}

#[test]
fn an_abandoned_or_refused_start_keeps_what_earlier_attempts_left() {
    // Codex round 2, finding 3: the first id's receipt could not be taken back; the run starts
    // under a fresh id and is then given up.
    let run = first_id();
    let left = format!("{REPO}/{run}.jsonl");
    let world_with_leftover = || {
        let (mut fs, env) = world();
        plant(&mut fs, REPO, &run, true);
        refuse(&mut fs, Op::RemoveFile, &left);
        (fs, env)
    };
    let (mut fs, env) = world_with_leftover();
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    assert_eq!(reserved.place().left_behind, [left.as_str()]);
    let failed = reserved.abandon(
        &mut fs,
        &mut clock(),
        &mut MemoryStreams::new(),
        &config(),
        failure(),
    );
    assert_eq!(failed.receipt_left, [left.as_str()], "abandon");

    let (mut fs, env) = world_with_leftover();
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    let mut refusing = clock();
    refusing.set_wall(UnixMillis::new(-1));
    let Err(StartError::Refused { receipt_left, .. }) =
        reserved.bootstrap(&mut fs, &mut refusing, &mut MemoryStreams::new(), &config())
    else {
        panic!("a refusal");
    };
    assert_eq!(receipt_left, [left], "a refused bootstrap");
}

/// Randomness whose first draw is 9s and every later one zeros: at time 0, a held id and then the
/// placeholder itself.
struct ThenZeros {
    calls: u32,
}

impl Randomness for ThenZeros {
    fn fill(&mut self, dest: &mut [u8]) {
        self.calls += 1;
        dest.fill(if self.calls == 1 { 9 } else { 0 });
    }
}

#[test]
fn the_placeholder_is_never_placed_even_when_drawn() {
    // Codex round 3, finding 1: at time 0 a draw of zeros is the placeholder, which no run has.
    let at_zero = || MemoryClock::new(UnixMillis::new(0), MonotonicNanos::new(0));
    let run = {
        let (mut fs, env) = world();
        let reserved =
            start_at(&mut fs, &env, &mut ThenZeros { calls: 0 }, &mut at_zero()).unwrap();
        reserved.writer().id().to_owned()
    };
    assert_eq!(run, "00000000009999999999999999");
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    let state = state_receipt_dir(&fs, &env, None).unwrap().unwrap();
    let result = start_at(&mut fs, &env, &mut ThenZeros { calls: 0 }, &mut at_zero());
    let placeholder = format!("{PLACEHOLDER_RUN_ID}.jsonl");
    assert!(
        !names(&fs, REPO).contains(&placeholder),
        "{:?}",
        names(&fs, REPO)
    );
    assert!(!names(&fs, &state).contains(&placeholder));
    if let Ok(reserved) = result {
        assert_ne!(reserved.writer().id(), PLACEHOLDER_RUN_ID);
    }
}

#[test]
fn secret_holding_successors_do_not_use_up_the_search_for_a_free_failure_id() {
    // Codex round 3, finding 2: the drawn id is held, and its next four successors carry a
    // declared secret; the fifth is free.
    let run = {
        let (mut fs, env) = world();
        let reserved = start(&mut fs, &env, &mut Stuck { calls: 0 }).unwrap();
        reserved.writer().id().to_owned()
    };
    let stem = run.strip_suffix('9').unwrap();
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    let secrets = ["99A", "99B", "99C", "99D"];
    assert!(secrets.iter().all(|s| !run.contains(s)));
    let mut config = config();
    config.secrets = SecretSet::new(secrets);
    let result = reserve_run(
        &mut fs,
        &env,
        &mut clock(),
        &mut Stuck { calls: 0 },
        &mut MemoryStreams::new(),
        &config,
    );
    let named = failure_run(result);
    assert_ne!(named, PLACEHOLDER_RUN_ID, "a free successor was there");
    assert_eq!(named, format!("{stem}E"));
}

// --- Codex round 4: one contract for the placeholder. It is never placed and never named by any
// line, except a `startup.failed` line whose id could not be chosen free of a declared secret
// (spec §3.2). ---

/// Randomness that gives zeros: at time 0, a draw that would spell the placeholder.
struct Zeros;

impl Randomness for Zeros {
    fn fill(&mut self, dest: &mut [u8]) {
        dest.fill(0);
    }
}

fn at_zero() -> MemoryClock {
    MemoryClock::new(UnixMillis::new(0), MonotonicNanos::new(0))
}

fn failure_line_run(config: &StartConfig<'_>) -> String {
    let (mut fs, env) = world();
    let result = reserve_run(
        &mut fs,
        &env,
        &mut at_zero(),
        &mut Zeros,
        &mut MemoryStreams::new(),
        config,
    );
    failure_run(result)
}

#[test]
fn an_early_failure_or_a_secret_session_at_time_zero_never_names_the_placeholder() {
    // Round 4, finding 1: no secret is involved, so the placeholder may not be named.
    let mut early = config();
    early.early_failure = Some(StartupFailure::unknown_command(&["count", "list"]));
    let named = failure_line_run(&early);
    assert_ne!(named, PLACEHOLDER_RUN_ID, "an early failure");
    assert!(RunId::parse(&named).is_some(), "{named}");

    let mut session = config();
    session.session = Some("ses-hunter2");
    session.secrets = SecretSet::new(["hunter2"]);
    let named = failure_line_run(&session);
    assert_ne!(named, PLACEHOLDER_RUN_ID, "a session that carries a secret");
    assert!(RunId::parse(&named).is_some(), "{named}");
}

#[test]
fn the_placeholder_is_not_a_run_id_so_no_receipt_can_be_placed_for_it() {
    // Round 4, finding 2: `place_receipt` takes a run id, and the placeholder is not one, so the
    // public call cannot be made with it; the wasm probe refuses it as "not a run id".
    assert_eq!(RunId::parse(PLACEHOLDER_RUN_ID), None);
    let (fs, _) = world();
    assert!(
        fs.metadata(&format!("{REPO}/{PLACEHOLDER_RUN_ID}.jsonl"))
            .is_err()
    );
}

#[test]
fn the_exhaustion_problem_names_the_last_collision_and_the_unusable_draws_apart() {
    // Round 4, finding 3. Stuck randomness: one collision, then sixteen draws that repeat it.
    let run = {
        let (mut fs, env) = world();
        let reserved = start(&mut fs, &env, &mut Stuck { calls: 0 }).unwrap();
        reserved.writer().id().to_owned()
    };
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &run, true);
    let Err(StartError::Failed(failed)) = start(&mut fs, &env, &mut Stuck { calls: 0 }) else {
        panic!("a run whose every candidate is held must not start");
    };
    let problem = &failed.failure.problem;
    assert!(
        problem.contains(&run) && problem.contains(REPO),
        "{problem}"
    );
    assert!(
        problem.contains("16 more draws were not usable"),
        "the repeats are reported apart: {problem}"
    );

    // Seventeen different draws, each held: the last collision is named, and no draw was
    // unusable.
    let mut draws = MemoryRandomness::from_seed(11);
    let mut now = clock();
    let ids: Vec<String> = (0..17)
        .map(|_| RunId::generate(&mut now, &mut draws).as_str().to_owned())
        .collect();
    let (mut fs, env) = world();
    for id in &ids {
        plant(&mut fs, REPO, id, true);
    }
    let Err(StartError::Failed(failed)) =
        start(&mut fs, &env, &mut MemoryRandomness::from_seed(11))
    else {
        panic!("a run whose every candidate is held must not start");
    };
    let problem = &failed.failure.problem;
    let last = ids.last().unwrap();
    assert!(
        problem.contains(last.as_str()) && problem.contains(REPO),
        "{problem}"
    );
    assert!(!problem.contains("not usable"), "{problem}");
}

/// A host that holds directories open, over the in-memory filesystem, whose create of `stage`
/// fails while staging the file, before the exclusive publication: it never sees that the name is
/// taken.
struct StagingFails {
    inner: MemoryFilesystem,
    /// The name whose create fails while staging; `*` fails every create through a handle.
    stage: String,
}

impl Filesystem for StagingFails {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.inner.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.inner.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.inner.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.inner.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.inner.create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        true
    }
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.inner.open_dir(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.inner.close_dir(dir);
    }
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        if relative == self.stage || self.stage == "*" {
            return Err(FsError::new(
                FsErrorKind::Other,
                String::from("staging failed"),
            ));
        }
        self.inner.create_new_in(dir, relative, bytes, access)
    }
    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.inner.append_in(dir, relative, bytes)
    }
    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        self.inner.remove_in(dir, relative)
    }
    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        self.inner.metadata_in(dir, relative)
    }
    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir_in(dir, relative)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.inner.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.inner.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_dir_all(path)
    }
}

#[test]
fn a_staging_error_at_a_taken_name_never_relocates_that_id() {
    // Codex full review, finding 1: another run owns `<run>.jsonl` in the repository, and this
    // host's create fails while staging, before the exclusive publication that would have said
    // so. The name is looked at through the handle still open, and the id is not relocated.
    let run = first_id();
    let name = format!("{run}.jsonl");
    let (mut inner, env) = world();
    plant(&mut inner, REPO, &name, false);
    let state = state_receipt_dir(&inner, &env, None).unwrap().unwrap();
    let mut fs = StagingFails {
        inner,
        stage: name.clone(),
    };
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    let got = reserved.writer().id().to_owned();
    assert_ne!(got, run, "the id another run owns was used again");
    assert!(
        fs.inner.metadata(&format!("{state}/{name}")).is_err(),
        "a second receipt of the id in the state directory"
    );
    untouched(&fs.inner, REPO, &name, false, "the other run's receipt");
    // Codex round 6: any failed create retires the id, and the repository, where creating just
    // failed, is not tried again: the fresh id goes to the state directory, and says why.
    assert_eq!(reserved.place().path, format!("{state}/{got}.jsonl"));
    let why = reserved.place().relocated.as_ref().unwrap();
    assert_eq!(why.cause, RelocationCause::ReceiptNotCreated);
    assert_eq!(why.remedy_target.as_deref(), Some(REPO));
}

#[test]
fn a_staging_error_with_a_quarantined_receipt_and_no_live_name_retires_the_id() {
    // Codex round 6, finding 1: the name is free, but a retention pass set a receipt of this id
    // aside, and a create that fails cannot show the id free. It is retired, and never placed in
    // another location.
    let run = first_id();
    let name = format!("{run}.jsonl");
    let (mut inner, env) = world();
    plant(
        &mut inner,
        REPO,
        &format!(".retention-{TOKEN}-{run}.held"),
        false,
    );
    let state = state_receipt_dir(&inner, &env, None).unwrap().unwrap();
    let mut fs = StagingFails {
        inner,
        stage: name.clone(),
    };
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    let got = reserved.writer().id().to_owned();
    assert_ne!(got, run, "an id whose create failed was used");
    assert!(
        fs.inner.metadata(&format!("{state}/{name}")).is_err(),
        "the retired id in the state directory"
    );
    assert_eq!(reserved.place().path, format!("{state}/{got}.jsonl"));
}

#[test]
fn a_staging_error_in_the_state_directory_retires_the_id_and_never_names_it() {
    // Codex round 7, finding 1: the repository cannot be used, so placement goes to the state
    // directory, where `<run>.jsonl` is another run's and staging fails before the create could
    // say so. The id is retired and redrawn; with every draw the same, the failure line never
    // names it.
    let run = {
        let (mut fs, env) = world();
        start(&mut fs, &env, &mut Stuck { calls: 0 })
            .unwrap()
            .writer()
            .id()
            .to_owned()
    };
    let name = format!("{run}.jsonl");
    let (mut inner, env) = world();
    let state = state_receipt_dir(&inner, &env, None).unwrap().unwrap();
    plant(&mut inner, &state, &name, false);
    inner.make_read_only("/work").unwrap();
    let mut fs = StagingFails { inner, stage: name };
    let named = failure_run(start(&mut fs, &env, &mut Stuck { calls: 0 }));
    assert_ne!(
        named, run,
        "the failure line names an id another run's receipt holds"
    );
}

#[test]
fn a_repository_staging_error_keeps_that_directory_for_the_failure_id_check() {
    // Codex round 7, finding 2: staging fails at the drawn id in the repository, every later draw
    // repeats it, and the successor's receipt is in the repository: the failure line skips both.
    let run = {
        let (mut fs, env) = world();
        start(&mut fs, &env, &mut Stuck { calls: 0 })
            .unwrap()
            .writer()
            .id()
            .to_owned()
    };
    let stem = run.strip_suffix('9').unwrap();
    let next = format!("{stem}A");
    let after = format!("{stem}B");
    let (mut inner, env) = world();
    plant(&mut inner, REPO, &format!("{run}.jsonl"), false);
    plant(&mut inner, REPO, &format!("{next}.jsonl"), false);
    let mut fs = StagingFails {
        inner,
        stage: format!("{run}.jsonl"),
    };
    let named = failure_run(start(&mut fs, &env, &mut Stuck { calls: 0 }));
    assert_ne!(named, run);
    assert_ne!(named, next, "the successor's receipt is in the repository");
    assert_eq!(named, after);
}

#[test]
fn a_refused_given_id_never_claims_a_replacement_was_placed() {
    // Codex round 7, finding 4: `place_receipt` draws no replacement, so its refusal says only
    // that the create failed and the id is retired.
    let receipt = format!("{REPO}/{}.jsonl", first_id());
    let (mut fs, env) = world();
    refuse(&mut fs, Op::CreateNew, &receipt);
    let failure = place_receipt(
        &mut fs,
        &env,
        &RunId::parse(&first_id()).unwrap(),
        &SecretSet::none(),
    )
    .unwrap_err();
    assert!(!failure.problem.contains("fresh"), "{}", failure.problem);
    assert!(failure.problem.contains("retired"), "{}", failure.problem);
}

#[test]
fn a_repository_directory_that_cannot_be_held_open_retires_the_id() {
    // Codex round 8, finding 1: `<run>.jsonl` is already in the repository and the directory
    // cannot be resolved to hold it open, so nothing about its contents is known. The id is
    // retired: a fresh id goes to the state directory, and a given id is refused.
    let run = first_id();
    let (mut fs, env) = world();
    plant(&mut fs, REPO, &format!("{run}.jsonl"), false);
    refuse(&mut fs, Op::Canonicalize, REPO);
    let state = state_receipt_dir(&fs, &env, None).unwrap().unwrap();
    let reserved = start(&mut fs, &env, &mut MemoryRandomness::from_seed(11)).unwrap();
    let got = reserved.writer().id().to_owned();
    assert_ne!(got, run, "the id evidence may hold was used");
    assert_eq!(reserved.place().path, format!("{state}/{got}.jsonl"));
    assert!(fs.metadata(&format!("{state}/{run}.jsonl")).is_err());

    let (mut fs, env) = world();
    plant(&mut fs, REPO, &format!("{run}.jsonl"), false);
    refuse(&mut fs, Op::Canonicalize, REPO);
    let failure = place_receipt(
        &mut fs,
        &env,
        &RunId::parse(&run).unwrap(),
        &SecretSet::none(),
    )
    .unwrap_err();
    assert_eq!(failure.code, StartupCode::ReceiptUnwritable);
    fs.clear_faults();
    assert_eq!(names(&fs, &state), Vec::<String>::new());
}

#[test]
fn a_state_create_that_always_fails_is_reported_as_that_not_as_held_evidence() {
    // Codex round 8, finding 2: the repository cannot be used and every create in the empty
    // state directory fails while staging (no space). Each id is retired and redrawn, and the
    // failure says the receipt could not be created, never that evidence holds the id or that
    // the randomness repeats.
    let (mut inner, env) = world();
    inner.make_read_only("/work").unwrap();
    let mut fs = StagingFails {
        inner,
        stage: String::from("*"),
    };
    let Err(StartError::Failed(failed)) =
        start(&mut fs, &env, &mut MemoryRandomness::from_seed(11))
    else {
        panic!("a run whose every create fails must not start");
    };
    let problem = &failed.failure.problem;
    let remedy = &failed.failure.remedy;
    assert!(problem.contains("could not be created"), "{problem}");
    assert!(!problem.contains("already holds"), "{problem}");
    assert!(!remedy.contains("randomness"), "{remedy}");
    // Codex round 9: the repository's cause survives beside the state directory's.
    assert!(problem.contains("/work/.parley-vous"), "{problem}");
}

#[test]
fn a_repository_retirement_whose_draws_repeat_is_reported_as_that() {
    // Codex round 9, finding 1: the repository cannot be resolved on the first attempt and every
    // later draw repeats that id, so placement never reaches the state directory. The failure
    // says why the repository retired it, never that evidence holds it.
    let (mut fs, env) = world();
    fs.create_dir_all(REPO, Access::Default).unwrap();
    refuse(&mut fs, Op::Canonicalize, REPO);
    let Err(StartError::Failed(failed)) = start(&mut fs, &env, &mut Stuck { calls: 0 }) else {
        panic!("a run whose every draw repeats a retired id must not start");
    };
    let problem = &failed.failure.problem;
    assert!(problem.contains("could not be held open"), "{problem}");
    assert!(!problem.contains("already holds"), "{problem}");
}

#[test]
fn a_retirement_that_may_have_left_a_receipt_never_says_there_is_none() {
    // Codex round 10: the repository receipt was created, the listing failed and it could not be
    // taken back, and every later draw repeats that id. The failure must not claim no receipt.
    let run = {
        let (mut fs, env) = world();
        start(&mut fs, &env, &mut Stuck { calls: 0 })
            .unwrap()
            .writer()
            .id()
            .to_owned()
    };
    let stuck = format!("{REPO}/{run}.jsonl");
    let (mut fs, env) = world();
    fs.create_dir_all(REPO, Access::Default).unwrap();
    refuse(&mut fs, Op::ListDir, REPO);
    refuse(&mut fs, Op::RemoveFile, &stuck);
    let Err(StartError::Failed(failed)) = start(&mut fs, &env, &mut Stuck { calls: 0 }) else {
        panic!("a run whose every draw repeats a retired id must not start");
    };
    let problem = &failed.failure.problem;
    assert!(!problem.starts_with("No receipt"), "{problem}");
    assert!(problem.starts_with("Run could not start"), "{problem}");
}

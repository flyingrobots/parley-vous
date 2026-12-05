//! Retention (spec §5.1), through the in-memory ports: the TypeScript writer's rows PE-5a, 5b,
//! 16a to 16f and 26a to 26d, the carried cases of a bundle whose removal fails partway, of the
//! listing the core must sort, of a believed future clock (flyingrobots/parley-vous#208) and of
//! the run's own receipt (flyingrobots/parley-vous#209), and the secure-path and declaration
//! rules: retention deletes only beneath the directory the run holds, never through a link, and
//! only under a `delete` bookkeeping effect the run declared.
//!
//! The oracle of every expected value is spec §5.1 and the rows of
//! `docs/topics/parley-emit/test-plan.md`. Times are the filesystem's: the in-memory filesystem
//! stamps each change with the time the test sets, which is how a test says how old a receipt is.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::num::NonZeroU64;

use parley_vous_core::memory::{
    Fault, MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams, Op,
    Paths,
};
use parley_vous_core::messages::HeadEffects;
use parley_vous_core::port::{
    Access, ByteWindow, DirHandle, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata,
    MonotonicNanos, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    DeclaredSecrets, EligibleBy, HEAD_MEMBER_BUDGET, HeadInput, NotRetained, Recovery, Refusal,
    Retained, Retention, RetentionOutcome, Run, SecretSet, StartConfig, Stop, StopAt, StrandCause,
    Stranded, build_head, collect_secret_values, reserve_run,
};
use serde_json::{Map, Value, json};

const DIR: &str = "/work/.parley-vous/receipts";
/// The lock one retention pass holds at a time.
const LOCK: &str = "/work/.parley-vous/receipts/.retention.lock";
/// The test's "now", in milliseconds since the epoch.
const NOW_MS: i64 = 1_796_181_228_333;
const NS_PER_MS: i64 = 1_000_000;
const HOUR_MS: i64 = 60 * 60 * 1000;
const DAY_MS: i64 = 24 * HOUR_MS;

/// The filesystem's time `ms` milliseconds after the test's "now" (negative: before it).
fn at(ms: i64) -> UnixNanos {
    UnixNanos::new((NOW_MS + ms) * NS_PER_MS)
}

struct World<F> {
    fs: F,
    env: MemoryEnvironment,
    clock: MemoryClock,
    streams: MemoryStreams,
    randomness: MemoryRandomness,
}

fn memory() -> MemoryFilesystem {
    let mut fs = MemoryFilesystem::new(at(-30 * DAY_MS));
    fs.create_dir_all(DIR, Access::Default).unwrap();
    fs.set_time(at(0));
    fs
}

fn world() -> World<MemoryFilesystem> {
    world_on(memory())
}

fn world_on<F: Filesystem>(fs: F) -> World<F> {
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    World {
        fs,
        env,
        clock: MemoryClock::new(UnixMillis::new(NOW_MS), MonotonicNanos::new(0)),
        streams: MemoryStreams::new(),
        randomness: MemoryRandomness::from_seed(99),
    }
}

/// How a run is started.
#[derive(Clone, Copy)]
struct Start<'a> {
    tool: &'a str,
    seed: u64,
    dry_run: bool,
    /// The `delete` scope the head declares, if any.
    delete: Option<&'a str>,
    /// The values of the run's declared secrets, each supplied in a variable of its own.
    secrets: &'a [&'a str],
    /// The head's `resolved` holds one value this many bytes long.
    resolved_bytes: usize,
    /// A `note` member on the `delete` bookkeeping entry, beside its `op` and `scope`.
    delete_note: Option<&'a str>,
}

fn tool(name: &str, seed: u64) -> Start<'_> {
    Start {
        tool: name,
        seed,
        dry_run: false,
        delete: Some("/work/.parley-vous/receipts/"),
        secrets: &[],
        resolved_bytes: 0,
        delete_note: None,
    }
}

fn effects(delete: Option<&str>) -> HeadEffects {
    effects_noted(delete, None)
}

/// [`effects`], with `note` as a member of the `delete` entry.
fn effects_noted(delete: Option<&str>, note: Option<&str>) -> HeadEffects {
    let mut bookkeeping = vec![json!({"op": "create", "scope": "/work/.parley-vous/receipts/"})];
    if let Some(scope) = delete {
        let mut entry = json!({"op": "delete", "scope": scope});
        if let Some(note) = note {
            entry
                .as_object_mut()
                .unwrap()
                .insert("note".into(), json!(note));
        }
        bookkeeping.push(entry);
    }
    let mut extra = Map::new();
    extra.insert("bookkeeping".into(), Value::Array(bookkeeping));
    HeadEffects {
        reads: Some(vec![]),
        writes: Some(vec![]),
        network: Some(false),
        idempotent: Some(true),
        extra,
    }
}

/// A started run, its head written.
fn start<F: Filesystem>(w: &mut World<F>, how: Start<'_>) -> Run {
    let cfg = StartConfig {
        tool: how.tool,
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: how.dry_run,
        secrets: SecretSet::new(how.secrets.iter().copied()),
        early_failure: None,
    };
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(how.seed),
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    let began = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &cfg)
        .unwrap();
    let mut run = Run::new(began);
    let argv = vec![how.tool.to_owned()];
    let vars: Vec<String> = (0..how.secrets.len())
        .map(|i| format!("SECRET_{i}"))
        .collect();
    for (name, value) in vars.iter().zip(how.secrets) {
        w.env.set_var(name, value);
    }
    let declared = DeclaredSecrets::classify(vars.iter().map(String::as_str));
    let supplied = collect_secret_values(&argv, &declared, &w.env).unwrap();
    let mut resolved = Map::new();
    if how.resolved_bytes > 0 {
        resolved.insert("big".into(), Value::String("y".repeat(how.resolved_bytes)));
    }
    let head = build_head(
        &HeadInput {
            tool: how.tool,
            version: "0.1.0",
            inv: None,
            session: None,
            argv: &argv,
            resolved: &resolved,
            inputs: &[],
            effects: effects_noted(how.delete, how.delete_note),
            dry_run: how.dry_run,
        },
        &declared,
        &supplied,
    )
    .unwrap();
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    run
}

fn keep(count: u64) -> Retention {
    Retention::by_count(NonZeroU64::new(count).unwrap())
}

fn retain<F: Filesystem>(w: &mut World<F>, run: &mut Run, count: u64) -> Retained {
    run.retain(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        &mut w.randomness,
        keep(count),
    )
    .unwrap()
}

fn end<F: Filesystem>(w: &mut World<F>, run: &mut Run) -> u8 {
    run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0)
        .unwrap()
        .status
}

fn head_line(tool: &str) -> String {
    head_line_for(tool, "R")
}

/// The head of a receipt of `tool` written by the run `run`.
fn head_line_for(tool: &str, run: &str) -> String {
    format!(
        r#"{{"event":"receipt.head","t":1,"seq":1,"run":"{run}","tool":"{tool}","v":"1.0.0","argv":[],"resolved":{{}},"inputs":[],"_schema":{{"id":"parley-vous.receipt.head","version":"1.0.0"}}}}"#
    ) + "\n"
}

const STEP_LINE: &str = "{\"event\":\"receipt.step\",\"t\":2,\"seq\":2,\"run\":\"R\",\"decision\":\"d\",\"because\":\"b\",\"_schema\":{\"id\":\"parley-vous.receipt.step\",\"version\":\"1.0.0\"}}\n";

/// The protocol `end` of the run `R`, the run of [`head_line`].
const END_LINE: &str = "{\"event\":\"end\",\"t\":3,\"seq\":3,\"run\":\"R\",\"status\":0,\"receipt\":\"/r\",\"redacted\":false,\"_schema\":{\"id\":\"parley-vous.end\",\"version\":\"1.0.0\"}}\n";

/// The protocol `end` of the run `run`.
fn end_line(run: &str) -> String {
    END_LINE.replacen("\"run\":\"R\"", &format!("\"run\":\"{run}\""), 1)
}

/// `text` followed by the `end` of the run its first line names (`R` when it names none).
fn with_end(text: &str) -> String {
    let first = text.lines().next().unwrap_or_default();
    let run = first
        .split_once("\"run\":\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map_or("R", |(run, _)| run);
    text.to_owned() + &end_line(run)
}

/// A receipt of `tool` named `<run>.jsonl`, written by the run `rid(label)` as its head says,
/// last written `ms` milliseconds from now, complete (its last line is `end`) or not.
fn plant(fs: &mut MemoryFilesystem, label: &str, tool: &str, ms: i64, complete: bool) {
    let mut text = planted(label, tool);
    if complete {
        text.push_str(&end_line(&rid(label)));
    }
    plant_bytes(fs, &file(label), text.as_bytes(), ms);
}

/// What `plant` writes before any `end`: the head of `rid(label)` and a step.
fn planted(label: &str, tool: &str) -> String {
    head_line_for(tool, &rid(label)) + STEP_LINE
}

fn plant_bytes(fs: &mut MemoryFilesystem, name: &str, bytes: &[u8], ms: i64) {
    fs.set_time(at(ms));
    fs.create_new(&format!("{DIR}/{name}"), bytes, Access::Default)
        .unwrap();
    fs.set_time(at(0));
}

/// A sidecar directory `<stem>/` holding `files`.
fn sidecars(fs: &mut MemoryFilesystem, label: &str, files: &[&str]) {
    let stem = rid(label);
    for name in files {
        fs.create_dir_all(&format!("{DIR}/{stem}"), Access::OwnerOnly)
            .unwrap();
        fs.create_new(&format!("{DIR}/{stem}/{name}"), b"{}", Access::OwnerOnly)
            .unwrap();
    }
}

/// The run id a test names `label`: a ULID, since retention takes only a run id's receipt for a
/// candidate. Derived from the label (FNV-1a), so the same label is the same id everywhere.
fn rid(label: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in label.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("01JD{hash:020}00")
}

/// The owner a sidecar quarantine name records for the receipt `plant(label, "count", ..)`
/// writes: the first 16 hexadecimal digits of the SHA-256 of its first line.
fn owner(label: &str) -> String {
    let head = head_line_for("count", &rid(label));
    let line = head.strip_suffix('\n').unwrap();
    parley_vous_core::digest::sha256_hex(line.as_bytes())
        .get(..16)
        .unwrap()
        .to_owned()
}

/// The receipt file a test names `label`.
fn file(label: &str) -> String {
    format!("{}.jsonl", rid(label))
}

fn names(fs: &MemoryFilesystem) -> BTreeSet<String> {
    fs.list_dir(DIR).unwrap().into_iter().collect()
}

fn exists(fs: &MemoryFilesystem, path: &str) -> bool {
    fs.metadata(path).is_ok()
}

fn own(run: &Run) -> String {
    run.started()
        .place
        .path
        .rsplit('/')
        .next()
        .unwrap()
        .to_owned()
}

fn step_of(retained: &Retained) -> Value {
    let line = retained
        .step
        .as_ref()
        .expect("a decision is recorded")
        .as_ref()
        .unwrap();
    serde_json::from_str(line.line.text()).unwrap()
}

/// Every `receipt.step` line in `run`'s receipt.
fn steps(fs: &MemoryFilesystem, run: &Run) -> Vec<Value> {
    String::from_utf8(fs.read(&run.started().place.path).unwrap())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|l| l["event"] == "receipt.step")
        .collect()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

// PE-5a, and the carried case of the listing the core sorts: the in-memory listing comes in
// descending byte order, so a core that took the host's order would delete the newest.
#[test]
fn retention_by_count_deletes_the_oldest_bundles() {
    let mut w = world();
    let mut receipts = Vec::new();
    let mut last = None;
    for i in 0..5_i64 {
        w.fs.set_time(at(i * 1000));
        w.clock.set_wall(UnixMillis::new(NOW_MS + i * 1000));
        let mut run = start(&mut w, tool("count", u64::try_from(i).unwrap() + 1));
        receipts.push(own(&run));
        last = Some(retain(&mut w, &mut run, 3));
        assert_eq!(end(&mut w, &mut run), 0);
    }
    let kept: BTreeSet<String> = receipts[2..].iter().cloned().collect();
    let left: BTreeSet<String> = names(&w.fs)
        .into_iter()
        .filter(|n| n.strip_suffix(".jsonl").is_some())
        .collect();
    assert_eq!(
        left, kept,
        "the two oldest are gone; the current run is kept"
    );
    let step = step_of(&last.unwrap());
    assert_eq!(step["decision"], "retention: deleted 1 receipt bundle(s)");
    assert_eq!(step["detail"]["receipts"], json!([receipts[1]]));
}

// PE-5b.
#[test]
fn a_dry_run_deletes_nothing_and_says_so() {
    let mut w = world();
    for (i, stem) in ["A1", "A2", "A3"].into_iter().enumerate() {
        plant(
            &mut w.fs,
            stem,
            "count",
            -HOUR_MS + i64::try_from(i).unwrap(),
            true,
        );
    }
    let mut run = start(
        &mut w,
        Start {
            dry_run: true,
            ..tool("count", 1)
        },
    );
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WouldDelete {
            counted: 4,
            receipts: vec![file("A1"), file("A2"), file("A3")],

            routes: vec![
                EligibleBy::Completed,
                EligibleBy::Completed,
                EligibleBy::Completed
            ],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
        }
    );
    assert!(names(&w.fs).is_superset(&set(&[&file("A1"), &file("A2"), &file("A3")])));
    assert_eq!(
        step_of(&retained)["decision"],
        "retention: would delete 3 receipt bundle(s)"
    );
    let bootstrap: Value = serde_json::from_str(run.started().bootstrap.text()).unwrap();
    let head: Value = serde_json::from_str(
        String::from_utf8(w.fs.read(&run.started().place.path).unwrap())
            .unwrap()
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        (bootstrap["dry_run"].clone(), head["dry_run"].clone()),
        (json!(true), json!(true))
    );
}

// PE-16a.
#[test]
fn retention_never_deletes_a_receipt_that_has_not_ended() {
    let mut w = world();
    let mut open = start(&mut w, tool("count", 1));
    w.fs.set_time(at(1000));
    w.clock.set_wall(UnixMillis::new(NOW_MS + 1000));
    let mut other = start(&mut w, tool("count", 2));
    let retained = retain(&mut w, &mut other, 1);
    assert_eq!(retained.outcome, RetentionOutcome::InFlight { counted: 2 });
    assert_eq!(end(&mut w, &mut other), 0);
    assert_eq!(
        end(&mut w, &mut open),
        0,
        "the open run's receipt survives and ends 0"
    );
    assert!(exists(&w.fs, &open.started().place.path));
}

// PE-16b.
#[test]
fn retention_deletes_a_bundles_sidecar_directory_with_its_receipt() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -HOUR_MS, true);
    sidecars(&mut w.fs, "OLD", &["7.json", "9.json"]);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![file("OLD")],

            routes: vec![EligibleBy::Completed],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
    assert!(!exists(&w.fs, &format!("{DIR}/{}", file("OLD"))));
    assert!(
        !exists(&w.fs, &format!("{DIR}/{}", rid("OLD"))),
        "the sidecar directory went too"
    );
}

/// A filesystem that appends to one receipt when it is looked at for the `nth` time through the
/// held directory: another run writing between retention's scan, decision and deletion. It can
/// also say it cannot hold a directory open.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is one independent interference a test turns on"
)]
struct Racing {
    inner: RefCell<MemoryFilesystem>,
    anchored: bool,
    name: String,
    nth: u32,
    seen: Cell<u32>,
    /// What happens to the receipt at the `nth` look: `None` appends a line, as its run writing;
    /// `Some(bytes)` replaces it with another file holding `bytes`, stamped with the time it had.
    replace: Option<Vec<u8>>,
    /// Bytes that replace the receipt just before retention first moves or removes it by name:
    /// after every look and every read of its owner.
    before_removal: Option<Vec<u8>>,
    /// Once the receipt has been moved away, a new file takes its name.
    take_name: bool,
    removal_seen: Cell<bool>,
    /// The host cannot rename beneath a handle, as the port's default says.
    refuse_rename: bool,
    /// The receipt's own rename (from its name) is refused, after `before_removal` acted.
    refuse_receipt_rename: bool,
    /// At the `nth` look the receipt is removed, instead of appended to or replaced.
    vanish: bool,
    /// Looking at a sidecar directory under its quarantine name fails.
    fail_sidecars_look: bool,
    /// The first look at a receipt under its quarantine name (`.held`) fails.
    fail_held_look_once: Cell<bool>,
    /// The receipt's `n`th read (counted from 1) fails.
    fail_read_nth: Option<u32>,
    reads: Cell<u32>,
    /// The process dies when retention first looks at a file under a quarantine name: after it
    /// moved the file aside, before it checked it.
    crash_at_check: bool,
    /// When retention first looks at a file under a quarantine name, a new receipt takes the
    /// original name, with a sidecar directory of its own.
    newcomer_at_check: bool,
    newcomer_done: Cell<bool>,
    /// Once a rename into a quarantine name leaves the receipt's name free, a new receipt takes
    /// it, with a sidecar directory of its own.
    newcomer_between_renames: bool,
    /// Just before the directory at the receipt's stem is moved aside, a regular file takes its
    /// place.
    file_at_stem_before_move: bool,
    /// At the first look at a receipt under its quarantine name, its writer resumes: it appends
    /// to the receipt, and makes a new sidecar directory at the stem.
    resume_at_check: Cell<bool>,
    /// At the first look at a receipt under its quarantine name, its writer resumes in the real
    /// order: it makes a new sidecar at the stem, and has not appended yet.
    stem_reoccupied_at_check: Cell<bool>,
    /// What the receipt's run appends at the `nth` look, when `replace` is `None`: a step line
    /// unless this says otherwise.
    append_bytes: Option<Vec<u8>>,
    /// The process dies right after the `n`th rename beneath the handle (counted from 1).
    crash_after_rename: Option<u32>,
    renames: Cell<u32>,
    /// The process dies right after the `n`th removal beneath the handle (counted from 1).
    crash_after_remove: Option<u32>,
    removes: Cell<u32>,
}

impl Racing {
    fn new(fs: MemoryFilesystem, name: &str, nth: u32) -> Self {
        Self {
            inner: RefCell::new(fs),
            anchored: true,
            name: name.to_owned(),
            nth,
            seen: Cell::new(0),
            replace: None,
            before_removal: None,
            take_name: false,
            removal_seen: Cell::new(false),
            refuse_rename: false,
            refuse_receipt_rename: false,
            vanish: false,
            fail_sidecars_look: false,
            fail_held_look_once: Cell::new(false),
            fail_read_nth: None,
            reads: Cell::new(0),
            crash_at_check: false,
            newcomer_at_check: false,
            newcomer_done: Cell::new(false),
            newcomer_between_renames: false,
            file_at_stem_before_move: false,
            resume_at_check: Cell::new(false),
            stem_reoccupied_at_check: Cell::new(false),
            append_bytes: None,
            crash_after_rename: None,
            renames: Cell::new(0),
            crash_after_remove: None,
            removes: Cell::new(0),
        }
    }
}

impl Racing {
    /// Replaces the receipt with `before_removal`'s bytes the first time it is about to be moved
    /// or removed by name, and says whether this was that time.
    fn just_before_removal(&mut self, relative: &str) -> bool {
        if relative != self.name || self.removal_seen.get() {
            return false;
        }
        self.removal_seen.set(true);
        if let Some(bytes) = &self.before_removal {
            let fs = self.inner.get_mut();
            let path = format!("{DIR}/{relative}");
            let was = fs.metadata(&path).unwrap().modified();
            fs.remove_file(&path).unwrap();
            fs.set_time(was);
            fs.create_new(&path, bytes, Access::Default).unwrap();
            fs.set_time(at(0));
        }
        true
    }
}

impl Filesystem for Racing {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.inner.borrow().read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.inner.borrow().read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.inner.borrow().metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.inner.borrow().list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.borrow().canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.inner.get_mut().create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.inner.get_mut().create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        self.anchored
    }
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.inner.get_mut().open_dir(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.inner.get_mut().close_dir(dir);
    }
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        self.inner
            .get_mut()
            .create_new_in(dir, relative, bytes, access)
    }
    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        self.just_before_removal(relative);
        let removed = self.inner.get_mut().remove_in(dir, relative);
        self.removes.set(self.removes.get() + 1);
        assert!(
            self.crash_after_remove != Some(self.removes.get()),
            "the process dies after a removal"
        );
        removed
    }
    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        if self.refuse_rename {
            return Err(FsError::new(FsErrorKind::Other, "no atomic rename".into()));
        }
        if self.file_at_stem_before_move && Some(from) == self.name.strip_suffix(".jsonl") {
            self.file_at_stem_before_move = false;
            let fs = self.inner.get_mut();
            fs.remove_dir_all(&format!("{DIR}/{from}")).unwrap();
            fs.create_new(
                &format!("{DIR}/{from}"),
                b"not a directory",
                Access::Default,
            )
            .unwrap();
        }
        let first = self.just_before_removal(from);
        if self.refuse_receipt_rename && from == self.name {
            return Err(FsError::new(FsErrorKind::Other, "busy".into()));
        }
        let moved = self.inner.get_mut().rename_in(dir, from, to);
        if first && self.take_name && moved.is_ok() {
            self.inner
                .get_mut()
                .create_new(&format!("{DIR}/{from}"), b"newcomer\n", Access::Default)
                .unwrap();
        }
        if self.newcomer_between_renames
            && to.starts_with(".retention-")
            && !self.newcomer_done.get()
            && self
                .inner
                .get_mut()
                .metadata(&format!("{DIR}/{}", self.name))
                .is_err()
        {
            self.newcomer_done.set(true);
            let stem = self.name.strip_suffix(".jsonl").unwrap().to_owned();
            let fs = self.inner.get_mut();
            fs.create_new(
                &format!("{DIR}/{}", self.name),
                (head_line_for("count", &stem) + STEP_LINE).as_bytes(),
                Access::Default,
            )
            .unwrap();
            fs.create_dir_all(&format!("{DIR}/{stem}"), Access::OwnerOnly)
                .unwrap();
            fs.create_new(&format!("{DIR}/{stem}/9.json"), b"mine", Access::OwnerOnly)
                .unwrap();
        }
        self.renames.set(self.renames.get() + 1);
        assert!(
            self.crash_after_rename != Some(self.renames.get()),
            "the process dies after a rename"
        );
        moved
    }
    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        // The check looks at the receipt under its quarantine name (`.held`).
        if relative.starts_with(".retention-") && relative.strip_suffix(".held").is_some() {
            assert!(!self.crash_at_check, "the process dies here");
            if self.newcomer_at_check && !self.newcomer_done.replace(true) {
                let mut fs = self.inner.borrow_mut();
                let stem = self.name.strip_suffix(".jsonl").unwrap();
                fs.create_new(
                    &format!("{DIR}/{}", self.name),
                    (head_line_for("count", stem) + STEP_LINE).as_bytes(),
                    Access::Default,
                )
                .unwrap();
                fs.create_dir_all(&format!("{DIR}/{stem}"), Access::OwnerOnly)
                    .unwrap();
                fs.create_new(&format!("{DIR}/{stem}/9.json"), b"mine", Access::OwnerOnly)
                    .unwrap();
            }
        }
        if relative == self.name {
            self.seen.set(self.seen.get() + 1);
            if self.seen.get() == self.nth {
                let mut fs = self.inner.borrow_mut();
                let path = format!("{DIR}/{relative}");
                if self.vanish {
                    fs.remove_file(&path).unwrap();
                } else if let Some(bytes) = &self.replace {
                    let was = fs.metadata(&path).unwrap().modified();
                    fs.remove_file(&path).unwrap();
                    fs.set_time(was);
                    fs.create_new(&path, bytes, Access::Default).unwrap();
                } else {
                    fs.set_time(at(0));
                    let bytes = self.append_bytes.as_deref().unwrap_or(STEP_LINE.as_bytes());
                    fs.append(&path, bytes, IfAbsent::Fail).unwrap();
                }
                fs.set_time(at(0));
            }
        }
        if relative.starts_with(".retention-")
            && relative.strip_suffix(".held").is_some()
            && self.stem_reoccupied_at_check.replace(false)
        {
            let mut fs = self.inner.borrow_mut();
            let stem = self.name.strip_suffix(".jsonl").unwrap();
            fs.create_dir_all(&format!("{DIR}/{stem}"), Access::OwnerOnly)
                .unwrap();
            fs.create_new(&format!("{DIR}/{stem}/2.json"), b"new", Access::OwnerOnly)
                .unwrap();
        }
        if relative.starts_with(".retention-")
            && relative.strip_suffix(".held").is_some()
            && self.resume_at_check.replace(false)
        {
            let mut fs = self.inner.borrow_mut();
            let stem = self.name.strip_suffix(".jsonl").unwrap();
            fs.append(
                &format!("{DIR}/{relative}"),
                STEP_LINE.as_bytes(),
                IfAbsent::Fail,
            )
            .unwrap();
            fs.create_dir_all(&format!("{DIR}/{stem}"), Access::OwnerOnly)
                .unwrap();
            fs.create_new(&format!("{DIR}/{stem}/2.json"), b"new", Access::OwnerOnly)
                .unwrap();
        }
        if relative.starts_with(".retention-")
            && relative.strip_suffix(".held").is_some()
            && self.fail_held_look_once.replace(false)
        {
            return Err(FsError::new(FsErrorKind::Other, "eio".into()));
        }
        if self.fail_sidecars_look
            && relative.starts_with(".retention-")
            && relative.strip_suffix(".sidecars").is_some()
        {
            return Err(FsError::new(FsErrorKind::Other, "eio".into()));
        }
        self.inner.borrow().metadata_in(dir, relative)
    }
    fn open_dir_to_read(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.inner.get_mut().open_dir_to_read(path)
    }
    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        self.inner.borrow().list_dir_in(dir, relative)
    }
    fn read_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        self.inner.borrow().read_in(dir, relative)
    }
    fn read_at_in(
        &self,
        dir: DirHandle,
        relative: &str,
        window: ByteWindow,
    ) -> Result<Vec<u8>, FsError> {
        if relative == self.name {
            self.reads.set(self.reads.get() + 1);
            if self.fail_read_nth == Some(self.reads.get()) {
                return Err(FsError::new(FsErrorKind::Other, "eio".into()));
            }
        }
        self.inner.borrow().read_at_in(dir, relative, window)
    }
    fn supports_rename_in(&self) -> bool {
        !self.refuse_rename && self.inner.borrow().supports_rename_in()
    }
    fn supports_remove_dir_all_in(&self) -> bool {
        self.inner.borrow().supports_remove_dir_all_in()
    }
    fn remove_dir_all_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        self.inner.get_mut().remove_dir_all_in(dir, relative)
    }
    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.inner.get_mut().append_in(dir, relative, bytes)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.inner.get_mut().append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.inner.get_mut().hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.get_mut().remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.get_mut().remove_dir_all(path)
    }
}

/// An incomplete receipt two days old whose run appends to it when retention looks at it for the
/// `nth` time: 1 is the scan, 2 the decision, 3 the check just before the deletion.
fn racing_retention(nth: u32) -> (Retained, bool) {
    let mut fs = memory();
    plant(&mut fs, "SLOW", "count", -2 * DAY_MS, false);
    let mut w = world_on(Racing::new(fs, &file("SLOW"), nth));
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let survives =
        w.fs.inner
            .borrow()
            .metadata(&format!("{DIR}/{}", file("SLOW")))
            .is_ok();
    (retained, survives)
}

// PE-16c, the age read at the decision: the run appends after the scan and before the decision.
#[test]
fn retention_rereads_a_receipts_age_at_the_decision() {
    let (retained, survives) = racing_retention(2);
    assert!(survives, "{:?}", retained.outcome);
    // Round 9, finding 4: it changed after the scan, so it is not confirmed; that is not the
    // same as being in flight, and the outcome and the step say which.
    assert_eq!(
        retained.outcome,
        RetentionOutcome::NoneConfirmed {
            counted: 2,
            in_flight: 0,
            unconfirmed: 1,
        }
    );
    let step = step_of(&retained);
    assert_eq!(step["decision"], "retention: nothing deleted");
    assert_eq!(
        (
            step["detail"]["in_flight"].clone(),
            step["detail"]["unconfirmed"].clone()
        ),
        (json!(0), json!(1))
    );
}

// PE-16c, the receipt compared again before its deletion: the run appends after the decision.
#[test]
fn retention_spares_a_receipt_that_moved_since_the_decision() {
    let (retained, survives) = racing_retention(3);
    assert!(survives, "{:?}", retained.outcome);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
}

// The control for both: a run that does not append loses its two-day-old receipt.
#[test]
fn an_incomplete_receipt_nobody_appends_to_is_deleted_once_stale() {
    let (retained, survives) = racing_retention(u32::MAX);
    assert!(!survives, "{:?}", retained.outcome);
}

// PE-16d.
#[test]
fn retention_spares_an_incomplete_receipt_written_within_the_grace_period() {
    let mut w = world();
    plant(&mut w.fs, "BUSY", "count", -HOUR_MS, false);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(retained.outcome, RetentionOutcome::InFlight { counted: 2 });
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("BUSY"))));
    let step = step_of(&retained);
    assert_eq!(step["decision"], "retention: nothing to delete");
    assert!(
        step["because"]
            .as_str()
            .unwrap()
            .contains("every receipt past the count is still in flight"),
        "{step}"
    );
}

// PE-16e.
#[test]
fn retention_deletes_a_complete_receipt_beyond_the_count_whatever_its_age() {
    let mut w = world();
    plant(&mut w.fs, "DONE", "count", -HOUR_MS, true);
    sidecars(&mut w.fs, "DONE", &["4.json"]);
    let mut run = start(&mut w, tool("count", 1));
    retain(&mut w, &mut run, 1);
    assert!(!exists(&w.fs, &format!("{DIR}/{}", file("DONE"))));
    assert!(!exists(&w.fs, &format!("{DIR}/{}", rid("DONE"))));
}

/// Whether an incomplete receipt last written `ms` before the run's own receipt survives
/// retention with a count of 1.
fn incomplete_survives(ms: i64) -> bool {
    let mut w = world();
    plant(&mut w.fs, "CRASHED", "count", -ms, false);
    let mut run = start(&mut w, tool("count", 1));
    retain(&mut w, &mut run, 1);
    exists(&w.fs, &format!("{DIR}/{}", file("CRASHED")))
}

// PE-16f, the boundary: unmodified for exactly 24 hours is still in flight.
#[test]
fn retention_spares_an_incomplete_receipt_unmodified_for_exactly_the_grace_period() {
    assert!(incomplete_survives(DAY_MS));
}

// PE-16f, past the boundary: its run is treated as crashed.
#[test]
fn retention_deletes_an_incomplete_receipt_once_it_is_unmodified_past_the_grace_period() {
    assert!(!incomplete_survives(DAY_MS + 1));
}

// flyingrobots/parley-vous#208: the grace period is judged by the filesystem's clock, so a clock
// port that believes it is far in the future does not expire a receipt still being written.
#[test]
fn a_believed_future_clock_does_not_expire_a_receipt_still_being_written() {
    let mut w = world();
    plant(&mut w.fs, "LIVE", "count", -60_000, false);
    w.clock.set_wall(UnixMillis::new((1 << 48) - 1));
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("LIVE"))),
        "{:?}",
        retained.outcome
    );
    assert_eq!(retained.outcome, RetentionOutcome::InFlight { counted: 2 });
}

// flyingrobots/parley-vous#209: the count is exceeded, the run's own receipt counts toward it
// and survives, and the other receipt goes in its place. The own receipt is also spared by the
// grace period (its age is zero by its own time), so this pins the outcome, not one guard.
#[test]
fn retention_counts_the_runs_own_receipt_and_never_deletes_it() {
    let mut w = world();
    plant(&mut w.fs, "PRIOR", "count", -HOUR_MS, true);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![file("PRIOR")],

            routes: vec![EligibleBy::Completed],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
    assert_eq!(end(&mut w, &mut run), 0);
    assert!(exists(&w.fs, &run.started().place.path));
}

/// `a` receipts of tool A (complete, an hour old and newer) and `b` of tool B (complete, older
/// than all of A's), each with a sidecar.
fn neighbours(fs: &mut MemoryFilesystem, a: i64, b: i64) {
    for i in 0..b {
        let stem = format!("B{i:03}");
        plant(fs, &stem, "parley-vous-read", -2 * DAY_MS + i, true);
        sidecars(fs, &stem, &["1.json"]);
    }
    for i in 0..a {
        let stem = format!("A{i:03}");
        plant(fs, &stem, "count", -HOUR_MS + i, true);
        sidecars(fs, &stem, &["1.json"]);
    }
}

// PE-26a.
#[test]
fn fourteen_reads_beside_fifty_receipts_do_not_push_any_of_the_tools_history_out() {
    let mut w = world();
    neighbours(&mut w.fs, 49, 14);
    let before = names(&w.fs);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 50);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 50 }
    );
    assert!(retained.step.is_none());
    assert!(
        steps(&w.fs, &run).is_empty(),
        "no retention decision is recorded"
    );
    assert!(names(&w.fs).is_superset(&before));
}

// PE-26b.
#[test]
fn the_tools_own_excess_is_still_expired_oldest_first_and_a_neighbours_receipts_are_never_counted()
{
    let mut w = world();
    neighbours(&mut w.fs, 50, 14);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 50);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 51,
            receipts: vec![file("A000")],

            routes: vec![EligibleBy::Completed],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
    assert!(!exists(&w.fs, &format!("{DIR}/{}", rid("A000"))));
    for i in 0..14 {
        assert!(exists(
            &w.fs,
            &format!("{DIR}/{}", file(&format!("B{i:03}")))
        ));
        assert!(exists(
            &w.fs,
            &format!("{DIR}/{}/1.json", rid(&format!("B{i:03}")))
        ));
    }
}

// PE-26c.
#[test]
fn a_file_whose_head_cannot_be_read_is_not_the_tools_and_is_left_alone() {
    let mut w = world();
    plant_bytes(&mut w.fs, &file("EMPTY"), b"", -2 * DAY_MS);
    plant_bytes(
        &mut w.fs,
        &file("PROSE"),
        format!("not json\n{END_LINE}").as_bytes(),
        -2 * DAY_MS,
    );
    plant_bytes(
        &mut w.fs,
        &file("STEP"),
        format!("{STEP_LINE}{END_LINE}").as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(names(&w.fs).is_superset(&set(&[&file("EMPTY"), &file("PROSE"), &file("STEP")])));
    assert_eq!(end(&mut w, &mut run), 0);
}

// PE-26d.
#[test]
fn the_decision_counts_the_tools_own_receipts() {
    let mut w = world();
    neighbours(&mut w.fs, 3, 5);
    let mut run = start(&mut w, tool("count", 1));
    let step = step_of(&retain(&mut w, &mut run, 2));
    assert_eq!(step["decision"], "retention: deleted 2 receipt bundle(s)");
    assert_eq!(
        (
            step["detail"]["counted"].clone(),
            step["detail"]["count"].clone()
        ),
        (json!(4), json!(2))
    );
    let because = step["because"].as_str().unwrap();
    assert!(
        because.contains("this tool has 4 receipts here, 2 over the retention count of 2"),
        "{because}"
    );
}

// The carried case of a bundle whose removal fails partway: the receipt goes first, a sidecar
// that cannot be removed stays with what is left of its directory, and the step and the outcome
// say so.
#[test]
fn a_bundle_whose_sidecar_removal_fails_partway_is_reported_with_what_remains() {
    let mut w = world();
    plant(&mut w.fs, "PART", "count", -HOUR_MS, true);
    sidecars(&mut w.fs, "PART", &["1.json", "2.json"]);
    // The sidecars are removed under their quarantine name, which only retention knows: the
    // first entry (`2.json`, in the memory filesystem's descending order) goes, the next fails.
    w.fs.inject(
        Op::RemoveDirAll,
        Paths::Under(DIR),
        Fault::Refuse(FsErrorKind::Other, "busy".into()),
        1,
        None,
    )
    .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let aside = quarantined(&w.fs);
    assert_eq!(aside.len(), 1, "{:?}", retained.outcome);
    assert!(
        aside[0].ends_with(&format!("-{}-{}.sidecars", rid("PART"), owner("PART"))),
        "{aside:?}"
    );
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![file("PART")],
            left: vec![format!("{DIR}/{}", aside[0])],
            spared: vec![],
            conflicted: vec![],
            // Round 10, finding 5: a host error stops the pass.
            stopped: Some(Stop {
                at: StopAt::Deletion,
                kind: FsErrorKind::Other,
            }),
            stranded: vec![],
        }
    );
    assert!(
        !exists(&w.fs, &format!("{DIR}/{}", file("PART"))),
        "the receipt went first"
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}/1.json", aside[0])));
    assert!(
        !exists(&w.fs, &format!("{DIR}/{}", rid("PART"))),
        "what remains is never put back at the stem, which a new receipt may own"
    );
    let step = step_of(&retained);
    // Round 13 (CodeRabbit): what remains of each unfinished bundle is in the step.
    assert_eq!(
        step["detail"]["unfinished"],
        json!([{"receipt": file("PART"), "left": [format!("{DIR}/{}", aside[0])]}])
    );
    assert_eq!(
        end(&mut w, &mut run),
        0,
        "a failed deletion is not a failed sink"
    );
}

// The same case at the receipt: one that cannot be removed keeps every sidecar.
#[test]
fn a_receipt_that_cannot_be_removed_keeps_its_sidecars() {
    let mut w = world();
    plant(&mut w.fs, "STUCK", "count", -HOUR_MS, true);
    sidecars(&mut w.fs, "STUCK", &["1.json"]);
    w.fs.inject(
        Op::RemoveFile,
        // Retention removes it under its quarantine name, which only it knows.
        Paths::Under(DIR),
        Fault::Refuse(FsErrorKind::Other, "busy".into()),
        0,
        None,
    )
    .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![file("STUCK")],
            // Round 13, finding 2: each part where it is, the sidecars back at the stem.
            left: vec![
                format!("{DIR}/{}", file("STUCK")),
                format!("{DIR}/{}", rid("STUCK")),
            ],
            spared: vec![],
            conflicted: vec![],
            // Round 10, finding 5: a host error stops the pass.
            stopped: Some(Stop {
                at: StopAt::Deletion,
                kind: FsErrorKind::Other,
            }),
            stranded: vec![],
        }
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}/1.json", rid("STUCK"))));
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("STUCK"))),
        "under its own name again"
    );
}

// Secure path: a name that is a link is not a receipt, and what it points to is not read or
// deleted.
#[test]
fn a_receipt_name_that_is_a_link_is_neither_counted_nor_followed() {
    let mut w = world();
    w.fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    w.fs.set_time(at(-2 * DAY_MS));
    w.fs.create_new(
        "/elsewhere/victim.jsonl",
        with_end(&(head_line("count"))).as_bytes(),
        Access::Default,
    )
    .unwrap();
    w.fs.symlink(
        &format!("{DIR}/{}", file("LINK")),
        "/elsewhere/victim.jsonl",
    )
    .unwrap();
    w.fs.set_time(at(0));
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(exists(&w.fs, "/elsewhere/victim.jsonl"));
    assert!(names(&w.fs).contains(&file("LINK")));
}

// Secure path: a link where a sidecar directory would be is removed, not followed.
#[test]
fn a_sidecar_name_that_is_a_link_spares_the_bundle_and_its_target() {
    // Round 5, finding 1(b): only a directory at the stem is a sidecar directory.
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -HOUR_MS, true);
    w.fs.create_dir_all("/precious", Access::Default).unwrap();
    w.fs.create_new("/precious/keep.txt", b"keep", Access::Default)
        .unwrap();
    w.fs.symlink(&format!("{DIR}/{}", rid("OLD")), "/precious")
        .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![file("OLD")],
            conflicted: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
    assert!(names(&w.fs).is_superset(&set(&[&rid("OLD"), &file("OLD")])));
    assert!(exists(&w.fs, "/precious/keep.txt"));
}

// Declaration: a deletion is a bookkeeping effect the head declares (spec §4.3).
#[test]
fn retention_deletes_nothing_the_run_did_not_declare() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -HOUR_MS, true);
    let mut run = start(
        &mut w,
        Start {
            delete: None,
            ..tool("count", 1)
        },
    );
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::NotPerformed(NotRetained::Undeclared)
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("OLD"))));
    assert_eq!(step_of(&retained)["decision"], "retention: not performed");
}

// Declaration: a scope covers the directory by whole components, so a sibling that shares a
// prefix covers nothing.
#[test]
fn a_delete_scope_that_only_shares_a_prefix_does_not_cover_the_receipt_directory() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -HOUR_MS, true);
    let mut run = start(
        &mut w,
        Start {
            delete: Some("/work/.parley-vous/rec/"),
            ..tool("count", 1)
        },
    );
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::NotPerformed(NotRetained::Undeclared)
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("OLD"))));
}

// Declaration: a scope above the receipt directory covers it.
#[test]
fn a_delete_scope_above_the_receipt_directory_covers_it() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -HOUR_MS, true);
    let mut run = start(
        &mut w,
        Start {
            delete: Some("/work/.parley-vous/"),
            ..tool("count", 1)
        },
    );
    retain(&mut w, &mut run, 1);
    assert!(!exists(&w.fs, &format!("{DIR}/{}", file("OLD"))));
}

// Only beneath a held directory: a host that cannot hold one open has no retention.
#[test]
fn a_host_that_cannot_hold_the_receipt_directory_open_deletes_nothing() {
    let mut fs = memory();
    plant(&mut fs, "OLD", "count", -HOUR_MS, true);
    let mut racing = Racing::new(fs, "", 0);
    racing.anchored = false;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::NotPerformed(NotRetained::NoHeldDirectory)
    );
    assert!(
        w.fs.inner
            .borrow()
            .metadata(&format!("{DIR}/{}", file("OLD")))
            .is_ok()
    );
}

#[test]
fn retention_after_end_is_refused_and_deletes_nothing() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -HOUR_MS, true);
    let mut run = start(&mut w, tool("count", 1));
    assert_eq!(end(&mut w, &mut run), 0);
    let refused = run.retain(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        &mut w.randomness,
        keep(1),
    );
    assert_eq!(refused, Err(Refusal::AfterEnd));
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("OLD"))));
}

// Codex round 1, finding 1: ownership is the tool identity the head publishes. The head writes
// `/tool` as declared even when a secret overlaps it, so retention compares with that, never with
// a scrubbed form that another tool's receipt could carry.
#[test]
fn a_secret_that_overlaps_the_tool_name_does_not_make_another_tools_receipts_its_own() {
    let mut w = world();
    plant(&mut w.fs, "R1", "[redacted]", -2 * HOUR_MS, true);
    plant(&mut w.fs, "R2", "[redacted]", -HOUR_MS, true);
    let mut run = start(
        &mut w,
        Start {
            secrets: &["count"],
            ..tool("count", 1)
        },
    );
    let head: Value = serde_json::from_str(
        String::from_utf8(w.fs.read(&run.started().place.path).unwrap())
            .unwrap()
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        head["tool"], "count",
        "the head publishes the tool as declared"
    );
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(names(&w.fs).is_superset(&set(&[&file("R1"), &file("R2")])));
}

/// Two old completed receipts of this tool, past a count of 1 even without the run's own, and a
/// run whose head append meets `fault`. Whether the older survives.
fn retention_after_a_failed_head(fault: Fault) -> (Retained, bool) {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * HOUR_MS, true);
    plant(&mut w.fs, "NEWER", "count", -HOUR_MS, true);
    w.fs.inject(Op::Append, Paths::Under(DIR), fault, 0, Some(1))
        .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    (retained, exists(&w.fs, &format!("{DIR}/{}", file("OLD"))))
}

// Codex round 1, finding 2: no deletion without a head that reached the receipt whole.
#[test]
fn retention_after_a_head_append_that_failed_deletes_nothing() {
    let (retained, survives) =
        retention_after_a_failed_head(Fault::Refuse(FsErrorKind::Other, "disk".into()));
    assert!(survives, "{:?}", retained.outcome);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::NotPerformed(NotRetained::HeadNotInReceipt)
    );
}

// Codex round 1, finding 2: a head cut short is not a declaration either.
#[test]
fn retention_after_a_short_head_append_deletes_nothing() {
    let (retained, survives) = retention_after_a_failed_head(Fault::ShortWrite { written: 10 });
    assert!(survives, "{:?}", retained.outcome);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::NotPerformed(NotRetained::HeadNotInReceipt)
    );
}

/// This tool's completed receipt, two days old, replaced at the `nth` look (2: the decision, 3:
/// just before the deletion) by another tool's completed receipt of the same length and time,
/// beside a newer completed receipt of this tool; the count leaves room to delete one.
fn retention_with_a_swapped_owner(nth: u32) -> (Retained, bool) {
    let mut fs = memory();
    plant(&mut fs, "SWAP", "count", -2 * DAY_MS, true);
    plant(&mut fs, "NEXT", "count", -DAY_MS, true);
    let mut racing = Racing::new(fs, &file("SWAP"), nth);
    let theirs = with_end(&planted("SWAP", "other"));
    assert_eq!(theirs.len(), with_end(&planted("SWAP", "count")).len());
    racing.replace = Some(theirs.into_bytes());
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 2);
    let survives =
        w.fs.inner
            .borrow()
            .metadata(&format!("{DIR}/{}", file("SWAP")))
            .is_ok();
    (retained, survives)
}

// Codex round 1, finding 3: ownership is checked again at the decision.
#[test]
fn another_tools_receipt_swapped_in_before_the_decision_is_not_deleted() {
    let (retained, survives) = retention_with_a_swapped_owner(2);
    assert!(survives, "{:?}", retained.outcome);
    // Round 10, finding 1: it is no longer this tool's, so it no longer counts and the excess
    // shrinks to nothing: this tool's next receipt is kept.
    assert_eq!(
        retained.outcome,
        RetentionOutcome::NoneConfirmed {
            counted: 3,
            in_flight: 0,
            unconfirmed: 1,
        }
    );
}

// Codex round 1, finding 3: and again just before the deletion, where the length and time alone
// cannot tell the two files apart.
#[test]
fn another_tools_receipt_swapped_in_before_the_deletion_is_not_deleted() {
    let (retained, survives) = retention_with_a_swapped_owner(3);
    assert!(survives, "{:?}", retained.outcome);
    // Round 10, finding 1: the swapped one is no longer this tool's, so it no longer counts and
    // the excess shrinks to nothing: this tool's next receipt is kept.
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 3,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
}

// Codex round 1, finding 4: a last line longer than the tail window is not read as `end` from
// its suffix, so a fresh incomplete receipt whose malformed last line ends in an `end`-shaped
// object is still in flight.
#[test]
fn an_end_shaped_suffix_of_a_long_last_line_does_not_complete_a_receipt() {
    let mut w = world();
    let mut end_object = String::from(
        r#"{"event":"end","t":3,"seq":3,"run":"R","status":0,"receipt":"/r","redacted":false,"pad":""#,
    );
    let tail = r#"","_schema":{"id":"parley-vous.end","version":"1.0.0"}}"#;
    while end_object.len() + tail.len() < 8191 {
        end_object.push('x');
    }
    end_object.push_str(tail);
    assert_eq!(
        end_object.len() + 1,
        8192,
        "the window holds exactly the object and its newline"
    );
    let text = head_line("count") + r#"{"event":"receipt.step","junk":"# + &end_object + "\n";
    plant_bytes(&mut w.fs, &file("LONG"), text.as_bytes(), -HOUR_MS);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("LONG"))),
        "{:?}",
        retained.outcome
    );
    assert_eq!(retained.outcome, RetentionOutcome::InFlight { counted: 2 });
}

/// This tool's completed receipt, two days old, replaced by another tool's completed receipt of
/// the same length and time at the last moment: after retention's final look and owner read,
/// just before it moves or removes the file. With `take_name`, a new file takes the name once
/// retention has moved the file aside.
fn retention_with_a_last_moment_swap(take_name: bool) -> (Retained, MemoryFilesystem) {
    let mut fs = memory();
    plant(&mut fs, "SWAP", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "SWAP", &["1.json"]);
    let mut racing = Racing::new(fs, &file("SWAP"), 0);
    racing.before_removal = Some(with_end(&(planted("SWAP", "other"))).into_bytes());
    racing.take_name = take_name;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    (retained, w.fs.inner.into_inner())
}

/// Every file beneath the receipt directory whose content begins with another tool's head.
fn theirs(fs: &MemoryFilesystem) -> Vec<String> {
    names(fs)
        .into_iter()
        .filter(|n| {
            fs.read(&format!("{DIR}/{n}"))
                .is_ok_and(|b| b.starts_with(planted("SWAP", "other").as_bytes()))
        })
        .collect()
}

// Codex round 2: the file deleted is the file whose owner was checked. Another tool's receipt
// put at the name after the final owner read is not deleted: it is moved back, and its name is
// its own again.
#[test]
fn another_tools_receipt_swapped_in_after_the_final_owner_read_is_not_deleted() {
    let (retained, fs) = retention_with_a_last_moment_swap(false);
    assert_eq!(theirs(&fs), [file("SWAP")], "{:?}", retained.outcome);
    // Round 9, finding 1: the original sidecars do not follow it back to the stem, since the
    // receipt given back is another tool's: they stay aside, reported.
    assert!(
        !exists(&fs, &format!("{DIR}/{}", rid("SWAP"))),
        "{:?}",
        retained.outcome
    );
    let aside = quarantined(&fs);
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert!(exists(&fs, &format!("{DIR}/{}/1.json", aside[0])));
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
            stranded: vec![Stranded {
                receipt: rid("SWAP"),
                quarantined_as: aside[0].clone(),
                cause: StrandCause::OwnershipUnconfirmed,
            }],
        }
    );
}

// Round 9, finding 1: the same where the receipt's own rename fails after it was replaced: the
// receipt never moved, and the sidecars do not go back behind another tool's receipt.
#[test]
fn sidecars_do_not_go_back_behind_a_replaced_receipt_that_could_not_be_moved() {
    let mut fs = memory();
    plant(&mut fs, "SWAP", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "SWAP", &["1.json"]);
    let mut racing = Racing::new(fs, &file("SWAP"), 0);
    racing.before_removal = Some(with_end(&(planted("SWAP", "other"))).into_bytes());
    racing.refuse_receipt_rename = true;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let fs = w.fs.inner.into_inner();
    assert_eq!(theirs(&fs), [file("SWAP")], "{:?}", retained.outcome);
    assert!(
        !exists(&fs, &format!("{DIR}/{}", rid("SWAP"))),
        "{:?}",
        retained.outcome
    );
    assert_eq!(quarantined(&fs).len(), 1);
}

// Codex round 2: when the name was taken meanwhile, the file is left under its quarantine name,
// never deleted, and the step and the outcome name both.
#[test]
fn a_file_whose_name_was_taken_meanwhile_is_left_under_its_quarantine_name_and_reported() {
    let (retained, fs) = retention_with_a_last_moment_swap(true);
    let kept = theirs(&fs);
    assert_eq!(kept.len(), 1, "{:?}", retained.outcome);
    let held_aside = kept[0].clone();
    assert_ne!(held_aside, file("SWAP"));
    assert!(
        held_aside.strip_suffix(".jsonl").is_none(),
        "a quarantine name is never a receipt's"
    );
    assert_eq!(
        fs.read(&format!("{DIR}/{}", file("SWAP"))).unwrap(),
        b"newcomer\n"
    );
    // Its sidecars were moved aside with it, and stay aside with it: the stem may be the
    // newcomer's.
    let sidecars_aside = quarantined(&fs)
        .into_iter()
        .find(|n| n.ends_with(&format!("-{}-{}.sidecars", rid("SWAP"), owner("SWAP"))))
        .expect("the sidecars are aside");
    assert!(
        exists(&fs, &format!("{DIR}/{sidecars_aside}/1.json")),
        "no sidecar goes"
    );
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
            stranded: vec![
                Stranded {
                    receipt: file("SWAP"),
                    quarantined_as: held_aside.clone(),
                    cause: StrandCause::NameTaken,
                },
                Stranded {
                    receipt: rid("SWAP"),
                    quarantined_as: sidecars_aside.clone(),
                    cause: StrandCause::OwnershipUnconfirmed,
                },
            ],
        }
    );
    assert_eq!(
        step_of(&retained)["detail"]["stranded"],
        json!([
            {"receipt": file("SWAP"), "quarantined_as": held_aside, "cause": "name_taken"},
            {"receipt": rid("SWAP"), "quarantined_as": sidecars_aside, "cause": "ownership_unconfirmed"}
        ])
    );
}

// Codex round 2: a deletion goes through a quarantine name and leaves nothing behind there.
#[test]
fn a_deleted_bundle_leaves_no_quarantine_name_behind() {
    let mut w = world();
    plant(&mut w.fs, "GONE", "count", -2 * DAY_MS, true);
    sidecars(&mut w.fs, "GONE", &["1.json"]);
    let mut run = start(&mut w, tool("count", 1));
    retain(&mut w, &mut run, 1);
    assert_eq!(names(&w.fs), set(&[&own(&run)]));
}

// Codex round 2: a host with no atomic rename beneath a handle deletes nothing.
#[test]
fn a_host_that_cannot_rename_beneath_the_handle_deletes_nothing() {
    let mut fs = memory();
    plant(&mut fs, "OLD", "count", -2 * DAY_MS, true);
    let mut racing = Racing::new(fs, "", 0);
    racing.refuse_rename = true;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        w.fs.inner
            .borrow()
            .metadata(&format!("{DIR}/{}", file("OLD")))
            .is_ok(),
        "{:?}",
        retained.outcome
    );
}

/// The entries beneath the receipt directory under a quarantine name.
fn quarantined(fs: &MemoryFilesystem) -> Vec<String> {
    names(fs)
        .into_iter()
        .filter(|n| n.starts_with(".retention-"))
        .collect()
}

/// A pass that dies after moving this tool's old completed receipt `SWAP` (with a sidecar) aside
/// and before checking it.
fn crashed_pass() -> World<Racing> {
    let mut fs = memory();
    plant(&mut fs, "SWAP", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "SWAP", &["1.json"]);
    let mut racing = Racing::new(fs, &file("SWAP"), 0);
    racing.crash_at_check = true;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        retain(&mut w, &mut run, 1);
    }));
    assert!(died.is_err(), "the pass dies at the check");
    w.fs.crash_at_check = false;
    assert_ne!(quarantined(&w.fs.inner.borrow()), Vec::<String>::new());
    // The dead pass's lock stays until a person removes it (the contract's clause A).
    w.fs.inner.get_mut().remove_file(LOCK).unwrap();
    w
}

// Codex round 3, finding 1: a pass interrupted after it moved a receipt aside leaves it under a
// name the next pass recovers it from, before it scans; nothing left under a quarantine name is
// ever deleted.
#[test]
fn a_later_pass_restores_what_an_interrupted_pass_left_under_a_quarantine_name() {
    let mut w = crashed_pass();
    w.clock.set_wall(UnixMillis::new(NOW_MS + 1000));
    let mut run = start(&mut w, tool("count", 2));
    let retained = retain(&mut w, &mut run, 10);
    let fs = w.fs.inner.into_inner();
    assert_eq!(
        fs.read(&format!("{DIR}/{}", file("SWAP"))).unwrap(),
        with_end(&(planted("SWAP", "count"))).into_bytes(),
        "{:?}",
        retained.recovery
    );
    assert!(
        exists(&fs, &format!("{DIR}/{}/1.json", rid("SWAP"))),
        "its sidecars too"
    );
    assert_eq!(quarantined(&fs), Vec::<String>::new());
    assert_eq!(retained.recovery.restored, vec![rid("SWAP"), file("SWAP")]);
    assert_eq!(
        step_of_recovery(&retained)["detail"]["restored"],
        json!([rid("SWAP"), file("SWAP")])
    );
}

// Codex round 3, finding 1: a leftover whose name was taken meanwhile is left and reported.
#[test]
fn a_leftover_whose_name_was_taken_is_left_under_its_quarantine_name_and_reported() {
    let mut w = crashed_pass();
    w.fs.inner
        .get_mut()
        .create_new(
            &format!("{DIR}/{}", file("SWAP")),
            b"newcomer\n",
            Access::Default,
        )
        .unwrap();
    let mut run = start(&mut w, tool("count", 2));
    let retained = retain(&mut w, &mut run, 10);
    let fs = w.fs.inner.into_inner();
    let stranded: Vec<String> = retained
        .recovery
        .stranded
        .iter()
        .map(|s| s.receipt.clone())
        .collect();
    // The receipt's name is taken, so its sidecars stay aside with it.
    assert_eq!(
        stranded,
        [file("SWAP"), rid("SWAP")],
        "{:?}",
        retained.recovery
    );
    let left = &retained.recovery.stranded[0].quarantined_as;
    assert_eq!(
        fs.read(&format!("{DIR}/{left}")).unwrap(),
        with_end(&(planted("SWAP", "count"))).into_bytes()
    );
    assert_eq!(
        fs.read(&format!("{DIR}/{}", file("SWAP"))).unwrap(),
        b"newcomer\n"
    );
}

fn step_of_recovery(retained: &Retained) -> Value {
    let line = retained
        .recovery_step
        .as_ref()
        .expect("the recovery is recorded")
        .as_ref()
        .unwrap();
    serde_json::from_str(line.line.text()).unwrap()
}

// Codex round 3, finding 2: a valid receipt's sidecars are moved aside with it, so a new receipt
// that takes the name, with a sidecar directory of its own, keeps both.
#[test]
fn a_receipt_that_takes_the_name_during_the_check_keeps_its_own_sidecars() {
    let mut fs = memory();
    plant(&mut fs, "SWAP", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "SWAP", &["1.json"]);
    let mut racing = Racing::new(fs, &file("SWAP"), 0);
    racing.newcomer_at_check = true;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let fs = w.fs.inner.into_inner();
    assert_eq!(
        fs.read(&format!("{DIR}/{}/9.json", rid("SWAP"))).unwrap(),
        b"mine",
        "{:?}",
        retained.outcome
    );
    assert!(exists(&fs, &format!("{DIR}/{}", file("SWAP"))));
    // Round 14, finding 4: something at the stem at the final check means the run may be
    // alive, so nothing is deleted. The old bundle cannot take its names back from the newcomer,
    // so it stays aside, stranded, evidence for an operator.
    assert!(!exists(&fs, &format!("{DIR}/{}/1.json", rid("SWAP"))));
    let aside = quarantined(&fs);
    assert_eq!(aside.len(), 2, "{aside:?}");
    let RetentionOutcome::Deleted {
        receipts, stranded, ..
    } = &retained.outcome
    else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &Vec::<String>::new());
    let causes: Vec<StrandCause> = stranded.iter().map(|entry| entry.cause).collect();
    assert_eq!(
        causes,
        [StrandCause::NameTaken, StrandCause::OwnershipUnconfirmed]
    );
}

// Codex round 3, finding 2: when the sidecar directory cannot be moved aside, the receipt goes
// back under its name and nothing is deleted.
#[test]
fn a_sidecar_directory_that_cannot_be_moved_aside_puts_everything_back() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    sidecars(&mut w.fs, "OLD", &["1.json"]);
    // The sidecar directory moves first; its rename fails at once, so nothing moved.
    w.fs.inject(
        Op::Rename,
        Paths::Under(DIR),
        Fault::Refuse(FsErrorKind::Other, "busy".into()),
        0,
        Some(1),
    )
    .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("OLD"))),
        "{:?}",
        retained.outcome
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}/1.json", rid("OLD"))));
    assert_eq!(quarantined(&w.fs), Vec::<String>::new());
}

// Contract clause B: the sidecar directory moves aside before the receipt, so the receipt's
// name is never free while the old sidecars still sit at the stem. A new receipt that takes the
// name the moment it is free keeps its own sidecars.
#[test]
fn a_newcomer_that_takes_the_name_between_the_quarantine_renames_keeps_its_sidecars() {
    let mut fs = memory();
    plant(&mut fs, "SWAP", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "SWAP", &["1.json"]);
    let mut racing = Racing::new(fs, &file("SWAP"), 0);
    racing.newcomer_between_renames = true;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let fs = w.fs.inner.into_inner();
    assert_eq!(
        fs.read(&format!("{DIR}/{}/9.json", rid("SWAP"))).unwrap(),
        b"mine",
        "{:?}",
        retained.outcome
    );
    assert!(
        !exists(&fs, &format!("{DIR}/{}/1.json", rid("SWAP"))),
        "the old sidecar went"
    );
}

// Contract clause B: when the receipt cannot be moved aside, its sidecars go back.
#[test]
fn a_receipt_that_cannot_be_moved_aside_gets_its_sidecars_back() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    sidecars(&mut w.fs, "OLD", &["1.json"]);
    // The sidecar rename's source and target pass; the receipt's source fails, once.
    w.fs.inject(
        Op::Rename,
        Paths::Under(DIR),
        Fault::Refuse(FsErrorKind::Other, "busy".into()),
        2,
        Some(1),
    )
    .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("OLD"))),
        "{:?}",
        retained.outcome
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}/1.json", rid("OLD"))));
    assert_eq!(quarantined(&w.fs), Vec::<String>::new());
}

// Contract clause A: a pass that finds the lock held does nothing, says so, and leaves the lock.
#[test]
fn a_pass_that_finds_the_lock_held_does_nothing_and_leaves_the_lock() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    w.fs.create_new(LOCK, b"another pass\n", Access::OwnerOnly)
        .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::NotPerformed(NotRetained::Locked)
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("OLD"))));
    assert_eq!(w.fs.read(LOCK).unwrap(), b"another pass\n");
    let because = step_of(&retained)["because"].as_str().unwrap().to_owned();
    assert!(
        because.contains("another retention pass holds the lock")
            && because.contains("until a person removes it"),
        "{because}"
    );
}

// Contract clause A: a pass that finds the lock held recovers nothing either.
#[test]
fn a_pass_that_finds_the_lock_held_recovers_nothing() {
    let mut w = crashed_pass();
    let before = quarantined(&w.fs.inner.borrow());
    w.fs.inner
        .get_mut()
        .create_new(LOCK, b"another pass\n", Access::OwnerOnly)
        .unwrap();
    let mut run = start(&mut w, tool("count", 2));
    let retained = retain(&mut w, &mut run, 10);
    assert_eq!(retained.recovery, Recovery::default());
    assert_eq!(quarantined(&w.fs.inner.borrow()), before);
}

// Contract clause A: the pass takes the lock and lets it go when it is done.
#[test]
fn a_pass_holds_the_lock_while_it_works_and_removes_it_when_done() {
    let mut fs = memory();
    plant(&mut fs, "OLD", "count", -2 * DAY_MS, true);
    let mut racing = Racing::new(fs, &file("OLD"), 0);
    racing.crash_after_remove = Some(1);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        retain(&mut w, &mut run, 1);
    }));
    assert!(died.is_err());
    assert!(
        w.fs.inner.borrow().metadata(LOCK).is_ok(),
        "the lock is held while the pass works"
    );
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    let mut run = start(&mut w, tool("count", 1));
    retain(&mut w, &mut run, 1);
    assert!(!exists(&w.fs, LOCK), "and gone when it is done");
}

// Contract clause A: the lock goes on an error path too.
#[test]
fn a_pass_that_cannot_list_still_removes_its_lock() {
    let mut w = world();
    // The run starts first: placement lists the directory too, and one it cannot list is not
    // used for the receipt (flyingrobots/parley-vous#362).
    let mut run = start(&mut w, tool("count", 1));
    w.fs.inject(
        Op::ListDir,
        Paths::Exactly(DIR),
        Fault::Refuse(FsErrorKind::Other, "eio".into()),
        0,
        None,
    )
    .unwrap();
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        // Round 11: a listing that fails is a host error, which stops the pass at recovery.
        RetentionOutcome::Stopped(Stop {
            at: StopAt::Recovery,
            kind: FsErrorKind::Other,
        })
    );
    assert!(!exists(&w.fs, LOCK));
}

// Contract clause A: a lock the pass cannot remove is reported, and disables retention.
#[test]
fn a_lock_that_cannot_be_removed_is_reported() {
    let mut w = world();
    w.fs.inject(
        Op::RemoveFile,
        Paths::Exactly(LOCK),
        Fault::Refuse(FsErrorKind::Other, "eio".into()),
        0,
        None,
    )
    .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(retained.lock_left, Some(String::from(LOCK)));
}

/// Where a pass dies.
#[derive(Clone, Copy, Debug)]
enum Crash {
    /// After the `n`th rename of the deleting pass.
    Rename(u32),
    /// After the `n`th removal of the deleting pass.
    Remove(u32),
}

/// This tool's old completed `SWAP` and another tool's old completed `THEIRS`, each with a
/// sidecar. A pass dies at `crash`; a person removes its stale lock; a later pass, with a count
/// that deletes nothing, recovers. Returns the later pass and the filesystem after it.
fn crash_and_recover(crash: Crash) -> (Retained, MemoryFilesystem) {
    let mut fs = memory();
    plant(&mut fs, "SWAP", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "SWAP", &["1.json"]);
    plant(&mut fs, "THEIRS", "other", -3 * DAY_MS, true);
    sidecars(&mut fs, "THEIRS", &["1.json"]);
    let mut racing = Racing::new(fs, &file("SWAP"), 0);
    match crash {
        Crash::Rename(n) => racing.crash_after_rename = Some(n),
        Crash::Remove(n) => racing.crash_after_remove = Some(n),
    }
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        retain(&mut w, &mut run, 1);
    }));
    assert!(died.is_err(), "the pass dies at {crash:?}");
    w.fs.crash_after_rename = None;
    w.fs.crash_after_remove = None;
    let mut later = start(&mut w, tool("count", 2));
    let locked = retain(&mut w, &mut later, 10);
    assert_eq!(
        locked.outcome,
        RetentionOutcome::NotPerformed(NotRetained::Locked),
        "a dead pass's lock disables retention"
    );
    w.fs.inner.get_mut().remove_file(LOCK).unwrap();
    let mut last = start(&mut w, tool("count", 3));
    let retained = retain(&mut w, &mut last, 10);
    let fs = w.fs.inner.into_inner();
    assert!(
        exists(&fs, &format!("{DIR}/{}", file("THEIRS"))),
        "{crash:?}"
    );
    assert!(
        exists(&fs, &format!("{DIR}/{}/1.json", rid("THEIRS"))),
        "{crash:?}"
    );
    (retained, fs)
}

// Contract: a crash after the sidecars moved aside, before the receipt: nothing is lost. Round 14,
// finding 2: the receipt was never quarantined with them, so whose they are cannot be proven:
// they stay aside, stranded for an operator, and the receipt is untouched.
#[test]
fn a_crash_after_the_sidecars_moved_aside_loses_nothing() {
    let (retained, fs) = crash_and_recover(Crash::Rename(1));
    assert!(
        exists(&fs, &format!("{DIR}/{}", file("SWAP"))),
        "{:?}",
        retained.recovery
    );
    let aside = quarantined(&fs);
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert!(exists(&fs, &format!("{DIR}/{}/1.json", aside[0])));
    assert_eq!(
        retained.recovery.stranded,
        vec![Stranded {
            receipt: rid("SWAP"),
            quarantined_as: aside[0].clone(),
            cause: StrandCause::ReceiptNotQuarantined,
        }]
    );
}

// Contract: a crash after the receipt moved aside too: both are whole again.
#[test]
fn a_crash_after_the_receipt_moved_aside_loses_nothing() {
    let (retained, fs) = crash_and_recover(Crash::Rename(2));
    assert!(
        exists(&fs, &format!("{DIR}/{}", file("SWAP"))),
        "{:?}",
        retained.recovery
    );
    assert!(exists(&fs, &format!("{DIR}/{}/1.json", rid("SWAP"))));
    assert_eq!(quarantined(&fs), Vec::<String>::new());
}

// Contract: a crash after the receipt was deleted, before its sidecars: the sidecars are kept,
// stranded, never deleted by recovery.
#[test]
fn a_crash_after_the_receipt_was_deleted_keeps_its_sidecars_stranded() {
    let (retained, fs) = crash_and_recover(Crash::Remove(1));
    assert!(!exists(&fs, &format!("{DIR}/{}", file("SWAP"))));
    let aside = quarantined(&fs);
    assert_eq!(aside.len(), 1, "{:?}", retained.recovery);
    assert!(exists(&fs, &format!("{DIR}/{}/1.json", aside[0])));
    assert_eq!(
        retained.recovery.stranded,
        vec![Stranded {
            receipt: rid("SWAP"),
            quarantined_as: aside[0].clone(),
            cause: StrandCause::ReceiptNotQuarantined,
        }]
    );
}

// Contract clause C: a crash during recovery, after the receipt went back and before its
// sidecars: nothing is lost. Round 14, finding 2: the sidecars are then alone under their token,
// so a later pass leaves them stranded for an operator, never restoring them on a digest alone.
#[test]
fn a_crash_during_recovery_loses_nothing() {
    let mut fs = memory();
    plant(&mut fs, "SWAP", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "SWAP", &["1.json"]);
    let mut racing = Racing::new(fs, &file("SWAP"), 0);
    racing.crash_after_rename = Some(2);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        retain(&mut w, &mut run, 1);
    }));
    assert!(died.is_err());
    w.fs.inner.get_mut().remove_file(LOCK).unwrap();
    // The recovering pass dies after its first rename: the receipt is back, the sidecars not.
    w.fs.renames.set(0);
    w.fs.crash_after_rename = Some(1);
    let mut second = start(&mut w, tool("count", 2));
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        retain(&mut w, &mut second, 10);
    }));
    assert!(died.is_err());
    assert!(
        w.fs.inner
            .borrow()
            .metadata(&format!("{DIR}/{}", file("SWAP")))
            .is_ok()
    );
    w.fs.crash_after_rename = None;
    w.fs.inner.get_mut().remove_file(LOCK).unwrap();
    let mut third = start(&mut w, tool("count", 3));
    let retained = retain(&mut w, &mut third, 10);
    let fs = w.fs.inner.into_inner();
    assert!(
        exists(&fs, &format!("{DIR}/{}", file("SWAP"))),
        "{:?}",
        retained.recovery
    );
    let aside = quarantined(&fs);
    assert_eq!(aside.len(), 1, "{aside:?} {:?}", retained.recovery);
    assert!(exists(&fs, &format!("{DIR}/{}/1.json", aside[0])));
    assert_eq!(
        retained.recovery.stranded,
        vec![Stranded {
            receipt: rid("SWAP"),
            quarantined_as: aside[0].clone(),
            cause: StrandCause::ReceiptNotQuarantined,
        }]
    );
}

/// Every entry beneath the receipt directory, with a file's bytes, except the receipts of `skip`.
fn tree(fs: &MemoryFilesystem, skip: &[&str]) -> Vec<(String, Option<Vec<u8>>)> {
    let mut out = Vec::new();
    let mut todo = vec![String::from(DIR)];
    while let Some(dir) = todo.pop() {
        let mut entries = fs.list_dir(&dir).unwrap();
        entries.sort();
        for name in entries {
            let path = format!("{dir}/{name}");
            if skip.iter().any(|s| path.contains(s)) {
                continue;
            }
            if let Ok(bytes) = fs.read(&path) {
                out.push((path, Some(bytes)));
            } else {
                // A directory is walked; anything else unreadable (a dangling link) is listed.
                if fs.list_dir(&path).is_ok() {
                    todo.push(path.clone());
                }
                out.push((path, None));
            }
        }
    }
    out.sort();
    out
}

// Contract clause D: a dry run takes no lock, recovers nothing and deletes nothing: it leaves
// the tree byte for byte as it was, apart from its own receipt, and says what it would do.
#[test]
fn a_dry_run_leaves_the_tree_byte_identical_and_says_what_it_would_do() {
    let mut w = crashed_pass();
    w.fs.inner.get_mut().set_time(at(0));
    plant(w.fs.inner.get_mut(), "OLDER", "count", -3 * DAY_MS, true);
    let mut run = start(
        &mut w,
        Start {
            dry_run: true,
            ..tool("count", 5)
        },
    );
    let own_stem = own(&run).strip_suffix(".jsonl").unwrap().to_owned();
    let before = tree(&w.fs.inner.borrow(), &[&own_stem]);
    let retained = retain(&mut w, &mut run, 1);
    let after = tree(&w.fs.inner.borrow(), &[&own_stem]);
    assert_eq!(
        before, after,
        "{:?} {:?}",
        retained.recovery, retained.outcome
    );
    assert_eq!(
        retained.outcome,
        // The interrupted pass's run, OLDER, the dry run's own, and SWAP, which recovery would
        // give back (round 5, finding 4): the two completed ones go, oldest first.
        RetentionOutcome::WouldDelete {
            counted: 4,
            receipts: vec![file("OLDER"), file("SWAP")],

            routes: vec![EligibleBy::Completed, EligibleBy::Completed],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
        }
    );
    assert_eq!(retained.recovery.restored, vec![rid("SWAP"), file("SWAP")]);
    let decision = step_of_recovery(&retained)["decision"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        decision.starts_with("retention: would restore"),
        "{decision}"
    );
}

// Round 5, finding 1(a): only a receipt named by a run id is a candidate. A file named
// `<run>.jsonl.jsonl` is not, so another tool's receipt `<run>.jsonl` is never taken for its
// sidecar directory.
#[test]
fn a_name_that_is_not_a_run_id_is_never_a_candidate() {
    let mut w = world();
    let odd = format!("{}.jsonl", file("ODD"));
    plant_bytes(
        &mut w.fs,
        &odd,
        with_end(&(head_line("count"))).as_bytes(),
        -2 * DAY_MS,
    );
    plant(&mut w.fs, "ODD", "other", -2 * DAY_MS, true);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert_eq!(
        w.fs.read(&format!("{DIR}/{}", file("ODD"))).unwrap(),
        with_end(&(planted("ODD", "other"))).into_bytes()
    );
    assert!(exists(&w.fs, &format!("{DIR}/{odd}")));
}

// Round 5, finding 1(c): the lock and quarantine names are never candidates, so a receipt-like
// file named after the lock never moves it.
#[test]
fn a_file_named_after_the_lock_is_never_a_candidate() {
    let mut w = world();
    plant_bytes(
        &mut w.fs,
        ".retention.lock.jsonl",
        with_end(&(head_line("count"))).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(exists(&w.fs, &format!("{DIR}/.retention.lock.jsonl")));
}

// Round 5, finding 1(b): a regular file at the stem is not a sidecar directory: the bundle is
// spared and reported, and neither name is touched.
#[test]
fn a_file_at_the_sidecar_name_spares_the_bundle() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    plant_bytes(&mut w.fs, &rid("OLD"), b"not a directory", -2 * DAY_MS);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![file("OLD")],
            conflicted: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
    assert_eq!(
        w.fs.read(&format!("{DIR}/{}", rid("OLD"))).unwrap(),
        b"not a directory"
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("OLD"))));
    assert_eq!(step_of(&retained)["detail"]["spared"], json!([file("OLD")]));
}

// Round 5, finding 2: a run whose bootstrap line announced a dry run deletes nothing, whatever
// its head says.
#[test]
fn a_dry_run_the_bootstrap_announced_deletes_nothing_whatever_the_head_says() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: true,
        secrets: SecretSet::new([]),
        early_failure: None,
    };
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(1),
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    let began = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &cfg)
        .unwrap();
    let mut run = Run::new(began);
    let argv = vec![String::from("count")];
    let declared = DeclaredSecrets::classify([]);
    let supplied = collect_secret_values(&argv, &declared, &w.env).unwrap();
    let head = build_head(
        &HeadInput {
            tool: "count",
            version: "0.1.0",
            inv: None,
            session: None,
            argv: &argv,
            resolved: &Map::new(),
            inputs: &[],
            effects: effects(Some("/work/.parley-vous/receipts/")),
            dry_run: false,
        },
        &declared,
        &supplied,
    )
    .unwrap();
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("OLD"))),
        "{:?}",
        retained.outcome
    );
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WouldDelete {
            counted: 2,
            receipts: vec![file("OLD")],

            routes: vec![EligibleBy::Completed],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
        }
    );
}

// Round 5, finding 3: a pass whose recovery cannot list the directory stops there: no scan, no
// deletion, and its lock is released.
#[test]
fn a_pass_whose_recovery_cannot_list_deletes_nothing() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    let mut run = start(&mut w, tool("count", 1));
    w.fs.inject(
        Op::ListDir,
        Paths::Exactly(DIR),
        Fault::Refuse(FsErrorKind::Other, "eio".into()),
        0,
        Some(1),
    )
    .unwrap();
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        // Round 11: a listing that fails is a host error, which stops the pass at recovery.
        RetentionOutcome::Stopped(Stop {
            at: StopAt::Recovery,
            kind: FsErrorKind::Other,
        })
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("OLD"))));
    assert!(!exists(&w.fs, LOCK));
}

/// The starting state of the preview tests: an interrupted pass left `SWAP` aside, and `OLDER`
/// is older still; with `locked`, another pass holds the lock.
fn preview_world(locked: bool) -> World<Racing> {
    let mut w = crashed_pass();
    w.fs.inner.get_mut().set_time(at(0));
    plant(w.fs.inner.get_mut(), "OLDER", "count", -3 * DAY_MS, true);
    if locked {
        w.fs.inner
            .get_mut()
            .create_new(LOCK, b"another pass\n", Access::OwnerOnly)
            .unwrap();
    }
    w
}

/// The decision of a pass with a count of 1 from `preview_world(locked)`, as `(counted,
/// receipts)`, or the reason it did nothing; and what it gave or would give back.
fn decision_from(locked: bool, dry_run: bool) -> (String, Vec<String>) {
    let mut w = preview_world(locked);
    let mut run = start(
        &mut w,
        Start {
            dry_run,
            ..tool("count", 5)
        },
    );
    let own_stem = own(&run).strip_suffix(".jsonl").unwrap().to_owned();
    let before = tree(&w.fs.inner.borrow(), &[&own_stem]);
    let retained = retain(&mut w, &mut run, 1);
    if dry_run {
        let after = tree(&w.fs.inner.borrow(), &[&own_stem]);
        assert_eq!(before, after, "a dry run changes nothing");
    }
    (summary(&retained.outcome).1, retained.recovery.restored)
}

/// An outcome as `(kind, decision)`: the decision is the same text for a dry run's
/// `WouldDelete` and a live pass's `Deleted`, so the two compare; the kind tells them apart.
fn summary(outcome: &RetentionOutcome) -> (&'static str, String) {
    match outcome {
        RetentionOutcome::WouldDelete {
            counted,
            receipts,
            spared,
            ..
        } => (
            "WouldDelete",
            format!("{counted} {receipts:?} spared {spared:?}"),
        ),
        RetentionOutcome::Deleted {
            counted,
            receipts,
            spared,
            ..
        } => (
            "Deleted",
            format!("{counted} {receipts:?} spared {spared:?}"),
        ),
        other => ("other", format!("{other:?}")),
    }
}

// Round 5, finding 4: the preview decides on the state recovery would produce.
#[test]
fn a_dry_run_previews_what_a_live_pass_does_after_recovery() {
    assert_eq!(decision_from(false, true), decision_from(false, false));
}

// Round 5, finding 4: with the lock held, the preview says the live pass would do nothing.
#[test]
fn a_dry_run_previews_a_held_lock_as_a_pass_that_does_nothing() {
    assert_eq!(decision_from(true, true), decision_from(true, false));
}

// Round 5, finding 5: oldest first holds even when a candidate changes after the scan. The
// oldest receipt was still in flight at the scan and gets its `end` before the decision: it is
// now the newest, so it is skipped, and its completed neighbour, older than it now, goes.
#[test]
fn a_candidate_that_changes_after_the_scan_is_skipped_and_order_holds() {
    let mut fs = memory();
    plant(&mut fs, "FIRST", "count", -HOUR_MS, false);
    plant(&mut fs, "SECOND", "count", -HOUR_MS / 2, true);
    let mut racing = Racing::new(fs, &file("FIRST"), 2);
    racing.append_bytes = Some(end_line(&rid("FIRST")).into_bytes());
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 2);
    let fs = w.fs.inner.into_inner();
    assert!(
        exists(&fs, &format!("{DIR}/{}", file("FIRST"))),
        "{:?}",
        retained.outcome
    );
    assert!(!exists(&fs, &format!("{DIR}/{}", file("SECOND"))));
}

// Round 5, finding 6: a step the receipt did not take says so.
#[test]
fn a_step_the_receipt_refused_is_not_reported_as_written() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    let mut run = start(&mut w, tool("count", 1));
    w.fs.inject(
        Op::Append,
        Paths::Under(DIR),
        Fault::Refuse(FsErrorKind::Other, "disk full".into()),
        0,
        None,
    )
    .unwrap();
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        !exists(&w.fs, &format!("{DIR}/{}", file("OLD"))),
        "the deletion happened"
    );
    let step = retained.step.unwrap().unwrap();
    assert!(!step.in_receipt, "the receipt refused the step");
}

// Round 5, finding 1(b): with a file at the stem the bundle is spared before anything moves:
// neither name is touched, not even to be moved back.
#[test]
fn a_file_at_the_sidecar_name_is_never_moved() {
    let mut fs = memory();
    plant(&mut fs, "OLD", "count", -2 * DAY_MS, true);
    plant_bytes(&mut fs, &rid("OLD"), b"not a directory", -2 * DAY_MS);
    let mut w = world_on(Racing::new(fs, &file("OLD"), 0));
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(w.fs.renames.get(), 0, "{:?}", retained.outcome);
}

// Round 5, finding 1(b): what moved aside must be the directory that was looked at. A file put
// at the stem between the look and the move goes back, and the bundle is spared.
#[test]
fn a_file_put_at_the_sidecar_name_after_the_look_goes_back_and_spares_the_bundle() {
    let mut fs = memory();
    plant(&mut fs, "OLD", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "OLD", &["1.json"]);
    let mut racing = Racing::new(fs, &file("OLD"), 0);
    racing.file_at_stem_before_move = true;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let fs = w.fs.inner.into_inner();
    assert_eq!(
        fs.read(&format!("{DIR}/{}", rid("OLD"))).unwrap(),
        b"not a directory",
        "{:?}",
        retained.outcome
    );
    assert!(exists(&fs, &format!("{DIR}/{}", file("OLD"))));
    assert_eq!(quarantined(&fs), Vec::<String>::new());
}

/// A quarantine entry beneath the receipt directory, holding a completed receipt of this tool.
fn plant_quarantined(fs: &mut MemoryFilesystem, name: &str) {
    plant_bytes(
        fs,
        name,
        with_end(&(planted("NOTE", "count"))).as_bytes(),
        -DAY_MS,
    );
}

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

// Round 6, finding 1: only a quarantine name the writer generates is recovered: a 32-digit
// lowercase token and a run id. Anything else is never renamed.
#[test]
fn a_quarantine_name_the_writer_cannot_generate_is_never_recovered() {
    let mut w = world();
    let unrelated = [
        format!(".retention-{TOKEN}-notes.held"),
        format!(".retention-{}-{}.held", TOKEN.to_uppercase(), rid("NOTE")),
        format!(
            ".retention-{}-{}.held",
            TOKEN.get(1..).unwrap(),
            rid("NOTE")
        ),
    ];
    for name in &unrelated {
        plant_quarantined(&mut w.fs, name);
    }
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 10);
    assert_eq!(retained.recovery, Recovery::default());
    for name in &unrelated {
        assert!(exists(&w.fs, &format!("{DIR}/{name}")), "{name}");
    }
    assert!(!exists(&w.fs, &format!("{DIR}/notes.jsonl")));
    assert!(!exists(&w.fs, &format!("{DIR}/{}", file("NOTE"))));
}

// Round 6, finding 1: and a dry run does not offer to recover one.
#[test]
fn a_dry_run_offers_no_recovery_of_a_name_the_writer_cannot_generate() {
    let mut w = world();
    plant_quarantined(&mut w.fs, &format!(".retention-{TOKEN}-notes.held"));
    let mut run = start(
        &mut w,
        Start {
            dry_run: true,
            ..tool("count", 1)
        },
    );
    let retained = retain(&mut w, &mut run, 10);
    assert_eq!(retained.recovery.restored, Vec::<String>::new());
    assert_eq!(retained.recovery.stranded, Vec::<Stranded>::new());
}

// Round 6, finding 2: sidecars aside go back only behind the receipt of their own run, by its
// head's `run`, not by a matching tool name.
#[test]
fn sidecars_aside_behind_another_runs_receipt_stay_stranded() {
    let mut w = world();
    // A receipt of this tool at the name, written by another run (its head says `R`).
    plant_bytes(
        &mut w.fs,
        &file("SWAP"),
        (head_line("count") + STEP_LINE).as_bytes(),
        -HOUR_MS,
    );
    let aside = format!(
        ".retention-{TOKEN}-{}-{}.sidecars",
        rid("SWAP"),
        owner("SWAP")
    );
    w.fs.create_dir_all(&format!("{DIR}/{aside}"), Access::OwnerOnly)
        .unwrap();
    w.fs.create_new(&format!("{DIR}/{aside}/1.json"), b"{}", Access::OwnerOnly)
        .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 10);
    assert!(
        exists(&w.fs, &format!("{DIR}/{aside}/1.json")),
        "{:?}",
        retained.recovery
    );
    assert!(!exists(&w.fs, &format!("{DIR}/{}", rid("SWAP"))));
    assert_eq!(
        retained.recovery.stranded,
        vec![Stranded {
            receipt: rid("SWAP"),
            quarantined_as: aside,
            cause: StrandCause::ReceiptNotQuarantined,
        }]
    );
}

/// The decision of a pass with a count of 1 over a completed old receipt whose sidecar name
/// holds a file (`link` false) or a link, dry or live.
fn decision_over_a_strange_stem(link: bool, dry_run: bool) -> (&'static str, String) {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    if link {
        w.fs.symlink(&format!("{DIR}/{}", rid("OLD")), "/nowhere")
            .unwrap();
    } else {
        plant_bytes(&mut w.fs, &rid("OLD"), b"a file", -2 * DAY_MS);
    }
    let mut run = start(
        &mut w,
        Start {
            dry_run,
            ..tool("count", 1)
        },
    );
    let own_stem = own(&run).strip_suffix(".jsonl").unwrap().to_owned();
    let before = tree(&w.fs, &[&own_stem]);
    let outcome = retain(&mut w, &mut run, 1).outcome;
    if dry_run {
        assert_eq!(
            before,
            tree(&w.fs, &[&own_stem]),
            "a dry run changes nothing"
        );
    }
    summary(&outcome)
}

// Round 6, finding 3: the preview spares what a live pass spares: a file at the stem.
#[test]
fn a_dry_run_spares_a_bundle_with_a_file_at_its_sidecar_name_as_a_live_pass_does() {
    assert_eq!(
        decision_over_a_strange_stem(false, true).1,
        decision_over_a_strange_stem(false, false).1
    );
}

// Round 6, finding 3: and a link at the stem.
#[test]
fn a_dry_run_spares_a_bundle_with_a_link_at_its_sidecar_name_as_a_live_pass_does() {
    assert_eq!(
        decision_over_a_strange_stem(true, true).1,
        decision_over_a_strange_stem(true, false).1
    );
}

// Round 6, finding 4: `in_receipt` is the step's own append. Here it lands, and the `redaction`
// event that follows it (the step holds a declared secret) is refused.
#[test]
fn a_step_that_landed_is_in_the_receipt_though_its_redaction_failed() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    let mut run = start(
        &mut w,
        Start {
            secrets: &["retention"],
            ..tool("count", 1)
        },
    );
    w.fs.inject(
        Op::Append,
        Paths::Under(DIR),
        Fault::Refuse(FsErrorKind::Other, "disk full".into()),
        1,
        Some(1),
    )
    .unwrap();
    let retained = retain(&mut w, &mut run, 1);
    let step = retained.step.unwrap().unwrap();
    assert!(
        step.line.text().contains("[redacted]"),
        "the step had a secret replaced"
    );
    assert!(step.in_receipt, "the step's own append landed");
    let receipt = String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap();
    assert!(receipt.contains(step.line.text()));
}

/// A bundle an interrupted pass left aside under `TOKEN`: the receipt `held` (bytes) and, when
/// `sidecars_dir` says, its sidecar directory holding `1.json`, or else a regular file in its
/// place.
fn plant_aside(fs: &mut MemoryFilesystem, label: &str, held: &[u8], sidecars_dir: bool) {
    let stem = rid(label);
    plant_bytes(
        fs,
        &format!(".retention-{TOKEN}-{stem}.held"),
        held,
        -2 * DAY_MS,
    );
    let aside = format!("{DIR}/.retention-{TOKEN}-{stem}-{}.sidecars", owner(label));
    if sidecars_dir {
        fs.create_dir_all(&aside, Access::OwnerOnly).unwrap();
        fs.create_new(&format!("{aside}/1.json"), b"{}", Access::OwnerOnly)
            .unwrap();
    } else {
        fs.create_new(&aside, b"a file", Access::OwnerOnly).unwrap();
    }
}

// Round 7, finding 1: a receipt restored from `.held` must be the run's own before its sidecars
// follow it. One that was replaced before it was moved aside (its head names another run) is
// given its name back, and the sidecars stay stranded.
#[test]
fn sidecars_do_not_follow_a_restored_receipt_of_another_run() {
    let mut w = world();
    plant_aside(
        &mut w.fs,
        "SWAP",
        with_end(&(head_line("count") + STEP_LINE)).as_bytes(),
        true,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 10);
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("SWAP"))),
        "{:?}",
        retained.recovery
    );
    assert!(!exists(&w.fs, &format!("{DIR}/{}", rid("SWAP"))));
    assert_eq!(
        retained.recovery.stranded,
        vec![Stranded {
            receipt: rid("SWAP"),
            quarantined_as: format!(
                ".retention-{TOKEN}-{}-{}.sidecars",
                rid("SWAP"),
                owner("SWAP")
            ),
            cause: StrandCause::OwnershipUnconfirmed,
        }]
    );
}

/// A head line naming a tool-owned schema, with otherwise this tool's `tool` and the run `run`.
fn foreign_head(run: &str) -> String {
    format!(
        r#"{{"event":"receipt.head","t":1,"seq":1,"run":"{run}","tool":"count","v":"1.0.0","argv":[],"resolved":{{}},"inputs":[],"_schema":{{"id":"count.receipt.head","version":"1.0.0"}}}}"#
    ) + "\n"
}

// Round 7, finding 2: a first line that names a tool's own schema is not a protocol head,
// whatever its event, `tool` and `run` say: the file is not a candidate.
#[test]
fn a_head_under_a_foreign_schema_is_not_a_candidate() {
    let mut w = world();
    plant_bytes(
        &mut w.fs,
        &file("ALIEN"),
        with_end(&(foreign_head(&rid("ALIEN")))).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("ALIEN"))));
}

/// The first 16 hexadecimal digits of the SHA-256 of `head`'s first line, as a sidecar
/// quarantine name records it.
fn digest_of(head: &str) -> String {
    let line = head.lines().next().unwrap();
    parley_vous_core::digest::sha256_hex(line.as_bytes())
        .get(..16)
        .unwrap()
        .to_owned()
}

/// A bundle an interrupted pass left aside under one token: the receipt starting with `head`
/// under `.held`, and its sidecars under a name recording `head`'s own digest. Recovery runs,
/// and says whether the sidecars went back to the stem.
fn sidecars_restored_behind(label: &str, head: &str) -> bool {
    let mut w = world();
    let stem = rid(label);
    plant_bytes(
        &mut w.fs,
        &format!(".retention-{TOKEN}-{stem}.held"),
        (head.to_owned() + STEP_LINE).as_bytes(),
        -HOUR_MS,
    );
    let aside = format!(".retention-{TOKEN}-{stem}-{}.sidecars", digest_of(head));
    w.fs.create_dir_all(&format!("{DIR}/{aside}"), Access::OwnerOnly)
        .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 10);
    // The receipt goes back under its name in both cases: a receipt alone is its name's.
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file(label))),
        "{:?}",
        retained.recovery
    );
    let restored = exists(&w.fs, &format!("{DIR}/{stem}"));
    assert_eq!(restored, !exists(&w.fs, &format!("{DIR}/{aside}")));
    restored
}

// Round 7, finding 2: nor is it a recovery owner for sidecars left aside. The foreign head is
// the very receipt quarantined with them, under their token and with their digest, so only its
// schema keeps them aside; the same bundle with a protocol head is restored.
#[test]
fn a_head_under_a_foreign_schema_owns_no_stranded_sidecars() {
    assert!(!sidecars_restored_behind(
        "ALIEN",
        &foreign_head(&rid("ALIEN"))
    ));
    assert!(sidecars_restored_behind(
        "NATIVE",
        &head_line_for("count", &rid("NATIVE"))
    ));
}

// Round 7, finding 2, the same rule for `end`: a last line that names a tool's own schema is not
// the protocol's `end`, so a receipt it closes is still in flight.
#[test]
fn an_end_under_a_foreign_schema_does_not_complete_a_receipt() {
    let mut w = world();
    let foreign_end = "{\"event\":\"end\",\"t\":3,\"seq\":3,\"run\":\"R\",\"status\":0,\"receipt\":\"/r\",\"redacted\":false,\"_schema\":{\"id\":\"count.end\",\"version\":\"1.0.0\"}}\n";
    plant_bytes(
        &mut w.fs,
        &file("BUSY"),
        (planted("BUSY", "count") + foreign_end).as_bytes(),
        -HOUR_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("BUSY"))),
        "{:?}",
        retained.outcome
    );
    assert_eq!(retained.outcome, RetentionOutcome::InFlight { counted: 2 });
}

/// The decision of a pass with a count of 1 over a completed receipt of this tool left aside
/// with a regular file in place of its sidecar directory, dry or live.
fn decision_over_a_bundle_aside_with_a_strange_sidecar_entry(
    dry_run: bool,
) -> (&'static str, String) {
    let mut w = world();
    plant_aside(
        &mut w.fs,
        "ASIDE",
        with_end(&(planted("ASIDE", "count"))).as_bytes(),
        false,
    );
    let mut run = start(
        &mut w,
        Start {
            dry_run,
            ..tool("count", 1)
        },
    );
    let own_stem = own(&run).strip_suffix(".jsonl").unwrap().to_owned();
    let before = tree(&w.fs, &[&own_stem]);
    let outcome = retain(&mut w, &mut run, 1).outcome;
    if dry_run {
        assert_eq!(
            before,
            tree(&w.fs, &[&own_stem]),
            "a dry run changes nothing"
        );
    }
    summary(&outcome)
}

// Round 7, finding 3: the preview checks what recovery would put at the stem.
#[test]
fn a_dry_run_spares_a_bundle_whose_sidecar_entry_recovery_would_restore_as_a_file() {
    // Round 8, finding C: concretely, in each mode. Two receipts counted (this run's and the
    // one recovery gives back), none deleted, that one spared.
    let expected = format!("2 [] spared [{:?}]", file("ASIDE"));
    assert_eq!(
        decision_over_a_bundle_aside_with_a_strange_sidecar_entry(true),
        ("WouldDelete", expected.clone())
    );
    assert_eq!(
        decision_over_a_bundle_aside_with_a_strange_sidecar_entry(false),
        ("Deleted", expected)
    );
}

// Round 7, finding 4: the dry-run step records what it would spare, as the live step does.
#[test]
fn a_dry_run_step_records_what_it_would_spare() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    plant_bytes(&mut w.fs, &rid("OLD"), b"a file", -2 * DAY_MS);
    let mut run = start(
        &mut w,
        Start {
            dry_run: true,
            ..tool("count", 1)
        },
    );
    let step = step_of(&retain(&mut w, &mut run, 1));
    assert_eq!(step["detail"]["spared"], json!([file("OLD")]));
    assert!(
        step["because"]
            .as_str()
            .unwrap()
            .contains("something other than a directory"),
        "{step}"
    );
}

/// The decision of a pass with a count of 1 over a receipt of this tool left aside under one
/// token, and, under a later token, a regular file left aside for the same stem's sidecars.
fn decision_over_split_tokens(dry_run: bool) -> ((&'static str, String), Vec<String>) {
    let mut w = world();
    let stem = rid("SPLIT");
    plant_bytes(
        &mut w.fs,
        &format!(".retention-{TOKEN}-{stem}.held"),
        with_end(&(planted("SPLIT", "count"))).as_bytes(),
        -2 * DAY_MS,
    );
    let later = "f".repeat(32);
    plant_bytes(
        &mut w.fs,
        &format!(".retention-{later}-{stem}-{}.sidecars", owner("SPLIT")),
        b"a file",
        -2 * DAY_MS,
    );
    let mut run = start(
        &mut w,
        Start {
            dry_run,
            ..tool("count", 1)
        },
    );
    let own_stem = own(&run).strip_suffix(".jsonl").unwrap().to_owned();
    let before = tree(&w.fs, &[&own_stem]);
    let outcome = retain(&mut w, &mut run, 1).outcome;
    if dry_run {
        assert_eq!(
            before,
            tree(&w.fs, &[&own_stem]),
            "a dry run changes nothing"
        );
    }
    let conflicted = match &outcome {
        RetentionOutcome::Deleted { conflicted, .. }
        | RetentionOutcome::WouldDelete { conflicted, .. } => conflicted.clone(),
        other => panic!("{other:?}"),
    };
    (summary(&outcome), conflicted)
}

// Round 8, finding A: the dry run is the live pass on an overlay, so it decides as a live pass
// does where recovery spans two tokens for one stem.
#[test]
fn a_dry_run_decides_as_a_live_pass_where_a_bundle_is_split_across_tokens() {
    // Round 14, finding 2: the sidecars under the later token are alone, so they are stranded
    // and the stem is a conflict: the receipt is spared as conflicted, not as a stranger.
    let expected = String::from("2 [] spared []");
    assert_eq!(
        decision_over_split_tokens(false),
        (("Deleted", expected.clone()), vec![file("SPLIT")])
    );
    assert_eq!(
        decision_over_split_tokens(true),
        (("WouldDelete", expected), vec![file("SPLIT")])
    );
}

// Round 8, finding B: quarantine entries are grouped by token and stem, so two bundles under one
// token are each recovered.
#[test]
fn two_bundles_under_one_token_are_each_recovered() {
    let mut w = world();
    for label in ["ONE", "TWO"] {
        plant_bytes(
            &mut w.fs,
            &format!(".retention-{TOKEN}-{}.held", rid(label)),
            with_end(&(planted(label, "count"))).as_bytes(),
            -2 * DAY_MS,
        );
    }
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 10);
    let mut expected = vec![file("ONE"), file("TWO")];
    expected.sort();
    assert_eq!(retained.recovery.restored, expected);
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("ONE"))));
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("TWO"))));
}

/// The summary of a pass over this run's receipt and two completed old ones, keep 2, the oldest
/// with a file at its sidecar name, dry or live, with the host tree checked unchanged for a dry
/// run.
fn decision_over_a_spared_oldest(dry_run: bool) -> (&'static str, String) {
    let mut w = world();
    plant(&mut w.fs, "OLDEST", "count", -3 * DAY_MS, true);
    plant_bytes(&mut w.fs, &rid("OLDEST"), b"a file", -3 * DAY_MS);
    plant(&mut w.fs, "NEXT", "count", -2 * DAY_MS, true);
    let mut run = start(
        &mut w,
        Start {
            dry_run,
            ..tool("count", 1)
        },
    );
    let own_stem = own(&run).strip_suffix(".jsonl").unwrap().to_owned();
    let before = tree(&w.fs, &[&own_stem]);
    let outcome = retain(&mut w, &mut run, 2).outcome;
    if dry_run {
        assert_eq!(
            before,
            tree(&w.fs, &[&own_stem]),
            "a dry run changes nothing"
        );
    } else {
        assert!(!exists(&w.fs, &format!("{DIR}/{}", file("NEXT"))));
        assert!(exists(&w.fs, &format!("{DIR}/{}", file("OLDEST"))));
    }
    summary(&outcome)
}

// Round 9, finding 3: a spared bundle does not use up the deletion quota: the next eligible one
// is deleted in its place.
#[test]
fn a_spared_bundle_is_replaced_by_the_next_eligible_one() {
    let expected = format!("3 [{:?}] spared [{:?}]", file("NEXT"), file("OLDEST"));
    assert_eq!(
        decision_over_a_spared_oldest(false),
        ("Deleted", expected.clone())
    );
    assert_eq!(
        decision_over_a_spared_oldest(true),
        ("WouldDelete", expected)
    );
}

/// The summary of a pass with a count of 1 over a completed old receipt, on a host that refuses
/// every rename beneath a handle, dry or live; the host tree is checked unchanged for a dry run.
fn decision_without_rename(dry_run: bool) -> (&'static str, String) {
    let mut fs = memory();
    plant(&mut fs, "OLD", "count", -2 * DAY_MS, true);
    let mut racing = Racing::new(fs, "", 0);
    racing.refuse_rename = true;
    let mut w = world_on(racing);
    let mut run = start(
        &mut w,
        Start {
            dry_run,
            ..tool("count", 1)
        },
    );
    let own_stem = own(&run).strip_suffix(".jsonl").unwrap().to_owned();
    let before = tree(&w.fs.inner.borrow(), &[&own_stem]);
    let outcome = retain(&mut w, &mut run, 1).outcome;
    let fs = w.fs.inner.into_inner();
    if dry_run {
        assert_eq!(before, tree(&fs, &[&own_stem]), "a dry run changes nothing");
    }
    assert!(exists(&fs, &format!("{DIR}/{}", file("OLD"))));
    summary(&outcome)
}

// Round 9, finding 2: a dry run on a host without an atomic rename predicts what a live pass
// does there: nothing deleted.
#[test]
fn a_dry_run_on_a_host_without_rename_predicts_no_deletion() {
    // Round 10, finding 4: the host says it has no atomic rename, and neither pass acts.
    let expected = ("other", String::from("NotPerformed(Unsupported)"));
    assert_eq!(decision_without_rename(false), expected.clone());
    assert_eq!(decision_without_rename(true), expected);
}

// Round 10, finding 1: a counted receipt that vanishes before its judgment no longer counts, so
// the excess shrinks with it: never delete below the count.
#[test]
fn a_counted_receipt_that_vanishes_shrinks_the_excess() {
    let mut fs = memory();
    plant(&mut fs, "GONE", "count", -3 * DAY_MS, true);
    plant(&mut fs, "KEPT", "count", -2 * DAY_MS, true);
    let mut racing = Racing::new(fs, &file("GONE"), 2);
    racing.vanish = true;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 2);
    let fs = w.fs.inner.into_inner();
    assert!(
        exists(&fs, &format!("{DIR}/{}", file("KEPT"))),
        "{:?}",
        retained.outcome
    );
}

// Round 10, finding 3: a moved sidecar entry that cannot be looked at is not taken for a
// stranger and put back unchecked: it stays quarantined, reported, and the pass stops.
#[test]
fn a_moved_sidecar_entry_that_cannot_be_looked_at_stays_quarantined() {
    let mut fs = memory();
    plant(&mut fs, "OLD", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "OLD", &["1.json"]);
    let mut racing = Racing::new(fs, &file("OLD"), 0);
    racing.fail_sidecars_look = true;
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let fs = w.fs.inner.into_inner();
    assert!(
        !exists(&fs, &format!("{DIR}/{}", rid("OLD"))),
        "{:?}",
        retained.outcome
    );
    let aside = quarantined(&fs);
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert!(exists(&fs, &format!("{DIR}/{}/1.json", aside[0])));
    assert!(exists(&fs, &format!("{DIR}/{}", file("OLD"))));
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: Some(Stop {
                at: StopAt::Quarantine,
                kind: FsErrorKind::Other,
            }),
            stranded: vec![Stranded {
                receipt: rid("OLD"),
                quarantined_as: aside[0].clone(),
                cause: StrandCause::InspectionFailed,
            }],
        }
    );
    // Round 11, finding 4: the step says why, truthfully: not that the name was taken.
    let because = step_of(&retained)["because"].as_str().unwrap().to_owned();
    assert!(
        because.contains("could not be inspected") && !because.contains("name was taken"),
        "{because}"
    );
}

// Round 10, finding 5: a host error quarantining a chosen receipt stops the pass, so a live
// pass never deletes a receipt a dry run did not list in its place.
#[test]
fn a_host_error_quarantining_the_oldest_stops_the_pass() {
    let mut w = world();
    plant(&mut w.fs, "OLDEST", "count", -3 * DAY_MS, true);
    plant(&mut w.fs, "NEXT", "count", -2 * DAY_MS, true);
    w.fs.inject(
        Op::Rename,
        Paths::Exactly(&format!("{DIR}/{}", file("OLDEST"))),
        Fault::Refuse(FsErrorKind::Other, "eio".into()),
        0,
        None,
    )
    .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("OLDEST"))));
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("NEXT"))),
        "{:?}",
        retained.outcome
    );
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 3,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: Some(Stop {
                at: StopAt::Quarantine,
                kind: FsErrorKind::Other,
            }),
            stranded: vec![],
        }
    );
}

// Round 10, finding 6, restated by round 11: a tail that cannot be read is not evidence of a
// receipt in flight, nor any other state: a host error stops the pass.
#[test]
fn a_tail_that_cannot_be_read_stops_the_pass() {
    let mut fs = memory();
    plant(&mut fs, "UNREAD", "count", -HOUR_MS, true);
    // Its reads: the head at the scan, the head at the decision, then the tail.
    let mut racing = Racing::new(fs, &file("UNREAD"), 0);
    racing.fail_read_nth = Some(3);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: Some(Stop {
                at: StopAt::Judgment,
                kind: FsErrorKind::Other,
            }),
            stranded: vec![],
        }
    );
}

// Round 11, finding 1: a host error looking at the receipt under its quarantine name is not a
// confirmed state: the receipt goes back, the pass stops, and the newer receipt is not deleted.
#[test]
fn a_host_error_checking_the_quarantined_receipt_stops_the_pass() {
    let mut fs = memory();
    plant(&mut fs, "OLDEST", "count", -3 * DAY_MS, true);
    plant(&mut fs, "NEXT", "count", -2 * DAY_MS, true);
    let racing = Racing::new(fs, "", 0);
    racing.fail_held_look_once.set(true);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 2);
    let fs = w.fs.inner.into_inner();
    assert!(
        exists(&fs, &format!("{DIR}/{}", file("OLDEST"))),
        "{:?}",
        retained.outcome
    );
    assert!(exists(&fs, &format!("{DIR}/{}", file("NEXT"))));
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 3,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: Some(Stop {
                at: StopAt::Quarantine,
                kind: FsErrorKind::Other,
            }),
            stranded: vec![],
        }
    );
}

// Round 11, finding 2: a host error in recovery stops the pass before the scan: the receipt
// recovery gave back is not deleted.
#[test]
fn a_host_error_in_recovery_stops_the_pass_before_the_scan() {
    let mut w = world();
    let stem = rid("SPLIT");
    plant_bytes(
        &mut w.fs,
        &format!(".retention-{TOKEN}-{stem}.held"),
        with_end(&(planted("SPLIT", "count"))).as_bytes(),
        -2 * DAY_MS,
    );
    let later = TOKEN;
    plant_bytes(
        &mut w.fs,
        &format!(".retention-{later}-{stem}-{}.sidecars", owner("SPLIT")),
        b"a file",
        -2 * DAY_MS,
    );
    // The first restore meets the fault at its source and its target and passes; the second
    // restore's source fails, once.
    w.fs.inject(
        Op::Rename,
        Paths::Under(DIR),
        Fault::Refuse(FsErrorKind::Other, "eio".into()),
        2,
        Some(1),
    )
    .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        exists(&w.fs, &format!("{DIR}/{}", file("SPLIT"))),
        "{:?}",
        retained.outcome
    );
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Stopped(Stop {
            at: StopAt::Recovery,
            kind: FsErrorKind::Other,
        })
    );
    assert_eq!(
        retained.recovery.stranded,
        vec![Stranded {
            receipt: stem.clone(),
            quarantined_as: format!(".retention-{later}-{stem}-{}.sidecars", owner("SPLIT")),
            cause: StrandCause::HostError,
        }]
    );
    let recorded = step_of(&retained);
    assert_eq!(recorded["decision"], "retention: stopped");
    assert_eq!(
        recorded["detail"]["stopped"],
        json!({"at": "recovery", "kind": "other"})
    );
}

// Round 11, finding 3: a transient error reading a candidate's head is not "no longer this
// tool's": it does not shrink the excess; it stops the pass, and every receipt remains.
#[test]
fn a_transient_head_read_error_stops_the_pass_and_deletes_nothing() {
    let mut fs = memory();
    plant(&mut fs, "OLDEST", "count", -3 * DAY_MS, true);
    plant(&mut fs, "NEXT", "count", -2 * DAY_MS, true);
    // Its reads: the head at the scan, then the head at the decision, which fails.
    let mut racing = Racing::new(fs, &file("OLDEST"), 0);
    racing.fail_read_nth = Some(2);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 2);
    let fs = w.fs.inner.into_inner();
    assert!(exists(&fs, &format!("{DIR}/{}", file("OLDEST"))));
    assert!(exists(&fs, &format!("{DIR}/{}", file("NEXT"))));
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 3,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: Some(Stop {
                at: StopAt::Judgment,
                kind: FsErrorKind::Other,
            }),
            stranded: vec![],
        }
    );
}

// Round 12, finding 1: run ids are unique only with high probability. Tool A's sidecars, left
// aside by a pass that stopped after moving them, do not go back behind a receipt of tool B
// that has the same run id: the quarantine name records A, and B's head does not match it.
#[test]
fn sidecars_aside_do_not_go_back_behind_another_tools_receipt_with_the_same_run_id() {
    let mut fs = memory();
    plant(&mut fs, "SAME", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "SAME", &["1.json"]);
    let mut racing = Racing::new(fs, &file("SAME"), 0);
    racing.crash_after_rename = Some(1);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        retain(&mut w, &mut run, 1);
    }));
    assert!(
        died.is_err(),
        "the pass dies after moving the sidecars aside"
    );
    w.fs.crash_after_rename = None;
    // A person removes the lock; tool A's receipt is gone, and tool B's has the same run id.
    {
        let fs = w.fs.inner.get_mut();
        fs.remove_file(LOCK).unwrap();
        fs.remove_file(&format!("{DIR}/{}", file("SAME"))).unwrap();
        fs.create_new(
            &format!("{DIR}/{}", file("SAME")),
            with_end(&(planted("SAME", "other"))).as_bytes(),
            Access::Default,
        )
        .unwrap();
    }
    let mut other = start(&mut w, tool("other", 2));
    let retained = retain(&mut w, &mut other, 10);
    let fs = w.fs.inner.into_inner();
    assert!(
        !exists(&fs, &format!("{DIR}/{}", rid("SAME"))),
        "{:?}",
        retained.recovery
    );
    let aside = quarantined(&fs);
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert_eq!(
        retained.recovery.stranded,
        vec![Stranded {
            receipt: rid("SAME"),
            quarantined_as: aside[0].clone(),
            cause: StrandCause::ReceiptNotQuarantined,
        }]
    );
}

// Round 12, finding 2: when recovery gives a receipt back but cannot give its sidecars back
// (the stem is taken), the decision spares the bundle: what is at the stem is not its sidecars.
#[test]
fn a_stem_recovery_could_not_resolve_is_never_deleted_as_sidecars() {
    let mut w = world();
    let stem = rid("CLASH");
    plant_bytes(
        &mut w.fs,
        &format!(".retention-{TOKEN}-{stem}.held"),
        with_end(&(planted("CLASH", "count"))).as_bytes(),
        -2 * DAY_MS,
    );
    let aside = format!(
        "{DIR}/.retention-{TOKEN}-{stem}-{}.sidecars",
        owner("CLASH")
    );
    w.fs.create_dir_all(&aside, Access::OwnerOnly).unwrap();
    w.fs.create_new(&format!("{aside}/1.json"), b"{}", Access::OwnerOnly)
        .unwrap();
    // Something else occupies the stem.
    w.fs.create_dir_all(&format!("{DIR}/{stem}"), Access::OwnerOnly)
        .unwrap();
    w.fs.create_new(
        &format!("{DIR}/{stem}/mine.json"),
        b"mine",
        Access::OwnerOnly,
    )
    .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        w.fs.read(&format!("{DIR}/{stem}/mine.json")).unwrap(),
        b"mine",
        "{:?}",
        retained.outcome
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("CLASH"))));
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![file("CLASH")],
            stopped: None,
            stranded: vec![],
        }
    );
}

// Round 12, finding 3: a dry run whose simulated pass stopped on a host error keeps the stop.
#[test]
fn a_dry_run_that_stopped_says_where_and_why() {
    let mut fs = memory();
    plant(&mut fs, "UNREAD", "count", -HOUR_MS, true);
    // Its reads: the head at the scan, the head at the decision, then the tail, which fails.
    let mut racing = Racing::new(fs, &file("UNREAD"), 0);
    racing.fail_read_nth = Some(3);
    let mut w = world_on(racing);
    let mut run = start(
        &mut w,
        Start {
            dry_run: true,
            ..tool("count", 1)
        },
    );
    let retained = retain(&mut w, &mut run, 1);
    let expected_stop = Stop {
        at: StopAt::Judgment,
        kind: FsErrorKind::Other,
    };
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WouldDelete {
            counted: 2,
            receipts: vec![],

            routes: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: Some(expected_stop),
        }
    );
    let because = step_of(&retained)["because"].as_str().unwrap().to_owned();
    assert!(
        because.contains("could not determine") && because.contains("at judgment"),
        "{because}"
    );
}

// Round 12, finding 4: when the receipt cannot be removed, goes back under its name, and its
// sidecars cannot, each part is reported where it is.
#[test]
fn each_part_of_a_bundle_whose_rollback_half_failed_is_reported_where_it_is() {
    let mut w = world();
    plant(&mut w.fs, "HALF", "count", -2 * DAY_MS, true);
    sidecars(&mut w.fs, "HALF", &["1.json"]);
    let stem = rid("HALF");
    // The receipt cannot be removed under its quarantine name.
    w.fs.inject(
        Op::RemoveFile,
        Paths::Under(DIR),
        Fault::Refuse(FsErrorKind::Other, "eio".into()),
        0,
        None,
    )
    .unwrap();
    // The stem is met first as the source of the sidecars' move aside, which passes, then as
    // the target of their move back, which fails, once.
    w.fs.inject(
        Op::Rename,
        Paths::Exactly(&format!("{DIR}/{stem}")),
        Fault::Refuse(FsErrorKind::Other, "eio".into()),
        1,
        Some(1),
    )
    .unwrap();
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let aside = quarantined(&w.fs);
    assert_eq!(aside.len(), 1, "{aside:?} {:?}", retained.outcome);
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("HALF"))));
    let RetentionOutcome::Deleted { left, stranded, .. } = &retained.outcome else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(
        left,
        &vec![
            format!("{DIR}/{}", file("HALF")),
            format!("{DIR}/{}", aside[0]),
        ]
    );
    assert_eq!(
        stranded,
        &vec![Stranded {
            receipt: stem,
            quarantined_as: aside[0].clone(),
            cause: StrandCause::HostError,
        }]
    );
}

// Round 13, finding 1: sidecars are tied to the very receipt they were moved aside with, by its
// first line's digest. A receipt of the same tool and the same run id with another head does
// not get them.
#[test]
fn sidecars_aside_do_not_go_back_behind_another_head_of_the_same_tool_and_run() {
    let mut fs = memory();
    plant(&mut fs, "SAME", "count", -2 * DAY_MS, true);
    sidecars(&mut fs, "SAME", &["1.json"]);
    let mut racing = Racing::new(fs, &file("SAME"), 0);
    racing.crash_after_rename = Some(1);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        retain(&mut w, &mut run, 1);
    }));
    assert!(died.is_err());
    w.fs.crash_after_rename = None;
    {
        let fs = w.fs.inner.get_mut();
        fs.remove_file(LOCK).unwrap();
        fs.remove_file(&format!("{DIR}/{}", file("SAME"))).unwrap();
        let other_head = head_line_for("count", &rid("SAME")).replace("\"t\":1", "\"t\":7");
        fs.create_new(
            &format!("{DIR}/{}", file("SAME")),
            with_end(&(other_head + STEP_LINE)).as_bytes(),
            Access::Default,
        )
        .unwrap();
    }
    let mut later = start(&mut w, tool("count", 2));
    let retained = retain(&mut w, &mut later, 10);
    let fs = w.fs.inner.into_inner();
    assert!(
        !exists(&fs, &format!("{DIR}/{}", rid("SAME"))),
        "{:?}",
        retained.recovery
    );
    let aside = quarantined(&fs);
    assert_eq!(
        retained.recovery.stranded,
        vec![Stranded {
            receipt: rid("SAME"),
            quarantined_as: aside[0].clone(),
            cause: StrandCause::ReceiptNotQuarantined,
        }]
    );
}

/// A world whose working directory, and so its receipt directory, has a literal `[redacted]`
/// in its path, with one old completed receipt of this tool.
fn world_under_a_literal_marker() -> (World<MemoryFilesystem>, String) {
    let dir = String::from("/work/[redacted]/.parley-vous/receipts");
    let mut fs = MemoryFilesystem::new(at(-30 * DAY_MS));
    fs.create_dir_all(&dir, Access::Default).unwrap();
    fs.set_time(at(-2 * DAY_MS));
    fs.create_new(
        &format!("{dir}/{}", file("OLD")),
        with_end(&(planted("OLD", "count"))).as_bytes(),
        Access::Default,
    )
    .unwrap();
    fs.set_time(at(0));
    let mut w = world_on(fs);
    w.env = MemoryEnvironment::new("/work/[redacted]");
    w.env.set_var("XDG_STATE_HOME", "/state");
    (w, dir)
}

// Round 13, finding 4 (CodeRabbit): a scope the head redacted never authorizes a deletion, even
// when its redacted text happens to cover the receipt directory.
#[test]
fn a_redacted_delete_scope_authorizes_nothing() {
    let (mut w, dir) = world_under_a_literal_marker();
    let mut run = start(
        &mut w,
        Start {
            delete: Some("/work/classified/"),
            secrets: &["classified"],
            ..tool("count", 1)
        },
    );
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::NotPerformed(NotRetained::Undeclared)
    );
    assert!(exists(&w.fs, &format!("{dir}/{}", file("OLD"))));
}

// Round 13, finding 4: a scope that literally holds the marker, and was not redacted, still does.
#[test]
fn a_scope_that_literally_holds_the_marker_still_authorizes() {
    let (mut w, dir) = world_under_a_literal_marker();
    let mut run = start(
        &mut w,
        Start {
            delete: Some("/work/[redacted]/"),
            ..tool("count", 1)
        },
    );
    retain(&mut w, &mut run, 1);
    assert!(!exists(&w.fs, &format!("{dir}/{}", file("OLD"))));
}

// Round 13, finding 6 (CodeRabbit): a writer that resumes while its old sidecars are aside and
// makes a new sidecar directory at the stem: both are kept, the old ones stranded as such.
#[test]
fn a_writer_that_resumes_keeps_its_new_sidecars_and_its_old_ones_aside() {
    let mut fs = memory();
    plant(&mut fs, "IDLE", "count", -2 * DAY_MS, false);
    sidecars(&mut fs, "IDLE", &["1.json"]);
    let racing = Racing::new(fs, &file("IDLE"), 0);
    racing.resume_at_check.set(true);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let fs = w.fs.inner.into_inner();
    assert!(
        exists(&fs, &format!("{DIR}/{}", file("IDLE"))),
        "{:?}",
        retained.outcome
    );
    assert_eq!(
        fs.read(&format!("{DIR}/{}/2.json", rid("IDLE"))).unwrap(),
        b"new"
    );
    let aside = quarantined(&fs);
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert!(exists(&fs, &format!("{DIR}/{}/1.json", aside[0])));
    let RetentionOutcome::Deleted { stranded, .. } = &retained.outcome else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(
        stranded,
        &vec![Stranded {
            receipt: rid("IDLE"),
            quarantined_as: aside[0].clone(),
            cause: StrandCause::WriterResumed,
        }]
    );
    let because = step_of(&retained)["because"].as_str().unwrap().to_owned();
    assert!(because.contains("writer resumed"), "{because}");
}

// Round 13, finding 7 (CodeRabbit): a head of this writer's shape is counted however large its
// `resolved` is: its identity comes first in the line and its `_schema` last, and only those
// are read.
#[test]
fn a_receipt_with_a_huge_head_is_still_counted() {
    let mut w = world();
    let big = "x".repeat(3 * 1024 * 1024);
    let head = format!(
        r#"{{"event":"receipt.head","t":1,"seq":1,"run":"{}","tool":"count","v":"1.0.0","argv":[],"resolved":{{"big":"{big}"}},"inputs":[],"_schema":{{"id":"parley-vous.receipt.head","version":"1.0.0"}}}}"#,
        rid("BIG")
    ) + "\n";
    plant_bytes(
        &mut w.fs,
        &file("BIG"),
        with_end(&(head + STEP_LINE)).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert!(
        !exists(&w.fs, &format!("{DIR}/{}", file("BIG"))),
        "{:?}",
        retained.outcome
    );
}

// Round 13, finding 9 (CodeRabbit): the step says by which route each bundle could be deleted.
#[test]
fn the_step_says_why_each_deleted_bundle_could_be() {
    let mut w = world();
    plant(&mut w.fs, "IDLE", "count", -2 * DAY_MS, false);
    plant(&mut w.fs, "DONE", "count", -HOUR_MS, true);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Deleted {
            counted: 3,
            receipts: vec![file("IDLE"), file("DONE")],
            routes: vec![EligibleBy::Idle, EligibleBy::Completed],
            unfinished: vec![],
            left: vec![],
            spared: vec![],
            conflicted: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
    let step = step_of(&retained);
    assert_eq!(
        step["detail"]["routes"],
        json!([
            {"receipt": file("IDLE"), "eligible_by": "idle"},
            {"receipt": file("DONE"), "eligible_by": "completed"}
        ])
    );
}

// Round 13, finding 7: the core writer's own heads keep the line contract retention reads them
// by (identity first, `_schema` last), however large `resolved` is: a run's receipt with a
// 200 KiB `resolved` is counted by a later pass.
#[test]
fn this_writers_own_large_heads_are_counted() {
    let mut w = world();
    let mut first = start(
        &mut w,
        Start {
            resolved_bytes: 200 * 1024,
            ..tool("count", 1)
        },
    );
    let path = first.started().place.path.clone();
    assert_eq!(end(&mut w, &mut first), 0);
    let head = String::from_utf8(w.fs.read(&path).unwrap()).unwrap();
    let head = head.lines().next().unwrap().to_owned();
    assert!(
        head.starts_with(r#"{"event":"receipt.head","#),
        "{}",
        head.get(..80).unwrap()
    );
    assert!(head.ends_with(r#""_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}"#));
    w.fs.set_time(at(1000));
    w.clock.set_wall(UnixMillis::new(NOW_MS + 1000));
    let mut later = start(&mut w, tool("count", 2));
    let retained = retain(&mut w, &mut later, 1);
    assert!(!exists(&w.fs, &path), "{:?}", retained.outcome);
}

/// A head line of `tool`'s shape with a 3 MiB `resolved`, whose `_schema` names `schema`, with
/// `tool` placed before (`tool_first`) or after `resolved`.
fn huge_head(label: &str, schema: &str, tool_first: bool) -> String {
    let big = "x".repeat(3 * 1024 * 1024);
    let run = rid(label);
    let (before, after) = if tool_first {
        (r#""tool":"count","#, "")
    } else {
        ("", r#","tool":"count""#)
    };
    format!(
        r#"{{"event":"receipt.head","t":1,"seq":1,"run":"{run}",{before}"v":"1.0.0","resolved":{{"big":"{big}"}}{after},"_schema":{{"id":"{schema}","version":"1.0.0"}}}}"#
    ) + "\n"
}

// Round 13, finding 7: a long head under a foreign schema is not this writer's.
#[test]
fn a_huge_head_under_a_foreign_schema_is_not_counted() {
    let mut w = world();
    let head = huge_head("FOREIGN", "count.receipt.head", true);
    plant_bytes(
        &mut w.fs,
        &file("FOREIGN"),
        with_end(&(head)).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
}

// Round 13, finding 7: a long head out of the line contract (its `tool` after `resolved`) does
// not fit, so it is not counted and never deleted.
#[test]
fn a_huge_head_out_of_the_line_contract_is_not_counted() {
    let mut w = world();
    let head = huge_head("ODDORDER", "parley-vous.receipt.head", false);
    plant_bytes(
        &mut w.fs,
        &file("ODDORDER"),
        with_end(&(head)).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("ODDORDER"))));
}

// Round 14, finding 1: a long head is validated whole, in bounded memory: one invalid byte
// between the two windows read for identity makes it no head.
#[test]
fn a_huge_head_with_an_invalid_middle_is_not_counted() {
    let mut w = world();
    let head = huge_head("CORRUPT", "parley-vous.receipt.head", true);
    let middle = head.len() / 2;
    let mut bytes = head.into_bytes();
    // An escape JSON does not have, in the middle of the long string.
    bytes[middle] = b'\\';
    bytes[middle + 1] = b'q';
    bytes.extend_from_slice(end_line(&rid("CORRUPT")).as_bytes());
    plant_bytes(&mut w.fs, &file("CORRUPT"), &bytes, -2 * DAY_MS);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("CORRUPT"))));
}

// Round 14, finding 3: the final check compares the quarantined receipt's first-line digest with
// the one taken before the move: another head swapped in under the name (same tool, length and
// time) is put back, not deleted.
#[test]
fn another_head_swapped_in_before_the_move_is_not_deleted() {
    let mut fs = memory();
    plant(&mut fs, "SWAP", "count", -2 * DAY_MS, true);
    let mut racing = Racing::new(fs, &file("SWAP"), 0);
    let other = head_line_for("count", &rid("SWAP")).replace("\"t\":1", "\"t\":7");
    racing.before_removal = Some(with_end(&(other.clone() + STEP_LINE)).into_bytes());
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let fs = w.fs.inner.into_inner();
    assert!(
        fs.read(&format!("{DIR}/{}", file("SWAP")))
            .is_ok_and(|b| b.starts_with(other.as_bytes())),
        "{:?}",
        retained.outcome
    );
    assert_eq!(quarantined(&fs), Vec::<String>::new());
}

// Round 14, finding 4: a writer that resumes in the real order (a new sidecar at the stem first,
// its receipt not yet appended): the receipt goes back and nothing is deleted; the old sidecars
// stay aside, stranded as such.
#[test]
fn a_writer_that_resumes_in_the_real_order_loses_nothing() {
    let mut fs = memory();
    plant(&mut fs, "IDLE", "count", -2 * DAY_MS, false);
    sidecars(&mut fs, "IDLE", &["1.json"]);
    let racing = Racing::new(fs, &file("IDLE"), 0);
    racing.stem_reoccupied_at_check.set(true);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let fs = w.fs.inner.into_inner();
    assert!(
        exists(&fs, &format!("{DIR}/{}", file("IDLE"))),
        "{:?}",
        retained.outcome
    );
    assert_eq!(
        fs.read(&format!("{DIR}/{}/2.json", rid("IDLE"))).unwrap(),
        b"new"
    );
    let aside = quarantined(&fs);
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert!(exists(&fs, &format!("{DIR}/{}/1.json", aside[0])));
    let RetentionOutcome::Deleted {
        receipts, stranded, ..
    } = &retained.outcome
    else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &Vec::<String>::new());
    assert_eq!(
        stranded,
        &vec![Stranded {
            receipt: rid("IDLE"),
            quarantined_as: aside[0].clone(),
            cause: StrandCause::WriterResumed,
        }]
    );
}

// Round 14, finding 5: a secret in a member of the delete entry other than its `op` and `scope`
// does not disable the declaration.
#[test]
fn a_secret_beside_the_delete_scope_does_not_disable_it() {
    let mut w = world();
    plant(&mut w.fs, "OLD", "count", -2 * DAY_MS, true);
    let mut run = start(
        &mut w,
        Start {
            secrets: &["hush"],
            delete_note: Some("hush"),
            ..tool("count", 1)
        },
    );
    retain(&mut w, &mut run, 1);
    assert!(!exists(&w.fs, &format!("{DIR}/{}", file("OLD"))));
}

// Round 14, finding 6: a last line longer than retention reads cannot be verified as `end`, so a
// receipt deleted by its age is not called incomplete: its route says completion was not
// verified.
#[test]
fn an_unverifiable_last_line_is_deleted_by_age_with_completion_unverified() {
    let mut w = world();
    let long_end = format!(
        r#"{{"event":"end","t":3,"seq":3,"run":"R","status":0,"receipt":"/r","redacted":false,"pad":"{}","_schema":{{"id":"parley-vous.end","version":"1.0.0"}}}}"#,
        "x".repeat(10_000)
    ) + "\n";
    plant_bytes(
        &mut w.fs,
        &file("LONGEND"),
        (planted("LONGEND", "count") + &long_end).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let RetentionOutcome::Deleted {
        receipts, routes, ..
    } = &retained.outcome
    else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &vec![file("LONGEND")]);
    assert_eq!(routes, &vec![EligibleBy::IdleCompletionUnverified]);
}

// Round 15, finding 1: a long head that repeats a member name states no single value (spec §1.5
// rule 2), so it yields no identity: this tool's `tool` early and another after `resolved` is
// not counted, and the receipt and its sidecars survive.
#[test]
fn a_huge_head_that_repeats_a_member_name_is_not_counted() {
    let mut w = world();
    let head = huge_head("TWICE", "parley-vous.receipt.head", true).replacen(
        ",\"_schema\"",
        ",\"tool\":\"other\",\"_schema\"",
        1,
    );
    plant_bytes(
        &mut w.fs,
        &file("TWICE"),
        with_end(&(head)).as_bytes(),
        -2 * DAY_MS,
    );
    sidecars(&mut w.fs, "TWICE", &["4.json"]);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("TWICE"))));
    assert!(exists(&w.fs, &format!("{DIR}/{}/4.json", rid("TWICE"))));
}

// Round 15, finding 1: a short head is judged by the same rule, with names compared once their
// escapes are read and at any depth; the name this tool's `tool` repeats comes last, where a
// parse that keeps the last value would read it as this tool's.
#[test]
fn a_head_that_repeats_a_member_name_at_any_depth_is_not_counted() {
    for (label, from, to) in [
        ("PLAINREP", "\"tool\":", "\"tool\":\"other\",\"tool\":"),
        (
            "ESCAPEDREP",
            "\"tool\":",
            "\"to\\u006fl\":\"other\",\"tool\":",
        ),
        (
            "NESTEDREP",
            "\"resolved\":{}",
            "\"resolved\":{\"a\":1,\"a\":2}",
        ),
    ] {
        let mut w = world();
        let head = head_line_for("count", &rid(label));
        assert!(head.contains(from), "{head}");
        let head = head.replacen(from, to, 1);
        plant_bytes(
            &mut w.fs,
            &file(label),
            with_end(&(head + STEP_LINE)).as_bytes(),
            -2 * DAY_MS,
        );
        sidecars(&mut w.fs, label, &["4.json"]);
        let mut run = start(&mut w, tool("count", 1));
        let retained = retain(&mut w, &mut run, 1);
        assert_eq!(
            retained.outcome,
            RetentionOutcome::WithinCount { counted: 1 },
            "{label}"
        );
        assert!(exists(&w.fs, &format!("{DIR}/{}", file(label))), "{label}");
        assert!(
            exists(&w.fs, &format!("{DIR}/{}/4.json", rid(label))),
            "{label}"
        );
    }
}

// Round 15, finding 2: a last line that repeats `event` is no valid `end`, whatever its last
// value says, so a fresh receipt ending in one is in flight and survives the grace period.
#[test]
fn a_last_line_that_repeats_event_is_not_an_end() {
    let mut w = world();
    let end = end_line(&rid("REPEND"));
    let last = end.replacen(
        "{\"event\":\"end\"",
        "{\"event\":\"receipt.step\",\"event\":\"end\"",
        1,
    );
    assert_ne!(last, end);
    plant_bytes(
        &mut w.fs,
        &file("REPEND"),
        (planted("REPEND", "count") + &last).as_bytes(),
        -HOUR_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(retained.outcome, RetentionOutcome::InFlight { counted: 2 });
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("REPEND"))));
}

// Round 15, finding 3: an `end` nested deeper than the reader reads is beyond its limit, neither
// an end nor not one, so a receipt deleted by its age says completion was not verified, and the
// step says why in terms that cover nesting.
#[test]
fn a_last_line_nested_beyond_the_reader_limit_is_unverified() {
    let mut w = world();
    let deep = format!("{}{}", "[".repeat(130), "]".repeat(130));
    let last = end_line(&rid("DEEPEND")).replacen(
        ",\"_schema\"",
        &format!(",\"pad\":{deep},\"_schema\""),
        1,
    );
    assert!(last.len() < 8192);
    plant_bytes(
        &mut w.fs,
        &file("DEEPEND"),
        (planted("DEEPEND", "count") + &last).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let RetentionOutcome::Deleted {
        receipts, routes, ..
    } = &retained.outcome
    else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &vec![file("DEEPEND")]);
    assert_eq!(routes, &vec![EligibleBy::IdleCompletionUnverified]);
    let step = step_of(&retained);
    let because = step["because"].as_str().unwrap();
    assert!(because.contains("nests deeper"), "{because}");
}

/// Asserts that a head over 64 KiB that is `huge_head` changed by `from` -> `to` keeps the
/// receipt and its sidecars, and is not counted.
fn huge_head_variant_survives(label: &str, from: &str, to: &str) {
    let head = huge_head(label, "parley-vous.receipt.head", true);
    assert!(head.len() > 64 * 1024);
    head_survives(label, &head, from, to);
}

/// Asserts that a head of a short line changed by `from` -> `to` keeps the receipt and its
/// sidecars, and is not counted.
fn short_head_variant_survives(label: &str, from: &str, to: &str) {
    let head = head_line_for("count", &rid(label));
    assert!(head.len() < 64 * 1024);
    head_survives(label, &head, from, to);
}

fn head_survives(label: &str, head: &str, from: &str, to: &str) {
    let mut w = world();
    assert!(head.contains(from), "{label}");
    let head = head.replacen(from, to, 1);
    plant_bytes(
        &mut w.fs,
        &file(label),
        with_end(&(head)).as_bytes(),
        -2 * DAY_MS,
    );
    sidecars(&mut w.fs, label, &["4.json"]);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 },
        "{label}"
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file(label))), "{label}");
    assert!(
        exists(&w.fs, &format!("{DIR}/{}/4.json", rid(label))),
        "{label}"
    );
}

// Round 15, the gap closed: a head the reader holds back as beyond its limits (spec §1.5) has
// no identity. A lone high surrogate escape in a value of a long head.
#[test]
fn a_huge_head_with_a_lone_high_surrogate_is_not_counted() {
    huge_head_variant_survives("LONEHIGH", "\"big\":\"xxxx", "\"big\":\"\\ud800xxxx");
}

// A lone low surrogate escape in a value of a long head.
#[test]
fn a_huge_head_with_a_lone_low_surrogate_is_not_counted() {
    huge_head_variant_survives("LONELOW", "\"big\":\"xxxx", "\"big\":\"\\udc00xxxx");
}

// The key serde_json reserves for a number it holds as text, nested in a long head.
#[test]
fn a_huge_head_with_the_reserved_number_key_is_not_counted() {
    huge_head_variant_survives(
        "RESERVED",
        "\"resolved\":{",
        "\"resolved\":{\"n\":{\"$serde_json::private::Number\":\"1\"},",
    );
}

// Round 16, finding 1: a head the reader quarantines for its integers (spec §1.5 rule 1) is no
// evidence of ownership, on either side of 64 KiB. `seq` written as a fraction.
#[test]
fn a_head_with_a_fractional_seq_is_not_counted() {
    short_head_variant_survives("SEQFRAC", "\"seq\":1,", "\"seq\":1.0,");
    huge_head_variant_survives("SEQFRACL", "\"seq\":1,", "\"seq\":1.0,");
}

// `t` written with an exponent.
#[test]
fn a_head_with_an_exponent_t_is_not_counted() {
    short_head_variant_survives("TEXP", "\"t\":1,", "\"t\":1e3,");
    huge_head_variant_survives("TEXPL", "\"t\":1,", "\"t\":1e3,");
}

// An integer field of the `receipt.head` schema out of its bounds.
#[test]
fn a_head_with_a_schema_integer_out_of_bounds_is_not_counted() {
    let to = ",\"redacted\":{\"argv\":[-1]},\"_schema\"";
    short_head_variant_survives("ARGVNEG", ",\"_schema\"", to);
    huge_head_variant_survives("ARGVNEGL", ",\"_schema\"", to);
}

// Round 16, finding 2: an `end` the reader reports a violation of (`status` above 255) is not a
// completed receipt: a fresh one is in flight and survives the grace period.
#[test]
fn an_end_with_a_violation_is_not_completed() {
    let mut w = world();
    let end = end_line(&rid("BADEND"));
    let last = end.replacen("\"status\":0", "\"status\":256", 1);
    assert_ne!(last, end);
    plant_bytes(
        &mut w.fs,
        &file("BADEND"),
        (planted("BADEND", "count") + &last).as_bytes(),
        -HOUR_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(retained.outcome, RetentionOutcome::InFlight { counted: 2 });
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("BADEND"))));
}

// Round 16, finding 3: a head with more member names open at once than retention's budget is
// not judged: it is spared, with its sidecars, and reported.
#[test]
fn a_head_over_the_member_budget_is_spared_and_reported() {
    let mut w = world();
    let mut members = String::new();
    for i in 0..=HEAD_MEMBER_BUDGET {
        members.push_str("\"k");
        members.push_str(&i.to_string());
        members.push_str("\":0,");
    }
    let head = head_line_for("count", &rid("CROWDED")).replacen(
        "\"resolved\":{}",
        &format!("\"resolved\":{{{members}\"last\":0}}"),
        1,
    );
    plant_bytes(
        &mut w.fs,
        &file("CROWDED"),
        with_end(&(head)).as_bytes(),
        -2 * DAY_MS,
    );
    sidecars(&mut w.fs, "CROWDED", &["4.json"]);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("CROWDED"))));
    assert!(exists(&w.fs, &format!("{DIR}/{}/4.json", rid("CROWDED"))));
    assert_eq!(retained.unjudged, vec![file("CROWDED")]);
    let step = retained
        .unjudged_step
        .as_ref()
        .expect("a step")
        .as_ref()
        .expect("written");
    let step: Value = serde_json::from_str(step.line.text()).unwrap();
    assert_eq!(step["detail"]["unjudged"], json!([file("CROWDED")]));
}

// Round 16, finding 3: a long member name and a long value within the budget are judged as any
// head is: the receipt is counted and, complete and past the count, deleted.
#[test]
fn a_head_with_a_32_mib_member_name_is_judged() {
    let mut w = world();
    let name = "n".repeat(32 * 1024 * 1024);
    let value = "v".repeat(4 * 1024 * 1024);
    let head = head_line_for("count", &rid("LONGNAME")).replacen(
        "\"resolved\":{}",
        &format!("\"resolved\":{{\"{name}\":\"{value}\"}}"),
        1,
    );
    plant_bytes(
        &mut w.fs,
        &file("LONGNAME"),
        with_end(&(head)).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let RetentionOutcome::Deleted { receipts, .. } = &retained.outcome else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &vec![file("LONGNAME")]);
    assert_eq!(retained.unjudged, Vec::<String>::new());
}

// Round 16, finding 1: a head the reader cannot place (spec §1.3: no usable `run` and `seq`) is
// no evidence of ownership, on either side of 64 KiB: `seq` as a string, or an empty `run`.
#[test]
fn a_head_without_a_usable_envelope_is_not_counted() {
    short_head_variant_survives("SEQSTR", "\"seq\":1,", "\"seq\":\"1\",");
    huge_head_variant_survives("SEQSTRL", "\"seq\":1,", "\"seq\":\"1\",");
    let empty = |label: &str| {
        (
            format!("\"run\":\"{}\"", rid(label)),
            String::from("\"run\":\"\""),
        )
    };
    let (from, to) = empty("RUNEMPTY");
    short_head_variant_survives("RUNEMPTY", &from, &to);
    let (from, to) = empty("RUNEMPTYL");
    huge_head_variant_survives("RUNEMPTYL", &from, &to);
}

/// Asserts that a head changed by `from` -> `to`, old and complete, is counted and, past the
/// count, deleted.
fn head_is_counted(label: &str, head: &str, from: &str, to: &str) {
    let mut w = world();
    assert!(head.contains(from), "{label}");
    let head = head.replacen(from, to, 1);
    plant_bytes(
        &mut w.fs,
        &file(label),
        with_end(&(head)).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let RetentionOutcome::Deleted { receipts, .. } = &retained.outcome else {
        panic!("{label}: {:?}", retained.outcome);
    };
    assert_eq!(receipts, &vec![file(label)], "{label}");
}

// Round 17, finding 1: for a version of `receipt.head` the core does not ship, the reader checks
// only the envelope's integers, so a `redacted.argv` item of 0.5 does not stop the head from
// being this tool's, on either side of 64 KiB.
#[test]
fn an_unshipped_head_version_is_judged_by_the_envelope_rules_only() {
    let from = ",\"_schema\":{\"id\":\"parley-vous.receipt.head\",\"version\":\"1.0.0\"}";
    let to = ",\"redacted\":{\"argv\":[0.5]},\"_schema\":{\"id\":\"parley-vous.receipt.head\",\"version\":\"1.1.0\"}";
    head_is_counted(
        "UNSHIPPED",
        &head_line_for("count", &rid("UNSHIPPED")),
        from,
        to,
    );
    head_is_counted(
        "UNSHIPPEDL",
        &huge_head("UNSHIPPEDL", "parley-vous.receipt.head", true),
        from,
        to,
    );
}

/// A head with one more member name than the budget allows open at once.
fn crowded_head(label: &str) -> String {
    let mut members = String::new();
    for i in 0..=HEAD_MEMBER_BUDGET {
        members.push_str("\"k");
        members.push_str(&i.to_string());
        members.push_str("\":0,");
    }
    head_line_for("count", &rid(label)).replacen(
        "\"resolved\":{}",
        &format!("\"resolved\":{{{members}\"last\":0}}"),
        1,
    )
}

// Round 17, finding 2: a scan that stops on a host error after it met a head it could not judge
// still reports that head, and deletes nothing.
#[test]
fn a_scan_that_stops_still_reports_the_heads_it_could_not_judge() {
    let mut fs = memory();
    let (crowded, failing) = (file("CROWDEDA"), file("FAILSB"));
    plant_bytes(
        &mut fs,
        &failing,
        with_end(&(planted("FAILSB", "count"))).as_bytes(),
        -2 * DAY_MS,
    );
    plant_bytes(
        &mut fs,
        &crowded,
        with_end(&(crowded_head("CROWDEDA"))).as_bytes(),
        -2 * DAY_MS,
    );
    // The scan walks the host's listing: the crowded head must come before the failing one.
    let listed = fs.list_dir(DIR).unwrap();
    let at = |name: &str| listed.iter().position(|n| n == name).unwrap();
    assert!(at(&crowded) < at(&failing), "{listed:?}");
    // The failing receipt's first read is its head, at the scan.
    let mut racing = Racing::new(fs, &failing, 0);
    racing.fail_read_nth = Some(1);
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::Stopped(Stop {
            at: StopAt::Scan,
            kind: FsErrorKind::Other,
        })
    );
    assert_eq!(retained.unjudged, vec![crowded.clone()]);
    let step = retained
        .unjudged_step
        .as_ref()
        .expect("a step")
        .as_ref()
        .expect("written");
    let step: Value = serde_json::from_str(step.line.text()).unwrap();
    assert_eq!(step["detail"]["unjudged"], json!([crowded.clone()]));
    let fs = w.fs.inner.borrow();
    assert!(exists(&fs, &format!("{DIR}/{crowded}")));
    assert!(exists(&fs, &format!("{DIR}/{failing}")));
}

// Round 18, CodeRabbit 1: an `end` closes only its own run. A fresh receipt whose head is run A's
// and whose last line is run B's `end` is not completed: it is in flight, and survives.
#[test]
fn an_end_of_another_run_does_not_complete_a_receipt() {
    let mut w = world();
    plant_bytes(
        &mut w.fs,
        &file("RUNA"),
        (planted("RUNA", "count") + &end_line(&rid("RUNB"))).as_bytes(),
        -HOUR_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(retained.outcome, RetentionOutcome::InFlight { counted: 2 });
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("RUNA"))));
}

// Round 18, CodeRabbit 1, at the final check: a fresh receipt completed by its own `end` at the
// decision whose `end` names another run by the check (same length and time) is put back.
#[test]
fn an_end_of_another_run_at_the_check_puts_the_receipt_back() {
    let mut fs = memory();
    plant(&mut fs, "RUNC", "count", -HOUR_MS, true);
    let mut racing = Racing::new(fs, &file("RUNC"), 0);
    let other = planted("RUNC", "count") + &end_line(&rid("RUND"));
    assert_eq!(other.len(), with_end(&planted("RUNC", "count")).len());
    racing.before_removal = Some(other.into_bytes());
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let RetentionOutcome::Deleted { receipts, .. } = &retained.outcome else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &Vec::<String>::new());
    assert!(exists(
        &w.fs.inner.borrow(),
        &format!("{DIR}/{}", file("RUNC"))
    ));
}

// Round 18, CodeRabbit 2: a head that cannot be judged at the decision is not lost: it still
// counts, is reported, and the next eligible receipt takes its place.
#[test]
fn a_head_unjudged_at_the_decision_still_counts() {
    let mut fs = memory();
    plant(&mut fs, "UNJA", "count", -3 * DAY_MS, true);
    plant(&mut fs, "UNJB", "count", -2 * DAY_MS, true);
    // At its second look (the decision's), A's head becomes one over the member budget.
    let mut racing = Racing::new(fs, &file("UNJA"), 2);
    racing.replace = Some(with_end(&crowded_head("UNJA")).into_bytes());
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 2);
    let RetentionOutcome::Deleted { receipts, .. } = &retained.outcome else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &vec![file("UNJB")]);
    // Round 19, finding 2: it counted at the scan and still counts, so it is reported apart
    // from the heads the scan could not judge, and the step says so.
    assert_eq!(retained.unjudged, Vec::<String>::new());
    assert_eq!(retained.unjudged_counted, vec![file("UNJA")]);
    let step = retained
        .unjudged_step
        .as_ref()
        .expect("a step")
        .as_ref()
        .expect("written");
    let step: Value = serde_json::from_str(step.line.text()).unwrap();
    assert_eq!(step["detail"]["unjudged_counted"], json!([file("UNJA")]));
    assert_eq!(step["detail"]["unjudged"], json!([]));
    let because = step["because"].as_str().unwrap();
    assert!(
        because.contains("still counted") && !because.contains("never counted"),
        "{because}"
    );
    assert!(exists(
        &w.fs.inner.borrow(),
        &format!("{DIR}/{}", file("UNJA"))
    ));
}

// Round 18, CodeRabbit 2, at the final check: a receipt whose head cannot be judged under its
// quarantine name is put back and reported, not lost.
#[test]
fn a_head_unjudged_at_the_check_is_put_back_and_reported() {
    let mut fs = memory();
    plant(&mut fs, "UNJC", "count", -2 * DAY_MS, true);
    let mut racing = Racing::new(fs, &file("UNJC"), 0);
    racing.before_removal = Some(with_end(&crowded_head("UNJC")).into_bytes());
    let mut w = world_on(racing);
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(retained.unjudged, Vec::<String>::new());
    assert_eq!(retained.unjudged_counted, vec![file("UNJC")]);
    assert!(exists(
        &w.fs.inner.borrow(),
        &format!("{DIR}/{}", file("UNJC"))
    ));
}

/// The `end` of `run` padded to exactly `len` bytes, its newline included.
fn end_of_length(run: &str, len: usize) -> String {
    let plain = end_line(run);
    let pad = len - plain.len() - ",\"pad\":\"\"".len();
    let end = plain.replacen(
        ",\"_schema\"",
        &format!(",\"pad\":\"{}\",\"_schema\"", "x".repeat(pad)),
        1,
    );
    assert_eq!(end.len(), len);
    end
}

// Round 18, CodeRabbit 3: an `end` of exactly 8192 bytes, its newline included, fills the window
// retention reads; the newline before it is read too, so it completes a fresh receipt.
#[test]
fn an_end_that_fills_the_window_completes_a_receipt() {
    let mut w = world();
    plant_bytes(
        &mut w.fs,
        &file("FULLEND"),
        (planted("FULLEND", "count") + &end_of_length(&rid("FULLEND"), 8192)).as_bytes(),
        -HOUR_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let RetentionOutcome::Deleted {
        receipts, routes, ..
    } = &retained.outcome
    else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &vec![file("FULLEND")]);
    assert_eq!(routes, &vec![EligibleBy::Completed]);
}

// Round 18, CodeRabbit 3: one byte more is longer than retention reads: not verified, so a fresh
// receipt is in flight.
#[test]
fn an_end_one_byte_past_the_window_is_not_verified() {
    let mut w = world();
    plant_bytes(
        &mut w.fs,
        &file("OVEREND"),
        (planted("OVEREND", "count") + &end_of_length(&rid("OVEREND"), 8193)).as_bytes(),
        -HOUR_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(retained.outcome, RetentionOutcome::InFlight { counted: 2 });
}

// Round 18, CodeRabbit 4: a recovery whose receipt cannot be given back reports its sidecars
// too, stranded by the host error, before it stops.
#[test]
fn a_recovery_that_cannot_give_the_receipt_back_reports_its_sidecars() {
    let mut w = crashed_pass();
    let aside = quarantined(&w.fs.inner.borrow());
    let part = |suffix: &str| {
        aside
            .iter()
            .find(|n| n.strip_suffix(suffix).is_some())
            .unwrap()
            .clone()
    };
    let (held, sidecars) = (part(".held"), part(".sidecars"));
    w.fs.inner
        .get_mut()
        .inject(
            Op::Rename,
            Paths::Exactly(&format!("{DIR}/{held}")),
            Fault::Refuse(FsErrorKind::Other, "eio".into()),
            0,
            None,
        )
        .unwrap();
    let mut run = start(&mut w, tool("count", 2));
    let retained = retain(&mut w, &mut run, 10);
    assert!(
        matches!(retained.outcome, RetentionOutcome::Stopped(_)),
        "{:?}",
        retained.outcome
    );
    let stranded: Vec<(String, StrandCause)> = retained
        .recovery
        .stranded
        .iter()
        .map(|s| (s.quarantined_as.clone(), s.cause))
        .collect();
    assert_eq!(
        stranded,
        vec![
            (held, StrandCause::HostError),
            (sidecars, StrandCause::HostError)
        ]
    );
}

/// A head of exactly `len` bytes, its newline excluded, whose `resolved` holds one long string
/// ending in `tail`.
fn head_of_length(label: &str, len: usize, tail: &str) -> String {
    let short = head_line_for("count", &rid(label)).replacen(
        "\"resolved\":{}",
        &format!("\"resolved\":{{\"big\":\"{tail}\"}}"),
        1,
    );
    let pad = len + 1 - short.len();
    let head = short.replacen("\"big\":\"", &format!("\"big\":\"{}", "x".repeat(pad)), 1);
    assert_eq!(head.len(), len + 1);
    head
}

// Round 18, CodeRabbit 5: a head of exactly 64 MiB is read to its end and judged.
#[test]
fn a_head_of_exactly_64_mib_is_judged() {
    let mut w = world();
    let head = head_of_length("EXACT", 64 * 1024 * 1024, "");
    plant_bytes(
        &mut w.fs,
        &file("EXACT"),
        with_end(&head).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let RetentionOutcome::Deleted { receipts, .. } = &retained.outcome else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &vec![file("EXACT")]);
}

// Round 18, CodeRabbit 5: bytes past 64 MiB are never judged, so an invalid escape just past the
// limit makes the head unjudged and reported, not "not a head".
#[test]
fn a_head_invalid_only_past_64_mib_is_unjudged() {
    let mut w = world();
    // The line's first 64 MiB are a valid prefix, inside a string; its next bytes are `\q`, an
    // escape JSON does not have.
    let limit = 64 * 1024 * 1024;
    let short = head_line_for("count", &rid("PAST")).replacen(
        "\"resolved\":{}",
        "\"resolved\":{\"big\":\"\\q\"}",
        1,
    );
    let at = short.find("\\q").unwrap();
    let head = short.replacen("\\q", &format!("{}\\q", "x".repeat(limit - at)), 1);
    assert_eq!(head.find("\\q"), Some(limit));
    plant_bytes(
        &mut w.fs,
        &file("PAST"),
        with_end(&head).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert_eq!(retained.unjudged, vec![file("PAST")]);
}

// Round 18, CodeRabbit 6: a long `v` after `tool` crosses the first 64 KiB, but the identity
// before it is whole: the head is counted.
#[test]
fn a_long_value_after_the_identity_keeps_the_head_counted() {
    let mut w = world();
    let head = head_line_for("count", &rid("LONGV")).replacen(
        "\"v\":\"1.0.0\"",
        &format!("\"v\":\"{}\"", "1".repeat(70 * 1024)),
        1,
    );
    plant_bytes(
        &mut w.fs,
        &file("LONGV"),
        with_end(&head).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let RetentionOutcome::Deleted { receipts, .. } = &retained.outcome else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &vec![file("LONGV")]);
}

/// The head of `tool` for `label`'s run with as many spaces before `"tool"` as put the byte
/// at `last` of the line's first 64 KiB window at index 65535, and a `resolved` that carries the
/// line past 64 KiB.
fn head_with_tool_at(label: &str, tool: &str, last: &str) -> String {
    let head = head_line_for(tool, &rid(label)).replacen(
        "\"resolved\":{}",
        &format!("\"resolved\":{{\"big\":\"{}\"}}", "x".repeat(70 * 1024)),
        1,
    );
    let at = head.find(last).unwrap() + last.len() - 1;
    let spaces = 64 * 1024 - 1 - at;
    let head = head.replacen(",\"tool\"", &format!(",{}\"tool\"", " ".repeat(spaces)), 1);
    assert_eq!(head.find(last).unwrap() + last.len() - 1, 64 * 1024 - 1);
    head
}

// Round 19, finding 1: a `tool` whose closing quote is the window's last byte is whole: the
// head is this tool's, and is counted.
#[test]
fn a_tool_closed_at_the_window_edge_is_taken() {
    let mut w = world();
    let head = head_with_tool_at("EDGE", "count", "\"tool\":\"count\"");
    plant_bytes(
        &mut w.fs,
        &file("EDGE"),
        with_end(&head).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    let RetentionOutcome::Deleted { receipts, .. } = &retained.outcome else {
        panic!("{:?}", retained.outcome);
    };
    assert_eq!(receipts, &vec![file("EDGE")]);
}

// Round 18, CodeRabbit 6, made sharp by round 19, finding 3: a `tool` that crosses the first
// 64 KiB is not taken in part. The window ends right after `count`, so a reader that took the
// visible part would count another tool's receipt as this tool's.
#[test]
fn a_tool_that_crosses_the_window_is_not_taken() {
    let mut w = world();
    let head = head_with_tool_at("LONGTOOL", "countdown", "\"tool\":\"count");
    plant_bytes(
        &mut w.fs,
        &file("LONGTOOL"),
        with_end(&head).as_bytes(),
        -2 * DAY_MS,
    );
    let mut run = start(&mut w, tool("count", 1));
    let retained = retain(&mut w, &mut run, 1);
    assert_eq!(
        retained.outcome,
        RetentionOutcome::WithinCount { counted: 1 }
    );
    assert!(exists(&w.fs, &format!("{DIR}/{}", file("LONGTOOL"))));
}

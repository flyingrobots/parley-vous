//! `Run::abort` fails closed (spec §5.4): a part of the bundle is reported as left unless its
//! absence is established, on a host that holds no directory open and on one that does. Codex
//! round 7 of flyingrobots/parley-vous#357.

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
    Access, ByteWindow, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata, MonotonicNanos,
    UnixMillis, UnixNanos,
};
use parley_vous_core::write::{Run, SecretSet, StartConfig, reserve_run};

/// The memory filesystem as a host that cannot hold a directory open: the receipt is created,
/// appended to and removed by path. With the flag set, every `remove_file` fails with `Other`
/// before it reaches the memory filesystem, which would otherwise answer `NotFound` for a file
/// that is gone whatever fault is injected.
struct PathOnly(MemoryFilesystem, bool);

impl Filesystem for PathOnly {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.0.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.0.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.0.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.0.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.0.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.0.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.0.create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        false
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.0.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.0.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        if self.1 {
            return Err(FsError::new(
                FsErrorKind::Other,
                "permission denied".to_owned(),
            ));
        }
        self.0.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.0.remove_dir_all(path)
    }
}

fn memory() -> MemoryFilesystem {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    fs
}

/// A run reserved and bootstrapped through `fs`, its head not written.
fn started<F: Filesystem>(fs: &mut F) -> Run {
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let mut streams = MemoryStreams::new();
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::none(),
        early_failure: None,
    };
    let reserved = reserve_run(
        fs,
        &env,
        &mut clock,
        &mut MemoryRandomness::from_seed(5),
        &mut streams,
        &cfg,
    )
    .unwrap();
    Run::new(
        reserved
            .bootstrap(fs, &mut clock, &mut streams, &cfg)
            .unwrap(),
    )
}

fn refuse(fs: &mut MemoryFilesystem, op: Op, path: &str) {
    fs.inject(
        op,
        Paths::Exactly(path),
        Fault::Refuse(FsErrorKind::Other, "permission denied".to_owned()),
        0,
        None,
    )
    .unwrap();
}

#[test]
fn a_receipt_whose_removal_and_look_both_fail_is_reported_as_left() {
    let mut fs = PathOnly(memory(), false);
    let run = started(&mut fs);
    assert_eq!(
        run.started().place.handle,
        None,
        "a host that holds nothing open"
    );
    let path = run.started().place.path.clone();
    refuse(&mut fs.0, Op::RemoveFile, &path);
    refuse(&mut fs.0, Op::Metadata, &path);
    assert_eq!(run.abort(&mut fs), vec![path.clone()]);
    fs.0.clear_faults();
    assert!(fs.0.metadata(&path).is_ok(), "the receipt is still there");
}

#[test]
fn a_receipt_whose_removal_fails_and_that_is_found_gone_is_not_reported() {
    let mut fs = PathOnly(memory(), false);
    let run = started(&mut fs);
    let path = run.started().place.path.clone();
    fs.0.remove_file(&path).unwrap();
    // The remove now fails with NotFound: absence is established.
    assert_eq!(run.abort(&mut fs), Vec::<String>::new());
}

#[test]
fn a_receipt_whose_removal_fails_otherwise_but_that_is_looked_up_gone_is_not_reported() {
    let mut fs = PathOnly(memory(), false);
    let run = started(&mut fs);
    let path = run.started().place.path.clone();
    fs.0.remove_file(&path).unwrap();
    // The remove fails with Other, so abort must look: the look says NotFound, and absence is
    // established.
    fs.1 = true;
    assert_eq!(
        fs.remove_file(&path).map_err(|e| e.kind()),
        Err(FsErrorKind::Other)
    );
    assert_eq!(run.abort(&mut fs), Vec::<String>::new());
}

#[test]
fn a_receipt_removed_by_path_is_not_reported() {
    let mut fs = PathOnly(memory(), false);
    let run = started(&mut fs);
    let path = run.started().place.path.clone();
    assert_eq!(run.abort(&mut fs), Vec::<String>::new());
    assert!(fs.0.metadata(&path).is_err());
}

#[test]
fn a_receipt_the_held_directory_cannot_remove_is_reported_as_left() {
    let mut fs = memory();
    let run = started(&mut fs);
    assert!(
        run.started().place.handle.is_some(),
        "a host that holds the directory open"
    );
    let path = run.started().place.path.clone();
    refuse(&mut fs, Op::RemoveFile, &path);
    refuse(&mut fs, Op::Metadata, &path);
    assert_eq!(run.abort(&mut fs), vec![path]);
}

//! What a start through the bridge says may remain when placement met another writer's receipt
//! (flyingrobots/parley-vous#362, Codex full review of PR #389, finding 2): `StartOutcome.left`
//! can name a path from before the bootstrap line whose owner is not known, and the bridge SDL
//! says so, and that a caller must never delete one. Through the native host of `bridge_world`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod bridge_world;

use bridge_world::{PathOnly, World};
use parley_vous_core::bridge::{Bridge, Host};
use parley_vous_core::port::{
    Access, ByteWindow, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata,
};
use serde_json::Value;

const COUNT: &str = r#"{"tool":"count","version":"0.1.0","commands":[{"name":"count","intent":"count what it is given","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":[],"emits":[{"id":"count.result","version":"1.0.0","schema":{"type":"object"}}]}]}"#;

/// The transcript's path filesystem, where every receipt create fails. The first is beaten by
/// another writer, whose receipt appears at the name; every later one publishes nothing.
struct Raced {
    inner: PathOnly,
    raced: Option<String>,
}

impl Filesystem for Raced {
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
        if !path.contains("/receipts/") {
            return self.inner.create_new(path, bytes, access);
        }
        if self.raced.is_none() {
            self.raced = Some(path.to_owned());
            self.inner.create_new(path, b"B\n", access).unwrap();
            return Err(FsError::new(FsErrorKind::Other, "close failed".into()));
        }
        Err(FsError::new(FsErrorKind::NotFound, "no directory".into()))
    }
    fn creates_anchored(&self) -> bool {
        false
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
fn a_start_that_met_another_writers_receipt_names_it_as_left_and_the_sdl_says_never_delete() {
    let mut world = World::new();
    let mut fs = Raced {
        inner: World::new().fs,
        raced: None,
    };
    let mut host = Host {
        fs: &mut fs,
        env: &world.env,
        clock: &mut world.clock,
        randomness: &mut world.randomness,
        streams: &mut world.streams,
    };
    let answer: Value = serde_json::from_slice(&Bridge::new().start(
        &mut host,
        COUNT.as_bytes(),
        br#"{"argv":["count"]}"#,
    ))
    .unwrap();
    assert_eq!(
        answer["outcome"]["code"], "startup.receipt_unwritable",
        "{answer}"
    );
    let raced = fs.raced.clone().unwrap();
    let left: Vec<&str> = answer["left"]
        .as_array()
        .expect("left is present")
        .iter()
        .map(|path| path.as_str().unwrap())
        .collect();
    assert!(left.contains(&raced.as_str()), "{answer}");
    assert_eq!(
        fs.inner.read(&raced).unwrap(),
        b"B\n",
        "the other writer's receipt is kept"
    );

    // The SDL's description of `left`, as generated.
    let schema: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../generated/bridge/StartOutcome.schema.json"
    )))
    .unwrap();
    let described = schema["properties"]["left"]["description"]
        .as_str()
        .unwrap();
    for words in [
        "before its bootstrap line",
        "owner may not be known",
        "never delete",
    ] {
        assert!(
            described.contains(words),
            "{words:?} is not in {described:?}"
        );
    }
}

/// As [`Raced`], but only the first receipt create fails (beaten by another writer); every later
/// one succeeds, so the run starts under a fresh id.
struct RacedOnce {
    inner: PathOnly,
    raced: Option<String>,
}

impl Filesystem for RacedOnce {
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
        if path.contains("/receipts/") && self.raced.is_none() {
            self.raced = Some(path.to_owned());
            self.inner.create_new(path, b"B\n", access).unwrap();
            return Err(FsError::new(FsErrorKind::Other, "close failed".into()));
        }
        self.inner.create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        false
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
fn a_started_run_names_what_its_placement_left_and_abort_names_it_again() {
    // flyingrobots/parley-vous#392: the run starts under a fresh id, after its first create met
    // another writer's receipt. Both the start and an abort report that path.
    let mut world = World::new();
    let mut fs = RacedOnce {
        inner: World::new().fs,
        raced: None,
    };
    let mut bridge = Bridge::new();
    let answer: Value = {
        let mut host = Host {
            fs: &mut fs,
            env: &world.env,
            clock: &mut world.clock,
            randomness: &mut world.randomness,
            streams: &mut world.streams,
        };
        serde_json::from_slice(&bridge.start(&mut host, COUNT.as_bytes(), br#"{"argv":["count"]}"#))
            .unwrap()
    };
    assert_eq!(answer["outcome"]["code"], "run.started", "{answer}");
    let raced = fs.raced.clone().unwrap();
    let left: Vec<&str> = answer["left"]
        .as_array()
        .expect("left is present on a started run")
        .iter()
        .map(|path| path.as_str().unwrap())
        .collect();
    assert!(left.contains(&raced.as_str()), "{answer}");
    let run = u32::try_from(answer["run"].as_i64().unwrap()).unwrap();
    let aborted: Value = serde_json::from_slice(&bridge.abort(&mut fs, run)).unwrap();
    let left: Vec<&str> = aborted["left"]
        .as_array()
        .expect("left is present")
        .iter()
        .map(|path| path.as_str().unwrap())
        .collect();
    assert!(left.contains(&raced.as_str()), "{aborted}");
    assert_eq!(fs.inner.read(&raced).unwrap(), b"B\n", "never deleted");
}

//! Harness for the explicit-project fixture suite (flyingrobots/parley-vous#630).
//!
//! It writes the hand-written files under `runner/fixtures/explicit-project/` into an RFC 0002
//! project directory and leaves the native worktree's `.parley-vous/` untouched.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test helper, shared by the explicit-project suite, that fails loudly"
)]

use std::path::PathBuf;

use parley_vous_core::memory::{MemoryEnvironment, MemoryFilesystem};
use parley_vous_core::port::{Access, Filesystem, UnixNanos};

/// Native worktree whose writer still uses `.parley-vous/`.
pub const NATIVE_CWD: &str = "/native";
/// Platform state base used by the fixture world.
pub const STATE_BASE: &str = "/state";
/// RFC 0002 §6 project key: SHA-256 hex, never a displayed name.
pub const PROJECT_KEY: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// Golden runner run.
pub const RUN: &str = "01MA6E00000000000000000001";
/// Native run placed by the native writer.
pub const NATIVE_RUN: &str = "01M81NYC9E28S33150VJB00001";
/// UTC day of the fixture history segments.
pub const HISTORY_DAY: &str = "2026-12-18";

/// Explicit project directory under the RFC 0002 state layout.
pub fn project_dir() -> String {
    format!("{STATE_BASE}/parley-vous/projects/{PROJECT_KEY}")
}

/// Receipt path the runner writes under the explicit project directory.
pub fn project_receipt_path() -> String {
    format!("{}/receipts/{RUN}.jsonl", project_dir())
}

/// History segment path under the explicit project directory.
pub fn project_history_path() -> String {
    format!("{}/history/{HISTORY_DAY}.jsonl", project_dir())
}

/// Native default receipt directory.
pub fn native_receipts_dir() -> String {
    format!("{NATIVE_CWD}/.parley-vous/receipts")
}

/// In-memory world with a native worktree, a state base, and an empty project directory tree.
pub struct FixtureWorld {
    /// Filesystem the readers and the native writer share.
    pub fs: MemoryFilesystem,
    /// Environment naming the native working directory and the state base.
    pub env: MemoryEnvironment,
}

impl FixtureWorld {
    /// A world whose project receipts are not yet written.
    pub fn empty() -> Self {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all(NATIVE_CWD, Access::Default).unwrap();
        fs.create_dir_all(&format!("{}/receipts", project_dir()), Access::Default)
            .unwrap();
        fs.create_dir_all(&format!("{}/history", project_dir()), Access::Default)
            .unwrap();
        let mut env = MemoryEnvironment::new(NATIVE_CWD);
        env.set_var("XDG_STATE_HOME", STATE_BASE);
        env.set_home_dir(Some("/home/u"));
        Self { fs, env }
    }

    /// True when `path` exists on the fixture filesystem.
    pub fn exists(&self, path: &str) -> bool {
        self.fs.metadata(path).is_ok()
    }
}

fn fixture_bytes(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../runner/fixtures/explicit-project")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|error| panic!("fixture {name} could not be read: {error}"))
}

fn put(world: &mut FixtureWorld, path: &str, bytes: &[u8]) {
    let dir = path
        .rsplit_once('/')
        .map_or("/", |(dir, _)| if dir.is_empty() { "/" } else { dir });
    world.fs.create_dir_all(dir, Access::Default).unwrap();
    world.fs.create_new(path, bytes, Access::Default).unwrap();
}

/// Materialise the golden explicit-project receipt.
pub fn write_golden_receipt(world: &mut FixtureWorld) {
    put(
        world,
        &project_receipt_path(),
        &fixture_bytes("golden.jsonl"),
    );
}

/// Materialise a project receipt that also carries protocol error and warning records.
pub fn write_mixed_receipt(world: &mut FixtureWorld) {
    put(
        world,
        &project_receipt_path(),
        &fixture_bytes("mixed.jsonl"),
    );
}

/// Materialise project history used by the defect cases. The previous UTC day is left absent.
pub fn write_history_fixtures(world: &mut FixtureWorld) {
    put(
        world,
        &project_history_path(),
        &fixture_bytes("history.jsonl"),
    );
    put(
        world,
        &format!("{}/history/truncated-{HISTORY_DAY}.jsonl", project_dir()),
        &fixture_bytes("truncated.jsonl"),
    );
    put(
        world,
        &format!("{}/history/conflict-{HISTORY_DAY}.jsonl", project_dir()),
        &fixture_bytes("conflict.jsonl"),
    );
}

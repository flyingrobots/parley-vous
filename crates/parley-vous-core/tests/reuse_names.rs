//! The reader's eligibility ruling is an identification and a reading of a receipt's records, and
//! is named so: reuse, never replay (RFC 0001 C6, ruling B6; flyingrobots/parley-vous#568). This
//! holds the Rust public surface to it: no source file of the core (the reader, the bridge with its
//! generated payload types, every other module) or of the adapter crate keeps a retired name of
//! the ruling, whether as a type, a re-export, a field, a method, a module or a serialized key.
//! Prose that uses the word accurately ("reuse eligibility does not establish replayability") is
//! not a name.
#![allow(clippy::expect_used, reason = "test code fails loudly")]

use std::fs;
use std::path::{Path, PathBuf};

use parley_vous_core::bridge::{OpenedBundle, OpenedReuseEligibility};
use parley_vous_core::read::{Bundle, Load, ReuseEligibility, ReuseReason, Ruling};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("the source directory is readable") {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Whether a line keeps a retired name of the ruling: the types, the method and the count by
/// name; `replay` itself only where it is a name (a field read, a field or key declared, a module
/// path or declaration, a serialized key, a file path), never where it is a word of prose.
fn retired_name(line: &str) -> bool {
    const NAMES: [&str; 5] = [
        "Replay",
        "ReplayReason",
        "OpenedReplay",
        "replay_of",
        "replay_unavailable",
    ];
    tokens(line).into_iter().any(|(start, token)| {
        if NAMES.contains(&token) {
            return true;
        }
        if token != "replay" {
            return false;
        }
        let before = line.get(..start).unwrap_or_default();
        let after = line
            .get(start..)
            .and_then(|s| s.strip_prefix(token))
            .unwrap_or_default();
        let prev = before.chars().next_back();
        let quoted = prev == Some('"') && after.starts_with('"');
        let declared = after.trim_start().starts_with(':');
        let module = before.split_whitespace().next_back() == Some("mod");
        quoted || declared || module || matches!(prev, Some('.' | '/'))
    })
}

/// The identifier-shaped tokens of a line, each with its byte offset.
fn tokens(line: &str) -> Vec<(usize, &str)> {
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in line.char_indices().chain([(line.len(), ' ')]) {
        match (is_ident(c), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                if let Some(token) = line.get(s..i) {
                    out.push((s, token));
                }
                start = None;
            }
            _ => {}
        }
    }
    out
}

#[test]
fn the_guard_catches_each_retired_name_and_passes_prose_that_uses_the_word() {
    let caught = [
        "export interface Replay {",
        "import { type Replay } from \"./load.ts\";",
        "pub enum ReplayReason {",
        "use super::replay::{Lookup, Ruling};",
        "mod replay;",
        "    pub replay: Replay,",
        "  replay: { unavailable: true, reasons: [] },",
        "o.bundle?.replay.unavailable",
        "pub fn replay_of(&self, run: &str) -> Option<Replay> {",
        "\"replay_unavailable\": counts.replay_unavailable,",
        "{\"replay\":{\"unavailable\":true}}",
        "pub struct OpenedReplay {",
        "see crates/parley-vous-core/src/read/replay.rs",
    ];
    let passed = [
        "// Reuse eligibility does not establish replayability.",
        "/// A reader MUST NOT replay from a receipt that carries `redacted` (spec §5.3).",
        "// the run cannot be replayed, and it still opens",
        "    pub reuse: ReuseEligibility,",
    ];
    let missed: Vec<&str> = caught.into_iter().filter(|l| !retired_name(l)).collect();
    let flagged: Vec<&str> = passed.into_iter().filter(|l| retired_name(l)).collect();
    assert_eq!((missed, flagged), (Vec::new(), Vec::new()));
}

#[test]
fn no_source_file_of_the_rust_public_surface_keeps_a_retired_name() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = manifest.parent().expect("the core sits in crates/");
    let mut files = Vec::new();
    sources(&manifest.join("src"), &mut files);
    sources(&crates.join("parley-vous").join("src"), &mut files);
    let mut offenders = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).expect("a source file is readable");
        for (i, line) in text.lines().enumerate() {
            if retired_name(line) {
                offenders.push(format!(
                    "{}:{}: {}",
                    file.strip_prefix(crates).unwrap_or(file).display(),
                    i + 1,
                    line.trim()
                ));
            }
        }
    }
    assert_eq!(offenders, Vec::<String>::new());
}

#[test]
fn the_ruling_is_reached_by_its_reuse_names() {
    // Each name stands in a type position, so a name the rename missed fails to compile.
    fn of_bundle(b: &Bundle) -> &ReuseEligibility {
        &b.reuse
    }
    fn of_ruling(r: &Ruling) -> &ReuseEligibility {
        &r.reuse
    }
    fn of_load(l: &Load, run: &str) -> Option<ReuseEligibility> {
        l.reuse_of(run)
    }
    fn of_bridge(b: &OpenedBundle) -> &OpenedReuseEligibility {
        &b.reuse
    }
    let _ = (of_bundle, of_ruling, of_load, of_bridge);
    assert_eq!(ReuseReason::NoEnd.as_str(), "receipt.no_end");
}

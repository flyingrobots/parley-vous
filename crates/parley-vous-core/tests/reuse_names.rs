//! The reader's eligibility ruling is an identification and a reading of a receipt's records, and
//! is named so: reuse, never replay (RFC 0001 C6, ruling B6; flyingrobots/parley-vous#568). This
//! holds the core's public surface to it: the reader's modules, the bridge (its generated payload
//! types included) and the crate root, with the documentation on them, say "replay" nowhere, so a
//! renamed export, a re-export or a doc comment on the surface cannot keep the old word.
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

#[test]
fn no_file_of_the_core_s_public_reader_surface_says_replay() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![root.join("lib.rs")];
    sources(&root.join("read"), &mut files);
    sources(&root.join("bridge"), &mut files);
    let mut offenders = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).expect("a source file is readable");
        for (i, line) in text.lines().enumerate() {
            if line.to_ascii_lowercase().contains("replay") {
                offenders.push(format!(
                    "{}:{}: {}",
                    file.strip_prefix(&root).unwrap_or(file).display(),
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

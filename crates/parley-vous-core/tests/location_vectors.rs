//! The state-key vectors, `conformance/locations/state-keys.jsonl` (spec §5): each case is a
//! canonical repository root and the key a writer or reader derives for it. The core derives the
//! key of a root that does not exist in the in-memory filesystem (so its canonical path is itself).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]

mod read_common;

use parley_vous_core::read::state_receipt_dir;
use read_common::world;
use serde_json::Value;

fn cases() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conformance/locations/state-keys.jsonl"
    );
    std::fs::read_to_string(path)
        .expect("the vectors file")
        .lines()
        .map(|l| serde_json::from_str(l).expect("a case"))
        .collect()
}

#[test]
fn every_root_has_the_key_the_file_gives_it() {
    let (fs, mut env) = world();
    env.set_var("XDG_STATE_HOME", "/state");
    let cases = cases();
    assert!(cases.len() >= 15);
    for case in &cases {
        let root = case["root"].as_str().unwrap();
        let key = case["key"].as_str().unwrap();
        let got = state_receipt_dir(&fs, &env, Some(root)).unwrap().unwrap();
        assert_eq!(
            got,
            format!("/state/parley-vous/{key}/receipts"),
            "{}",
            case["name"]
        );
        if let Some(path) = std::env::var_os("PARLEY_VECTORS_REPORT") {
            use std::io::Write;
            let mut out = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap();
            writeln!(
                out,
                "rust-locations\t{}\t{key}",
                case["name"].as_str().unwrap()
            )
            .unwrap();
        }
    }
}

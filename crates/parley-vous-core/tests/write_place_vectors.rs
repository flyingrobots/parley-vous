//! The state-key vectors (`conformance/locations/state-keys.jsonl`, spec §5) through the writer:
//! each case is a canonical repository root, and a receipt the writer places in the state
//! directory for that root lands in `<base>/parley-vous/<key>/receipts`, so the writer and the
//! reader, which both read this file, cannot derive different keys.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{Fault, MemoryEnvironment, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::{FsErrorKind, UnixNanos};
use parley_vous_core::read::Where;
use parley_vous_core::write::{RunId, SecretSet, place_receipt};
use serde_json::Value;

const RUN: &str = "01M81NYC9E28S33150VJB00001";

#[test]
fn the_writer_places_each_root_where_the_vectors_say() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conformance/locations/state-keys.jsonl"
    );
    let text = std::fs::read_to_string(path).expect("the vectors file");
    let mut count = 0;
    for line in text.lines() {
        let case: Value = serde_json::from_str(line).unwrap();
        let (root, key) = (
            case["root"].as_str().unwrap(),
            case["key"].as_str().unwrap(),
        );
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        let mut env = MemoryEnvironment::new(root);
        env.set_var("XDG_STATE_HOME", "/state");
        // The repository location is made unusable, so the state location is the one placed.
        let dir = if root == "/" {
            String::from("/.parley-vous")
        } else {
            format!("{root}/.parley-vous")
        };
        fs.inject(
            Op::CreateDirAll,
            Paths::Under(&dir),
            Fault::Refuse(FsErrorKind::Other, "denied".into()),
            0,
            None,
        )
        .unwrap();
        let placed = place_receipt(
            &mut fs,
            &env,
            &RunId::parse(RUN).unwrap(),
            &SecretSet::none(),
        )
        .unwrap();
        assert_eq!(placed.kind, Where::State, "{}", case["name"]);
        assert_eq!(
            placed.path,
            format!("/state/parley-vous/{key}/receipts/{RUN}.jsonl"),
            "{}",
            case["name"]
        );
        count += 1;
        if let Some(report) = std::env::var_os("PARLEY_VECTORS_REPORT") {
            use std::io::Write;
            let mut out = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(report)
                .unwrap();
            writeln!(
                out,
                "rust-writer-locations\t{}\t{key}",
                case["name"].as_str().unwrap()
            )
            .unwrap();
        }
    }
    assert!(count >= 15, "{count} vectors");
}

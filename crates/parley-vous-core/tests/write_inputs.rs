//! Inputs and `inv` (spec §2.2): the TypeScript writer's rows PE-2a to PE-2k, PE-14f, PE-19a,
//! PE-19b, PE-35i and the tree half of PE-40a, run against the in-memory filesystem.
//!
//! The adapter's halves stay the adapter's (a Node `Buffer`, `TypeError`); here the same rules are
//! a typed [`InputError`].

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::digest::sha256_hex;
use parley_vous_core::memory::{MemoryClock, MemoryFilesystem, MemoryRandomness};
use parley_vous_core::messages::{InputDescriptor, ReceiptInputs, from_line};
use parley_vous_core::port::{
    Access, ByteWindow, DirHandle, EntryKind, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata,
    MonotonicNanos, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    DeclaredInput, INPUT_DIGESTED_AT_END, INPUT_UNREAD, INPUT_UNREADABLE, InputError, Inputs,
    LineWriter, MAX_TREE_DEPTH, Question, RunId, Scrub, SecretSet, check_line, digest_input,
    digest_tree,
};
use serde_json::{Map, Value, json};

const CWD: &str = "/work";

fn fs() -> MemoryFilesystem {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(1));
    fs.create_dir_all(CWD, Access::Default).unwrap();
    fs
}

fn put(fs: &mut MemoryFilesystem, path: &str, bytes: &str) {
    let dir = path.rsplit_once('/').unwrap().0;
    if !dir.is_empty() {
        fs.create_dir_all(dir, Access::Default).unwrap();
    }
    if fs.metadata(path).is_ok() {
        fs.remove_file(path).unwrap();
    }
    fs.create_new(path, bytes.as_bytes(), Access::Default)
        .unwrap();
}

fn file(path: &str) -> DeclaredInput {
    DeclaredInput {
        path: path.into(),
        role: None,
        exclude: vec![],
        digest_at_end: false,
    }
}

fn role(path: &str, role: &str) -> DeclaredInput {
    DeclaredInput {
        role: Some(role.into()),
        ..file(path)
    }
}

fn resolved() -> Map<String, Value> {
    json!({"command": "count", "args": ["a.txt"]})
        .as_object()
        .unwrap()
        .clone()
}

fn question(resolved: &Map<String, Value>) -> Question<'_> {
    Question {
        tool: "t",
        version: "0.0.1",
        command: "count",
        resolved,
    }
}

fn settle(
    fs: &mut MemoryFilesystem,
    declared: Vec<DeclaredInput>,
    secrets: &[&str],
) -> (Vec<InputDescriptor>, Option<String>) {
    let mut inputs = Inputs::new(CWD, declared, SecretSet::new(secrets.iter().copied())).unwrap();
    let resolved = resolved();
    let settled = inputs.settle(fs, &question(&resolved)).unwrap().unwrap();
    (settled.inputs().to_vec(), settled.inv().map(String::from))
}

/// The record as the run writes it: after the bootstrap line, which takes `seq` 0.
fn line_of(record: &parley_vous_core::write::Record) -> String {
    line_with_secrets(record, SecretSet::none())
}

/// As [`line_of`], through a writer that holds `secrets`, as the run's does.
fn line_with_secrets(record: &parley_vous_core::write::Record, secrets: SecretSet) -> String {
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut writer = LineWriter::new(run, secrets);
    let first = parley_vous_core::write::Record::parse(
        r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#,
    )
    .unwrap();
    writer
        .line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    writer
        .line(&mut clock, record, &Scrub::Writer { verbatim: &[] })
        .unwrap()
        .text()
        .to_owned()
}

fn digest(text: &str) -> String {
    sha256_hex(text.as_bytes())
}

#[test]
fn pe_2a_the_same_inputs_give_the_same_inv() {
    let mut a = fs();
    put(&mut a, "/work/a.txt", "hello");
    let first = settle(&mut a, vec![file("a.txt")], &[]);
    let second = settle(&mut a, vec![file("a.txt")], &[]);
    assert!(first.1.is_some());
    assert_eq!(first, second);
    assert_eq!(first.0[0].sha256.as_deref(), Some(digest("hello").as_str()));
}

#[test]
fn pe_2b_editing_one_input_byte_changes_inv() {
    let mut a = fs();
    put(&mut a, "/work/a.txt", "hello");
    let before = settle(&mut a, vec![file("a.txt")], &[]).1;
    put(&mut a, "/work/a.txt", "hellp");
    let after = settle(&mut a, vec![file("a.txt")], &[]).1;
    assert!(before.is_some() && after.is_some());
    assert_ne!(before, after);
}

#[test]
fn pe_2c_with_no_inputs_inv_is_known_at_the_bootstrap_line_and_settling_emits_nothing() {
    let resolved = resolved();
    let q = question(&resolved);
    let inv = q.inv(&SecretSet::none(), &[]).unwrap();
    // The identity pinned by the TypeScript writer for this question (inv-pinned.jsonl).
    let plain = json!({"command": "count", "args": []})
        .as_object()
        .unwrap()
        .clone();
    let pinned = question(&plain).inv(&SecretSet::none(), &[]).unwrap();
    assert_eq!(
        pinned.as_deref(),
        Some("7fb511024de69c464034facb3a1b209ae0879523e20c6bdb0753443e8ac82a54")
    );
    assert_eq!(inv.as_deref().map(str::len), Some(64));
    let mut inputs = Inputs::new(CWD, vec![], SecretSet::none()).unwrap();
    assert!(inputs.settle(&mut fs(), &q).unwrap().is_none());
}

#[test]
fn pe_2d_declared_inputs_settle_into_a_receipt_inputs_record_with_inv() {
    let mut a = fs();
    put(&mut a, "/work/a.txt", "hello");
    let mut inputs = Inputs::new(CWD, vec![file("a.txt")], SecretSet::none()).unwrap();
    let resolved = resolved();
    let settled = inputs
        .settle(&mut a, &question(&resolved))
        .unwrap()
        .unwrap();
    let record = settled.record().unwrap();
    assert_eq!(record.event(), "receipt.inputs");
    let text = line_of(&record);
    check_line(&text).unwrap();
    let message: ReceiptInputs = from_line(&text).unwrap();
    assert_eq!(
        message.inputs[0].sha256.as_deref(),
        Some(digest("hello").as_str())
    );
    assert_eq!(message.inv.as_deref(), settled.inv());
    assert!(message.inv.is_some());
}

#[test]
fn pe_2d_a_second_settlement_is_nothing() {
    let mut a = fs();
    put(&mut a, "/work/a.txt", "hello");
    let mut inputs = Inputs::new(CWD, vec![file("a.txt")], SecretSet::none()).unwrap();
    let resolved = resolved();
    assert!(
        inputs
            .settle(&mut a, &question(&resolved))
            .unwrap()
            .is_some()
    );
    assert!(
        inputs
            .settle(&mut a, &question(&resolved))
            .unwrap()
            .is_none()
    );
}

#[test]
fn pe_2e_a_missing_input_is_recorded_unreadable_and_there_is_no_inv() {
    let (inputs, inv) = settle(&mut fs(), vec![file("gone.txt")], &[]);
    assert_eq!(inputs[0].error.as_deref(), Some(INPUT_UNREADABLE));
    assert_eq!(inputs[0].sha256, None);
    assert_eq!(inv, None);
    // The record is still a valid line.
    let mut inputs = Inputs::new(CWD, vec![file("gone.txt")], SecretSet::none()).unwrap();
    let resolved = resolved();
    let record = inputs
        .settle(&mut fs(), &question(&resolved))
        .unwrap()
        .unwrap()
        .record()
        .unwrap();
    let text = line_of(&record);
    check_line(&text).unwrap();
    assert!(!text.contains("\"inv\""));
}

#[test]
fn pe_2f_a_declared_secret_that_differs_gives_the_same_inv() {
    let mut a = fs();
    put(&mut a, "/work/a.txt", "hello");
    let mut with = |secret: &str| {
        let resolved =
            json!({"command": "count", "token": secret, "note": format!("uses {secret}")})
                .as_object()
                .unwrap()
                .clone();
        let mut inputs = Inputs::new(CWD, vec![file("a.txt")], SecretSet::new([secret])).unwrap();
        inputs
            .settle(&mut a, &question(&resolved))
            .unwrap()
            .unwrap()
            .inv()
            .map(String::from)
    };
    let one = with("hunter2-aaaa");
    assert!(one.is_some());
    assert_eq!(one, with("correct-horse"));
}

#[test]
fn pe_2g_an_input_the_program_could_not_read_stays_unread_though_the_file_appears() {
    let mut a = fs();
    let mut inputs =
        Inputs::new(CWD, vec![file("a.txt"), file("b.txt")], SecretSet::none()).unwrap();
    inputs.unreadable("a.txt", None).unwrap();
    inputs.unreadable("b.txt", Some("tool.lost_it")).unwrap();
    put(&mut a, "/work/a.txt", "now it exists");
    put(&mut a, "/work/b.txt", "and this");
    let resolved = resolved();
    let settled = inputs
        .settle(&mut a, &question(&resolved))
        .unwrap()
        .unwrap();
    assert_eq!(settled.inputs()[0].error.as_deref(), Some(INPUT_UNREADABLE));
    assert_eq!(settled.inputs()[1].error.as_deref(), Some("tool.lost_it"));
    assert!(settled.inputs().iter().all(|i| i.sha256.is_none()));
    assert_eq!(settled.inv(), None);
}

#[test]
fn pe_2g_unreadable_refuses_an_undeclared_path_a_bad_code_and_a_settled_run() {
    let mut inputs = Inputs::new(CWD, vec![file("a.txt")], SecretSet::none()).unwrap();
    assert_eq!(
        inputs.unreadable("other.txt", None),
        Err(InputError::NotDeclared)
    );
    assert_eq!(
        inputs.unreadable("a.txt", Some("Bad")),
        Err(InputError::BadCode)
    );
    assert_eq!(
        inputs.unreadable("a.txt", Some("nodots")),
        Err(InputError::BadCode)
    );
    let resolved = resolved();
    inputs.settle(&mut fs(), &question(&resolved)).unwrap();
    assert_eq!(inputs.unreadable("a.txt", None), Err(InputError::Settled));
}

#[test]
fn pe_2g_a_code_that_holds_a_secret_is_replaced_by_the_writers_own() {
    let mut inputs = Inputs::new(CWD, vec![file("a.txt")], SecretSet::new(["s3cr3t"])).unwrap();
    inputs.unreadable("a.txt", Some("tool.s3cr3t")).unwrap();
    let resolved = resolved();
    let settled = inputs
        .settle(&mut fs(), &question(&resolved))
        .unwrap()
        .unwrap();
    assert_eq!(settled.inputs()[0].error.as_deref(), Some(INPUT_UNREADABLE));
}

#[test]
fn pe_2h_a_file_read_and_then_rewritten_is_recorded_as_the_bytes_read() {
    let mut a = fs();
    put(&mut a, "/work/a.txt", "hello");
    let mut inputs = Inputs::new(CWD, vec![file("a.txt")], SecretSet::none()).unwrap();
    let mut bytes = inputs.read_input(&a, "a.txt").unwrap();
    assert_eq!(bytes, b"hello");
    // The caller changes the buffer and the file; neither moves the digest.
    bytes[0] = b'J';
    put(&mut a, "/work/a.txt", "rewritten");
    let resolved = resolved();
    let settled = inputs
        .settle(&mut a, &question(&resolved))
        .unwrap()
        .unwrap();
    assert_eq!(
        settled.inputs()[0].sha256.as_deref(),
        Some(digest("hello").as_str())
    );
    // Equal to a run that read the same bytes and left the file alone.
    let mut still = fs();
    put(&mut still, "/work/a.txt", "hello");
    assert_eq!(
        settled.inv().map(String::from),
        settle(&mut still, vec![file("a.txt")], &[]).1
    );
}

#[test]
fn pe_2i_a_declared_file_never_read_through_the_writer_is_digested_at_settlement() {
    let mut a = fs();
    put(&mut a, "/work/a.txt", "hello");
    let mut inputs = Inputs::new(CWD, vec![file("a.txt")], SecretSet::none()).unwrap();
    // The handler reads it itself and rewrites it; the writer sees the file as it is then.
    put(&mut a, "/work/a.txt", "rewritten");
    let resolved = resolved();
    let settled = inputs
        .settle(&mut a, &question(&resolved))
        .unwrap()
        .unwrap();
    assert_eq!(
        settled.inputs()[0].sha256.as_deref(),
        Some(digest("rewritten").as_str())
    );
}

#[test]
fn pe_2j_reading_a_missing_file_returns_the_port_error_and_records_it_unreadable() {
    let mut a = fs();
    let mut inputs = Inputs::new(CWD, vec![file("a.txt")], SecretSet::none()).unwrap();
    let error = inputs.read_input(&a, "a.txt").unwrap_err();
    assert!(matches!(error, InputError::Read(_)));
    put(&mut a, "/work/a.txt", "it appears before end");
    let resolved = resolved();
    let settled = inputs
        .settle(&mut a, &question(&resolved))
        .unwrap()
        .unwrap();
    assert_eq!(settled.inputs()[0].error.as_deref(), Some(INPUT_UNREADABLE));
    assert_eq!(settled.inputs()[0].sha256, None);
    assert_eq!(settled.inv(), None);
}

#[test]
fn pe_2k_read_input_resolves_and_keeps_its_digest_and_refuses_what_it_cannot_record() {
    let mut a = fs();
    put(&mut a, "/work/rel.txt", "relative");
    put(&mut a, "/elsewhere/abs.txt", "absolute");
    let mut inputs = Inputs::new(
        CWD,
        vec![
            file("rel.txt"),
            file("/elsewhere/abs.txt"),
            role("-", "stdin"),
            role("dir", "tree"),
        ],
        SecretSet::none(),
    )
    .unwrap();
    assert_eq!(inputs.read_input(&a, "rel.txt").unwrap(), b"relative");
    assert_eq!(
        inputs.read_input(&a, "/elsewhere/abs.txt").unwrap(),
        b"absolute"
    );
    assert_eq!(
        inputs.read_input(&a, "nowhere.txt"),
        Err(InputError::NotDeclared)
    );
    assert_eq!(inputs.read_input(&a, "-"), Err(InputError::IsStdin));
    assert_eq!(inputs.read_input(&a, "dir"), Err(InputError::IsTree));
    assert_eq!(
        inputs.supply("nowhere.txt", b"x"),
        Err(InputError::NotDeclared)
    );
    inputs.supply("-", b"piped").unwrap();
    // The last of read_input, supply and unreadable for a path is the record.
    inputs.unreadable("rel.txt", None).unwrap();
    inputs.read_input(&a, "rel.txt").unwrap();
    put(&mut a, "/work/dir/x", "x");
    let resolved = resolved();
    let settled = inputs
        .settle(&mut a, &question(&resolved))
        .unwrap()
        .unwrap();
    let got = settled.inputs();
    assert_eq!(got[0].sha256.as_deref(), Some(digest("relative").as_str()));
    assert_eq!(got[1].sha256.as_deref(), Some(digest("absolute").as_str()));
    assert_eq!(got[2].sha256.as_deref(), Some(digest("piped").as_str()));
    assert!(got[3].sha256.is_some());
    // After settlement every one is refused.
    assert_eq!(inputs.read_input(&a, "rel.txt"), Err(InputError::Settled));
    assert_eq!(inputs.supply("-", b"late"), Err(InputError::Settled));
}

#[test]
fn pe_2k_a_later_supply_replaces_a_read_and_the_last_record_wins() {
    let mut a = fs();
    put(&mut a, "/work/a.txt", "read");
    let mut inputs = Inputs::new(CWD, vec![file("a.txt")], SecretSet::none()).unwrap();
    inputs.read_input(&a, "a.txt").unwrap();
    inputs.supply("a.txt", b"supplied").unwrap();
    let resolved = resolved();
    let settled = inputs
        .settle(&mut a, &question(&resolved))
        .unwrap()
        .unwrap();
    assert_eq!(
        settled.inputs()[0].sha256.as_deref(),
        Some(digest("supplied").as_str())
    );
}

#[test]
fn pe_14f_a_secret_in_a_declared_input_path_stays_out_of_inv_and_the_receipt() {
    let with = |secret: &str| {
        let mut a = fs();
        let path = format!("{secret}.txt");
        put(&mut a, &format!("/work/{path}"), "same bytes");
        let mut inputs = Inputs::new(CWD, vec![file(&path)], SecretSet::new([secret])).unwrap();
        let resolved = resolved();
        let settled = inputs
            .settle(&mut a, &question(&resolved))
            .unwrap()
            .unwrap();
        (
            settled.inv().map(String::from),
            settled.inputs()[0].path.clone(),
        )
    };
    let (inv_a, path_a) = with("hunter2-aa");
    let (inv_b, path_b) = with("correct-horse");
    assert!(inv_a.is_some());
    assert_eq!(inv_a, inv_b);
    assert_eq!(path_a, "[redacted].txt");
    assert_eq!(path_b, "[redacted].txt");
}

fn tree_fs() -> MemoryFilesystem {
    let mut a = fs();
    put(&mut a, "/work/src/a.rs", "a");
    put(&mut a, "/work/src/b/c.rs", "c");
    put(&mut a, "/work/src/secret.pem", "key one");
    put(&mut a, "/work/src/.parley-vous/receipts/r.jsonl", "receipt");
    a
}

fn tree(a: &mut MemoryFilesystem, exclude: &[&str]) -> String {
    let exclude: Vec<String> = exclude.iter().map(|e| (*e).to_owned()).collect();
    digest_tree(a, "/work/src", &exclude, &SecretSet::none()).unwrap()
}

#[test]
fn pe_19a_a_tree_skips_state_and_honours_exclude_and_follows_content() {
    let mut a = tree_fs();
    let base = tree(&mut a, &["secret.pem"]);
    assert_eq!(base, tree(&mut a, &["secret.pem"]));
    // An edit to the excluded file does not move it; an edit to another file does.
    put(&mut a, "/work/src/secret.pem", "key two");
    assert_eq!(base, tree(&mut a, &["secret.pem"]));
    put(&mut a, "/work/src/a.rs", "changed");
    assert_ne!(base, tree(&mut a, &["secret.pem"]));
    // Excluding a directory excludes what is under it; a trailing slash is the same entry.
    let mut b = tree_fs();
    let without_dir = tree(&mut b, &["b/"]);
    put(&mut b, "/work/src/b/c.rs", "edited");
    assert_eq!(without_dir, tree(&mut b, &["b"]));
    // Excluded or not, a file differs in the digest only if it is counted.
    assert_ne!(
        tree(&mut tree_fs(), &[]),
        tree(&mut tree_fs(), &["secret.pem"])
    );
}

#[test]
fn pe_19a_a_declared_tree_input_digests_through_digest_input_and_excludes_by_declaration() {
    let mut a = tree_fs();
    let declared = DeclaredInput {
        exclude: vec!["secret.pem".into()],
        ..role("src", "tree")
    };
    let got = digest_input(&mut a, CWD, &declared, None, &SecretSet::none());
    assert_eq!(
        got.sha256.as_deref(),
        Some(tree(&mut a, &["secret.pem"]).as_str())
    );
    // A directory without the role is a tree as well.
    let plain = digest_input(&mut a, CWD, &file("src"), None, &SecretSet::none());
    assert_eq!(plain.sha256.as_deref(), Some(tree(&mut a, &[]).as_str()));
    // A tree that is a file is unreadable.
    let mut b = fs();
    put(&mut b, "/work/f", "x");
    assert_eq!(
        digest_input(&mut b, CWD, &role("f", "tree"), None, &SecretSet::none())
            .error
            .as_deref(),
        Some(INPUT_UNREADABLE)
    );
}

#[test]
fn pe_19a_the_tree_digest_is_the_sorted_listing_whatever_order_the_port_lists() {
    // The memory filesystem lists in descending order, deliberately. Files whose sorted order
    // differs from that, and from the order they were created in:
    let mut a = fs();
    for name in ["b", "a.txt", "a/x", "a/y", "Z"] {
        put(&mut a, &format!("/work/t/{name}"), name);
    }
    let mut expected = Vec::new();
    // Full relative paths sorted by UTF-16 code unit: Z, a.txt, a/x, a/y, b ('.' < '/').
    for name in ["Z", "a.txt", "a/x", "a/y", "b"] {
        expected.extend_from_slice(name.as_bytes());
        expected.push(0);
        expected.extend_from_slice(sha256_hex(name.as_bytes()).as_bytes());
        expected.push(b'\n');
    }
    assert_eq!(
        digest_tree(&mut a, "/work/t", &[], &SecretSet::none()).unwrap(),
        sha256_hex(&expected)
    );
}

#[test]
fn pe_19a_an_unreadable_entry_or_a_directory_loop_makes_the_tree_unreadable() {
    let mut a = tree_fs();
    a.symlink("/work/src/b/up", "/work/src").unwrap();
    assert!(digest_tree(&mut a, "/work/src", &[], &SecretSet::none()).is_err());
    let mut dangling = tree_fs();
    dangling
        .symlink("/work/src/dangling", "/work/nowhere")
        .unwrap();
    assert!(digest_tree(&mut dangling, "/work/src", &[], &SecretSet::none()).is_err());
    assert_eq!(
        digest_input(
            &mut dangling,
            CWD,
            &role("src", "tree"),
            None,
            &SecretSet::none()
        )
        .error
        .as_deref(),
        Some(INPUT_UNREADABLE)
    );
}

#[test]
fn pe_19b_a_supplied_stdin_is_digested_and_an_absolute_path_resolves() {
    let mut a = fs();
    put(&mut a, "/abs/in.txt", "absolute");
    let stdin = digest_input(
        &mut a,
        CWD,
        &role("-", "stdin"),
        Some(b"piped"),
        &SecretSet::none(),
    );
    assert_eq!(stdin.sha256.as_deref(), Some(digest("piped").as_str()));
    let absolute = digest_input(&mut a, CWD, &file("/abs/in.txt"), None, &SecretSet::none());
    assert_eq!(
        absolute.sha256.as_deref(),
        Some(digest("absolute").as_str())
    );
    let (inputs, inv) = {
        let mut inputs = Inputs::new(
            CWD,
            vec![role("-", "stdin"), file("/abs/in.txt")],
            SecretSet::none(),
        )
        .unwrap();
        inputs.supply("-", b"piped").unwrap();
        let resolved = resolved();
        let settled = inputs
            .settle(&mut a, &question(&resolved))
            .unwrap()
            .unwrap();
        (settled.inputs().to_vec(), settled.inv().map(String::from))
    };
    assert!(inputs.iter().all(|i| i.sha256.is_some()));
    assert!(inv.is_some());
}

#[test]
fn pe_19b_a_stdin_nobody_supplied_is_unread() {
    let got = digest_input(
        &mut fs(),
        CWD,
        &role("-", "stdin"),
        None,
        &SecretSet::none(),
    );
    assert_eq!(got.error.as_deref(), Some(INPUT_UNREAD));
    assert_eq!(got.sha256, None);
}

fn pinned(preimage: &Value) -> Option<String> {
    let resolved = preimage["resolved"].as_object().unwrap();
    let inputs: Vec<InputDescriptor> = preimage["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| serde_json::from_value(i.clone()).unwrap())
        .collect();
    Question {
        tool: preimage["tool"].as_str().unwrap(),
        version: preimage["v"].as_str().unwrap(),
        command: preimage["command"].as_str().unwrap(),
        resolved,
    }
    .inv(&SecretSet::none(), &inputs)
    .unwrap()
}

#[test]
fn pe_35i_the_identities_the_typescript_writer_pinned_are_reproduced() {
    // `packages/parley-vous/test/write/fixtures/inv-pinned.jsonl`, the `computeInv` lines.
    let one_file = json!({"tool": "t", "v": "0.0.1", "command": "count",
        "resolved": {"command": "count", "args": ["a.txt"]},
        "inputs": [{"path": "a.txt", "sha256": "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"}]});
    assert_eq!(
        pinned(&one_file).as_deref(),
        Some("ccbda1cedb572812b81b010d85e48be0e7e988fbbfa938d9c65e5e056f3b4fb4")
    );
    let role_and_tree = json!({"tool": "footprint", "v": "1.2.3", "command": "report",
        "resolved": {"command": "report", "range": "main..HEAD", "depth": 2, "ratio": 0.25},
        "inputs": [
            {"path": "-", "role": "stdin", "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"},
            {"path": "src", "role": "tree", "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}]});
    assert_eq!(
        pinned(&role_and_tree).as_deref(),
        Some("8f14fef1e7bf83d22385aa1231c2e0f25ced93bec014804da7df791a62341535")
    );
    let unread = json!({"tool": "t", "v": "0.0.1", "command": "count", "resolved": {},
        "inputs": [{"path": "a.txt", "error": "input.unreadable"}]});
    assert_eq!(pinned(&unread), None);
}

#[test]
fn pe_35i_an_integer_beyond_the_safe_range_keeps_its_digits_in_the_identity() {
    let make = |n: &str| {
        let text = format!(r#"{{"command":"count","n":{n}}}"#);
        let resolved: Map<String, Value> = serde_json::from_str(&text).unwrap();
        question(&resolved)
            .inv(&SecretSet::none(), &[])
            .unwrap()
            .unwrap()
    };
    // One apart, past 2^53: two identities, each the SHA-256 of the literal canonical text.
    let (a, b) = (make("9007199254740993"), make("9007199254740992"));
    assert_ne!(a, b);
    assert_eq!(
        a,
        sha256_hex(
            br#"{"command":"count","inputs":[],"resolved":{"command":"count","n":9007199254740993},"tool":"t","v":"0.0.1"}"#
        )
    );
    // The same integer spelt as a number with an exponent is the same identity.
    assert_eq!(make("9.007199254740993e15"), a);
}

#[test]
fn pe_40a_a_tree_digest_skips_a_state_directory_and_counts_a_legacy_one_as_content() {
    let mut a = fs();
    put(&mut a, "/work/t/a", "a");
    let bare = digest_tree(&mut a, "/work/t", &[], &SecretSet::none()).unwrap();
    // A file under .parley-vous/receipts/, at any depth, is not content.
    put(&mut a, "/work/t/.parley-vous/receipts/r.jsonl", "receipt");
    put(&mut a, "/work/t/sub/.parley-vous/x", "x");
    put(&mut a, "/work/t/sub/keep", "k");
    let with_state = digest_tree(&mut a, "/work/t", &[], &SecretSet::none()).unwrap();
    let mut b = fs();
    put(&mut b, "/work/t/a", "a");
    put(&mut b, "/work/t/sub/keep", "k");
    assert_eq!(
        with_state,
        digest_tree(&mut b, "/work/t", &[], &SecretSet::none()).unwrap()
    );
    assert_ne!(with_state, bare);
    // A .parley directory is content.
    let mut c = fs();
    put(&mut c, "/work/t/a", "a");
    put(&mut c, "/work/t/.parley/receipts/r.jsonl", "old");
    assert_ne!(
        digest_tree(&mut c, "/work/t", &[], &SecretSet::none()).unwrap(),
        bare
    );
}

#[test]
fn the_inv_ignores_where_the_run_was() {
    let mut a = fs();
    put(&mut a, "/work/a.txt", "hello");
    let mut other = MemoryFilesystem::new(UnixNanos::new(99));
    other.create_dir_all("/elsewhere", Access::Default).unwrap();
    other
        .append("/elsewhere/x", b"", IfAbsent::Create(Access::Default))
        .unwrap();
    put(&mut other, "/elsewhere/a.txt", "hello");
    let here = settle(&mut a, vec![file("a.txt")], &[]).1;
    let mut inputs = Inputs::new("/elsewhere", vec![file("a.txt")], SecretSet::none()).unwrap();
    let resolved = resolved();
    let there = inputs
        .settle(&mut other, &question(&resolved))
        .unwrap()
        .unwrap()
        .inv()
        .map(String::from);
    assert_eq!(here, there);
}

// Codex review of flyingrobots/parley-vous#293, round 1.

#[test]
fn a_link_inside_a_tree_makes_the_tree_unreadable_so_it_cannot_bypass_an_exclusion() {
    // Spec §2.2: a credential's contents MUST NOT contribute to a directory digest, and a
    // program that cannot establish that exclusion MUST omit inv. A link's target is not
    // known to be outside the excluded paths, so the tree is withheld.
    let mut a = tree_fs();
    a.symlink("/work/src/alias.pem", "/work/src/secret.pem")
        .unwrap();
    let exclude = vec!["secret.pem".to_owned()];
    assert!(digest_tree(&mut a, "/work/src", &exclude, &SecretSet::none()).is_err());
    let declared = DeclaredInput {
        exclude,
        ..role("src", "tree")
    };
    let got = digest_input(&mut a, CWD, &declared, None, &SecretSet::none());
    assert_eq!(got.error.as_deref(), Some(INPUT_UNREADABLE));
    assert_eq!(got.sha256, None);
    // A link to a directory, and one that points outside the tree, are refused alike.
    let mut b = tree_fs();
    b.symlink("/work/src/dir-alias", "/work/src/b").unwrap();
    assert!(digest_tree(&mut b, "/work/src", &[], &SecretSet::none()).is_err());
    let mut c = tree_fs();
    put(&mut c, "/elsewhere/f", "x");
    c.symlink("/work/src/out", "/elsewhere/f").unwrap();
    assert!(digest_tree(&mut c, "/work/src", &[], &SecretSet::none()).is_err());
}

#[test]
fn a_secret_in_a_tree_entry_name_stays_out_of_the_tree_digest() {
    let with = |pin: &str| {
        let mut a = fs();
        put(&mut a, &format!("/work/t/key-{pin}.txt"), "same bytes");
        put(&mut a, "/work/t/other", "o");
        let secrets = SecretSet::new([pin]);
        let one = digest_tree(&mut a, "/work/t", &[], &secrets).unwrap();
        // Through a whole run: the same inv for two PINs.
        let mut inputs = Inputs::new(CWD, vec![role("t", "tree")], secrets).unwrap();
        let resolved = resolved();
        let inv = inputs
            .settle(&mut a, &question(&resolved))
            .unwrap()
            .unwrap()
            .inv()
            .map(String::from);
        (one, inv)
    };
    let (digest_a, inv_a) = with("4729");
    let (digest_b, inv_b) = with("8310");
    assert_eq!(digest_a, digest_b);
    assert!(inv_a.is_some());
    assert_eq!(inv_a, inv_b);
    // Without the secret declared the names are in the digest (the digest is over scrubbed names).
    let mut a = fs();
    put(&mut a, "/work/t/key-4729.txt", "same bytes");
    put(&mut a, "/work/t/other", "o");
    let plain = digest_tree(&mut a, "/work/t", &[], &SecretSet::none()).unwrap();
    assert_ne!(plain, digest_a);
}

#[test]
fn a_read_error_keeps_its_kind_and_never_the_path() {
    let a = fs();
    let mut inputs =
        Inputs::new(CWD, vec![file("pin-4729.txt")], SecretSet::new(["4729"])).unwrap();
    let error = inputs.read_input(&a, "pin-4729.txt").unwrap_err();
    assert!(matches!(
        error,
        InputError::Read(parley_vous_core::port::FsErrorKind::NotFound)
    ));
    assert!(!format!("{error:?}").contains("4729"), "{error:?}");
    assert!(!format!("{error}").contains("4729"));
}

#[test]
fn two_declarations_sharing_a_path_are_refused_at_the_start() {
    let declared = vec![file("-"), role("-", "stdin")];
    assert_eq!(
        Inputs::new(CWD, declared, SecretSet::none()).unwrap_err(),
        InputError::Ambiguous
    );
    assert_eq!(
        Inputs::new(CWD, vec![file("a"), file("a")], SecretSet::none()).unwrap_err(),
        InputError::Ambiguous
    );
    // Distinct paths are fine, including one reached by another spelling of a path.
    assert!(Inputs::new(CWD, vec![file("a"), file("b")], SecretSet::none()).is_ok());
}

#[test]
fn a_regular_file_named_like_the_state_directory_is_content() {
    let mut a = fs();
    put(&mut a, "/work/t/a", "a");
    let bare = digest_tree(&mut a, "/work/t", &[], &SecretSet::none()).unwrap();
    put(&mut a, "/work/t/.parley-vous", "not a directory");
    let one = digest_tree(&mut a, "/work/t", &[], &SecretSet::none()).unwrap();
    assert_ne!(bare, one);
    put(&mut a, "/work/t/.parley-vous", "edited");
    assert_ne!(
        one,
        digest_tree(&mut a, "/work/t", &[], &SecretSet::none()).unwrap()
    );
}

#[test]
fn the_traversal_order_is_pinned_by_a_literal_digest() {
    // Full relative paths sorted by UTF-16 code unit: `a.txt` comes before `a/x` ('.' is below
    // '/'). An astral name (U+10000, surrogates D800 DC00) sorts below U+FF5E in UTF-16 and above
    // it in UTF-8.
    let mut a = fs();
    for name in ["a.txt", "a/x", "b", "\u{ff5e}", "\u{10000}"] {
        put(&mut a, &format!("/work/o/{name}"), name);
    }
    let order = ["a.txt", "a/x", "b", "\u{10000}", "\u{ff5e}"];
    let mut expected = Vec::new();
    for name in order {
        expected.extend_from_slice(name.as_bytes());
        expected.push(0);
        expected.extend_from_slice(sha256_hex(name.as_bytes()).as_bytes());
        expected.push(b'\n');
    }
    let got = digest_tree(&mut a, "/work/o", &[], &SecretSet::none()).unwrap();
    assert_eq!(got, sha256_hex(&expected));
    // Note: previously 135a79f3f84f3c29406309fb96d1bd0a2d39669fdf97bdf5016e80735bfb850c under
    // component-by-component depth-first order. Full-path order changes tree digests (and thus
    // `inv` values) for any tree with interleaved directory and file names.
    assert_eq!(
        got,
        "95c901cf4260533e9989ac1228c15e7c7e40e587fc29d82596bbff12b493c814"
    );
}

// Codex review of flyingrobots/parley-vous#293, round 2.

#[test]
fn changing_only_a_secret_filename_across_a_sibling_does_not_move_the_digest_or_inv() {
    // `4729.txt` sorts before `6000.txt` and `8310.txt` after it, so an order taken from the
    // original names would move the entry. The order comes from the scrubbed names.
    let with = |pin: &str| {
        let mut a = fs();
        put(&mut a, &format!("/work/t/{pin}.txt"), "same bytes");
        put(&mut a, "/work/t/6000.txt", "sibling");
        let secrets = SecretSet::new([pin]);
        let one = digest_tree(&mut a, "/work/t", &[], &secrets).unwrap();
        let mut inputs = Inputs::new(CWD, vec![role("t", "tree")], secrets).unwrap();
        let resolved = resolved();
        let inv = inputs
            .settle(&mut a, &question(&resolved))
            .unwrap()
            .unwrap()
            .inv()
            .map(String::from);
        (one, inv)
    };
    let (digest_a, inv_a) = with("4729");
    let (digest_b, inv_b) = with("8310");
    assert_eq!(digest_a, digest_b);
    assert!(inv_a.is_some());
    assert_eq!(inv_a, inv_b);
}

#[test]
fn entries_whose_scrubbed_names_are_equal_are_ordered_by_their_content() {
    // Both names scrub to `[redacted].txt`; which of the two holds which bytes must not matter.
    let build = |first: &str, second: &str| {
        let mut a = fs();
        put(&mut a, "/work/t/1111.txt", first);
        put(&mut a, "/work/t/2222.txt", second);
        digest_tree(&mut a, "/work/t", &[], &SecretSet::new(["1111", "2222"])).unwrap()
    };
    assert_eq!(build("x", "y"), build("y", "x"));
    assert_ne!(build("x", "y"), build("x", "x"));
}

// Codex review of flyingrobots/parley-vous#293, round 3.

#[test]
fn entries_are_ordered_by_their_scrubbed_paths_so_directories_with_equal_scrubbed_names_interleave()
{
    // `1111/` and `2222/` both become `[redacted]/`, so the order is by whole scrubbed paths:
    // `[redacted]/a`, `[redacted]/b`, `[redacted]/z`, though `1111/z` and `2222/b` are in
    // different directories and a walk that finished each directory first would put `z` before `b`.
    let mut a = fs();
    put(&mut a, "/work/t/1111/a", "a");
    put(&mut a, "/work/t/2222/b", "b");
    put(&mut a, "/work/t/1111/z", "z");
    let got = digest_tree(&mut a, "/work/t", &[], &SecretSet::new(["1111", "2222"])).unwrap();
    let mut expected = Vec::new();
    for (name, bytes) in [("a", "a"), ("b", "b"), ("z", "z")] {
        expected.extend_from_slice(format!("[redacted]/{name}").as_bytes());
        expected.push(0);
        expected.extend_from_slice(sha256_hex(bytes.as_bytes()).as_bytes());
        expected.push(b'\n');
    }
    assert_eq!(got, sha256_hex(&expected));
}

#[test]
fn tree_digest_follows_normalised_exclusions_and_full_path_order() {
    // Independent fixture covering interleaved directory and file names (UTF-16 full-path order:
    // '-' (0x2D) < '.' (0x2E) < '/' (0x2F) < '0' (0x30)), equivalent admitted exclusion spellings,
    // and directory-prefix boundaries (`b` excludes `b` and `b/...`, not `b.txt` or `bar`).
    let mut a = fs();
    for name in [
        "a0",
        "a/x",
        "a.txt",
        "a-b/x",
        "b.txt",
        "bar/keep",
        "b/drop",
        "src/secret.pem",
        "nested/dir/skip",
    ] {
        put(&mut a, &format!("/work/t/{name}"), name);
    }
    let expected_order = ["a-b/x", "a.txt", "a/x", "a0", "b.txt", "bar/keep"];
    let mut expected = Vec::new();
    for name in expected_order {
        expected.extend_from_slice(name.as_bytes());
        expected.push(0);
        expected.extend_from_slice(sha256_hex(name.as_bytes()).as_bytes());
        expected.push(b'\n');
    }
    let expected_digest = sha256_hex(&expected);

    let canonical_excl: Vec<String> = ["b", "src/secret.pem", "nested/dir"]
        .into_iter()
        .map(String::from)
        .collect();
    let equivalent_excl: Vec<String> = ["./b/", "././src/./secret.pem", "nested//dir///"]
        .into_iter()
        .map(String::from)
        .collect();

    assert_eq!(
        digest_tree(&mut a, "/work/t", &canonical_excl, &SecretSet::none()).unwrap(),
        expected_digest
    );
    assert_eq!(
        digest_tree(&mut a, "/work/t", &equivalent_excl, &SecretSet::none()).unwrap(),
        expected_digest
    );
    // An absolute exclusion spelling is not treated as a root-relative path.
    assert_ne!(
        digest_tree(
            &mut a,
            "/work/t",
            &[
                String::from("/b"),
                String::from("/src/secret.pem"),
                String::from("/nested/dir")
            ],
            &SecretSet::none(),
        )
        .unwrap(),
        expected_digest
    );
}

// Codex review of flyingrobots/parley-vous#293, round 2, finding 2: a link put in place between
// the walk's check of an entry and the read of its bytes.

/// A change made to the filesystem when the bytes of the file at `.0` (relative to the tree) are
/// first read: the moment between the walk's check of that entry and its read.
type Swap = (&'static str, fn(&mut MemoryFilesystem));

/// The memory filesystem, with one [`Swap`].
struct SwapAtRead {
    fs: core::cell::RefCell<MemoryFilesystem>,
    swap: core::cell::RefCell<Option<Swap>>,
}

impl SwapAtRead {
    fn new(fs: MemoryFilesystem, swap: Option<Swap>) -> Self {
        Self {
            fs: core::cell::RefCell::new(fs),
            swap: core::cell::RefCell::new(swap),
        }
    }

    /// Makes the change, once, if `relative` names the file it waits for.
    fn swap_at(&self, relative: &str) {
        let due = self
            .swap
            .borrow()
            .is_some_and(|(at, _)| relative == at || relative.ends_with(&format!("/{at}")));
        if due && let Some((_, swap)) = self.swap.borrow_mut().take() {
            swap(&mut self.fs.borrow_mut());
        }
    }
}

impl Filesystem for SwapAtRead {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.swap_at(path.strip_prefix("/work/src/").unwrap_or(path));
        self.fs.borrow().read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.fs.borrow().read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.fs.borrow().metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.fs.borrow().list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.fs.borrow().canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.fs.get_mut().create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.fs.get_mut().create_new(path, bytes, access)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.fs.get_mut().append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.fs.get_mut().hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.fs.get_mut().remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.fs.get_mut().remove_dir_all(path)
    }
    fn open_dir_to_read(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.fs.get_mut().open_dir_to_read(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.fs.get_mut().close_dir(dir);
    }
    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        self.fs.borrow().list_dir_in(dir, relative)
    }
    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        self.fs.borrow().metadata_in(dir, relative)
    }
    fn read_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        self.swap_at(relative);
        self.fs.borrow().read_in(dir, relative)
    }
}

/// The tree of `tree_fs`, and a credential outside it with a file named as one inside.
fn tree_and_credential() -> MemoryFilesystem {
    let mut a = tree_fs();
    put(&mut a, "/creds/c.rs", "the credential");
    put(&mut a, "/creds/a.rs", "the credential");
    a
}

#[test]
fn a_file_replaced_by_a_link_after_the_walk_checked_it_makes_the_tree_unreadable() {
    // Spec §2.2: a credential's contents MUST NOT contribute to a directory digest. The walk saw a
    // regular file; by the time its bytes are read it is a link to a credential.
    let exclude = vec!["secret.pem".to_owned()];
    let mut control = SwapAtRead::new(tree_and_credential(), None);
    assert_eq!(
        digest_tree(&mut control, "/work/src", &exclude, &SecretSet::none()).unwrap(),
        digest_tree(
            &mut tree_and_credential(),
            "/work/src",
            &exclude,
            &SecretSet::none()
        )
        .unwrap(),
        "with nothing swapped, the tree digests as the memory filesystem's own"
    );
    let mut swapped = SwapAtRead::new(
        tree_and_credential(),
        Some(("a.rs", |fs: &mut MemoryFilesystem| {
            fs.remove_file("/work/src/a.rs").unwrap();
            fs.symlink("/work/src/a.rs", "/creds/a.rs").unwrap();
        })),
    );
    assert!(
        digest_tree(&mut swapped, "/work/src", &exclude, &SecretSet::none()).is_err(),
        "a file that became a link before its read is never followed"
    );
    assert!(swapped.swap.borrow().is_none(), "the swap was made");
}

#[test]
fn a_directory_replaced_by_a_link_after_the_walk_listed_it_makes_the_tree_unreadable() {
    // The same, for a directory of the tree: its entries are read through a link to elsewhere.
    let mut swapped = SwapAtRead::new(
        tree_and_credential(),
        Some(("b/c.rs", |fs: &mut MemoryFilesystem| {
            fs.remove_dir_all("/work/src/b").unwrap();
            fs.symlink("/work/src/b", "/creds").unwrap();
        })),
    );
    assert!(
        digest_tree(&mut swapped, "/work/src", &[], &SecretSet::none()).is_err(),
        "a directory that became a link before its files were read is never followed"
    );
    assert!(swapped.swap.borrow().is_none(), "the swap was made");
}

// Codex review of flyingrobots/parley-vous#293, round 5: an entry is classified from what the
// held directory says of it, never by a path lookup.

#[test]
fn a_link_to_a_device_socket_or_pipe_makes_the_tree_unreadable() {
    let mut a = tree_fs();
    put(&mut a, "/elsewhere/keep", "x");
    a.add_other("/elsewhere/pipe").unwrap();
    a.symlink("/work/src/pipe-link", "/elsewhere/pipe").unwrap();
    assert!(
        digest_tree(&mut a, "/work/src", &[], &SecretSet::none()).is_err(),
        "an unexcluded link is never skipped, whatever it leads to"
    );
    // A device itself, not a link, is still skipped unread.
    let mut b = tree_fs();
    b.add_other("/work/src/pipe").unwrap();
    assert_eq!(
        digest_tree(&mut b, "/work/src", &[], &SecretSet::none()).unwrap(),
        digest_tree(&mut tree_fs(), "/work/src", &[], &SecretSet::none()).unwrap()
    );
}

#[test]
fn a_root_retargeted_mid_walk_cannot_steer_how_an_entry_is_classified() {
    // The held tree has a pipe (skipped) and a file read first (`z.txt`, the memory filesystem
    // lists in descending order). At that read the root's path is made to name another directory,
    // where the pipe's name is a link to a file. The walk still classifies the held pipe.
    let held = || {
        let mut a = tree_and_credential();
        put(&mut a, "/work/src/z.txt", "z");
        a.add_other("/work/src/pipe").unwrap();
        a
    };
    let expected = digest_tree(&mut held(), "/work/src", &[], &SecretSet::none()).unwrap();
    let mut swapped = SwapAtRead::new(
        held(),
        Some(("z.txt", |fs: &mut MemoryFilesystem| {
            fs.move_dir("/work/src", "/work/moved").unwrap();
            fs.create_dir_all("/work/src", Access::Default).unwrap();
            fs.symlink("/work/src/pipe", "/creds/a.rs").unwrap();
        })),
    );
    assert_eq!(
        digest_tree(&mut swapped, "/work/src", &[], &SecretSet::none()).unwrap(),
        expected,
        "the entries of the directory that was opened, classified as that directory holds them"
    );
    assert!(swapped.swap.borrow().is_none(), "the swap was made");
}

// Codex (GitHub) review thread on flyingrobots/parley-vous#293, inputs.rs: the settled descriptors
// are scrubbed once; writing the record through the run's writer must not scrub them again.

#[test]
fn the_written_record_carries_the_settled_descriptors_when_a_secret_is_inside_the_marker() {
    // `red` occurs in `[redacted]`: a second scrub would turn `[redacted].txt` into
    // `[[redacted]acted].txt`, which is not the path `inv` was computed over.
    let mut a = fs();
    put(&mut a, "/work/red.txt", "hello");
    let secrets = || SecretSet::new(["red"]);
    let mut inputs = Inputs::new(CWD, vec![role("red.txt", "red")], secrets()).unwrap();
    let resolved = resolved();
    let settled = inputs
        .settle(&mut a, &question(&resolved))
        .unwrap()
        .unwrap();
    assert_eq!(settled.inputs()[0].path, "[redacted].txt");
    let text = line_with_secrets(&settled.record().unwrap(), secrets());
    check_line(&text).unwrap();
    let message: ReceiptInputs = from_line(&text).unwrap();
    assert_eq!(
        message.inputs,
        settled.inputs(),
        "the record carries the descriptors as settled"
    );
    assert_eq!(message.inv.as_deref(), settled.inv());
    assert_eq!(
        question(&resolved)
            .inv(&SecretSet::none(), &message.inputs)
            .unwrap()
            .as_deref(),
        settled.inv(),
        "the emitted descriptors recompute to the emitted inv"
    );
    // A secret that is not inside a marker is still never written in the clear.
    assert!(!text.contains("red.txt"), "{text}");
}

#[test]
fn a_writer_holding_a_secret_the_settlement_did_not_still_scrubs_the_descriptors() {
    // The descriptors are written as settled only where the writer finds none of its own secrets
    // outside a marker: a record settled without `1234` and written by a writer that holds it
    // never carries it.
    let mut a = fs();
    put(&mut a, "/work/pin1234.txt", "hello");
    let mut inputs =
        Inputs::new(CWD, vec![role("pin1234.txt", "r1234")], SecretSet::none()).unwrap();
    let resolved = resolved();
    let settled = inputs
        .settle(&mut a, &question(&resolved))
        .unwrap()
        .unwrap();
    let text = line_with_secrets(&settled.record().unwrap(), SecretSet::new(["1234"]));
    check_line(&text).unwrap();
    assert!(!text.contains("1234"), "{text}");
    let message: ReceiptInputs = from_line(&text).unwrap();
    assert_eq!(message.inputs[0].path, "pin[redacted].txt");
    assert_eq!(message.inputs[0].role.as_deref(), Some("r[redacted]"));
}

// CodeRabbit review of flyingrobots/parley-vous#293.

#[test]
fn a_tree_input_cannot_be_supplied_and_supplied_bytes_never_stand_for_a_tree() {
    // A tree is digested through its directory, with `exclude` applied, or not at all: bytes the
    // caller hands over would skip both (and give an `inv` on a host that cannot hold one open).
    let mut a = tree_fs();
    let declared = DeclaredInput {
        exclude: vec!["secret.pem".into()],
        ..role("src", "tree")
    };
    let mut inputs = Inputs::new(CWD, vec![declared.clone()], SecretSet::none()).unwrap();
    assert_eq!(inputs.supply("src", b"anything"), Err(InputError::IsTree));
    let got = digest_input(
        &mut a,
        CWD,
        &declared,
        Some(b"anything".as_slice()),
        &SecretSet::none(),
    );
    assert_eq!(
        got.sha256.as_deref(),
        Some(tree(&mut tree_fs(), &["secret.pem"]).as_str()),
        "the tree's own digest, never the supplied bytes'"
    );
}

/// A tree whose deepest directory is `levels` below its root (`d/d/.../d`), holding one file `f`,
/// made up at the port: the memory filesystem resolves each path from the top, which makes a walk
/// hundreds of levels deep take seconds. Only what `digest_tree` calls is answered.
struct Nested {
    levels: usize,
    unused: MemoryFilesystem,
}

fn nested(levels: usize) -> Nested {
    Nested {
        levels,
        unused: fs(),
    }
}

impl Nested {
    /// How many `d` levels `relative` goes down, and whether it ends at the file.
    fn place(&self, relative: &str) -> Result<(usize, bool), FsError> {
        let names: Vec<&str> = relative.split('/').filter(|n| !n.is_empty()).collect();
        let file = names.last() == Some(&"f");
        let dirs = names.len() - usize::from(file);
        if names.iter().take(dirs).all(|n| *n == "d")
            && dirs <= self.levels
            && (!file || dirs == self.levels)
        {
            Ok((dirs, file))
        } else {
            Err(FsError::new(FsErrorKind::NotFound, "no such entry".into()))
        }
    }
}

impl Filesystem for Nested {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.unused.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.unused.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.unused.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.unused.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.unused.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.unused.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.unused.create_new(path, bytes, access)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.unused.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.unused.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.unused.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.unused.remove_dir_all(path)
    }
    fn open_dir_to_read(&mut self, _path: &str) -> Result<DirHandle, FsError> {
        Ok(DirHandle::new(7))
    }
    fn list_dir_in(&self, _dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        let (dirs, _) = self.place(relative)?;
        Ok(vec![if dirs == self.levels { "f" } else { "d" }.to_owned()])
    }
    fn metadata_in(&self, _dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        let (_, file) = self.place(relative)?;
        let kind = if file {
            EntryKind::File
        } else {
            EntryKind::Directory
        };
        Ok(Metadata::new(kind, 1, UnixNanos::new(1)))
    }
    fn read_in(&self, _dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        match self.place(relative)? {
            (_, true) => Ok(b"x".to_vec()),
            _ => Err(FsError::new(FsErrorKind::Other, "a directory".into())),
        }
    }
}

#[test]
fn a_tree_nested_to_the_documented_depth_digests_and_one_level_more_is_unreadable() {
    assert_eq!(MAX_TREE_DEPTH, 256);
    assert!(
        digest_tree(
            &mut nested(MAX_TREE_DEPTH),
            "/work/deep",
            &[],
            &SecretSet::none()
        )
        .is_ok(),
        "a directory {MAX_TREE_DEPTH} levels below the root is followed"
    );
    assert!(
        digest_tree(
            &mut nested(MAX_TREE_DEPTH + 1),
            "/work/deep",
            &[],
            &SecretSet::none()
        )
        .is_err(),
        "one level deeper is not"
    );
}

// --- flyingrobots/parley-vous#333 (owner's decision on #141): a declared file the writer digested
// itself at settlement is warned about, unless the tool opted it out. ---

/// The warnings settlement gives, each as `(code, problem, to the console too)`.
fn settle_warnings(fs: &mut MemoryFilesystem, inputs: &mut Inputs) -> Vec<(String, String, bool)> {
    let resolved = resolved();
    let settled = inputs.settle(fs, &question(&resolved)).unwrap().unwrap();
    settled
        .warnings()
        .iter()
        .map(|w| {
            let line: Value = serde_json::from_str(&line_of(w.record())).unwrap();
            (
                String::from(line.get("code").and_then(Value::as_str).unwrap()),
                String::from(line.get("problem").and_then(Value::as_str).unwrap()),
                w.console(),
            )
        })
        .collect()
}

fn inputs_of(declared: Vec<DeclaredInput>, secrets: &[&str]) -> Inputs {
    Inputs::new(CWD, declared, SecretSet::new(secrets.iter().copied())).unwrap()
}

#[test]
fn a_declared_file_left_to_settlement_is_warned_about_on_the_console_and_in_the_receipt() {
    let mut fs = fs();
    put(&mut fs, "/work/a.txt", "a");
    let mut inputs = inputs_of(vec![file("a.txt")], &[]);
    let warnings = settle_warnings(&mut fs, &mut inputs);
    assert_eq!(warnings.len(), 1);
    let (code, problem, console) = warnings.first().unwrap();
    assert_eq!(code, INPUT_DIGESTED_AT_END);
    assert!(problem.contains("a.txt"), "{problem}");
    assert!(console, "to the console too");
}

#[test]
fn an_input_read_supplied_or_marked_unreadable_is_not_warned_about() {
    let mut fs = fs();
    put(&mut fs, "/work/a.txt", "a");
    put(&mut fs, "/work/b.txt", "b");
    put(&mut fs, "/work/c.txt", "c");
    let mut inputs = inputs_of(vec![file("a.txt"), file("b.txt"), file("c.txt")], &[]);
    inputs.read_input(&fs, "a.txt").unwrap();
    inputs.supply("b.txt", b"b").unwrap();
    inputs.unreadable("c.txt", None).unwrap();
    assert_eq!(settle_warnings(&mut fs, &mut inputs), Vec::new());
}

#[test]
fn a_fallback_read_that_fails_gets_its_error_and_no_warning() {
    let mut fs = fs();
    let mut inputs = inputs_of(vec![file("missing.txt")], &[]);
    assert_eq!(settle_warnings(&mut fs, &mut inputs), Vec::new());
}

#[test]
fn standard_input_and_a_tree_are_not_this_rules() {
    let mut fs = fs();
    put(&mut fs, "/work/d/x.txt", "x");
    let mut inputs = inputs_of(vec![role("-", "stdin"), role("d", "tree")], &[]);
    assert_eq!(settle_warnings(&mut fs, &mut inputs), Vec::new());
}

#[test]
fn a_static_opt_out_declared_on_the_input_suppresses_the_warning_everywhere() {
    let mut fs = fs();
    put(&mut fs, "/work/a.txt", "a");
    let mut declared = file("a.txt");
    declared.digest_at_end = true;
    let mut inputs = inputs_of(vec![declared], &[]);
    assert_eq!(settle_warnings(&mut fs, &mut inputs), Vec::new());
}

#[test]
fn a_dynamic_opt_out_keeps_the_receipt_warning_and_drops_the_console_one() {
    let mut fs = fs();
    put(&mut fs, "/work/a.txt", "a");
    let mut inputs = inputs_of(vec![file("a.txt")], &[]);
    inputs.digest_at_end("a.txt").unwrap();
    let warnings = settle_warnings(&mut fs, &mut inputs);
    assert_eq!(warnings.len(), 1);
    let (code, _, console) = warnings.first().unwrap();
    assert_eq!(code, INPUT_DIGESTED_AT_END);
    assert!(!console, "the receipt only");
}

#[test]
fn a_secret_in_the_path_is_never_in_the_warning() {
    let mut fs = fs();
    put(&mut fs, "/work/hunter2.txt", "a");
    let mut inputs = inputs_of(vec![file("hunter2.txt")], &["hunter2"]);
    let warnings = settle_warnings(&mut fs, &mut inputs);
    assert_eq!(warnings.len(), 1);
    let (_, problem, _) = warnings.first().unwrap();
    assert!(!problem.contains("hunter2"), "{problem}");
}

#[test]
fn a_declared_directory_with_no_tree_role_is_not_warned_about() {
    // Codex on #401: a directory is digested as a tree whatever its role, so it is not this
    // rule's, which is for files.
    let mut fs = fs();
    put(&mut fs, "/work/d/x.txt", "x");
    let mut inputs = inputs_of(vec![file("d")], &[]);
    assert_eq!(settle_warnings(&mut fs, &mut inputs), Vec::new());
}

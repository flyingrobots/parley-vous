//! This module owns the probe export, the boundary's own check: each probe function up to
//! `supports-remove-dir-all-in` calls one port operation through its trait, on [`ImportedPorts`],
//! and returns what the trait returned, so a host's value crosses into the core's types and back.
//! The last three run a rule of the core over the ports, so a host sees which path its answers
//! take: the tree digest, receipt placement and retention.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::num::NonZeroU64;

use parley_vous_core::messages::HeadEffects;
use parley_vous_core::port::{Clock, DirHandle, Environment, Filesystem, Randomness, Streams};
use parley_vous_core::write::{
    DeclaredSecrets, HeadInput, Retention, Run, RunId, SecretSet, StartConfig, build_head,
    collect_secret_values, digest_tree, place_receipt, reserve_run,
};
use serde_json::{Map, Value, json};

use crate::Exports;
use crate::bindings::exports::parley_vous::core::probe::Guest;
use crate::bindings::parley_vous::core::types::{
    Access, ByteWindow, EntryMetadata, EnvError, FileMetadata, FsError, IfAbsent, Placed,
    StreamError, StreamName,
};
use crate::convert::{
    access_from_wit, entry_metadata_to_wit, env_error_to_wit, fs_error_to_wit, handle_to_wit,
    if_absent_from_wit, metadata_to_wit, stream_error_to_wit, stream_from_wit, window_from_wit,
};
use crate::ports::ImportedPorts;
use crate::runtime::trap;

impl Guest for Exports {
    fn read(path: String) -> Result<Vec<u8>, FsError> {
        ImportedPorts.read(&path).map_err(|e| fs_error_to_wit(&e))
    }

    fn read_at(path: String, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        ImportedPorts
            .read_at(&path, window_from_wit(window))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn metadata(path: String) -> Result<FileMetadata, FsError> {
        ImportedPorts
            .metadata(&path)
            .map(metadata_to_wit)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn list_dir(path: String) -> Result<Vec<String>, FsError> {
        ImportedPorts
            .list_dir(&path)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn canonicalize(path: String) -> Result<String, FsError> {
        ImportedPorts
            .canonicalize(&path)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn create_dir_all(path: String, access: Access) -> Result<(), FsError> {
        ImportedPorts
            .create_dir_all(&path, access_from_wit(access))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn create_new(path: String, bytes: Vec<u8>, access: Access) -> Result<(), FsError> {
        ImportedPorts
            .create_new(&path, &bytes, access_from_wit(access))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn append(path: String, bytes: Vec<u8>, if_absent: IfAbsent) -> Result<(), FsError> {
        ImportedPorts
            .append(&path, &bytes, if_absent_from_wit(if_absent))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn hard_link(existing: String, new: String) -> Result<(), FsError> {
        ImportedPorts
            .hard_link(&existing, &new)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn remove_file(path: String) -> Result<(), FsError> {
        ImportedPorts
            .remove_file(&path)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn remove_dir_all(path: String) -> Result<(), FsError> {
        ImportedPorts
            .remove_dir_all(&path)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn write(stream: StreamName, bytes: Vec<u8>) -> Result<(), StreamError> {
        ImportedPorts
            .write(stream_from_wit(stream), &bytes)
            .map_err(|e| stream_error_to_wit(&e))
    }

    fn wall() -> i64 {
        ImportedPorts.wall().get()
    }

    fn monotonic() -> u64 {
        ImportedPorts.monotonic().get()
    }

    fn var(name: String) -> Result<Option<String>, EnvError> {
        ImportedPorts.var(&name).map_err(|e| env_error_to_wit(&e))
    }

    fn current_dir() -> Result<String, EnvError> {
        ImportedPorts
            .current_dir()
            .map_err(|e| env_error_to_wit(&e))
    }

    fn home_dir() -> Result<Option<String>, EnvError> {
        ImportedPorts.home_dir().map_err(|e| env_error_to_wit(&e))
    }

    fn fill(len: u32) -> Vec<u8> {
        let Ok(len) = usize::try_from(len) else {
            trap()
        };
        let mut bytes = vec![0; len];
        ImportedPorts.fill(&mut bytes);
        bytes
    }

    fn creates_anchored() -> bool {
        ImportedPorts.creates_anchored()
    }

    fn open_dir(path: String) -> Result<u32, FsError> {
        ImportedPorts
            .open_dir(&path)
            .map(issued)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn close_dir(dir: u32) {
        ImportedPorts.close_dir(handle(dir));
    }

    fn create_new_in(
        dir: u32,
        relative: String,
        bytes: Vec<u8>,
        access: Access,
    ) -> Result<(), FsError> {
        ImportedPorts
            .create_new_in(handle(dir), &relative, &bytes, access_from_wit(access))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn remove_in(dir: u32, relative: String) -> Result<(), FsError> {
        ImportedPorts
            .remove_in(handle(dir), &relative)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn metadata_in(dir: u32, relative: String) -> Result<EntryMetadata, FsError> {
        ImportedPorts
            .metadata_in(handle(dir), &relative)
            .map(entry_metadata_to_wit)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn open_dir_to_read(path: String) -> Result<u32, FsError> {
        ImportedPorts
            .open_dir_to_read(&path)
            .map(issued)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn list_dir_in(dir: u32, relative: String) -> Result<Vec<String>, FsError> {
        ImportedPorts
            .list_dir_in(handle(dir), &relative)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn read_in(dir: u32, relative: String) -> Result<Vec<u8>, FsError> {
        ImportedPorts
            .read_in(handle(dir), &relative)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn append_in(dir: u32, relative: String, bytes: Vec<u8>) -> Result<(), FsError> {
        ImportedPorts
            .append_in(handle(dir), &relative, &bytes)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn read_at_in(dir: u32, relative: String, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        ImportedPorts
            .read_at_in(handle(dir), &relative, window_from_wit(window))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn rename_in(dir: u32, from: String, to: String) -> Result<(), FsError> {
        ImportedPorts
            .rename_in(handle(dir), &from, &to)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn remove_dir_all_in(dir: u32, relative: String) -> Result<(), FsError> {
        ImportedPorts
            .remove_dir_all_in(handle(dir), &relative)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn supports_rename_in() -> bool {
        ImportedPorts.supports_rename_in()
    }

    fn supports_remove_dir_all_in() -> bool {
        ImportedPorts.supports_remove_dir_all_in()
    }

    fn digest_tree(root: String) -> Result<String, FsError> {
        digest_tree(&mut ImportedPorts, &root, &[], &SecretSet::none())
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn place_receipt(run: String) -> Result<Placed, String> {
        // The run names the receipt's file, so only a run id is let through: nothing else reaches
        // the host.
        let Some(run) = RunId::parse(&run) else {
            return Err(String::from(
                "not a run id: a run id is 26 characters of Crockford base32, the first at most 7",
            ));
        };
        let mut fs = ImportedPorts;
        match place_receipt(&mut fs, &ImportedPorts, &run, &SecretSet::none()) {
            Ok(mut place) => {
                let anchored = place.handle.is_some();
                place.release(&mut fs);
                Ok(Placed {
                    path: place.path,
                    anchored,
                })
            }
            Err(failure) => Err(failure.problem),
        }
    }

    fn retain(tool: String, keep: u64, dry_run: bool) -> Result<String, String> {
        let Some(keep) = NonZeroU64::new(keep) else {
            return Err(String::from("keep is at least 1"));
        };
        retain_one_run(&tool, Retention::by_count(keep), dry_run)
    }
}

/// One run of `tool` that declares it may delete beneath its receipt directory, retains by
/// `policy` once its head is written, and ends with status 0: the retention outcome as the core's
/// `Debug` prints it, or which step failed.
fn retain_one_run(tool: &str, policy: Retention, dry_run: bool) -> Result<String, String> {
    let (mut fs, mut clock, mut streams, mut randomness) =
        (ImportedPorts, ImportedPorts, ImportedPorts, ImportedPorts);
    let config = StartConfig {
        tool,
        version: "0.0.0",
        session: None,
        inv: None,
        dry_run,
        secrets: SecretSet::none(),
        early_failure: None,
    };
    let reserved = reserve_run(
        &mut fs,
        &ImportedPorts,
        &mut clock,
        &mut randomness,
        &mut streams,
        &config,
    )
    .map_err(|e| format!("reserve: {e:?}"))?;
    let started = reserved
        .bootstrap(&mut fs, &mut clock, &mut streams, &config)
        .map_err(|e| format!("bootstrap: {e:?}"))?;
    let mut run = Run::new(started);
    match head_then_retain(&mut run, tool, policy, dry_run) {
        Ok(outcome) => match run.end(&mut fs, &mut clock, &mut streams, 0) {
            Ok(_) => Ok(outcome),
            Err(e) => {
                // An end that fails leaves the run open: abort it, so its directory is let go.
                let _ = run.abort(&mut fs);
                Err(format!("end: {e:?}"))
            }
        },
        Err(problem) => {
            // The run goes no further: its receipt is taken back and its directory let go.
            let _ = run.abort(&mut fs);
            Err(problem)
        }
    }
}

/// Writes the head of `run`, declaring `delete` bookkeeping over its receipt directory, then
/// retains by `policy`: the outcome as the core's `Debug` prints it, or which step failed.
fn head_then_retain(
    run: &mut Run,
    tool: &str,
    policy: Retention,
    dry_run: bool,
) -> Result<String, String> {
    let (mut fs, mut clock, mut streams, mut randomness) =
        (ImportedPorts, ImportedPorts, ImportedPorts, ImportedPorts);
    let scope = format!("{}/", run.started().place.dir);
    let argv = vec![tool.to_owned()];
    let declared = DeclaredSecrets::classify([]);
    let supplied = collect_secret_values(&argv, &declared, &ImportedPorts)
        .map_err(|e| format!("secrets: {e:?}"))?;
    let head = build_head(
        &HeadInput {
            tool,
            version: "0.0.0",
            inv: None,
            session: None,
            argv: &argv,
            resolved: &Map::new(),
            inputs: &[],
            effects: retaining_effects(&scope),
            dry_run,
        },
        &declared,
        &supplied,
    )
    .map_err(|e| format!("head: {e:?}"))?;
    run.write_head(&mut fs, &mut clock, &mut streams, &head, &supplied)
        .map_err(|e| format!("head: {e:?}"))?;
    let retained = run
        .retain(&mut fs, &mut clock, &mut streams, &mut randomness, policy)
        .map_err(|e| format!("retain: {e:?}"))?;
    Ok(format!("{:?}", retained.outcome))
}

/// Effects with nothing read or written of the subject matter, and the bookkeeping of a run that
/// creates, appends to and deletes beneath `scope`, its receipt directory (spec §4.3).
fn retaining_effects(scope: &str) -> HeadEffects {
    let bookkeeping = ["create", "append", "delete"]
        .iter()
        .map(|op| json!({"op": op, "scope": scope}))
        .collect();
    let mut extra = Map::new();
    extra.insert(String::from("bookkeeping"), Value::Array(bookkeeping));
    HeadEffects {
        reads: Some(Vec::new()),
        writes: Some(Vec::new()),
        network: Some(false),
        idempotent: Some(true),
        extra,
    }
}

/// The handle the probe's caller names, passed to the host as it is, 0 included: refusing one is
/// the host's to do.
fn handle(dir: u32) -> DirHandle {
    DirHandle::new(u64::from(dir))
}

/// A handle the host issued through the import, which is a `u32` it lowered.
fn issued(dir: DirHandle) -> u32 {
    handle_to_wit(dir).unwrap_or_else(|| trap())
}

//! This module owns how retention deletes a bundle it has chosen, bound to the very files whose
//! owner it checked, and how a later pass recovers what an interrupted one left aside (spec §5.1).
//!
//! # Quarantine names
//!
//! Checking a file by name and then deleting it by name leaves a window in which another file
//! can take the name. So retention first moves the bundle aside, each part in one atomic
//! no-replace rename beneath the held directory ([`Filesystem::rename_in`]), to a name no other
//! program can know or plant: `.retention-<token>-<stem>.held` for the receipt `<stem>.jsonl`,
//! and `.retention-<token>-<stem>.sidecars` for its sidecar directory `<stem>`, where `<token>`
//! is 128 bits from the randomness port as 32 lowercase hexadecimal digits, shared by the two
//! parts of one bundle. A quarantine name never ends in `.jsonl`, so no retention and no reader
//! takes it for a receipt, and it names the original, so the original name can always be given
//! back.
//!
//! # Deleting one bundle
//!
//! 1. The receipt is moved to its `.held` name, then the sidecar directory to its `.sidecars`
//!    name (a missing one is no sidecars). If the sidecar directory cannot be moved, the receipt
//!    is moved back and nothing is deleted.
//! 2. The file under the `.held` name is checked: this tool's head, the length and time of the
//!    decision, still eligible. A file that fails goes back under its name, and its sidecars
//!    under theirs, never replacing anything; a part whose name was taken meanwhile is left under
//!    its quarantine name and reported with both names ([`Stranded`]), never deleted.
//! 3. The receipt is deleted under its `.held` name; one that cannot be is moved back, with its
//!    sidecars, and kept whole. Then the sidecar directory is deleted under its `.sidecars` name,
//!    **never by the original stem**, which a new receipt may own by then. What cannot be deleted
//!    of it stays under that name and is reported.
//!
//! The receipt is moved before its sidecars and deleted before them, so the parts left by an
//! interrupted pass say how far it got: a `.held` name means the receipt was never deleted, and
//! a `.sidecars` name with no `.held` of its token means the receipt was.
//!
//! # Recovery
//!
//! Before it scans, every pass gives back what an earlier one left under quarantine names,
//! without replacing anything, and **never deletes any of it**: a `.held` file goes back to
//! `<stem>.jsonl`; a `.sidecars` directory goes back to `<stem>` only when its token's `.held`
//! file went back in the same pass, since otherwise its receipt was deleted, or its name is
//! another file's, and the stem may be a new receipt's. Everything else stays and is reported as
//! stranded. A dry run recovers too: recovery only gives names back.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Recovery, RetentionOutcome, Seen, Stranded, eligible, head_tool, observe};
use crate::port::{DirHandle, Filesystem, FsErrorKind, Randomness, UnixNanos};

/// The prefix of every quarantine name.
const QUARANTINE_PREFIX: &str = ".retention-";

/// The suffix of a quarantined receipt.
const HELD: &str = ".held";

/// The suffix of a quarantined sidecar directory.
const SIDECARS: &str = ".sidecars";

/// The digits of a token.
const HEX: &[u8; 16] = b"0123456789abcdef";

/// How many digits a token has: 128 bits.
const TOKEN_DIGITS: usize = 32;

/// What deleting needs to know of the run: where, whose receipts, and the filesystem's time to
/// judge a receipt's age by.
pub(super) struct Deleting<'a> {
    pub(super) dir: DirHandle,
    pub(super) dir_path: &'a str,
    pub(super) tool: &'a str,
    pub(super) reference: Option<UnixNanos>,
}

/// What became of the bundles chosen for deletion.
#[derive(Default)]
struct Tally {
    receipts: Vec<String>,
    unfinished: Vec<String>,
    left: Vec<String>,
    stranded: Vec<Stranded>,
}

/// The quarantine names of one bundle, and the names they stand for.
struct Bundle {
    receipt: String,
    stem: String,
    held: String,
    sidecars: String,
}

impl Bundle {
    fn new(receipt: &str, token: &str) -> Self {
        let stem = receipt.strip_suffix(".jsonl").unwrap_or(receipt);
        Self {
            receipt: String::from(receipt),
            stem: String::from(stem),
            held: alloc::format!("{QUARANTINE_PREFIX}{token}-{stem}{HELD}"),
            sidecars: alloc::format!("{QUARANTINE_PREFIX}{token}-{stem}{SIDECARS}"),
        }
    }
}

impl Deleting<'_> {
    /// Deletes each chosen bundle that is still the one decided on, through its quarantine
    /// names.
    pub(super) fn delete<F: Filesystem, R: Randomness>(
        &self,
        fs: &mut F,
        randomness: &mut R,
        chosen: Vec<Seen>,
        counted: u64,
    ) -> RetentionOutcome {
        let mut tally = Tally::default();
        for decided in chosen {
            self.delete_one(fs, randomness, &decided, &mut tally);
        }
        RetentionOutcome::Deleted {
            counted,
            receipts: tally.receipts,
            unfinished: tally.unfinished,
            left: tally.left,
            stranded: tally.stranded,
        }
    }

    fn delete_one<F: Filesystem, R: Randomness>(
        &self,
        fs: &mut F,
        randomness: &mut R,
        decided: &Seen,
        tally: &mut Tally,
    ) {
        // It moved since the decision, or another tool's file is at the name: not ours to touch.
        // This is only a filter; the check that binds is the one under the quarantine name.
        if observe(fs, self.dir, &decided.name).as_ref() != Some(decided)
            || head_tool(fs, self.dir, &decided.name).as_deref() != Some(self.tool)
        {
            return;
        }
        let bundle = Bundle::new(&decided.name, &token(randomness));
        // On any error nothing moved: the file stays under its own name, untouched.
        if fs
            .rename_in(self.dir, &bundle.receipt, &bundle.held)
            .is_err()
        {
            return;
        }
        let has_sidecars = match fs.rename_in(self.dir, &bundle.stem, &bundle.sidecars) {
            Ok(()) => true,
            Err(e) if e.kind() == FsErrorKind::NotFound => false,
            Err(_) => {
                self.give_back(fs, &bundle, false, &mut tally.stranded);
                return;
            }
        };
        if !self.still_ours(fs, decided, &bundle.held) {
            self.give_back(fs, &bundle, has_sidecars, &mut tally.stranded);
            return;
        }
        let receipt_gone = match fs.remove_in(self.dir, &bundle.held) {
            Ok(()) => true,
            Err(e) => e.kind() == FsErrorKind::NotFound,
        };
        if !receipt_gone {
            // Kept whole, under its own names again where they are free.
            let receipt_back = self.give_back(fs, &bundle, has_sidecars, &mut tally.stranded);
            let at = if receipt_back {
                &bundle.receipt
            } else {
                &bundle.held
            };
            tally.left.push(alloc::format!("{}/{at}", self.dir_path));
            tally.unfinished.push(bundle.receipt);
            return;
        }
        let sidecars_gone = !has_sidecars
            || match fs.remove_dir_all_in(self.dir, &bundle.sidecars) {
                Ok(()) => true,
                Err(e) => e.kind() == FsErrorKind::NotFound,
            };
        if sidecars_gone {
            tally.receipts.push(bundle.receipt);
        } else {
            // Never moved back to the stem, which a new receipt may own by now.
            tally
                .left
                .push(alloc::format!("{}/{}", self.dir_path, bundle.sidecars));
            tally.unfinished.push(bundle.receipt);
        }
    }

    /// Moves the bundle's parts back under their own names, the receipt first and its sidecars
    /// only if the receipt went back; each part that cannot go back is stranded. Says whether
    /// the receipt went back.
    fn give_back<F: Filesystem>(
        &self,
        fs: &mut F,
        bundle: &Bundle,
        has_sidecars: bool,
        stranded: &mut Vec<Stranded>,
    ) -> bool {
        let receipt_back = give_name_back(fs, self.dir, &bundle.held, &bundle.receipt, stranded);
        if has_sidecars {
            if receipt_back {
                give_name_back(fs, self.dir, &bundle.sidecars, &bundle.stem, stranded);
            } else {
                stranded.push(Stranded {
                    receipt: bundle.stem.clone(),
                    quarantined_as: bundle.sidecars.clone(),
                });
            }
        }
        receipt_back
    }

    /// Whether the file under `held` is the receipt decided on: this tool's head, the same
    /// length and modification time, and still eligible.
    fn still_ours<F: Filesystem>(&self, fs: &F, decided: &Seen, held: &str) -> bool {
        let Some(now) = observe(fs, self.dir, held) else {
            return false;
        };
        now.len == decided.len
            && now.modified == decided.modified
            && head_tool(fs, self.dir, held).as_deref() == Some(self.tool)
            && eligible(fs, self.dir, &now, self.reference)
    }
}

/// Renames `quarantine` back to `name`, never replacing anything; when it cannot, the entry is
/// stranded. Says whether it went back.
fn give_name_back<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    quarantine: &str,
    name: &str,
    stranded: &mut Vec<Stranded>,
) -> bool {
    let back = fs.rename_in(dir, quarantine, name).is_ok();
    if !back {
        stranded.push(Stranded {
            receipt: String::from(name),
            quarantined_as: String::from(quarantine),
        });
    }
    back
}

/// Gives back, without replacing anything, what earlier passes left under quarantine names
/// beneath the held directory, and deletes none of it. See the module's "Recovery".
pub(super) fn recover<F: Filesystem>(fs: &mut F, dir: DirHandle) -> Recovery {
    let mut recovery = Recovery::default();
    let Ok(mut names) = fs.list_dir_in(dir, "") else {
        return recovery;
    };
    names.sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    let parsed: Vec<(String, Part<'_>)> = names
        .iter()
        .filter_map(|name| parse(name).map(|part| (name.clone(), part)))
        .collect();
    let mut held_back: Vec<&str> = Vec::new();
    for (name, part) in parsed.iter().filter(|(_, part)| part.held) {
        let original = alloc::format!("{}.jsonl", part.stem);
        if give_name_back(fs, dir, name, &original, &mut recovery.stranded) {
            recovery.restored.push(original);
            held_back.push(part.token);
        }
    }
    for (name, part) in parsed.iter().filter(|(_, part)| !part.held) {
        let original = String::from(part.stem);
        if !held_back.contains(&part.token) {
            recovery.stranded.push(Stranded {
                receipt: original,
                quarantined_as: name.clone(),
            });
        } else if give_name_back(fs, dir, name, &original, &mut recovery.stranded) {
            recovery.restored.push(original);
        }
    }
    recovery
        .restored
        .sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    recovery
}

/// One part of a bundle under its quarantine name.
struct Part<'a> {
    token: &'a str,
    stem: &'a str,
    /// The receipt (`.held`), or its sidecar directory (`.sidecars`).
    held: bool,
}

/// The parts of a quarantine name, or `None` for any other name.
fn parse(name: &str) -> Option<Part<'_>> {
    let rest = name.strip_prefix(QUARANTINE_PREFIX)?;
    let token = rest.get(..TOKEN_DIGITS)?;
    if !token.bytes().all(|b| HEX.contains(&b)) {
        return None;
    }
    let rest = rest.get(TOKEN_DIGITS..)?.strip_prefix('-')?;
    let (stem, held) = match rest.strip_suffix(HELD) {
        Some(stem) => (stem, true),
        None => (rest.strip_suffix(SIDECARS)?, false),
    };
    (!stem.is_empty()).then_some(Part { token, stem, held })
}

/// A token only this call knows: 128 bits from the randomness port, as lowercase hexadecimal.
fn token<R: Randomness>(randomness: &mut R) -> String {
    let mut bytes = [0_u8; 16];
    randomness.fill(&mut bytes);
    let mut token = String::with_capacity(TOKEN_DIGITS);
    for byte in bytes {
        for nibble in [byte >> 4, byte & 0x0f] {
            token.push(char::from(
                HEX.get(usize::from(nibble)).copied().unwrap_or(b'0'),
            ));
        }
    }
    token
}

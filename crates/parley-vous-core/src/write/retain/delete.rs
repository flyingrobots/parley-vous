//! This module owns how retention deletes a bundle it has chosen: bound to the very file whose
//! owner it checked, through a quarantine name only it knows (spec §5.1).
//!
//! Checking a file by name and then deleting it by name leaves a window in which another file
//! can take the name; the deletion would then remove a file nobody checked. So the receipt is
//! first moved, in one atomic no-replace rename beneath the held directory
//! ([`Filesystem::rename_in`]), to a name made of 128 random bits that no other program can
//! know or plant. The file under that name is the file that was moved, and nothing else can move
//! it there or replace it, so it is checked once more under that name (this tool's head, the
//! same length and modification time as at the decision, still eligible) and only then deleted,
//! and its sidecar directory after it. A file that fails the check is moved back under its own
//! name, never replacing anything there; when the name was taken meanwhile it is left under the
//! quarantine name and reported with both names ([`Stranded`]), and never deleted. A receipt
//! that cannot be removed is moved back too, and keeps its sidecars.

use alloc::string::String;
use alloc::vec::Vec;

use super::{RetentionOutcome, Seen, Stranded, eligible, head_tool, observe};
use crate::port::{DirHandle, Filesystem, FsErrorKind, Randomness, UnixNanos};

/// The prefix of a quarantine name. It does not end in `.jsonl`, so no retention and no reader
/// takes a quarantined file for a receipt.
const QUARANTINE_PREFIX: &str = ".retention-";

/// The digits of a quarantine name.
const HEX: &[u8; 16] = b"0123456789abcdef";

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

impl Deleting<'_> {
    /// Deletes each chosen bundle that is still the one decided on: the receipt, through its
    /// quarantine name, then its sidecar directory.
    pub(super) fn delete<F: Filesystem, R: Randomness>(
        &self,
        fs: &mut F,
        randomness: &mut R,
        chosen: Vec<Seen>,
        counted: u64,
    ) -> RetentionOutcome {
        let mut tally = Tally::default();
        for decided in chosen {
            self.delete_one(fs, randomness, decided, &mut tally);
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
        decided: Seen,
        tally: &mut Tally,
    ) {
        // It moved since the decision, or another tool's file is at the name: not ours to touch.
        // This is only a filter; the check that binds is the one under the quarantine name.
        if observe(fs, self.dir, &decided.name).as_ref() != Some(&decided)
            || head_tool(fs, self.dir, &decided.name).as_deref() != Some(self.tool)
        {
            return;
        }
        let quarantine = quarantine_name(randomness);
        // On any error nothing moved: the file stays under its own name, untouched.
        if fs.rename_in(self.dir, &decided.name, &quarantine).is_err() {
            return;
        }
        if !self.still_ours(fs, &decided, &quarantine) {
            // Moved back, never over another file; a name taken meanwhile strands it.
            if fs.rename_in(self.dir, &quarantine, &decided.name).is_err() {
                tally.stranded.push(Stranded {
                    receipt: decided.name,
                    quarantined_as: quarantine,
                });
            }
            return;
        }
        let receipt_gone = match fs.remove_in(self.dir, &quarantine) {
            Ok(()) => true,
            Err(e) => e.kind() == FsErrorKind::NotFound,
        };
        if !receipt_gone {
            // Kept whole, sidecars included, and under its own name again where it can be, so a
            // reader still finds it.
            let at = if fs.rename_in(self.dir, &quarantine, &decided.name).is_ok() {
                decided.name.clone()
            } else {
                quarantine
            };
            tally.left.push(alloc::format!("{}/{at}", self.dir_path));
            tally.unfinished.push(decided.name);
            return;
        }
        let stem = decided.name.strip_suffix(".jsonl").unwrap_or(&decided.name);
        let sidecars_gone = match fs.remove_dir_all_in(self.dir, stem) {
            Ok(()) => true,
            Err(e) => e.kind() == FsErrorKind::NotFound,
        };
        if sidecars_gone {
            tally.receipts.push(decided.name);
        } else {
            tally.left.push(alloc::format!("{}/{stem}", self.dir_path));
            tally.unfinished.push(decided.name);
        }
    }

    /// Whether the file under `quarantine` is the receipt decided on: this tool's head, the same
    /// length and modification time, and still eligible.
    fn still_ours<F: Filesystem>(&self, fs: &F, decided: &Seen, quarantine: &str) -> bool {
        let Some(now) = observe(fs, self.dir, quarantine) else {
            return false;
        };
        now.len == decided.len
            && now.modified == decided.modified
            && head_tool(fs, self.dir, quarantine).as_deref() == Some(self.tool)
            && eligible(fs, self.dir, &now, self.reference)
    }
}

/// A name beneath the receipt directory that only this call knows: 128 bits from the
/// randomness port, as lowercase hexadecimal.
fn quarantine_name<R: Randomness>(randomness: &mut R) -> String {
    let mut bytes = [0_u8; 16];
    randomness.fill(&mut bytes);
    let mut name = String::from(QUARANTINE_PREFIX);
    for byte in bytes {
        for nibble in [byte >> 4, byte & 0x0f] {
            name.push(char::from(
                HEX.get(usize::from(nibble)).copied().unwrap_or(b'0'),
            ));
        }
    }
    name
}

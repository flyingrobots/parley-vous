//! This module owns deleting one history segment so that the file deleted is the file retention
//! judged (spec §5.1 for the stream).
//!
//! A cooperating run may append to an old segment, or create one again at its name, at any
//! moment, a run that started on that day among them. Unlinking the name after judging it would
//! delete whatever is there by then, a fresh line included. So the segment is first moved to a
//! name only this pass knows, in one atomic no-replace rename beneath the held directory
//! ([`Filesystem::rename_in`]): from then on no writer can reach it, since a writer appends by the
//! segment's name and creates a new segment when the name is gone, except an append that had
//! opened it before the move. It is then looked at again
//! under the new name, and deleted only if its length and modification time are those it was
//! judged by. Otherwise it goes back under its name, untouched; if that name was taken meanwhile
//! (a writer created the segment again), it is left under the quarantine name, never deleted, and
//! reported. That last look is the cutoff: a line an append that opened the segment before the
//! move writes after it is deleted with the segment (the history module's "Threat model").
//!
//! The quarantine name, `.history-<128 random bits>-<segment>.held`, is not a segment name, so
//! nothing ever deletes it. A pass that stops between the move and the deletion (a crash) leaves
//! it there whole: an operator may remove it, or append it back.

use alloc::string::String;

use crate::port::{DirHandle, EntryKind, Filesystem, FsErrorKind, Metadata, Randomness};

const HEX: &[u8; 16] = b"0123456789abcdef";

/// What became of one segment retention chose to delete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Removed {
    /// It was deleted, and it was the file judged.
    Deleted,
    /// It was gone already: another pass deleted it first.
    Gone,
    /// It changed after it was judged: it is back under its name, untouched.
    Changed,
    /// It changed, or could not be deleted, and its name was taken meanwhile: it is left under
    /// `held`. With `stop`, a host error refused to give it back.
    Stranded {
        held: String,
        stop: Option<FsErrorKind>,
    },
    /// A host error, before the move or while it was looked at or deleted under the quarantine
    /// name: the segment is under its name, untouched.
    Stopped(FsErrorKind),
}

/// A token only this call knows: 128 bits from the randomness port, as lowercase hexadecimal.
fn token<R: Randomness>(randomness: &mut R) -> String {
    let mut bytes = [0_u8; 16];
    randomness.fill(&mut bytes);
    let mut token = String::with_capacity(32);
    for byte in bytes {
        for nibble in [byte >> 4, byte & 0x0f] {
            token.push(char::from(
                HEX.get(usize::from(nibble)).copied().unwrap_or(b'0'),
            ));
        }
    }
    token
}

/// Deletes the segment `name` beneath `dir` if it is still the file `seen` described when it was
/// judged.
pub(super) fn remove_judged<F: Filesystem, R: Randomness>(
    fs: &mut F,
    randomness: &mut R,
    dir: DirHandle,
    name: &str,
    seen: Metadata,
) -> Removed {
    let held = alloc::format!(".history-{}-{name}.held", token(randomness));
    match fs.rename_in(dir, name, &held) {
        Ok(()) => {}
        Err(e) if e.kind() == FsErrorKind::NotFound => return Removed::Gone,
        // Nothing moved.
        Err(e) => return Removed::Stopped(e.kind()),
    }
    let same = match fs.metadata_in(dir, &held) {
        Ok(now) => {
            !now.is_link()
                && now.kind() == EntryKind::File
                && now.byte_len() == seen.byte_len()
                && now.modified() == seen.modified()
        }
        // A host error is never "unchanged": the segment goes back, and the pass stops.
        Err(e) => return put_back(fs, dir, name, held, Some(e.kind())),
    };
    if !same {
        return put_back(fs, dir, name, held, None);
    }
    match fs.remove_in(dir, &held) {
        Ok(()) => Removed::Deleted,
        Err(e) if e.kind() == FsErrorKind::NotFound => Removed::Deleted,
        Err(e) => put_back(fs, dir, name, held, Some(e.kind())),
    }
}

/// Gives the segment its name back. `error` is the host error that made the pass give it back,
/// which stops the pass once the segment is back.
fn put_back<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    name: &str,
    held: String,
    error: Option<FsErrorKind>,
) -> Removed {
    match fs.rename_in(dir, &held, name) {
        Ok(()) => error.map_or(Removed::Changed, Removed::Stopped),
        // A writer created the segment again meanwhile: both are kept, neither touched.
        Err(e) if e.kind() == FsErrorKind::AlreadyExists => Removed::Stranded { held, stop: error },
        Err(e) => Removed::Stranded {
            held,
            stop: Some(e.kind()),
        },
    }
}

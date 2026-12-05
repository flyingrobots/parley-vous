//! This module owns a read's retention of its own receipts (flyingrobots/parley-vous#435): the
//! policy a caller configures ([`ReaderRetention`]), and the pass every recorded read and
//! drill-down makes over the receipts reads left, through the core's retention
//! ([`Run::retain`](crate::write::Run::retain)) and nothing of its own.

use core::num::NonZeroU64;

/// How many receipts of its own reads a reader keeps in the receipt directory a read writes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReaderRetention {
    /// Keep every read's receipt: no read deletes anything, and its head declares no deletion.
    KeepAll,
    /// Keep the newest `n` receipts of this reader's reads, the read's own included.
    KeepLast(NonZeroU64),
}

/// How many receipts of its own reads a reader keeps unless told otherwise.
pub const DEFAULT_READ_RECEIPTS_KEPT: NonZeroU64 = match NonZeroU64::new(100) {
    Some(n) => n,
    None => NonZeroU64::MIN,
};

impl Default for ReaderRetention {
    fn default() -> Self {
        Self::KeepLast(DEFAULT_READ_RECEIPTS_KEPT)
    }
}

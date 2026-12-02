//! SHA-256, so the core can name a repository's state directory (spec §5) and, in later rule
//! areas, check a sidecar's `sha256` (§5). It is `RustCrypto`'s `sha2` (audited, `no_std`, pinned to
//! an exact version in `Cargo.toml`), not a digest written here. The writer
//! (flyingrobots/parley-vous#222) needs the same digest for `inv` (§2.2) and should use this one.

use alloc::string::String;
use core::fmt::Write as _;

use sha2::{Digest, Sha256};

/// The SHA-256 of `bytes`: 32 bytes.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// The SHA-256 of `bytes` as 64 lowercase hex digits.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(64);
    for byte in sha256(bytes) {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

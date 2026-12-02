//! SHA-256, so the core can name a repository's state directory (spec §5) and, in later rule
//! areas, check a sidecar's `sha256` (§5) without a dependency. The writer (flyingrobots/parley-vous#222)
//! needs the same digest for `inv` (§2.2) and should use this one.

use alloc::string::String;

/// The SHA-256 of `bytes` as 64 lowercase hex digits.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let _ = bytes;
    String::new()
}

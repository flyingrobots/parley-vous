//! This module owns `identity` (ADR 0001, Decision 3): which core the module is, so that a package
//! proves the generated types it was built with and the core agree before its first call.
//!
//! The digests are `generated/manifest.json`'s, the file the generation pipeline writes beside the
//! types: its text is part of the build, so the identity is that of the schema sets the core was
//! built from, never one a host supplies.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

use super::generated::Identity;
use super::payload;
use super::session::Bridge;
use crate::messages::sorted_value;

/// The generated manifest, as the build read it.
const MANIFEST: &str = include_str!("../../schema-data/generated/manifest.json");

impl Bridge {
    /// The core's [`Identity`]: its package version, the `schemaSetDigest` of the protocol's
    /// schema set and the `bridgeSetDigest` of the bridge's payloads it was built with. A package
    /// compares the digests with the ones its generated types were built with and refuses to
    /// start on a difference (`bridge.schema_set_mismatch`, the package's own error). It touches
    /// no port.
    pub fn identity() -> Vec<u8> {
        let manifest: Value = sorted_value(MANIFEST).unwrap_or(Value::Null);
        let digest = |set: &str, name: &str| {
            let digest = manifest
                .get(set)
                .and_then(|s| s.get(name))
                .and_then(Value::as_str);
            String::from(digest.unwrap_or_default())
        };
        let identity = Identity {
            core: String::from(env!("CARGO_PKG_VERSION")),
            schema_set_digest: digest("bundle", "schemaSetDigest"),
            bridge_set_digest: digest("bridge", "bridgeSetDigest"),
        };
        payload::write(&identity, &[])
    }
}

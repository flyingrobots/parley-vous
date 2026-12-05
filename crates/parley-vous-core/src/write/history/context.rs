//! The origin of identity fields carried from the writer to a history transform.

use crate::write::{Record, Scrub};

/// Which writer identity fields the original builder supplied. A transform invoked
/// outside a writer has an empty context. Passing this context through a composed
/// transform keeps the same provenance without inferring trust from JSON values.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ProjectionContext(u16);

const ROOTS: [&str; 11] = [
    "tool", "v", "inv", "sha256", "name", "id", "version", "code", "inputs", "effects", "emits",
];

impl ProjectionContext {
    pub(crate) fn for_line(record: &Record, how: &Scrub<'_>, receipt_only: &[&str]) -> Self {
        if !matches!(how, Scrub::Writer { .. }) || record.schema_version() != "1.0.0" {
            return Self::default();
        }
        // Only roots that actually declare identity positions in this message.
        // A caller's extension with the same name on another message is free data.
        let declared: &[&str] = match record.schema_id() {
            "parley-vous.run.bootstrap" => &["tool", "v", "inv"],
            "parley-vous.receipt.head" => &["tool", "v", "inv", "inputs", "effects"],
            "parley-vous.receipt.inputs" => &["inputs", "inv"],
            "parley-vous.command" => &["name", "effects", "emits"],
            "parley-vous.schema" => &["id", "version"],
            "parley-vous.sidecar" => &["sha256"],
            "parley-vous.cache.hit" => &["inv"],
            "parley-vous.warning" | "parley-vous.error" => &["code"],
            "parley-vous.startup.failed" => &["tool", "v", "code"],
            "parley-vous.history.transform" => &["name", "sha256"],
            _ => return Self::default(),
        };
        let mut bits = 0;
        for (index, &name) in ROOTS.iter().enumerate() {
            if declared.contains(&name)
                && !receipt_only.contains(&name)
                && record.body().contains_key(name)
            {
                bits |= 1 << index;
            }
        }
        Self(bits)
    }

    pub(crate) fn owns_root(self, path: &[alloc::string::String]) -> bool {
        self.0 != 0
            && path
                .first()
                .and_then(|root| ROOTS.iter().position(|&s| s == root))
                .is_some_and(|i| self.0 & (1 << i) != 0)
    }
}

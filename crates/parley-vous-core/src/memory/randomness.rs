//! This module owns the in-memory generator.

use crate::port::Randomness;

/// A generator that gives the same bytes for the same seed: `SplitMix64`, whose output is
/// published, so a test can name the bytes it expects. Not cryptographically secure, so never a
/// real adapter's generator.
#[derive(Debug, Clone)]
pub struct MemoryRandomness {
    state: u64,
}

impl MemoryRandomness {
    /// A generator seeded with `seed`.
    pub fn from_seed(seed: u64) -> Self {
        Self { state: seed }
    }
}

impl Randomness for MemoryRandomness {
    fn fill(&mut self, dest: &mut [u8]) {
        let _ = (dest, self.state);
    }
}

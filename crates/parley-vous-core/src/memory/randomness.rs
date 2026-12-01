//! This module owns the in-memory generator.

use crate::port::Randomness;

/// A generator that gives the same bytes for the same seed: `SplitMix64`, whose output is
/// published, so a test can name the bytes it expects. Each output fills eight bytes, least
/// significant first; a fill whose length is not a multiple of eight discards the rest of its
/// last output. Not cryptographically secure, so never a real adapter's generator.
#[derive(Debug, Clone)]
pub struct MemoryRandomness {
    state: u64,
}

impl MemoryRandomness {
    /// A generator seeded with `seed`.
    pub fn from_seed(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_output(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl Randomness for MemoryRandomness {
    fn fill(&mut self, dest: &mut [u8]) {
        for chunk in dest.chunks_mut(8) {
            for (byte, value) in chunk.iter_mut().zip(self.next_output().to_le_bytes()) {
                *byte = value;
            }
        }
    }
}

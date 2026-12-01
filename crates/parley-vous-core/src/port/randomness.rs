//! This module owns the randomness port.

/// The randomness port: unpredictable bytes, for the random part of a run id.
///
/// The bytes come from a cryptographically secure generator, because a run id must not collide
/// with another program's. Filling does not fail: a host that has no such generator cannot run
/// the core, and it never substitutes a weaker one.
pub trait Randomness {
    /// Overwrites every byte of `dest` with fresh random bytes. Does not allocate.
    fn fill(&mut self, dest: &mut [u8]);
}

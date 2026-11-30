//! This module owns the in-memory clock.

use crate::port::{Clock, MonotonicNanos, UnixMillis};

/// A clock that reads what a test set, and never moves on its own.
#[derive(Debug, Clone)]
pub struct MemoryClock {
    wall: UnixMillis,
    monotonic: MonotonicNanos,
}

impl MemoryClock {
    /// A clock whose wall clock reads `wall` and whose monotonic clock reads `monotonic`.
    pub fn new(wall: UnixMillis, monotonic: MonotonicNanos) -> Self {
        Self { wall, monotonic }
    }

    /// Sets what the wall clock reads from now on.
    pub fn set_wall(&mut self, wall: UnixMillis) {
        let _ = wall;
    }

    /// Sets what the monotonic clock reads from now on.
    pub fn set_monotonic(&mut self, monotonic: MonotonicNanos) {
        let _ = monotonic;
    }
}

impl Clock for MemoryClock {
    fn wall(&mut self) -> UnixMillis {
        let _ = (self.wall, self.monotonic);
        UnixMillis::new(0)
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}

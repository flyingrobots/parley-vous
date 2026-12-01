//! This module owns the clock port and the units of time that cross the core's ports.

/// A wall-clock reading: milliseconds since the Unix epoch.
///
/// The clock port reports it as the host reads it. Whether the core believes a reading (a run id
/// can hold only 0 to 2^48 - 1) is the core's rule, not the host's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnixMillis(i64);

impl UnixMillis {
    /// The reading `millis` milliseconds after the Unix epoch; negative is before it.
    pub const fn new(millis: i64) -> Self {
        Self(millis)
    }

    /// The milliseconds since the Unix epoch.
    pub const fn get(self) -> i64 {
        self.0
    }
}

/// A file's modification time: nanoseconds since the Unix epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnixNanos(i64);

impl UnixNanos {
    /// The time `nanos` nanoseconds after the Unix epoch; negative is before it.
    pub const fn new(nanos: i64) -> Self {
        Self(nanos)
    }

    /// The nanoseconds since the Unix epoch.
    pub const fn get(self) -> i64 {
        self.0
    }
}

/// A monotonic-clock reading in nanoseconds. Only the difference between two readings means
/// anything: the origin is the host's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonotonicNanos(u64);

impl MonotonicNanos {
    /// The reading `nanos` nanoseconds after the host's origin.
    pub const fn new(nanos: u64) -> Self {
        Self(nanos)
    }

    /// The nanoseconds after the host's origin.
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// The clock port: the wall clock, which stamps run ids, every line's `t`, the history stream's
/// day file and retention by age; and a monotonic clock, which a read's time budget is measured
/// on, so that a wall-clock adjustment mid-read moves no deadline.
///
/// Neither reading fails: a host that cannot read its clock cannot run the core.
pub trait Clock {
    /// The wall clock now. Does not block.
    fn wall(&mut self) -> UnixMillis;

    /// The monotonic clock now. Never earlier than an earlier reading. Does not block.
    fn monotonic(&mut self) -> MonotonicNanos;
}

//! The in-memory clock against the clock port's contract.
//! Oracle: the readings each test set; the clock never moves on its own.

use parley_vous_core::memory::MemoryClock;
use parley_vous_core::port::{Clock, MonotonicNanos, UnixMillis};

#[test]
fn wall_reads_the_time_the_clock_was_made_with() {
    let mut clock = MemoryClock::new(UnixMillis::new(1_795_326_412_346), MonotonicNanos::new(0));
    assert_eq!(clock.wall(), UnixMillis::new(1_795_326_412_346));
}

#[test]
fn wall_reads_the_time_set_last() {
    let mut clock = MemoryClock::new(UnixMillis::new(1), MonotonicNanos::new(0));
    clock.set_wall(UnixMillis::new(1_795_326_412_400));
    assert_eq!(clock.wall(), UnixMillis::new(1_795_326_412_400));
}

#[test]
fn monotonic_reads_the_time_the_clock_was_made_with() {
    let mut clock = MemoryClock::new(UnixMillis::new(0), MonotonicNanos::new(5_000_000));
    assert_eq!(clock.monotonic(), MonotonicNanos::new(5_000_000));
}

#[test]
fn monotonic_reads_the_time_set_last() {
    let mut clock = MemoryClock::new(UnixMillis::new(0), MonotonicNanos::new(1));
    clock.set_monotonic(MonotonicNanos::new(2_500_000_000));
    assert_eq!(clock.monotonic(), MonotonicNanos::new(2_500_000_000));
}

//! The in-memory stdout and stderr against the streams port's contract.
//! Oracle: the contract `Streams::write`'s documentation states (src/port/streams.rs).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::MemoryStreams;
use parley_vous_core::port::{StreamName, Streams};

#[test]
fn write_keeps_every_byte_written_to_stdout_in_order() {
    let mut streams = MemoryStreams::new();
    streams.write(StreamName::Stdout, b"{\"seq\":0}\n").unwrap();
    streams.write(StreamName::Stdout, b"{\"seq\":3}\n").unwrap();
    assert_eq!(
        streams.written(StreamName::Stdout),
        b"{\"seq\":0}\n{\"seq\":3}\n"
    );
}

#[test]
fn write_to_stderr_does_not_reach_stdout() {
    let mut streams = MemoryStreams::new();
    streams
        .write(StreamName::Stderr, b"{\"event\":\"error\"}\n")
        .unwrap();
    assert_eq!(
        (
            streams.written(StreamName::Stderr),
            streams.written(StreamName::Stdout)
        ),
        (&b"{\"event\":\"error\"}\n"[..], &b""[..])
    );
}

#[test]
fn write_to_a_refused_stream_fails_and_keeps_nothing() {
    let mut streams = MemoryStreams::new();
    streams.refuse(StreamName::Stdout);
    let err = streams.write(StreamName::Stdout, b"line\n").unwrap_err();
    assert_eq!(
        (err.stream(), streams.written(StreamName::Stdout)),
        (StreamName::Stdout, &b""[..])
    );
}

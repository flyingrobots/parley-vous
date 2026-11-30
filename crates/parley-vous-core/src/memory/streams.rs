//! This module owns the in-memory stdout and stderr.

use alloc::vec::Vec;

use crate::port::{StreamError, StreamName, Streams};

/// Stdout and stderr kept as bytes, either of which a test can make refuse writes.
#[derive(Debug, Clone, Default)]
pub struct MemoryStreams {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    stdout_refused: bool,
    stderr_refused: bool,
}

impl MemoryStreams {
    /// Two empty streams that accept every write.
    pub fn new() -> Self {
        Self::default()
    }

    /// Everything written to `stream` so far, in order.
    pub fn written(&self, stream: StreamName) -> &[u8] {
        let _ = stream;
        &[]
    }

    /// Makes every later write to `stream` fail, as a closed pipe does.
    pub fn refuse(&mut self, stream: StreamName) {
        let _ = stream;
    }
}

impl Streams for MemoryStreams {
    fn write(&mut self, stream: StreamName, bytes: &[u8]) -> Result<(), StreamError> {
        let _ = (
            bytes,
            &self.stdout,
            &self.stderr,
            self.stdout_refused,
            self.stderr_refused,
        );
        Err(StreamError::new(stream, "not implemented".into()))
    }
}

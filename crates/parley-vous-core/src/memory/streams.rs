//! This module owns the in-memory stdout and stderr.

use alloc::string::String;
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
        match stream {
            StreamName::Stdout => &self.stdout,
            StreamName::Stderr => &self.stderr,
        }
    }

    /// Makes every later write to `stream` fail, as a closed pipe does.
    pub fn refuse(&mut self, stream: StreamName) {
        match stream {
            StreamName::Stdout => self.stdout_refused = true,
            StreamName::Stderr => self.stderr_refused = true,
        }
    }
}

impl Streams for MemoryStreams {
    fn write(&mut self, stream: StreamName, bytes: &[u8]) -> Result<(), StreamError> {
        let (sink, refused) = match stream {
            StreamName::Stdout => (&mut self.stdout, self.stdout_refused),
            StreamName::Stderr => (&mut self.stderr, self.stderr_refused),
        };
        if refused {
            return Err(StreamError::new(
                stream,
                String::from("the stream refuses writes"),
            ));
        }
        sink.extend_from_slice(bytes);
        Ok(())
    }
}

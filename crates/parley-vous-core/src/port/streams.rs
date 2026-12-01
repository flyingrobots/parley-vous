//! This module owns the streams port: the process's stdout and stderr.

use alloc::string::String;
use core::fmt;

/// One of the two output streams the protocol writes to (§1.2). The core never reads stdin: a
/// program supplies its stdin bytes to the core as a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StreamName {
    /// The process's standard output: results and the bootstrap line.
    Stdout,
    /// The process's standard error: errors, warnings and startup failures.
    Stderr,
}

/// A write to a stream failed. The host's description is kept as text; the core decides what the
/// failure means for the run (§5.4: status 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamError {
    stream: StreamName,
    message: String,
}

impl StreamError {
    /// A failed write to `stream`, as the host describes it.
    pub fn new(stream: StreamName, message: String) -> Self {
        Self { stream, message }
    }

    /// The stream the write was for.
    pub fn stream(&self) -> StreamName {
        self.stream
    }

    /// The host's description of the failure.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for StreamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self.stream {
            StreamName::Stdout => "stdout",
            StreamName::Stderr => "stderr",
        };
        write!(f, "writing to {name} failed: {}", self.message)
    }
}

impl core::error::Error for StreamError {}

/// The streams port: stdout and stderr.
pub trait Streams {
    /// Writes all of `bytes` to `stream`, or fails. A host whose write is partial, or which must
    /// wait for a full pipe, continues until every byte is written; it never reports success for
    /// fewer. May block.
    ///
    /// It returns only after the bytes have left every buffer the host holds and been handed to
    /// the operating system: a failure the host would learn of at a later flush is this call's
    /// failure (§5.4), and the lines reach a reader as they happen. A host does not buffer a
    /// stream between calls.
    ///
    /// # Errors
    ///
    /// [`StreamError`] when the stream refuses the bytes, for example because it is closed.
    fn write(&mut self, stream: StreamName, bytes: &[u8]) -> Result<(), StreamError>;
}

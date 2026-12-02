//! Buffering a receipt file to newlines.

use alloc::vec::Vec;

use crate::port::{Filesystem, FsError};

/// How many bytes one read of a file asks for: 64 KiB.
pub const CHUNK_BYTES: u32 = 64 * 1024;

/// One complete line, or the unterminated fragment at the end of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawLine {
    /// The 1-based position, counting complete lines; the fragment takes the next number.
    pub n: usize,
    /// The bytes, without the newline that ended them.
    pub bytes: Vec<u8>,
}

/// Bytes in, complete lines out.
#[derive(Debug, Default)]
pub struct LineBuffer {
    held: Vec<u8>,
    n: usize,
}

impl LineBuffer {
    /// An empty buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes a chunk; returns the lines it finished.
    pub fn push(&mut self, chunk: &[u8]) -> Vec<RawLine> {
        let _ = (chunk, &self.held, self.n);
        Vec::new()
    }

    /// The fragment that never got its newline, if any.
    pub fn rest(&self) -> Option<RawLine> {
        None
    }

    /// How many complete lines have been taken out.
    pub fn count(&self) -> usize {
        0
    }
}

/// The lines of a file and the fragment after the last newline.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Split {
    /// Complete lines, in order.
    pub lines: Vec<RawLine>,
    /// The unterminated fragment.
    pub unterminated: Option<RawLine>,
}

/// Splits `bytes` the way a reader must.
pub fn split_lines(bytes: &[u8]) -> Split {
    let _ = bytes;
    Split::default()
}

/// Reads the file at the normalised `path` through the port, [`CHUNK_BYTES`] at a time.
///
/// # Errors
///
/// The port's error from the first read that fails.
pub fn read_lines(fs: &impl Filesystem, path: &str) -> Result<Split, FsError> {
    read_lines_chunked(fs, path, CHUNK_BYTES)
}

/// As [`read_lines`], asking for `chunk` bytes at a time.
///
/// # Errors
///
/// As [`read_lines`].
pub fn read_lines_chunked(
    fs: &impl Filesystem,
    path: &str,
    chunk: u32,
) -> Result<Split, FsError> {
    let _ = (fs, path, chunk);
    Ok(Split::default())
}

//! Buffering a receipt file to newlines.
//!
//! Spec §1.4: "A reader MUST buffer until a newline before parsing. A read chunk or a flush is
//! not a line boundary." So the buffer holds bytes, not characters (a multi-byte character split
//! across two reads is not two broken ones), and only `\n` ends a line: a carriage return stays
//! on the line, where it is JSON whitespace. What is left at the end of a file is not a line
//! (§5.4) and is reported as such by the caller.

use alloc::vec::Vec;

use crate::port::{ByteWindow, Filesystem, FsError};

/// How many bytes one read of a file asks for: 64 KiB, so a receipt of ordinary lines takes few
/// reads and a test can still prove the buffering with a small chunk.
pub const CHUNK_BYTES: u32 = 64 * 1024;

/// One complete line, or the unterminated fragment at the end of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawLine {
    /// The 1-based position, counting complete lines; the fragment takes the next number.
    pub n: usize,
    /// The bytes, without the newline that ended them.
    pub bytes: Vec<u8>,
}

/// Bytes in, complete lines out. The remainder is held until the newline that ends it arrives.
#[derive(Debug, Default)]
pub struct LineBuffer {
    held: Vec<u8>,
    /// How much of `held` is already known to hold no newline.
    searched: usize,
    n: usize,
}

impl LineBuffer {
    /// An empty buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes a chunk; returns the lines it finished, in order. A chunk that finishes none
    /// returns nothing.
    pub fn push(&mut self, chunk: &[u8]) -> Vec<RawLine> {
        self.held.extend_from_slice(chunk);
        let mut out = Vec::new();
        let mut start = 0;
        let mut from = self.searched;
        while let Some(at) = self
            .held
            .get(from..)
            .and_then(|tail| tail.iter().position(|&b| b == b'\n'))
        {
            let end = from + at;
            self.n += 1;
            out.push(RawLine {
                n: self.n,
                bytes: self.held.get(start..end).unwrap_or_default().to_vec(),
            });
            start = end + 1;
            from = start;
        }
        self.held.drain(..start);
        self.searched = self.held.len();
        out
    }

    /// The fragment that never got its newline, if any.
    pub fn rest(&self) -> Option<RawLine> {
        (!self.held.is_empty()).then(|| RawLine {
            n: self.n + 1,
            bytes: self.held.clone(),
        })
    }

    /// How many complete lines have been taken out.
    pub fn count(&self) -> usize {
        self.n
    }
}

/// The complete lines of a file and the fragment after its last newline.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Split {
    /// Complete lines, in order.
    pub lines: Vec<RawLine>,
    /// The unterminated fragment, which is not a line (§5.4).
    pub unterminated: Option<RawLine>,
}

/// Splits `bytes` the way a reader must: on newlines only, with the tail kept apart.
pub fn split_lines(bytes: &[u8]) -> Split {
    let mut buffer = LineBuffer::new();
    let lines = buffer.push(bytes);
    Split {
        lines,
        unterminated: buffer.rest(),
    }
}

/// Reads the file at the normalised `path` through the port, [`CHUNK_BYTES`] at a time, and
/// splits it.
///
/// # Errors
///
/// The port's error from the first read that fails; lines read before it are not returned.
pub(super) fn read_lines(fs: &impl Filesystem, path: &str) -> Result<Split, FsError> {
    read_lines_chunked(fs, path, CHUNK_BYTES)
}

/// As [`read_lines`], asking for `chunk` bytes at a time (at least 1).
///
/// # Errors
///
/// As [`read_lines`].
pub(super) fn read_lines_chunked(
    fs: &impl Filesystem,
    path: &str,
    chunk: u32,
) -> Result<Split, FsError> {
    let chunk = chunk.max(1);
    let mut buffer = LineBuffer::new();
    let mut lines = Vec::new();
    let mut offset: u64 = 0;
    loop {
        let bytes = fs.read_at(path, ByteWindow::new(offset, chunk))?;
        if bytes.is_empty() {
            break;
        }
        offset += u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        lines.extend(buffer.push(&bytes));
    }
    Ok(Split {
        lines,
        unterminated: buffer.rest(),
    })
}

#[cfg(test)]
mod tests {
    use super::{read_lines, read_lines_chunked, split_lines};
    use crate::memory::{Fault, MemoryFilesystem, Op, Paths};
    use crate::port::{Access, Filesystem, FsErrorKind, UnixNanos};
    use alloc::borrow::ToOwned;

    fn fs_with(path: &str, bytes: &[u8]) -> MemoryFilesystem {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/work", Access::Default).unwrap();
        fs.create_new(path, bytes, Access::Default).unwrap();
        fs
    }

    #[test]
    fn chunked_read_matches_whole_split_for_every_chunk_size() {
        let text = "one\ntwo \u{e9}\n\nlast";
        let fs = fs_with("/work/f.jsonl", text.as_bytes());
        let whole = split_lines(text.as_bytes());
        for chunk in [1, 2, 3, 5, 7, 64, 1000] {
            assert_eq!(
                read_lines_chunked(&fs, "/work/f.jsonl", chunk).unwrap(),
                whole,
                "chunk {chunk}"
            );
        }
        assert_eq!(read_lines(&fs, "/work/f.jsonl").unwrap(), whole);
    }

    #[test]
    fn zero_chunk_still_reads_the_file() {
        let fs = fs_with("/work/f.jsonl", b"a\nb\n");
        assert_eq!(
            read_lines_chunked(&fs, "/work/f.jsonl", 0)
                .unwrap()
                .lines
                .len(),
            2
        );
    }

    #[test]
    fn chunked_read_failing_partway_fails_whole_read() {
        let mut fs = fs_with("/work/f.jsonl", b"aaaa\nbbbb\ncccc\n");
        fs.inject(
            Op::ReadAt,
            Paths::Exactly("/work/f.jsonl"),
            Fault::Refuse(FsErrorKind::Other, "I/O error".to_owned()),
            1,
            None,
        )
        .unwrap();
        let err = read_lines_chunked(&fs, "/work/f.jsonl", 6).unwrap_err();
        assert_eq!(err.kind(), FsErrorKind::Other);
    }
}

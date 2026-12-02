//! Buffering a receipt file to newlines and splitting it into lines (spec §1.4, §5.4), through
//! the filesystem port. Oracle: the spec's text, and the TypeScript reader's rows RD-3a, RD-3b,
//! RD-3c, RD-5a and RD-5b (`docs/topics/parley-read/test-plan.md`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_common;

use parley_vous_core::memory::{Fault, Op, Paths};
use parley_vous_core::port::FsErrorKind;
use parley_vous_core::read::{LineBuffer, RawLine, read_lines, read_lines_chunked, split_lines};
use read_common::{put, world};

fn line(n: usize, text: &str) -> RawLine {
    RawLine {
        n,
        bytes: text.as_bytes().to_vec(),
    }
}

#[test]
fn rd_3a_a_line_split_across_two_reads_is_one_line() {
    let mut buffer = LineBuffer::new();
    assert_eq!(buffer.push(b"{\"event\":\"x\","), vec![]);
    assert_eq!(
        buffer.push(b"\"seq\":1}\n"),
        vec![line(1, "{\"event\":\"x\",\"seq\":1}")]
    );
    assert_eq!(buffer.rest(), None);
    assert_eq!(buffer.count(), 1);
}

#[test]
fn rd_3b_a_multi_byte_character_split_across_two_reads_is_decoded_whole() {
    let bytes = "{\"a\":\"é\"}\n".as_bytes();
    let at = bytes.iter().position(|&b| b == 0xC3).unwrap() + 1; // between the two bytes of é
    let mut buffer = LineBuffer::new();
    assert_eq!(buffer.push(&bytes[..at]), vec![]);
    let lines = buffer.push(&bytes[at..]);
    assert_eq!(lines, vec![line(1, "{\"a\":\"é\"}")]);
    assert_eq!(
        core::str::from_utf8(&lines[0].bytes).unwrap(),
        "{\"a\":\"é\"}"
    );
}

#[test]
fn rd_3c_only_a_newline_ends_a_line() {
    // A carriage return and a form feed are inside the line; CRLF leaves the CR on the line,
    // where it is JSON whitespace.
    let split = split_lines(b"a\rb\x0cc\r\nd\n");
    assert_eq!(split.lines, vec![line(1, "a\rb\x0cc\r"), line(2, "d")]);
    assert_eq!(split.unterminated, None);
}

#[test]
fn a_chunk_that_finishes_several_lines_returns_them_in_order() {
    let mut buffer = LineBuffer::new();
    assert_eq!(buffer.push(b"a\nb\nc"), vec![line(1, "a"), line(2, "b")]);
    assert_eq!(buffer.rest(), Some(line(3, "c")));
    assert_eq!(buffer.push(b"d\n"), vec![line(3, "cd")]);
    assert_eq!(buffer.rest(), None);
}

#[test]
fn empty_lines_are_lines_and_are_counted() {
    let split = split_lines(b"\n\na\n\n");
    assert_eq!(
        split.lines,
        vec![line(1, ""), line(2, ""), line(3, "a"), line(4, "")]
    );
    assert_eq!(split.unterminated, None);
}

#[test]
fn rd_5a_the_fragment_after_the_last_newline_is_not_a_line() {
    let split = split_lines(b"a\n{\"event\":\"end\"}");
    assert_eq!(split.lines, vec![line(1, "a")]);
    assert_eq!(split.unterminated, Some(line(2, "{\"event\":\"end\"}")));
}

#[test]
fn rd_5b_the_same_text_with_its_newline_is_a_line() {
    let split = split_lines(b"a\n{\"event\":\"end\"}\n");
    assert_eq!(
        split.lines,
        vec![line(1, "a"), line(2, "{\"event\":\"end\"}")]
    );
    assert_eq!(split.unterminated, None);
}

#[test]
fn an_empty_file_and_a_lone_newline() {
    assert_eq!(split_lines(b"").lines, vec![]);
    assert_eq!(split_lines(b"").unterminated, None);
    assert_eq!(split_lines(b"\n").lines, vec![line(1, "")]);
}

#[test]
fn bytes_that_are_not_utf_8_are_kept_as_they_are() {
    let split = split_lines(b"\xff\xfe\n\xc3");
    assert_eq!(split.lines[0].bytes, vec![0xff, 0xfe]);
    assert_eq!(split.unterminated.unwrap().bytes, vec![0xc3]);
}

#[test]
fn a_file_is_read_through_the_port_in_chunks_and_split_like_the_whole() {
    let (mut fs, _) = world();
    let text = "one\ntwo \u{e9}\n\nlast";
    put(&mut fs, "/work/f.jsonl", text.as_bytes());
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
fn a_zero_chunk_still_reads_the_file() {
    let (mut fs, _) = world();
    put(&mut fs, "/work/f.jsonl", b"a\nb\n");
    assert_eq!(
        read_lines_chunked(&fs, "/work/f.jsonl", 0)
            .unwrap()
            .lines
            .len(),
        2
    );
}

#[test]
fn a_file_larger_than_one_default_chunk_is_whole() {
    let (mut fs, _) = world();
    let big = (0..30_000)
        .map(|i| format!("{{\"i\":{i}}}\n"))
        .collect::<Vec<_>>()
        .concat();
    assert!(big.len() > 3 * 65_536);
    put(&mut fs, "/work/f.jsonl", big.as_bytes());
    let split = read_lines(&fs, "/work/f.jsonl").unwrap();
    assert_eq!(split.lines.len(), 30_000);
    assert_eq!(split.lines[29_999], line(30_000, "{\"i\":29999}"));
}

#[test]
fn a_read_that_fails_partway_fails_the_whole_read() {
    let (mut fs, _) = world();
    put(&mut fs, "/work/f.jsonl", b"aaaa\nbbbb\ncccc\n");
    // The first chunk reads; the second is refused.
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

#[test]
fn a_missing_file_and_a_directory_are_refused_by_the_port() {
    let (fs, _) = world();
    assert_eq!(
        read_lines(&fs, "/work/none.jsonl").unwrap_err().kind(),
        FsErrorKind::NotFound
    );
    assert_eq!(
        read_lines(&fs, "/work").unwrap_err().kind(),
        FsErrorKind::Other
    );
}

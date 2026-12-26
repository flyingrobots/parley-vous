//! The eight string formats of spec §4.7, each one plain code over the string: no regular
//! expression and no allocation. `conformance/formats/cases.jsonl` holds the cases every
//! implementation runs.
//!
//! A format decides a string alone. It is case-sensitive, asks nothing of the filesystem, and is
//! not a replacement for a field's other constraints (`minLength` is the schema's).

/// The name of the SHA-256 digest format.
pub const SHA256: &str = "parley-vous-sha256";
/// The name of the lowercase even-length hexadecimal format.
pub const HEX: &str = "parley-vous-hex";
/// The name of the dotted lowercase code format.
pub const CODE: &str = "parley-vous-code";
/// The name of the startup code format.
pub const STARTUP_CODE: &str = "parley-vous-startup-code";
/// The name of the core `MAJOR.MINOR.PATCH` format.
pub const SEMVER: &str = "parley-vous-semver";
/// The name of the absolute path format.
pub const ABSOLUTE_PATH: &str = "parley-vous-absolute-path";
/// The name of the relative path format.
pub const RELATIVE_PATH: &str = "parley-vous-relative-path";
/// The name of the JSON Pointer format (RFC 6901).
pub const JSON_POINTER: &str = "json-pointer";

/// Decides `text` against the format `name`: `Some(verdict)` for one of the eight names, `None`
/// for any other name (the protocol defines no other, so the caller decides what that means).
pub fn check(name: &str, text: &str) -> Option<bool> {
    Some(match name {
        SHA256 => sha256(text),
        HEX => hex(text),
        CODE => code(text),
        STARTUP_CODE => startup_code(text),
        SEMVER => semver(text),
        ABSOLUTE_PATH => absolute_path(text),
        RELATIVE_PATH => relative_path(text),
        JSON_POINTER => json_pointer(text),
        _ => return None,
    })
}

/// `parley-vous-sha256`: exactly 64 characters, each `0`-`9` or `a`-`f`.
pub fn sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `parley-vous-hex`: an even number of characters, each `0`-`9` or `a`-`f`.
pub fn hex(text: &str) -> bool {
    text.len().is_multiple_of(2) && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn code_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'))
}

/// `parley-vous-code`: two or more `.`-separated segments, each one or more of `a`-`z`, `0`-`9`
/// and `_`.
pub fn code(text: &str) -> bool {
    let mut segments = 0_usize;
    for segment in text.split('.') {
        if !code_segment(segment) {
            return false;
        }
        segments += 1;
    }
    segments >= 2
}

/// `parley-vous-startup-code`: a code whose first segment is exactly `startup`.
pub fn startup_code(text: &str) -> bool {
    code(text) && text.split('.').next() == Some("startup")
}

/// `parley-vous-semver`: three `.`-separated numbers, each `0` or a digit run without a leading
/// zero; any length.
pub fn semver(text: &str) -> bool {
    let mut segments = 0_usize;
    for segment in text.split('.') {
        let digits = segment.bytes().all(|b| b.is_ascii_digit());
        if segment.is_empty() || !digits || (segment.len() > 1 && segment.starts_with('0')) {
            return false;
        }
        segments += 1;
    }
    segments == 3
}

/// `parley-vous-absolute-path`: the first character is `/`.
pub fn absolute_path(text: &str) -> bool {
    text.starts_with('/')
}

/// `parley-vous-relative-path`: not empty, not beginning with `/`, no empty, `.` or `..` segment,
/// and no character below U+0020.
pub fn relative_path(text: &str) -> bool {
    !text.is_empty()
        && !text.chars().any(|c| c < '\u{20}')
        && text
            .split('/')
            .all(|segment| !matches!(segment, "" | "." | ".."))
}

/// `json-pointer`: the empty string, or `/`-led reference tokens in which every `~` is followed
/// by `0` or `1` (RFC 6901 §3).
pub fn json_pointer(text: &str) -> bool {
    if text.is_empty() {
        return true;
    }
    if !text.starts_with('/') {
        return false;
    }
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        if b == b'~' && !matches!(bytes.next(), Some(b'0' | b'1')) {
            return false;
        }
    }
    true
}

//! This module owns the ignore-file rule (spec §5.2): whether the `.gitignore` in `.parley-vous/`
//! is the writer's to rely on or a user's file that sends the receipt to the state directory.
//!
//! The file is the writer's when it has a line consisting of `*` and no negation that can match
//! the directory `receipts`: with `*` in force nothing under `receipts/` can be staged unless the
//! directory itself is re-included, because git cannot re-include a file whose parent directory is
//! excluded (gitignore(5)). A program that cannot tell whether a negation matches treats it as one
//! that does, so the rule below is deliberately cautious.
//!
//! [`negation_reaches_receipts`], for one line:
//!
//! - A line holding a NUL is not evaluated. git reads a pattern as a C string, so the pattern it
//!   sees ends at the NUL; the writer does not guess at the rest.
//! - Otherwise only a line that starts with `!` is a negation. Trailing spaces, one trailing `/`,
//!   one leading `/` and any leading `**/` are taken off.
//! - What is left is not evaluated when it holds a `/`, a backslash, or any character outside
//!   printable ASCII (a tab, a control character, any non-ASCII letter: how git folds the case of
//!   those is its own question), or a bracket expression that is unterminated or holds `[:`, `[=`
//!   or `[.`.
//! - Anything else is matched against `receipts` as git's wildmatch reads one path component: `*`
//!   any run, `?` one character, a bracket expression a set (`!` or `^` first negates it, the first
//!   member is literal even when it is `]`, `a-z` is a range, and a `-` after a range or beside
//!   either bracket is literal), everything else itself. The match ignores case, as git does
//!   where `core.ignorecase` is set, which only ever adds matches.
//!
//! It is the TypeScript and Python writers' rule, held to by `conformance/ignore`, which both
//! writers' verdicts and real git fixed.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// What the writer does with the contents of `.parley-vous/.gitignore`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IgnoreVerdict {
    /// A line consisting of `*` and no negation that can match `receipts`: the writer's to use.
    Ours,
    /// No line consists of `*`: a user's file.
    NoStar,
    /// A line holding a NUL, which the writer cannot rule out as a negation that matches.
    Nul,
    /// A negation (the first such line) that can match `receipts`, or that the writer cannot
    /// evaluate and so counts as one that can.
    Negation(String),
}

/// Judges the contents of the file. Bytes that are not UTF-8 are read as U+FFFD, which is not
/// printable ASCII, so a negation holding them is one the writer cannot evaluate.
pub fn ignore_verdict(content: &[u8]) -> IgnoreVerdict {
    let text = String::from_utf8_lossy(content);
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    if !lines.contains(&"*") {
        return IgnoreVerdict::NoStar;
    }
    match lines.iter().find(|line| negation_reaches_receipts(line)) {
        None => IgnoreVerdict::Ours,
        Some(line) if !line.starts_with('!') => IgnoreVerdict::Nul,
        Some(line) => IgnoreVerdict::Negation((*line).to_owned()),
    }
}

/// Whether the `.gitignore` line can match the directory `receipts`, or is one the writer cannot
/// evaluate exactly and so counts as one that can.
pub fn negation_reaches_receipts(line: &str) -> bool {
    if line.contains('\0') {
        return true;
    }
    let Some(rest) = line.strip_prefix('!') else {
        return false;
    };
    let mut pattern = rest.trim_end_matches(' ');
    pattern = pattern.strip_suffix('/').unwrap_or(pattern);
    pattern = pattern.strip_prefix('/').unwrap_or(pattern);
    while let Some(rest) = pattern.strip_prefix("**/") {
        pattern = rest;
    }
    if pattern.contains('/') || pattern.contains('\\') {
        return true;
    }
    if !pattern.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
        return true;
    }
    parse_glob(pattern.as_bytes()).is_none_or(|glob| matches(&glob, 0, b"receipts", 0))
}

/// One element of a path component's glob.
enum Token {
    Star,
    Any,
    Set {
        negated: bool,
        ranges: Vec<(u8, u8)>,
    },
}

fn special(pattern: &[u8], at: usize) -> bool {
    pattern.get(at) == Some(&b'[') && matches!(pattern.get(at + 1), Some(b':' | b'=' | b'.'))
}

/// A glob of printable ASCII with no `/` and no backslash, as tokens; `None` when it holds a
/// bracket expression the writer does not evaluate.
fn parse_glob(pattern: &[u8]) -> Option<Vec<Token>> {
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    while let Some(&c) = pattern.get(i) {
        match c {
            b'*' => {
                if !matches!(out.last(), Some(Token::Star)) {
                    out.push(Token::Star);
                }
            }
            b'?' => out.push(Token::Any),
            b'[' => {
                let mut j = i + 1;
                let negated = matches!(pattern.get(j), Some(b'!' | b'^'));
                if negated {
                    j += 1;
                }
                let mut ranges: Vec<(u8, u8)> = Vec::new();
                let mut previous: Option<u8> = None;
                let mut first = true;
                loop {
                    let &member = pattern.get(j)?;
                    if member == b']' && !first {
                        break;
                    }
                    if special(pattern, j) {
                        return None;
                    }
                    let after = pattern.get(j + 1).copied();
                    match (member, previous, after) {
                        (b'-', Some(low), Some(high)) if high != b']' => {
                            if special(pattern, j + 1) {
                                return None;
                            }
                            ranges.push((low, high));
                            previous = None;
                            j += 2;
                        }
                        _ => {
                            ranges.push((member, member));
                            previous = Some(member);
                            j += 1;
                        }
                    }
                    first = false;
                }
                out.push(Token::Set { negated, ranges });
                i = j;
            }
            literal => out.push(Token::Set {
                negated: false,
                ranges: alloc::vec![(literal, literal)],
            }),
        }
        i += 1;
    }
    Some(out)
}

/// Whether the tokens from `ti` match `text` from `si` to its end, ignoring case. `text` is lower
/// case.
fn matches(glob: &[Token], ti: usize, text: &[u8], si: usize) -> bool {
    let Some(token) = glob.get(ti) else {
        return si == text.len();
    };
    if matches!(token, Token::Star) {
        return (si..=text.len()).any(|k| matches(glob, ti + 1, text, k));
    }
    let Some(&c) = text.get(si) else {
        return false;
    };
    if let Token::Set { negated, ranges } = token {
        let upper = c.to_ascii_uppercase();
        let inside = ranges
            .iter()
            .any(|&(low, high)| (low <= c && c <= high) || (low <= upper && upper <= high));
        if inside == *negated {
            return false;
        }
    }
    matches(glob, ti + 1, text, si + 1)
}

//! A tool's input observations (§2.2) over an open run's native input ledger.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use super::{Bridge, Host, OpenRun};
use crate::bridge::generated::{InputAction, InputOutcome, InputRequest};
use crate::bridge::{outcome, payload};
use crate::port::{Clock, Filesystem, FsErrorKind, Streams};
use crate::write::{InputError, Refusal};

impl Bridge {
    /// Observes a declared input or explicitly settles the run's inputs. A read returns the
    /// caller's bytes, including invalid UTF-8, while the receipt carries only their digest.
    pub fn input<F: Filesystem, E, C: Clock, R, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        run: u32,
        bytes: &[u8],
    ) -> Vec<u8> {
        let result = match self.runs.get_mut(&run) {
            None => response(outcome::code(outcome::UNKNOWN_HANDLE)),
            Some(open) => match payload::read(bytes, &payload::INPUT_REQUEST) {
                Err(refused) => response(refused),
                Ok(request) => observe(open, host, &request),
            },
        };
        payload::write(&result, &[])
    }
}

fn response(outcome: outcome::Outcome) -> InputOutcome {
    InputOutcome {
        outcome,
        hex: None,
        read_error: None,
        inputs: None,
    }
}

fn observe<F: Filesystem, E, C: Clock, R, S: Streams>(
    open: &mut OpenRun,
    host: &mut Host<'_, F, E, C, R, S>,
    request: &InputRequest,
) -> InputOutcome {
    let mut invalid = Vec::new();
    let is_supply = matches!(request.action, InputAction::Supply);
    let is_finalise = matches!(request.action, InputAction::Finalise);
    if request.path.is_some() == is_finalise {
        invalid.push("/path".into());
    }
    if request.hex.is_some() != is_supply {
        invalid.push("/hex".into());
    }
    if request.code.is_some() && !matches!(request.action, InputAction::Unreadable) {
        invalid.push("/code".into());
    }
    let bytes = request.hex.as_deref().and_then(decode);
    if is_supply && request.hex.is_some() && bytes.is_none() {
        invalid.push("/hex".into());
    }
    if !invalid.is_empty() {
        return response(outcome::pointing(outcome::PAYLOAD_INVALID, invalid));
    }
    if open.run.has_ended() && !is_finalise {
        return response(outcome::refusal(&Refusal::AfterEnd, ""));
    }
    let path = request.path.as_deref().unwrap_or_default();
    let result = match request.action {
        InputAction::Finalise => {
            return match open.finalise(host) {
                Ok(inputs) => InputOutcome {
                    inputs: Some(inputs),
                    ..response(outcome::code("input.finalised"))
                },
                Err(fault) => response(outcome::refusal(&fault, "")),
            };
        }
        InputAction::Read => open
            .ledger()
            .and_then(|ledger| ledger.read_input(host.fs, path))
            .map(|bytes| InputOutcome {
                hex: Some(encode(&bytes)),
                ..response(outcome::code("input.read"))
            }),
        InputAction::Supply => open
            .ledger()
            .and_then(|ledger| ledger.supply(path, bytes.as_deref().unwrap_or_default()))
            .map(|()| response(outcome::code("input.supplied"))),
        InputAction::Unreadable => open
            .ledger()
            .and_then(|ledger| ledger.unreadable(path, request.code.as_deref()))
            .map(|()| response(outcome::code("input.marked_unreadable"))),
        InputAction::DigestAtEnd => open
            .ledger()
            .and_then(|ledger| ledger.digest_at_end(path))
            .map(|()| response(outcome::code("input.marked_at_end"))),
    };
    result.unwrap_or_else(|e| refused(&e))
}

fn refused(error: &InputError) -> InputOutcome {
    let (code, at) = match error {
        InputError::Read(kind) => {
            let name = match kind {
                FsErrorKind::NotFound => "not-found",
                FsErrorKind::AlreadyExists => "already-exists",
                FsErrorKind::ShortWrite { .. } => "short-write",
                FsErrorKind::NotUnicode => "not-unicode",
                FsErrorKind::InvalidPath => "invalid-path",
                FsErrorKind::Other => "other",
            };
            return InputOutcome {
                read_error: Some(name.into()),
                ..response(outcome::code("input.read_failed"))
            };
        }
        InputError::Settled => return response(outcome::code("input.settled")),
        InputError::NotDeclared => ("input.not_declared", "/path"),
        InputError::IsTree => ("input.is_tree", "/path"),
        InputError::IsStdin => ("input.is_stdin", "/path"),
        InputError::Ambiguous => ("input.ambiguous", "/path"),
        InputError::BadCode => ("input.bad_code", "/code"),
    };
    response(outcome::pointing(code, alloc::vec![at.into()]))
}

/// Hex is lowercase and has exactly two digits for each byte, including leading zeroes.
fn decode(hex: &str) -> Option<Vec<u8>> {
    fn digit(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        }
    }
    let (pairs, remainder) = hex.as_bytes().as_chunks::<2>();
    if !remainder.is_empty() {
        return None;
    }
    pairs
        .iter()
        .map(|&[hi, lo]| Some(digit(hi)? << 4 | digit(lo)?))
        .collect()
}

fn encode(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

//! The doctor's claim model (flyingrobots/parley-vous#592, RFC 0001 C10 / OG-32).
//!
//! A verdict is never an unqualified `CONFORMS`. It names the claim checked, the inputs given,
//! the obligations checked and skipped, and any material limitations. `CONFORMS` is emitted only
//! when `violations == 0` and every obligation belonging to the named claim was checked on the
//! inputs given.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::{Capture, Finding, Receipt};

/// A named claim the doctor can evaluate against a captured run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Claim {
    /// Full conformance of a captured run: framing, envelope, exact schema validation, lifecycle,
    /// retention, discovery, and agreement between delivered `end.status` and captured exit status.
    #[default]
    RunConformance,
    /// Conformance of a receipt alone (R1, R2, R3, R5, R6, R7 receipt, R8 receipt).
    /// Stream-dependent obligations (R4, R9, R10) and process exit status are outside scope.
    ReceiptConformance,
    /// Framing, line validity, envelope, and exact schema validation only (R1, R2, R3).
    SchemaValidation,
    /// Framing, line validity, and envelope fields only (R1, R2).
    ProtocolEnvelope,
}

impl Claim {
    /// All supported claim names, in order from broadest to narrowest.
    pub const ALL: [Self; 4] = [
        Self::RunConformance,
        Self::ReceiptConformance,
        Self::SchemaValidation,
        Self::ProtocolEnvelope,
    ];

    /// The claim's canonical wire name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RunConformance => "run.conformance",
            Self::ReceiptConformance => "receipt.conformance",
            Self::SchemaValidation => "schema.validation",
            Self::ProtocolEnvelope => "protocol.envelope",
        }
    }

    /// Parses a claim name from CLI or API input.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "run.conformance" => Some(Self::RunConformance),
            "receipt.conformance" => Some(Self::ReceiptConformance),
            "schema.validation" => Some(Self::SchemaValidation),
            "protocol.envelope" => Some(Self::ProtocolEnvelope),
            _ => None,
        }
    }

    /// Whether this claim requires the given obligation to be checked for `CONFORMS`.
    pub fn requires(self, obligation: &str) -> bool {
        match self {
            Self::RunConformance => true,
            Self::ReceiptConformance => matches!(
                obligation,
                "R1.lines"
                    | "R2.envelope"
                    | "R3.schema"
                    | "R5.receipt_head"
                    | "R6.one_run"
                    | "R7.terminal"
                    | "R8.redacted"
            ),
            Self::SchemaValidation => {
                matches!(obligation, "R1.lines" | "R2.envelope" | "R3.schema")
            }
            Self::ProtocolEnvelope => matches!(obligation, "R1.lines" | "R2.envelope"),
        }
    }
}

/// The verdict for a named claim (RFC 0001 C10, OG-32).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Zero violations AND every obligation of the named claim was checked on the inputs given.
    Conforms,
    /// Zero violations, but at least one obligation of the named claim was skipped or not fully
    /// validated.
    Partial,
    /// One or more violations were found.
    NonConforming,
}

impl Verdict {
    /// The verdict's canonical wire label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Conforms => "CONFORMS",
            Self::Partial => "PARTIAL",
            Self::NonConforming => "NON_CONFORMING",
        }
    }
}

/// Which inputs the doctor was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputsGiven {
    /// Whether stdout bytes were supplied.
    pub stdout: bool,
    /// Whether stderr bytes were supplied.
    pub stderr: bool,
    /// Whether a receipt was supplied, absent at the named path, or not named.
    pub receipt: &'static str,
    /// The captured process exit status, when supplied.
    pub exit_status: Option<i64>,
}

impl InputsGiven {
    pub(super) fn from_capture(capture: &Capture<'_>) -> Self {
        Self {
            stdout: capture.stdout.is_some(),
            stderr: capture.stderr.is_some(),
            receipt: match capture.receipt {
                Receipt::Present(_) => "present",
                Receipt::Absent => "absent",
                Receipt::NotNamed => "not_named",
            },
            exit_status: capture.exit_status,
        }
    }
}

/// An obligation the doctor did not check in full, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedObligation {
    /// The obligation identifier, e.g. `R4.bootstrap` or `R3.schema`.
    pub obligation: &'static str,
    /// Why it was not checked in full.
    pub reason: String,
}

/// The obligations checked and skipped during one doctor run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Obligations {
    /// Obligations checked in full.
    pub checked: Vec<&'static str>,
    /// Obligations skipped or only partially validated, with reasons.
    pub skipped: Vec<SkippedObligation>,
}

/// Context needed to assemble the claim's obligations and limitations.
pub(super) struct VerdictContext<'a> {
    pub(super) claim: Claim,
    pub(super) capture: &'a Capture<'a>,
    pub(super) partial: usize,
    pub(super) has_end_status: bool,
    pub(super) findings: &'a [Finding],
}

const ALL_OBLIGATIONS: [&str; 11] = [
    "R1.lines",
    "R2.envelope",
    "R3.schema",
    "R4.bootstrap",
    "R5.receipt_head",
    "R6.one_run",
    "R7.terminal",
    "R8.redacted",
    "R9.retention",
    "R10.discovery",
    "exit_status.agrees",
];

fn skip_reason(ctx: &VerdictContext<'_>, id: &str) -> Option<String> {
    if !ctx.claim.requires(id) {
        return Some(String::from("outside claim scope"));
    }
    let no_stdout = ctx.capture.stdout.is_none();
    let no_stderr = ctx.capture.stderr.is_none();
    let receipt_absent = ctx.capture.receipt == Receipt::Absent;
    let receipt_present = matches!(ctx.capture.receipt, Receipt::Present(_));
    match id {
        "R3.schema" if ctx.partial > 0 => Some(format!(
            "{} line(s) not validated in full (tool-owned, unknown schema pair, or beyond reader limits)",
            ctx.partial
        )),
        "R4.bootstrap" | "R9.retention" if no_stdout && no_stderr => {
            Some(String::from("no stdout or stderr given"))
        }
        "R4.bootstrap" | "R9.retention" | "R10.discovery" if no_stdout => {
            Some(String::from("no stdout given"))
        }
        "R4.bootstrap" | "R9.retention" if no_stderr => Some(String::from("no stderr given")),
        "R5.receipt_head" if ctx.capture.receipt == Receipt::NotNamed => {
            Some(String::from("no receipt named"))
        }
        "R5.receipt_head" if receipt_absent => Some(String::from("named receipt does not exist")),
        "R7.terminal"
            if receipt_absent
                && (ctx.claim == Claim::ReceiptConformance || (no_stdout && no_stderr)) =>
        {
            Some(String::from("named receipt does not exist"))
        }
        "R7.terminal" if ctx.claim == Claim::RunConformance && no_stdout && no_stderr => {
            Some(String::from("no stdout or stderr given"))
        }
        "R7.terminal" if ctx.claim == Claim::RunConformance && no_stdout => {
            Some(String::from("no stdout given"))
        }
        "R7.terminal" if ctx.claim == Claim::RunConformance && no_stderr => {
            Some(String::from("no stderr given"))
        }
        "R7.terminal"
            if ctx.claim == Claim::ReceiptConformance
                && ctx.capture.receipt == Receipt::NotNamed =>
        {
            Some(String::from("no receipt named"))
        }
        "R8.redacted" | "R9.retention" if !receipt_present => {
            Some(String::from("no receipt bytes given"))
        }
        "exit_status.agrees" if ctx.capture.exit_status.is_none() => {
            Some(String::from("no captured process exit status given"))
        }
        "exit_status.agrees" if !ctx.has_end_status => {
            Some(String::from("no delivered end with an integer status"))
        }
        _ => None,
    }
}

/// Evaluates the obligations, limitations, and final verdict for `ctx`.
pub(super) fn evaluate(
    ctx: &VerdictContext<'_>,
) -> (InputsGiven, Obligations, Vec<String>, Verdict) {
    let inputs = InputsGiven::from_capture(ctx.capture);
    let mut obligations = Obligations::default();
    let mut limitations = Vec::new();
    let mut missing_required = false;

    for id in ALL_OBLIGATIONS {
        match skip_reason(ctx, id) {
            None => obligations.checked.push(id),
            Some(reason) => {
                if ctx.claim.requires(id) {
                    missing_required = true;
                    limitations.push(format!("{id}: {reason}"));
                }
                obligations.skipped.push(SkippedObligation {
                    obligation: id,
                    reason,
                });
            }
        }
    }

    let verdict = if !ctx.findings.is_empty() {
        Verdict::NonConforming
    } else if missing_required {
        Verdict::Partial
    } else {
        Verdict::Conforms
    };

    if ctx.partial > 0 && !ctx.claim.requires("R3.schema") {
        limitations.push(format!(
            "{} line(s) not validated in full (outside {} claim scope)",
            ctx.partial,
            ctx.claim.as_str()
        ));
    }

    (inputs, obligations, limitations, verdict)
}

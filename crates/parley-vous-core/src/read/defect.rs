//! The defects a read reports, and the spec's names for them.

use alloc::string::String;
use alloc::sync::Arc;

/// What kind of defect a read found. The names are the vocabulary of `docs/topics/parley-read`
/// (the TypeScript reader's `DefectCode`), so a consumer sees the same word from either reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DefectCode {
    /// A complete line that is not a JSON object, or a line whose text breaks a rule of spec §1.5
    /// (a repeated member name, an integer field not written as digits, a `seq` outside its
    /// range): quarantined, kept verbatim, never a record (§1.4, §1.5).
    Quarantined,
    /// A complete line with nothing on it (§1.4).
    Blank,
    /// A line that is a JSON object but carries no usable `run` and `seq`, so it cannot be placed
    /// in a run (§1.3).
    NoEnvelope,
    /// The unterminated fragment at the end of a file: not a line (§5.4).
    Unterminated,
    /// A line this reader cannot read: it is not invalid, since another reader may read it
    /// (spec §1.5, "limits of a reader"). Held back, which is more than quarantined: a run it
    /// names, or may belong to, is never folded into another.
    BeyondReaderLimit,
    /// A valid line contains a number the consuming reader cannot return exactly.
    NumberUnrepresentable,
    /// A receipt file that could not be read at all.
    ReceiptUnreadable,
    /// A history segment that could not be read at all.
    HistoryUnreadable,
    /// A directory of receipts that could not be listed, or a file in it that could not be
    /// inspected: the files found may be incomplete.
    LocationUnreadable,
    /// The state directory cannot be worked out: the environment names no state base (no usable
    /// `XDG_STATE_HOME` and no home directory), or could not give one. Receipts there, if any,
    /// were not looked for.
    StateBaseUnavailable,
    /// Copies of one event, one `(run, seq)` read from more than one place or twice, disagree on a
    /// field they share (§1.3). A defect of whatever wrote them, not a second event.
    CopiesDisagree,
    /// Two projected copies of one event (§8) disagree on a body field, and neither is the less
    /// projected one, so neither is preferred.
    CopiesProjectedDisagree,
    /// A `sidecar` event whose stored file is not where it says (§5).
    SidecarMissing,
    /// A `sidecar` event that does not name a source, path, bytes and sha256, or whose file could
    /// not be read.
    SidecarUnreadable,
    /// A sidecar whose stored bytes do not match the declared `sha256`.
    SidecarDigestMismatch,
    /// A sidecar whose stored bytes match the declared `sha256` but not the declared `bytes`.
    SidecarBytesMismatch,
    /// A sidecar whose path is absolute or leaves the receipt's directory: never read.
    SidecarEscapesBundle,
    /// A sidecar whose stored bytes are not one JSON object this reader reads.
    SidecarUnparseable,
    /// The verified sidecar contains a number the consuming reader cannot return exactly.
    SidecarNumberUnrepresentable,
    /// A sidecar whose stored record is not the one its event expects.
    SidecarWrongRecord,
    /// A record that breaks the schema for its pair, or the bound on `t` and `seq` (§4.5, §1.5).
    RecordInvalid,
    /// A record of a `parley-vous.*` pair the core ships no schema for: only its envelope was
    /// checked (§4.5).
    RecordUnknownPair,
    /// A record whose schema holds a keyword the core could not decide, and no conclusive failure.
    RecordUndecided,
}

impl DefectCode {
    /// The code as the readers' output spells it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Quarantined => "line.quarantined",
            Self::Blank => "line.blank",
            Self::NoEnvelope => "line.no_envelope",
            Self::Unterminated => "line.unterminated",
            Self::NumberUnrepresentable => "line.number_unrepresentable",
            Self::SidecarNumberUnrepresentable => "sidecar.number_unrepresentable",
            Self::BeyondReaderLimit => "line.beyond_reader_limit",
            Self::ReceiptUnreadable => "receipt.unreadable",
            Self::HistoryUnreadable => "history.unreadable",
            Self::LocationUnreadable => "receipt.location_unreadable",
            Self::StateBaseUnavailable => "receipt.state_base_unavailable",
            Self::CopiesDisagree => "copies.disagree",
            Self::CopiesProjectedDisagree => "copies.projected_disagree",
            Self::SidecarMissing => "sidecar.missing",
            Self::SidecarUnreadable => "sidecar.unreadable",
            Self::SidecarDigestMismatch => "sidecar.digest_mismatch",
            Self::SidecarBytesMismatch => "sidecar.bytes_mismatch",
            Self::SidecarEscapesBundle => "sidecar.escapes_bundle",
            Self::SidecarUnparseable => "sidecar.unparseable",
            Self::SidecarWrongRecord => "sidecar.wrong_record",
            Self::RecordInvalid => "record.invalid",
            Self::RecordUnknownPair => "record.unknown_pair",
            Self::RecordUndecided => "record.number_undecided",
        }
    }

    /// Whether the defect is a quarantined line or fragment (§1.4, §5.4): kept, never a record,
    /// and wrong in its text. A held-back line is not one (it is not invalid), and neither is a
    /// file that could not be read.
    pub const fn is_quarantine(self) -> bool {
        !matches!(
            self,
            Self::BeyondReaderLimit
                | Self::NumberUnrepresentable
                | Self::ReceiptUnreadable
                | Self::HistoryUnreadable
                | Self::LocationUnreadable
                | Self::StateBaseUnavailable
                | Self::CopiesDisagree
                | Self::CopiesProjectedDisagree
                | Self::SidecarMissing
                | Self::SidecarUnreadable
                | Self::SidecarDigestMismatch
                | Self::SidecarBytesMismatch
                | Self::SidecarEscapesBundle
                | Self::SidecarUnparseable
                | Self::SidecarNumberUnrepresentable
                | Self::SidecarWrongRecord
                | Self::RecordInvalid
                | Self::RecordUnknownPair
                | Self::RecordUndecided
        )
    }

    /// Whether the defect is a receipt that could not be read or a sidecar that could not be
    /// used: records of a run that are not there, and so a reason a fold refuses it.
    pub const fn is_missing_evidence(self) -> bool {
        matches!(
            self,
            Self::ReceiptUnreadable
                | Self::SidecarMissing
                | Self::SidecarUnreadable
                | Self::SidecarDigestMismatch
                | Self::SidecarBytesMismatch
                | Self::SidecarEscapesBundle
                | Self::SidecarUnparseable
                | Self::SidecarNumberUnrepresentable
                | Self::SidecarWrongRecord
        )
    }

    /// Whether the reader held the line back: it could not read it, so it cannot say what it
    /// held (spec §1.5). A run with such a line is never folded into another.
    pub const fn is_held_back(self) -> bool {
        matches!(self, Self::BeyondReaderLimit | Self::NumberUnrepresentable)
    }
}

/// One thing wrong with a file or one of its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defect {
    /// What kind of defect.
    pub code: DefectCode,
    /// The spec section the rule is in, such as `§1.4`.
    pub section: &'static str,
    /// The normalised path of the file.
    pub file: String,
    /// The line's 1-based number, counting complete lines; the unterminated fragment takes the
    /// next number. `0` for a defect of the whole file.
    pub line: usize,
    /// What is wrong, in a sentence.
    pub problem: String,
    /// The run the defect is attributed to, when it can be (§1.4, §1.5). A usable run named by
    /// the line's own text takes precedence, even when it differs from the filename. When a
    /// non-held-back defect names no usable run, [`read_receipt_file`](super::read_receipt_file)
    /// attributes it to the filename's run when the file holds that run, else to the sole record
    /// run in the file (even when the filename names a different run), else leaves it `None`. A
    /// held-back defect that names no usable run stays `None` rather than being assigned to the
    /// file's run. This value is therefore not equivalent to
    /// [`FileRead::run`](super::FileRead::run).
    pub run: Option<String>,
    /// The `seq` the line states, when it states one that can be read without reading the line
    /// (a held-back line names its place by `(run, seq)` so that a drill-down can find it); for a
    /// sidecar defect, the `seq` of the record the sidecar holds; for copies of an event that
    /// disagree, that event's `seq`.
    pub seq: Option<u64>,
    /// The line's bytes, verbatim, for a quarantine; empty for a file that could not be read.
    /// Shared across `load.quarantined` and every bundle the defect is attributed to.
    pub raw: Arc<[u8]>,
    /// Set when `run` holds a surrogate escape no Rust string can hold, so `run` is the run's
    /// text as the line spelt it, escapes unread (`A\\ud800B`), not a decoded name: the core
    /// never rewrites a run into another.
    pub run_is_escaped: bool,
}

//! The writer's rules, written once (flyingrobots/parley-vous#222).
//!
//! The writer is built in parts, one pull request each, so that every rule has its tests when it
//! lands. This module holds writing one line, placing the receipt and starting a run (below,
//! "Starting a run"), the secrets of a run and the receipt head ("Secrets and the head"), a run
//! after its bootstrap line: the sinks, sidecars, `redaction` events, `receiptExtra`, `end` and
//! the exit status ("A run after its bootstrap line"), redaction against the declared schema
//! ([`LineWriter::line_checked`]), discovery and command selection ("Discovery and the command"),
//! the declared inputs and `inv` ("Inputs and `inv`"), output slots and `receipt.outputs`
//! ("Outputs and `complete`"), retention ("Retention"), and the shared
//! history stream and its transform ("The history stream"). Not built: the built-in history
//! transforms (#285), the `--human` rendering decision
//! (#287), validating a tool record the scrub left unchanged against its schema document (#328),
//! and the warning for a declared input not read through the writer (#333). No package calls these rules yet: `docs/ARCHITECTURE.md` (Table 6) maps each
//! capability to the package code that still decides it.
//!
//! - A [`Record`] is what to write: an event, its schema pair and its body, with no envelope.
//! - A [`LineWriter`] gives it one: `t` from the clock port, the next `seq` of the run's single
//!   sequence, and the run id ([`RunId`], from the clock and randomness ports); scrubs it of
//!   declared secrets ([`SecretSet`], [`Scrub`]); and renders exactly one JSON line ([`Line`]).
//! - [`number`] decides how a number is written, as the numeric corpus pins, and [`render_value`]
//!   writes any JSON value with it.
//! - [`check_line`] holds a finished line to spec §1.5. The writer runs it on every line. For a
//!   repository message (every schema in `schemas/` has a row in the writer's table) a line it
//!   writes never needs a reader's refusal; for a tool's own pair only rule 2 and `t` and `seq`
//!   are held until the schema check lands (#328). A record it cannot write is a [`Refusal`], with no
//!   `seq` taken.
//!
//! - [`LineWriter::line_checked`] holds a tool's record the scrub changed to the schema document
//!   the writer holds for its pair (spec §5.3): [`Refusal::Withheld`], with the structured error
//!   [`Withheld::to_record`] and status [`WITHHELD_STATUS`], when redaction made it invalid, or when
//!   the document cannot be evaluated ("cannot evaluate" is never a pass; see `withhold`).
//!
//! The core performs no I/O of its own: nothing here touches a port except what [`RunId::generate`]
//! and [`LineWriter::line`] read from the clock and randomness they are handed.
//!
//! # Writing a line, in order
//!
//! 1. To start a whole run use [`reserve_run`] (below), which makes the run id, the writer and the
//!    receipt together and writes the bootstrap line first. A caller that writes lines on its own
//!    (a test, a tool that never starts a run) does it by hand: `RunId::generate(&mut clock, &mut randomness)` makes the run id once, and
//!    `LineWriter::new(run, secrets)` takes the secrets the run declared (an empty value is
//!    dropped). A run has one writer, and it is not `Clone`.
//! 2. Build a [`Record`]: [`Record::parse`] from the JSON text of an object that names its `event`
//!    and `_schema`; [`Record::from_map`] from such an object; or [`Record::from_message`] from a
//!    generated message, whose own `t`, `seq` and `run` are replaced (build it with placeholders).
//!    A record that carries `t`, `seq` or `run`, or has no event or schema, or nests beyond
//!    [`MAX_DEPTH`] levels, is refused here.
//! 3. The schema pair (`_schema` id and version) is the tool's declared public identity: it is never
//!    redacted and never refused for holding a declared secret (owner ruling, 2026-12-02).
//!    `writer.line(&mut clock, &record, &Scrub::Tool)` for a tool's record, which is scrubbed in
//!    full, or `&Scrub::Writer { verbatim }` for a record the writer built, whose field names and
//!    scalars are its own. It scrubs, reads the clock, takes the next `seq`, renders, and holds
//!    the line to §1.5, in that order. The first line of a run takes `seq` 0 whatever it is: the
//!    writer does not know which line is the bootstrap, so the part that writes the bootstrap
//!    line (spec §3.1) makes it the first call, and that part owns the rule that it is.
//! 4. Write [`Line::to_bytes`] to every stream and the receipt the event goes to: one event, one
//!    `seq`, one `t`. Where the copies differ (a receipt's extra fields, `receiptExtra`),
//!    [`LineWriter::copies`] writes both at once ([`Copies`]): the receipt's copy is the record
//!    with them, the stream's the record without them, scrubbed once and each held to its schema;
//!    calling `line` twice would take two `seq`s. For each pointer in the receipt copy's
//!    [`Line::redacted_at`], a `redaction` line naming this line's `seq` follows (spec §5.3).
//!
//! ```
//! use parley_vous_core::memory::{MemoryClock, MemoryRandomness};
//! use parley_vous_core::port::{MonotonicNanos, UnixMillis};
//! use parley_vous_core::write::{LineWriter, Record, RunId, Scrub, SecretSet};
//!
//! let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
//! let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
//! let mut writer = LineWriter::new(run, SecretSet::new(["hunter2"]));
//! let record = Record::parse(
//!     r#"{"event":"result","note":"token hunter2","_schema":{"id":"count.result","version":"1.0.0"}}"#,
//! )?;
//! let line = writer.line(&mut clock, &record, &Scrub::Tool)?;
//! assert!(line.text().contains(r#""note":"token [redacted]""#));
//! assert_eq!((line.seq(), line.redacted_at()), (0, ["/note".to_string()].as_slice()));
//! # Ok::<(), parley_vous_core::write::Refusal>(())
//! ```
//!
//! # Starting a run
//!
//! [`reserve_run`] chooses a run id free of a declared secret, refuses a session that carries one,
//! and creates the receipt ([`place_receipt`]: repository location, ignore-file rule
//! ([`ignore_verdict`]), state fallback, nothing created through a link, and no run id that a
//! receipt, a sidecar directory or a retention quarantine name already holds: a fresh one is
//! placed instead). Then
//! [`Reserved::bootstrap`] writes the bootstrap line, the first line of the run and `seq` 0, to
//! stdout, or [`Reserved::abandon`] removes the receipt and writes the one `startup.failed` line to
//! stderr (a [`StartFailed`], status [`STARTUP_FAILED_STATUS`]). The receipt head, which takes
//! `seq` 1, comes next ("Secrets and the head"). Every fallback to the state directory has a
//! [`Place::relocated`], a `receipt.relocated` warning (a [`RelocationCause`], and
//! [`Relocation::to_record`]) the run writes once the head is in place.
//!
//! # Secrets and the head
//!
//! [`DeclaredSecrets::classify`] takes every command's declared names;
//! [`collect_secret_values`] reads the values from `argv` and the environment ([`Supplied`]), and
//! those values are the [`SecretSet`] the run's [`LineWriter`] scrubs with. [`build_head`] builds
//! the receipt head: `argv` redacted ([`redact_argv`]), `resolved` scrubbed, and `redacted`
//! recording every place; [`Head::line`] makes it `seq` 1.
//!
//! # A run after its bootstrap line
//!
//! [`Run::new`] takes the [`Started`] run; [`Run::write_head`] writes the head as the receipt's
//! first line (`seq` 1), the relocation warning after it (`seq` 2, only when placement fell back to
//! the state directory) and the report of a stdout that refused the bootstrap line (which takes
//! the next `seq`): from a repository placement with a working stdout the first record takes
//! `seq` 2. [`Run::emit`] writes a record to the stream its [`Route`] names and to the receipt as
//! one event (an `error` or a `warning` goes to stderr whatever route is named, so `Route::Receipt`
//! does not keep one off stderr), stores one over [`SIDECAR_THRESHOLD`] bytes beside the receipt, and
//! follows a line that had a secret replaced with a `redaction` event;
//! [`Run::emit_with_receipt_extra`] writes a record whose receipt copy carries members the stream's
//! omits (`receiptExtra`, spec §1.3); [`Run::uncaught`] reports
//! `uncaught.exception`; [`Run::end`] closes the run and gives the exit status. A sink that fails
//! is reported once and makes the status 4 (spec §3.4, §5.4).
//!
//! # Discovery and the command
//!
//! [`parse_invocation`] sets the writer's own flags (`--human`, `--humanize`, `--dry-run`,
//! `--schema`, `--help`, `-h`) aside, ends them at the first `--`, and chooses the command by
//! position: the first argument left, when it names one, and only that argument is removed; a tool
//! with one command may omit it; nothing after `--` is ever the command. With no command named, a
//! tool with several and no discovery asked for, it is a [`StartupFailure`]
//! (`startup.unknown_command`), which [`StartConfig::early_failure`] carries to [`reserve_run`] to
//! say before any receipt exists. [`discovery_records`] builds the `command` and `schema` lines a
//! discovery run writes between its bootstrap line and its `end` (spec §4.1, §4.2): write each with
//! [`Scrub::Writer`] and the line's `verbatim` members, so a tool's schema document is published as
//! declared. Every command names the writer's two error types whatever errors it declares; a
//! `parley-vous.*` pair is always the core's shipped definition, never a tool's; each line is held
//! to its own schema before it is returned (a declaration that breaks it is a [`DiscoveryError`],
//! `startup.declaration_invalid`), and a document nested past the limit is refused before it is
//! cloned. A tool that finds its arguments unusable before the bootstrap line gives the run up
//! with [`StartupFailure::arguments_invalid`] ([`Reserved::abandon`]).
//!
//! # Inputs and `inv`
//!
//! [`Inputs`] holds what a run declared as inputs (spec §2.2): [`Inputs::supply`] and
//! [`Inputs::read_input`] record the bytes the program saw, [`Inputs::unreadable`] an input it
//! could not read, and [`Inputs::settle`] digests the rest ([`digest_input`], [`digest_tree`]) and
//! gives the `receipt.inputs` record and `inv`. [`Question::inv`] is the derivation, documented in
//! the [`Question`] type's module; with no inputs it is known at the bootstrap line.
//!
//! # Outputs and `complete`
//!
//! [`Run::record_output`] allocates a new slot for one occurrence and binds it. [`Run::bind_slot`]
//! binds a caller-named slot. A slot is unique within the run: binding it twice is
//! [`Refusal::SlotBound`]. Producing the same bytes or the same path again allocates a new slot;
//! the writer does not identify an output by its digest or its path.
//!
//! [`Run::emit_outputs`] writes one `parley-vous.receipt.outputs` record for the occurrences bound
//! and not yet emitted. `complete` is the caller's statement only: [`CompletenessClaim::ClaimedComplete`],
//! [`CompletenessClaim::KnownPartial`], [`CompletenessClaim::Unknown`], or `None` when the caller
//! makes no claim. `None` leaves the member out. The writer supplies no default and never writes
//! `null`. A missing claim never stops the writer recording an output it knows of: [`Run::end`]
//! and a handled failure ([`Run::uncaught`]) record pending outputs with no `complete` member.
//! An explicit `unknown` is distinct from an absent member.
//!
//! Where a run emits more than one record, a record's `complete`, where present, speaks for every
//! output stated in that record and the ones before it, and for none stated after. A later record
//! without `complete` neither withdraws nor extends an earlier claim. The writer does not treat
//! `claimed_complete` as verified or as a footprint authority, and it adds no capability to check a
//! claim against the files on disk. A run that emits no `receipt.outputs` record has stated nothing
//! about its outputs.
//!
//! # Retention
//!
//! [`Run::retain`] applies a [`Retention`] policy to the tool's receipts in the run's receipt
//! directory once the head is written (spec §5.1), and records the decision as a `receipt.step`.
//! It deletes only beneath the directory held since placement and never through a link, only
//! under a `delete` bookkeeping effect the head declared, only the tool's own completed bundles
//! or incomplete ones unmodified for more than [`INCOMPLETE_GRACE_NANOS`] by the filesystem's
//! clock, never the run's own receipt, oldest first, and nothing on a dry run;
//! [`RetentionOutcome`] says what it did, and what remains of a bundle it could not finish.
//!
//! # The history stream
//!
//! [`reserve_run`] resolves the shared history stream (spec §8, informative) once the receipt is
//! placed: from [`HISTORY_ENV`], or the state directory's `parley-vous/history` when it exists,
//! held open for the run, or, when missing, created only after the head that declares it is in the
//! receipt. The bootstrap line names the daily segment the run means to start in, in
//! `paths.history`, and [`Started::history_bookkeeping`] gives the `create`, `append` and `delete`
//! entries beneath the directory that the head declares beside the receipt's. Every line the
//! receipt takes whole is then appended to the segment of the UTC day of its `t`, so the stream is
//! the receipt's bytes and nothing else. A stream asked for and not had
//! is a `history.unavailable` warning after the head ([`HistoryUnavailable`]); an append that fails
//! is one `history.write_failed` warning, and the stream ends for the run. Neither changes the exit
//! status. [`Run::retain_history`] keeps [`history_days`] daily segments, counted from the clock's
//! day when it runs and never fewer than [`HISTORY_MARGIN_DAYS`], and deletes older ones whole
//! ([`HistoryRetention`]).
//!
//! [`Run::project_history`], before the head, configures a [`HistoryTransform`] that projects the
//! stream's copy, never the receipt's. The copy then opens with a `parley-vous.history.transform`
//! line naming it ([`TransformIdentity`]), stream only, and the receipt records that line's `seq`
//! in a step. Each projected line keeps the receipt line's envelope, is withheld when it would
//! carry a declared secret the receipt line did not carry at that place, and is re-validated
//! against the schema for its exact pair; a withheld line is one warning naming its `seq`
//! ([`WithholdCause`]), and never changes the exit status.
//!
//! # What each refusal means for the caller
//!
//! A refusal writes nothing and takes no `seq`, and never carries a declared secret from the record. (The clock's reading in [`Refusal::ClockOutOfRange`] is the clock's, public like `t`, and is named even if a secret equals it.) What the run
//! does about it is [`Run`]'s (spec §3.3, §3.4, §5.4): the tables on [`Run::emit`] and
//! [`Run::end`] give each case in full ([`Run::write_head`] gives [`Refusal::SecretsDiffer`], and
//! [`Run::emit_with_receipt_extra`] gives [`Refusal::CopiesDisagree`]), and this is what each
//! means in short.
//!
//! | Refusal | Cause | The run |
//! | --- | --- | --- |
//! | [`Refusal::AfterEnd`], [`Refusal::StatusContradictsError`], [`Refusal::SecretsDiffer`], [`Refusal::Unreadable`], [`Refusal::NoEvent`], [`Refusal::NoSchema`], [`Refusal::OwnedMember`], [`Refusal::TooDeep`], [`Refusal::CopiesDisagree`] | The record is not one the writer can take; the caller built it wrong | A defect of the caller; no line was attempted |
//! | [`Refusal::Unrepresentable`], [`Refusal::Invalid`] | The record would break the numeric rules or spec §1.5 (an integer field spelt or sized wrong, a repeated name, a forbidden `null`, a field redaction made a non-number) | The tool's own output cannot be written: an error line in its place, then status 4 (spec §5.3, §5.4) |
//! | [`Refusal::EventCarriesSecret`] | A tool's event name holds a declared secret, which the envelope cannot redact | As above |
//! | [`Refusal::ClockOutOfRange`] | The clock's reading is not a time a line can hold as `t` | A failed port: status 4, and an error line only where a sink still works (spec §5.4) |
pub mod number;

mod check;
mod copies;
mod declared;
mod discovery;
mod head;
mod history;
mod human;
mod ignore;
mod inputs;
mod inv;
mod line;
mod measure;
mod outputs;
mod place;
mod record;
mod refusal;
mod render;
mod retain;
mod run;
mod scrub;
mod secrets;
mod shape;
mod shape_table;
mod short_secret;
mod start;
mod triggered_by;
mod unvalidated;
mod withhold;

pub use check::check_line;
pub use copies::Copies;
pub use declared::{
    DeclaredSecrets, Supplied, UnreadableVariable, collect_secret_values, redact_argv,
};
pub(crate) use discovery::discovery_preflight;
pub(crate) use discovery::human_requested;
pub use discovery::{
    Bookkeeping, CommandSpec, Discovery, DiscoveryError, DiscoveryLine, Effects, EmittedType,
    Invocation, ToolSpec, discovery_records, parse_invocation,
};
pub(crate) use head::build_head_with_order;
pub use head::{Head, HeadInput, InputDecl, build_head};
pub use history::{
    ContextualTransform, DeclaredProjection, HISTORY_DAYS_ENV, HISTORY_DEFAULT_DAYS, HISTORY_ENV,
    HISTORY_MARGIN_DAYS, HISTORY_MAX_DAYS, HistoryNotRetained, HistoryRefusal, HistoryRetained,
    HistoryRetention, HistoryStop, HistoryStranded, HistoryTransform, HistoryUnavailable,
    NUMBER_UNREPRESENTABLE_CODE, NoStream, ProjectionContext, ProjectionError, SuspectedSecrets,
    TRANSFORM_FAILED_CODE, TRANSFORM_INVALID_CODE, TRANSFORM_UNCHECKABLE_CODE,
    TRANSFORM_UNREDACTED_CODE, TransformFailed, TransformIdentity, WithholdCause, history_days,
};
pub(crate) use history::{ExternalHistory, HistorySelection, Window, retain_directory};
pub use human::{OutputMode, RenderFailed};
pub use ignore::{IgnoreVerdict, ignore_verdict, negation_reaches_receipts};
pub use inputs::{
    DeclaredInput, INPUT_DIGESTED_AT_END, INPUT_UNREAD, INPUT_UNREADABLE, InputError, InputWarning,
    Inputs, MAX_TREE_DEPTH, Settled, digest_input, digest_tree,
};
pub use inv::{INV_DERIVATION, Question};
pub use line::{Line, LineWriter, MAX_RUN_ID_MILLIS, PLACEHOLDER_RUN_ID, RunId};
pub(crate) use line::{
    placeholder_producer, render_record_unchecked_with_producer, render_record_with_producer,
};

pub(crate) use measure::within;
pub use outputs::{CompletenessClaim, ObservedOutput, OutputEffect};
pub use place::{Place, Relocation, RelocationCause, StartupCode, StartupFailure, place_receipt};
pub(crate) use record::MemberOrder;
pub use record::Record;
pub use refusal::{IntegerFault, Refusal, Violation};
pub(crate) use render::render_preimage;
pub use render::{MAX_DEPTH, render_value};
pub use retain::{
    EligibleBy, HEAD_MEMBER_BUDGET, INCOMPLETE_GRACE_NANOS, NotRetained, Recovery, Retained,
    Retention, RetentionOutcome, StepWritten, Stop, StopAt, StrandCause, Stranded,
};
pub(crate) use retain::{
    quarantined_receipt_parts, quarantined_receipt_stem, quarantined_sidecars_matches,
};
pub(crate) use run::CapturedFailure;
pub use run::{ERROR_STATUS, Emitted, Ended, Route, Run, SIDECAR_THRESHOLD, SINK_FAILED_STATUS};
pub use scrub::Scrub;
pub(crate) use scrub::{Pointer, check_publishable, scrub_value_with_skip};
pub use secrets::{REDACTED, SecretSet};
pub(crate) use start::{DirectBootstrap, Identified, identify_run_with_producer};
pub use start::{
    RelocationWritten, Reserved, STARTUP_FAILED_STATUS, StartConfig, StartError, StartFailed,
    Started, reserve_run, reserve_run_with_output,
};
pub use triggered_by::{
    TRIGGERED_BY_ENV, TriggeredByEnvUpdate, apply_triggered_by_env, child_triggered_by_env,
    decode_triggered_by, encode_triggered_by, read_triggered_by_env,
};
pub use unvalidated::{RECORD_INVALID_CODE, RECORD_UNCHECKED_CODE};
pub use withhold::{
    Check, REDACTION_CONFLICT_CODE, REDACTION_UNCHECKED_CODE, ScrubbedPointer, WITHHELD_STATUS,
    Withheld,
};

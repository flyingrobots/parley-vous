//! This module owns the shared history stream (spec §8, informative): where it is, its daily
//! segments, the appends that copy the receipt into it, and retention by day.
//!
//! The stream is an opt-in second copy of the receipt, one timeline across tools, repositories,
//! agents and people. The dependency runs one way: the stream consumes the format and the format
//! never requires the stream, so a run with no stream configured is the run that existed before
//! the stream did, and a stream that cannot be written is a warning, never a failure and never a
//! change to the exit status.
//!
//! # Where it is
//!
//! [`HISTORY_ENV`] (`PARLEY_VOUS_HISTORY`) names the directory, which is created owner-only when
//! it is missing; an off value (`0`, `off`, `false`, `no`, `none`, in any case, or empty) switches
//! the stream off. With the variable unset, the known state path
//! `$XDG_STATE_HOME/parley-vous/history` (or `~/.local/state/parley-vous/history`) is used when it
//! is already a directory, so the stream is opted into by creating that directory once and never
//! by surprise. The run's segment is `<dir>/YYYY-MM-DD.jsonl`, the UTC date of the clock's reading
//! when the run starts (the `day` module), and the bootstrap line names it in `paths.history`.
//!
//! A run has no stream, and says why once its head is written (a `history.unavailable`
//! warning, [`HistoryUnavailable`]), when its head declares no `append` bookkeeping covering the
//! segment (the stream is a write, spec §4.3), when the stream's path or the field name `history` would
//! carry a declared secret (the bootstrap line could not print it, §5.3), when the variable is
//! not an absolute path, when the reading's day has no segment name (after 9999-12-31,
//! flyingrobots/parley-vous#207), when the host cannot hold a directory open, or when the
//! directory cannot be created or held open. A missing directory is created only beneath an
//! existing one the host can hold open under the secure-path rule. Nothing is appended for a run
//! that has no stream.
//!
//! # Appends
//!
//! The stream receives the receipt's bytes, line by line, after the receipt has taken each one:
//! every line the receipt took whole is appended, in one write, to the segment, and nothing else
//! is. So the segment holds the receipt's redactions and nothing more (a declared secret cannot
//! reach the stream unless it reached the receipt first), a record stored as a sidecar reaches
//! the stream as its `sidecar` event and never as its stored bytes, and the bootstrap line, which
//! the receipt does not hold, is not on the stream.
//!
//! Every append goes through the directory held open since the run started
//! ([`Filesystem::open_dir`], under the secure-path rule), never by path, and no link is followed:
//! a link planted at a segment's name cannot redirect a line, and a dangling one is not created
//! through. A segment that is missing is created whole with its first line
//! ([`Filesystem::create_new_in`], owner-only); one another run created first is appended to. A
//! host that cannot hold a directory open has no stream, since appending by path would follow a
//! link at the segment's name.
//!
//! The first append that fails, or is cut short, ends the stream for the run: it is reported once
//! as a `history.write_failed` warning, and no later line is appended, since continuing a line
//! cut short could interleave with another writer's (spec §8). The stream is append-only: what it
//! received stays there, even of a run that is then abandoned and takes its receipt back
//! ([`Run::abort`](crate::write::Run::abort)).
//!
//! # The transform
//!
//! A run may project its copy with a [`HistoryTransform`]
//! ([`Run::project_history`](crate::write::Run::project_history)): the receipt is never projected,
//! and what the transform returns reaches the stream only under the rules of the `project`
//! module, each fail closed. The stream's copy then opens with a `parley-vous.history.transform`
//! line, and a line the transform withholds is a warning, never a failure.
//!
//! # Retention by day
//!
//! [`Run::retain_history`](crate::write::Run::retain_history) keeps
//! [`history_days`] daily segments, the run's own day included, and deletes the older ones whole,
//! since an append-only file with concurrent writers cannot be rewritten to expire a record. The
//! rules are those of the `retain` module.
//!
//! # Threat model
//!
//! As retention's (the owner's ruling of 2026-12-04): the stream is built for cooperating
//! writers, crashes and host errors. A process of the same user that means harm can already write
//! the stream, and is out of scope.
//!
//! Two limits remain:
//!
//! - **No lock between a writer and retention.** Retention deletes a segment only once it has
//!   gone unmodified for more than 24 hours, after moving it aside and finding it unchanged. The
//!   last look at it under its quarantine name is the cutoff: a line written before that look is
//!   seen and the segment goes back, but an append that opened the segment before the move and
//!   writes after that look loses its line, whether it finishes before the unlink or after it.
//!   That can be the append of any run whose segment is that old day's, a run whose clock reads
//!   that day as it starts included, whatever it wrote before. Closing it needs a lock between writers and retention, which the specification does
//!   not define; spec §5.1 accepts the like window for receipts, and the stream, informative
//!   (§8), takes the same position until a lock is specified.
//! - **The directory is created before the head declares it.** A missing directory
//!   [`HISTORY_ENV`] names is created at reservation, so that an unusable one means no
//!   `paths.history` on the bootstrap line (PE-22f), before the head can declare its `create`.
//!   This is a limitation of this implementation against spec §4.3, not an exception the
//!   specification grants. The stream is then written only when the head declares both `create`
//!   and `append` scopes covering the segment; otherwise a directory the run made stays, and
//!   nothing of the run is in it.

mod context;
mod day;
mod declared;
mod shapes;
mod suspected;
pub use declared::DeclaredProjection;
pub use suspected::SuspectedSecrets;
mod project;
mod quarantine;
mod retain;
mod warning;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

pub use context::ProjectionContext;
pub use day::{HISTORY_DEFAULT_DAYS, HISTORY_MAX_DAYS, history_days};
pub(crate) use project::WithheldLine;
pub use project::{
    ContextualTransform, HistoryRefusal, HistoryTransform, NUMBER_UNREPRESENTABLE_CODE,
    ProjectionError, TRANSFORM_FAILED_CODE, TRANSFORM_INVALID_CODE, TRANSFORM_UNCHECKABLE_CODE,
    TRANSFORM_UNREDACTED_CODE, TransformFailed, TransformIdentity, WithholdCause,
};
pub(crate) use retain::retain_segments;
pub use retain::{
    HistoryNotRetained, HistoryRetained, HistoryRetention, HistoryStop, HistoryStranded,
};
pub(crate) use warning::HistoryWarning;
pub use warning::{HistoryUnavailable, NoStream};

use crate::location::{join, normalise, state_base};
use crate::port::{
    Access, Clock, DirHandle, EntryKind, Environment, Filesystem, FsError, FsErrorKind,
};
use crate::write::discovery::Bookkeeping;
use crate::write::secrets::SecretSet;
use day::Day;
use project::{Projected, Projection};

/// The variable that names the stream's directory, or switches the stream off.
pub const HISTORY_ENV: &str = "PARLEY_VOUS_HISTORY";

/// The variable that says how many daily segments the stream keeps ([`history_days`]).
pub const HISTORY_DAYS_ENV: &str = "PARLEY_VOUS_HISTORY_DAYS";

/// The values of [`HISTORY_ENV`] that switch the stream off, compared without case once trimmed.
const OFF: [&str; 5] = ["0", "off", "false", "no", "none"];

/// The member of the bootstrap line's `paths` that names the segment.
pub(crate) const FIELD: &str = "history";

/// The run's stream, open: its directory held, and what it has done.
#[derive(Debug)]
pub(crate) struct Stream {
    /// The directory, normalised.
    pub(crate) dir: String,
    /// The segment's absolute path: what `paths.history` says.
    pub(crate) path: String,
    destination: Option<Destination>,
    /// An append failed: nothing more is appended.
    failed: bool,
    /// The failure not yet told to the run.
    unreported: Option<FsErrorKind>,
    /// The transform that projects the stream's copy, when one is configured (the `project`
    /// module).
    projection: Option<Box<Projection>>,
    /// How many lines the transform kept off the stream.
    withheld: u64,
    /// The warnings of withheld lines not yet told to the run.
    withheld_unreported: Vec<WithheldLine>,
    /// The line being mirrored is a warning about a withheld line: one withheld in turn raises no
    /// warning of its own, so one failure cannot raise another for ever.
    quiet: bool,
}

/// A package-supplied destination receives complete lines after the writer's projection.
pub(crate) trait ExternalHistory: core::fmt::Debug + Send + Sync {
    fn append(&mut self, line: &str) -> Result<(), FsErrorKind>;
    fn close(&mut self);
}

#[derive(Debug, Default)]
pub(crate) enum HistorySelection {
    #[default]
    Environment,
    Off,
    Host {
        dir: String,
        path: String,
        sink: Box<dyn ExternalHistory>,
    },
}

#[derive(Debug)]
struct Segment {
    handle: DirHandle,
    name: String,
    day: Day,
    days: u32,
}

#[derive(Debug)]
enum Destination {
    Segment(Segment),
    Host(Box<dyn ExternalHistory>),
}

impl Stream {
    fn new(dir: String, path: String, destination: Destination) -> Self {
        Self {
            dir,
            path,
            destination: Some(destination),
            failed: false,
            unreported: None,
            projection: None,
            withheld: 0,
            withheld_unreported: Vec::new(),
            quiet: false,
        }
    }

    fn append<F: Filesystem>(&mut self, fs: &mut F, bytes: &[u8]) {
        let result = match self.destination.as_mut() {
            Some(Destination::Segment(segment)) => {
                append_line(fs, segment.handle, &segment.name, bytes).map_err(|e| e.kind())
            }
            Some(Destination::Host(sink)) => core::str::from_utf8(bytes)
                .map_err(|_| FsErrorKind::Other)
                .and_then(|line| sink.append(line)),
            None => return,
        };
        if let Err(kind) = result {
            self.failed = true;
            self.unreported = Some(kind);
            if matches!(self.destination, Some(Destination::Host(_))) {
                self.close(fs);
            }
        }
    }

    fn close<F: Filesystem>(&mut self, fs: &mut F) {
        match self.destination.take() {
            Some(Destination::Segment(segment)) => fs.close_dir(segment.handle),
            Some(Destination::Host(mut sink)) => sink.close(),
            None => {}
        }
    }
}

/// Where the environment asks for the stream.
enum Asked {
    /// Nowhere: no stream.
    Off,
    /// Somewhere that cannot be had.
    Unavailable(NoStream),
    /// In `dir`, normalised, created if `create` and missing.
    At { dir: String, create: bool },
}

/// Where the environment asks for the stream: [`HISTORY_ENV`] when it is set, else the state
/// directory's `parley-vous/history` when that is already a directory.
fn asked<F: Filesystem, E: Environment>(fs: &F, env: &E) -> Asked {
    match env.var(HISTORY_ENV) {
        Err(_) => Asked::Unavailable(NoStream::Unreadable),
        Ok(Some(raw)) => {
            let value = raw.trim();
            if value.is_empty() || OFF.iter().any(|off| value.eq_ignore_ascii_case(off)) {
                return Asked::Off;
            }
            if !value.starts_with('/') {
                return Asked::Unavailable(NoStream::NotAbsolute);
            }
            match normalise("/", value) {
                Ok(dir) => Asked::At { dir, create: true },
                Err(_) => Asked::Unavailable(NoStream::Unreadable),
            }
        }
        Ok(None) => {
            let base = match state_base(env) {
                Ok(Some(base)) => base,
                Ok(None) => return Asked::Off,
                Err(_) => return Asked::Unavailable(NoStream::Unreadable),
            };
            let dir = join(&base, "parley-vous/history");
            // Opted into by creating the directory once: anything else there, or nothing, is no
            // stream. A host error is not "nothing": whether it was opted into is not known.
            match fs.metadata(&dir) {
                Ok(found) if found.kind() == EntryKind::Directory => {
                    Asked::At { dir, create: false }
                }
                Ok(_) => Asked::Off,
                Err(e) if e.kind() == FsErrorKind::NotFound => Asked::Off,
                Err(_) => Asked::Unavailable(NoStream::StateUnknown),
            }
        }
    }
}

/// Whether the nearest existing directory at or above `dir` can be held open, under the
/// secure-path rule. It is let go at once.
fn trusted_ancestor<F: Filesystem>(fs: &mut F, dir: &str) -> bool {
    let mut at = dir;
    loop {
        match fs.metadata(at) {
            Ok(found) if found.kind() == EntryKind::Directory => break,
            Err(e) if e.kind() == FsErrorKind::NotFound && at != "/" => {}
            _ => return false,
        }
        match at.rsplit_once('/') {
            Some(("", _)) => at = "/",
            Some((parent, _)) => at = parent,
            None => return false,
        }
    }
    match fs.open_dir(at) {
        Ok(handle) => {
            fs.close_dir(handle);
            true
        }
        Err(_) => false,
    }
}

/// Appends one whole line to the segment `name` beneath `dir`, in one write. A segment that is
/// missing is created whole with the line, owner-only, and one another run created first is
/// appended to. No link is followed, at the name or anywhere beneath the handle.
fn append_line<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    name: &str,
    bytes: &[u8],
) -> Result<(), FsError> {
    match fs.append_in(dir, name, bytes) {
        Err(e) if e.kind() == FsErrorKind::NotFound => {}
        appended => return appended,
    }
    match fs.create_new_in(dir, name, bytes, Access::OwnerOnly) {
        // Another run created it between the two calls: append, once.
        Err(e) if e.kind() == FsErrorKind::AlreadyExists => fs.append_in(dir, name, bytes),
        created => created,
    }
}

/// Whether, and where, a run has a stream.
#[derive(Debug)]
pub(crate) enum History {
    /// None was asked for.
    Off,
    /// One was asked for and cannot be had: the warning to write after the head.
    Unavailable(Box<HistoryUnavailable>),
    /// The stream.
    Open(Box<Stream>),
}

impl History {
    /// Resolves the stream from the environment and holds its directory open. It reads the clock
    /// only when a stream is asked for, and creates nothing for a run that cannot have one.
    pub(crate) fn open<F, E, C>(
        fs: &mut F,
        env: &E,
        clock: &mut C,
        secrets: &SecretSet,
        selection: HistorySelection,
    ) -> Self
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
    {
        let unavailable = |cause| Self::Unavailable(Box::new(HistoryUnavailable::new(cause)));
        match selection {
            HistorySelection::Off => return Self::Off,
            HistorySelection::Host {
                dir,
                path,
                mut sink,
            } => {
                if secrets.occurs_in(&dir) || secrets.occurs_in(&path) || secrets.occurs_in(FIELD) {
                    sink.close();
                    return unavailable(NoStream::SecretInPath);
                }
                return Self::Open(Box::new(Stream::new(dir, path, Destination::Host(sink))));
            }
            HistorySelection::Environment => {}
        }
        let (dir, create) = match asked(fs, env) {
            Asked::Off => return Self::Off,
            Asked::Unavailable(cause) => return unavailable(cause),
            Asked::At { dir, create } => (dir, create),
        };
        // An unreadable window is no reason to fail anything: it is the default.
        let days = history_days(env.var(HISTORY_DAYS_ENV).ok().flatten().as_deref());
        let day = Day::of_millis(clock.wall().get());
        let Some(name) = day.segment_name() else {
            return unavailable(NoStream::DayUnnamed);
        };
        let path = join(&dir, &name);
        // §5.3, as for the receipt's path: the bootstrap line cannot print a path, or a field
        // name, that discloses a declared secret. The receipt has nowhere else to go; the stream
        // is optional, so it yields, before anything is created.
        if secrets.occurs_in(&path) || secrets.occurs_in(FIELD) {
            return unavailable(NoStream::SecretInPath);
        }
        if !fs.creates_anchored() {
            return unavailable(NoStream::NoHeldDirectory);
        }
        if create
            && !fs
                .metadata(&dir)
                .is_ok_and(|m| m.kind() == EntryKind::Directory)
        {
            // Nothing is created beneath a directory the secure-path rule refuses: the nearest
            // that exists is held open, and so checked, first.
            if !trusted_ancestor(fs, &dir) {
                return unavailable(NoStream::CannotOpen);
            }
            if fs.create_dir_all(&dir, Access::OwnerOnly).is_err() {
                return unavailable(NoStream::CannotCreate);
            }
        }
        // Held from here to the end of the run: no append or deletion resolves the directory by
        // path again, and the host applies the secure-path rule to it and everything above.
        let Ok(handle) = fs.open_dir(&dir) else {
            return unavailable(NoStream::CannotOpen);
        };
        Self::Open(Box::new(Stream::new(
            dir,
            path,
            Destination::Segment(Segment {
                handle,
                name,
                day,
                days,
            }),
        )))
    }

    /// The segment's path, when the run has a stream.
    pub(crate) fn path(&self) -> Option<&str> {
        match self {
            Self::Open(stream) => Some(&stream.path),
            _ => None,
        }
    }

    /// Why the run has no stream although one was asked for.
    pub(crate) fn unavailable(&self) -> Option<&HistoryUnavailable> {
        match self {
            Self::Unavailable(why) => Some(why),
            _ => None,
        }
    }

    /// The stream, when there is one.
    pub(crate) fn stream(&self) -> Option<&Stream> {
        match self {
            Self::Open(stream) => Some(stream),
            _ => None,
        }
    }

    /// Appends one line the receipt took whole, or its projection when a transform is configured
    /// (`secrets` are the run's, which a projection must not restore). A failure ends the stream
    /// for the run and is held until [`History::take_failure`]; a line the transform withheld is
    /// counted, and its warning held until [`History::take_withheld`].
    pub(crate) fn mirror<F: Filesystem>(
        &mut self,
        fs: &mut F,
        bytes: &[u8],
        secrets: &SecretSet,
        context: ProjectionContext,
    ) {
        let Self::Open(stream) = self else {
            return;
        };
        if stream.failed || stream.destination.is_none() {
            return;
        }
        let projected;
        let bytes = match stream.projection.as_mut() {
            None => bytes,
            Some(projection) => match projection.project(bytes, secrets, context) {
                Projected::Line(line) => {
                    projected = line;
                    &projected
                }
                Projected::Withheld(warning) => {
                    stream.withheld += 1;
                    if let Some(warning) = warning
                        && !stream.quiet
                    {
                        stream.withheld_unreported.push(warning);
                    }
                    return;
                }
            },
        };
        stream.append(fs, bytes);
    }

    /// Configures the transform that projects the stream's copy. A run with no stream has nothing
    /// to project, and keeps nothing.
    pub(crate) fn project(
        &mut self,
        identity: TransformIdentity,
        transform: Box<dyn HistoryTransform>,
    ) {
        if let Self::Open(stream) = self {
            stream.projection = Some(Box::new(Projection::new(identity, transform)));
        }
    }

    /// Holds a tool's schema document for re-validating a projected line of its pair.
    pub(crate) fn hold_schema(
        &mut self,
        id: &str,
        version: &str,
        document: &crate::schema::HeldSchema,
    ) {
        if let Self::Open(stream) = self
            && let Some(projection) = stream.projection.as_mut()
        {
            projection.hold_schema(id, version, document.clone());
        }
    }

    /// The identity of the transform whose opening line is still to be written: a transform is
    /// configured, the stream is open and working, and no line has been written for it.
    pub(crate) fn to_announce(&self) -> Option<&TransformIdentity> {
        let Self::Open(stream) = self else {
            return None;
        };
        if stream.failed || stream.destination.is_none() {
            return None;
        }
        stream
            .projection
            .as_ref()
            .filter(|p| p.opened.is_none())
            .map(|p| &p.identity)
    }

    /// Appends the opening line of the projected copy, which took `seq` and reaches no other
    /// sink. The `seq` is kept whatever the append did: the receipt has no line there either way.
    pub(crate) fn announce<F: Filesystem>(&mut self, fs: &mut F, bytes: &[u8], seq: u64) {
        let Self::Open(stream) = self else {
            return;
        };
        let Some(projection) = stream.projection.as_mut() else {
            return;
        };
        projection.opened = Some(seq);
        if stream.failed || stream.destination.is_none() {
            return;
        }
        stream.append(fs, bytes);
    }

    /// The opening line's `seq` and the transform's identity, once the line has taken its `seq`.
    pub(crate) fn announced(&self) -> Option<(u64, &TransformIdentity)> {
        let projection = self.stream()?.projection.as_ref()?;
        Some((projection.opened?, &projection.identity))
    }

    /// The warnings of withheld lines, once each, for the run to write.
    pub(crate) fn take_withheld(&mut self) -> Vec<WithheldLine> {
        match self {
            Self::Open(stream) => core::mem::take(&mut stream.withheld_unreported),
            _ => Vec::new(),
        }
    }

    /// How many lines the transform kept off the stream.
    pub(crate) fn withheld(&self) -> u64 {
        self.stream().map_or(0, |stream| stream.withheld)
    }

    /// Says whether the lines mirrored from now on are warnings about withheld lines.
    pub(crate) fn set_quiet(&mut self, quiet: bool) {
        if let Self::Open(stream) = self {
            stream.quiet = quiet;
        }
    }

    /// The failure of an append, once, for the run to report.
    pub(crate) fn take_failure(&mut self) -> Option<FsErrorKind> {
        match self {
            Self::Open(stream) => stream.unreported.take(),
            _ => None,
        }
    }

    /// Gives the stream up before anything is appended to it, for `cause`: the run then has none,
    /// and says why after its head.
    pub(crate) fn decline<F: Filesystem>(&mut self, fs: &mut F, cause: NoStream) {
        if matches!(self, Self::Open(_)) {
            self.close(fs);
            *self = Self::Unavailable(Box::new(HistoryUnavailable::new(cause)));
        }
    }

    /// Lets go of the directory held open. Calling it again does nothing.
    pub(crate) fn close<F: Filesystem>(&mut self, fs: &mut F) {
        if let Self::Open(stream) = self {
            stream.close(fs);
        }
    }

    /// The bookkeeping a run with a stream declares beside the receipt's (spec §4.3): it may
    /// create the directory, append to the segment and delete old segments. Empty with no stream.
    pub(crate) fn bookkeeping(&self) -> Vec<Bookkeeping> {
        let Some(stream) = self.stream() else {
            return Vec::new();
        };
        let dir = alloc::format!("{}/", stream.dir.trim_end_matches('/'));
        ["create", "append", "delete"]
            .into_iter()
            .map(|op| Bookkeeping {
                op: String::from(op),
                scope: if op == "append" {
                    stream.path.clone()
                } else {
                    dir.clone()
                },
            })
            .collect()
    }
}

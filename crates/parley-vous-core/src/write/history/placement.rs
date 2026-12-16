//! This module owns where each line of the shared history stream goes (spec §8, informative;
//! flyingrobots/parley-vous#369): the stream is established only after the head that declares it
//! is in the receipt, and every line is placed in the segment of the UTC day of its own `t`.
//!
//! # Declared before performed
//!
//! A missing directory is not created when the run is reserved: the bootstrap line's
//! `paths.history` names the segment the run means to start in, an intended placement and not a
//! confirmed delivery. The head is built and delivered to the receipt first, its lines for the
//! stream held meanwhile ([`History::hold`]); only then, under a head the receipt took whole, is
//! the directory created and held open, and the held lines placed ([`History::establish`]). A
//! directory that cannot be created or held open then is a `history.unavailable` warning after the
//! head, as any stream asked for and not had; a head the receipt did not take creates nothing.
//!
//! # The segment of each line
//!
//! The segment is reassessed at every append, never cached from the run's start: a line goes to
//! the segment named for the UTC day of its `t`, the clock's reading the line itself carries. A run
//! that crosses midnight UTC continues in the next day's segment, which the head's `append` and
//! `create` scopes must cover; one they do not cover ends the stream there, with a
//! `history.unavailable` warning, and so does a `t` past 9999-12-31, which no segment is named for
//! (the `day` module). Neither touches the receipt, which takes every line as before.

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::day::Day;
use super::warning::{HistoryUnavailable, NoStream};
use super::{History, HostSink, Stream, TransformIdentity, append_line};
use crate::location::join;
use crate::port::{Access, Filesystem};
use crate::write::retain::Declared;

/// The opening line of a projected copy: its bytes, its `seq` and its `t`.
pub(crate) type Opening = (Vec<u8>, u64, u64);

impl History {
    /// Holds every line mirrored from now on, until [`History::establish`]: the head is being
    /// written, and nothing reaches the stream before it is in the receipt.
    pub(crate) fn hold(&mut self) {
        if let Self::Open(stream) = self
            && !stream.failed
            && (stream.host.is_some() || stream.handle.is_some() || stream.create_after_head)
        {
            stream.held = Some(Vec::new());
        }
    }

    /// Establishes the stream once the head is written: when the receipt took the head
    /// (`delivered`), creates the directory it declared if it was missing and holds it open, then
    /// places the projected copy's `opening` line and the lines held since [`History::hold`].
    /// Otherwise nothing is created and nothing is placed. `declared` is what the head declares:
    /// a later day's segment is written only under its scopes.
    ///
    /// Returns the `seq` the opening line took and the transform's identity, whatever became of
    /// the stream: the receipt has no line at that `seq` either way, and must say why.
    pub(crate) fn establish<F: Filesystem>(
        &mut self,
        fs: &mut F,
        delivered: bool,
        declared: &Declared,
        opening: Option<Opening>,
    ) -> Option<(u64, TransformIdentity)> {
        let Self::Open(stream) = self else {
            return None;
        };
        let held = stream.held.take().unwrap_or_default();
        let mut announced = None;
        if let (Some(projection), Some((_, seq, _))) = (stream.projection.as_mut(), &opening) {
            // The `seq` is kept whatever the append does: the receipt has no line there either way.
            projection.opened = Some(*seq);
            announced = Some((*seq, projection.identity.clone()));
        }
        if !delivered {
            self.close(fs);
            return announced;
        }
        stream.authorized = Some(Box::new(declared.clone()));
        if let Err(cause) = stream.create_declared(fs) {
            self.close(fs);
            *self = Self::Unavailable(Box::new(HistoryUnavailable::new(cause)));
            return announced;
        }
        if let Some((bytes, _, t)) = opening {
            stream.append(fs, t, &bytes);
        }
        for (t, bytes) in held {
            stream.append(fs, t, &bytes);
        }
        announced
    }

    /// Ends the stream before a run's last line at `t` when that line could not be placed (past
    /// 9999-12-31, or on a day the head does not declare), returning why, so the run can say so
    /// before the line: nothing may follow it. `None` when the line can be placed or no stream is
    /// open.
    pub(crate) fn end_before_last(&mut self, t: u64) -> Option<NoStream> {
        let Self::Open(stream) = self else {
            return None;
        };
        if stream.failed
            || (stream.handle.is_none() && !matches!(stream.host, Some(HostSink::Daily(_))))
        {
            return None;
        }
        let cause = stream.reassess(t).err()?;
        stream.failed = true;
        Some(cause)
    }
}

impl Stream {
    /// Creates the missing directory owner-only and holds it open, now that the head declares it.
    fn create_declared<F: Filesystem>(&mut self, fs: &mut F) -> Result<(), NoStream> {
        if matches!(self.host, Some(HostSink::Daily(_)))
            || !core::mem::take(&mut self.create_after_head)
        {
            return Ok(());
        }
        fs.create_dir_all(&self.dir, Access::OwnerOnly)
            .map_err(|_| NoStream::CannotCreate)?;
        let handle = fs.open_dir(&self.dir).map_err(|_| NoStream::CannotOpen)?;
        self.handle = Some(handle);
        Ok(())
    }

    /// Appends one whole line written at `t` to the segment of `t`'s UTC day. A line that cannot
    /// be placed, or an append that fails, ends the stream for the run.
    pub(super) fn append<F: Filesystem>(&mut self, fs: &mut F, t: u64, bytes: &[u8]) {
        if self.failed {
            return;
        }
        let segment = if matches!(self.host, Some(HostSink::Daily(_))) {
            if let Err(cause) = self.reassess(t) {
                self.failed = true;
                self.ended = Some(cause);
                return;
            }
            Some(join(&self.dir, &self.name))
        } else {
            None
        };
        if let Some(HostSink::Fixed(sink) | HostSink::Daily(sink)) = self.host.as_mut() {
            let result = core::str::from_utf8(bytes)
                .map_err(|_| crate::port::FsErrorKind::Other)
                .and_then(|line| {
                    sink.append(
                        line,
                        segment
                            .as_deref()
                            .map(|path| (path, self.create_after_head)),
                    )
                });
            self.create_after_head = false;
            if let Err(kind) = result {
                self.failed = true;
                self.unreported = Some(kind);
                if let Some(sink) = self.host.take() {
                    sink.close();
                }
            }
            return;
        }
        let Some(dir) = self.handle.filter(|_| !self.failed) else {
            return;
        };
        if let Err(cause) = self.reassess(t) {
            self.failed = true;
            self.ended = Some(cause);
            return;
        }
        if let Err(e) = append_line(fs, dir, &self.name, bytes) {
            self.failed = true;
            self.unreported = Some(e.kind());
        }
    }

    /// Makes the segment of `t`'s UTC day the current one: [`NoStream::DayUnnamed`] past
    /// 9999-12-31, and [`NoStream::Undeclared`] when the head's scopes do not cover its path.
    fn reassess(&mut self, t: u64) -> Result<(), NoStream> {
        let day = i64::try_from(t)
            .map(Day::of_millis)
            .map_err(|_| NoStream::DayUnnamed)?;
        if day == self.day {
            return Ok(());
        }
        let name = day.segment_name().ok_or(NoStream::DayUnnamed)?;
        let covered = self
            .authorized
            .as_ref()
            .is_some_and(|declared| declared.covers_append_and_create(&join(&self.dir, &name)));
        if !covered {
            return Err(NoStream::Undeclared);
        }
        self.day = day;
        self.name = name;
        Ok(())
    }
}

//! Explicitly constructed writers retain the core's line and delivery machinery.

use super::{
    Clock, Filesystem, Head, Phase, Record, Refusal, Run, Sink, Started, Streams, Supplied,
};
use crate::write::start::DirectBootstrap;

pub(super) struct Direct {
    metadata: DirectBootstrap,
    supplied: Supplied,
}

impl core::fmt::Debug for Direct {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("direct writer")
    }
}

impl Run {
    pub(crate) fn attached(
        started: Started,
        metadata: DirectBootstrap,
        supplied: Supplied,
        head_redacted: bool,
    ) -> Self {
        let mut run = Self::new(started);
        run.direct = Some(Direct { metadata, supplied });
        run.redacted = head_redacted;
        run
    }

    pub(crate) fn direct_bootstrap<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        _fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        inv: Option<&str>,
    ) -> Result<(), Refusal> {
        let direct = self.direct.as_ref().ok_or(Refusal::OutOfOrder)?;
        if self.started.writer.next_seq() != 0 {
            return Err(Refusal::OutOfOrder);
        }
        self.started
            .publish_direct_bootstrap(clock, streams, &direct.metadata, inv)
    }

    pub(crate) fn direct_head<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        record: &Record,
    ) -> Result<(), Refusal> {
        let supplied = self
            .direct
            .as_ref()
            .ok_or(Refusal::OutOfOrder)?
            .supplied
            .clone();
        let head = Head::from_direct(record.clone(), supplied.clone())?;
        self.write_head(fs, clock, streams, &head, &supplied)
    }

    // The shared core stages the announcement and its receipt note as one operation with
    // the head, so a refused head cannot leave a projection published on its own.
    pub(crate) fn direct_declare_projection<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        _fs: &mut F,
        _clock: &mut C,
        _streams: &mut S,
    ) -> Result<(), Refusal> {
        if self.direct.is_none() || !matches!(self.phase, Phase::Started) {
            return Err(Refusal::OutOfOrder);
        }
        Ok(())
    }

    pub(crate) fn direct_note_projection<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
    ) -> Result<(), Refusal> {
        if self.direct.is_none() || !matches!(self.phase, Phase::HeadWritten) {
            return Err(Refusal::OutOfOrder);
        }
        self.settle(fs, clock, streams)
    }

    pub(crate) fn flush_direct_bootstrap_failure<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
    ) {
        if self.direct.is_some()
            && self.started.stdout_failure.take().is_some()
            && let Some(sink) = self.kill(Sink::Stdout)
        {
            self.report(fs, clock, streams, &[sink]);
        }
    }
}

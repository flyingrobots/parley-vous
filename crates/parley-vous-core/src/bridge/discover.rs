//! This module owns the end of a discovery run within `start` (spec §4.1, §4.2): once its head is
//! written, its `command` and `schema` lines, then `end`. The run never reaches the caller as an
//! open handle.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};

use super::outcome;
use super::session::Host;
use super::start::Over;
use crate::port::{Clock, Filesystem, Streams};
use crate::write::{
    Bookkeeping, Discovery, ERROR_STATUS, Route, Run, SINK_FAILED_STATUS, Scrub, ToolSpec,
    discovery_records,
};

/// What a discovery run describes.
pub(super) struct Described<'a> {
    pub(super) unreadable_document: bool,
    pub(super) spec: &'a ToolSpec,
    pub(super) discovery: Discovery,
    pub(super) command: Option<&'a str>,
    pub(super) bookkeeping: &'a [Bookkeeping],
}

/// Writes the discovery lines and ends the run. A line that cannot be built or written is the
/// writer's own failure, reported as `uncaught.exception`, and the run ends 2 (4 when a sink
/// failed); a run whose `end` the clock refuses is let go with its receipt as written.
pub(super) fn discover<F, E, C, R, S>(
    host: &mut Host<'_, F, E, C, R, S>,
    mut run: Run,
    described: &Described<'_>,
) -> Over
where
    F: Filesystem,
    C: Clock,
    S: Streams,
{
    let line = run
        .started()
        .delivered_bootstrap()
        .map(|line| line.text().to_owned());
    let mut status = 0;
    if let Err(problem) = write_lines(host, &mut run, described) {
        let problem = format!("the tool's declaration could not be described: {problem}");
        if run
            .uncaught(host.fs, host.clock, host.streams, &problem)
            .is_ok()
        {
            status = ERROR_STATUS;
        }
    }
    let left = run.started().place.left_behind.clone();
    let (outcome, status) = match run.end(host.fs, host.clock, host.streams, status) {
        Ok(ended) => (outcome::code(outcome::RUN_DISCOVERED), ended.status),
        Err(refusal) => {
            run.release(host.fs);
            (outcome::refusal(&refusal, ""), SINK_FAILED_STATUS)
        }
    };
    Over {
        outcome,
        status,
        line,
        stderr_refused: false,
        left: Some(left),
    }
}

/// Each line, with the writer's scrub and its verbatim members: a schema document is published as
/// declared.
fn write_lines<F, E, C, R, S>(
    host: &mut Host<'_, F, E, C, R, S>,
    run: &mut Run,
    described: &Described<'_>,
) -> Result<(), String>
where
    F: Filesystem,
    C: Clock,
    S: Streams,
{
    if described.unreadable_document {
        return Err(String::from(
            "a tool-owned schema document could not be serialized as JSON",
        ));
    }
    let lines = discovery_records(
        described.spec,
        described.discovery,
        described.command,
        described.bookkeeping,
    )
    .map_err(|error| error.startup_failure().problem)?;
    for line in &lines {
        let scrub = Scrub::Writer {
            verbatim: line.verbatim,
        };
        run.emit(
            host.fs,
            host.clock,
            host.streams,
            Route::Stdout,
            &line.record,
            &scrub,
        )
        .map_err(|refusal| refusal.to_string())?;
    }
    Ok(())
}

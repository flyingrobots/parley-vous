//! Input settlement attached to a bridge run until it closes. A retried end resumes delivery
//! after the last accepted event and never samples an input twice.

use alloc::boxed::Box;
use alloc::string::String;
use core::fmt;
use serde_json::{Map, Value};

use super::Host;
use crate::bridge::asked::Asked;
use crate::port::{Clock, Filesystem, Streams};
use crate::write::{Ended, Inputs, Question, Record, Refusal, Route, Run, Scrub, Settled};

#[derive(Debug)]
pub(in crate::bridge) struct OpenRun {
    pub(in crate::bridge) run: Run,
    inputs: Option<Box<RunInputs>>,
}

impl OpenRun {
    pub(in crate::bridge) fn new(run: Run, asked: Asked) -> Self {
        let inputs = asked
            .inputs
            .zip(asked.invocation.and_then(|i| i.command))
            .map(|(ledger, command)| {
                Box::new(RunInputs {
                    tool: asked.tool,
                    version: asked.version,
                    command,
                    resolved: asked.resolved,
                    ledger,
                    delivery: None,
                })
            });
        Self { run, inputs }
    }

    pub(super) fn end<F: Filesystem, E, C: Clock, R, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        status: u8,
    ) -> Result<Ended, Refusal> {
        if let Some(inputs) = &mut self.inputs {
            self.run.check_end_status(status)?;
            inputs.finish(&mut self.run, host)?;
            self.inputs = None;
        }
        self.run.end(host.fs, host.clock, host.streams, status)
    }
}

struct RunInputs {
    tool: String,
    version: String,
    command: String,
    resolved: Map<String, Value>,
    ledger: Inputs,
    delivery: Option<Result<Option<Delivery>, Refusal>>,
}

impl fmt::Debug for RunInputs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RunInputs")
            .field("ledger", &self.ledger)
            .finish_non_exhaustive()
    }
}

struct Delivery {
    settled: Settled,
    record: Option<Record>,
    next_warning: usize,
}

impl RunInputs {
    fn finish<F: Filesystem, E, C: Clock, R, S: Streams>(
        &mut self,
        run: &mut Run,
        host: &mut Host<'_, F, E, C, R, S>,
    ) -> Result<(), Refusal> {
        let delivery = self.delivery.get_or_insert_with(|| {
            let question = Question {
                tool: &self.tool,
                version: &self.version,
                command: &self.command,
                resolved: &self.resolved,
            };
            self.ledger
                .settle(host.fs, &question)?
                .map(Delivery::new)
                .transpose()
        });
        let Some(delivery) = delivery.as_mut().map_err(|error| error.clone())? else {
            return Ok(());
        };
        delivery.write(run, host)
    }
}

impl Delivery {
    fn new(settled: Settled) -> Result<Self, Refusal> {
        Ok(Self {
            record: Some(settled.record()?),
            settled,
            next_warning: 0,
        })
    }

    fn write<F: Filesystem, E, C: Clock, R, S: Streams>(
        &mut self,
        run: &mut Run,
        host: &mut Host<'_, F, E, C, R, S>,
    ) -> Result<(), Refusal> {
        let scrub = Scrub::Writer { verbatim: &[] };
        if let Some(record) = &self.record {
            run.emit(
                host.fs,
                host.clock,
                host.streams,
                Route::Receipt,
                record,
                &scrub,
            )?;
            self.record = None;
        }
        for warning in self.settled.warnings().iter().skip(self.next_warning) {
            if warning.console() {
                run.emit(
                    host.fs,
                    host.clock,
                    host.streams,
                    Route::Stderr,
                    warning.record(),
                    &scrub,
                )?;
            } else {
                run.emit_receipt_warning(
                    host.fs,
                    host.clock,
                    host.streams,
                    warning.record(),
                    &scrub,
                )?;
            }
            self.next_warning += 1;
        }
        Ok(())
    }
}

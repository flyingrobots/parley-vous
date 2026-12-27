//! Run startup across asynchronous host callbacks while keeping ownership of the receipt.

use super::{Begun, not_started, opened, refused_start};
use crate::bridge::asked::{Asked, tool_spec};
use crate::bridge::callbacks::Hooks;
use crate::bridge::generated::StartupResolution;
use crate::bridge::once::ReadCache;
use crate::bridge::payload::STARTUP_RESOLUTION;
use crate::bridge::payload::{START_CONFIGURATION, TOOL_DECLARATION};
use crate::bridge::{Bridge, Host, StartConfiguration, StartOutcome, ToolDeclaration};
use crate::bridge::{outcome, payload};
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{Identified, Reserved, identify_run_with_producer};
use crate::write::{OutputMode, Run, StartError, ToolSpec, human_requested};
use alloc::{boxed::Box, format, string::String, vec::Vec};

#[allow(
    clippy::large_enum_variant,
    reason = "Identified is only held briefly before reservation"
)]
enum Stage {
    Identified(Identified),
    Reserved(Box<Reserved>),
}

pub(in crate::bridge) struct Pending {
    declaration: ToolDeclaration,
    configuration: StartConfiguration,
    spec: ToolSpec,
    cache: ReadCache,
    stage: Stage,
}

impl core::fmt::Debug for Pending {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self.stage {
            Stage::Identified(_) => "Pending(identified)",
            Stage::Reserved(_) => "Pending(reserved)",
        })
    }
}

impl Pending {
    pub(in crate::bridge) fn discard<F: Filesystem>(self, fs: &mut F) -> Vec<String> {
        match self.stage {
            Stage::Identified(_) => Vec::new(),
            Stage::Reserved(reserved) => reserved.discard(fs),
        }
    }
}

fn progress(code: &str, handle: u32) -> Vec<u8> {
    let answer = StartOutcome {
        outcome: outcome::code(code),
        run: Some(i64::from(handle)),
        line: None,
        left: None,
        run_id: None,
        receipt_path: None,
        status: None,
        stderr_refused: None,
    };
    payload::write(&answer, &[])
}

impl Bridge {
    /// Checks the declaration, chooses a run identity and reports early startup failures before
    /// the host resolves any credential. Success owns no file and emits no protocol line.
    pub fn identify_start<F: Filesystem, E: Environment, C: Clock, R: Randomness, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        declaration: &[u8],
        configuration: &[u8],
    ) -> Vec<u8> {
        let declaration = match payload::read::<ToolDeclaration>(declaration, &TOOL_DECLARATION) {
            Ok(value) => value,
            Err(e) => return refused_start(e),
        };
        let configuration =
            match payload::read::<StartConfiguration>(configuration, &START_CONFIGURATION) {
                Ok(value) => value,
                Err(e) => return refused_start(e),
            };
        let spec = match tool_spec(&declaration) {
            Ok(value) => value,
            Err(pointers) => {
                return refused_start(outcome::pointing(outcome::PAYLOAD_INVALID, pointers));
            }
        };
        let hooks = match Hooks::from_config(&configuration, self.callbacks.as_ref()) {
            Ok(value) => value,
            Err(e) => return refused_start(*e),
        };
        if !self.can_issue() {
            return refused_start(outcome::code(outcome::HANDLES_EXHAUSTED));
        }
        let cache = ReadCache::default();
        let env = cache.reading(host.env);
        let asked = Asked::new(&env, &declaration, &configuration, &spec);
        let human = human_requested(&configuration.argv);
        let output = if human {
            hooks.human.unwrap_or_else(OutputMode::prose)
        } else {
            OutputMode::default()
        };
        match identify_run_with_producer(
            host.clock,
            host.randomness,
            host.streams,
            &asked.config(),
            output,
            Some(asked.producer()),
        ) {
            Err(e) => self.finish_start_outcome(Begun::Over(Box::new(not_started(e, human))), None),
            Ok(identity) => {
                let Some(handle) = self.allocate() else {
                    return refused_start(outcome::code(outcome::HANDLES_EXHAUSTED));
                };
                self.pending.insert(
                    handle,
                    Pending {
                        declaration,
                        configuration,
                        spec,
                        cache,
                        stage: Stage::Identified(identity.with_history(hooks.history_sink)),
                    },
                );
                progress("run.identified", handle)
            }
        }
    }

    /// Places the receipt after credential probes and before argument and input resolvers.
    /// An unsuccessful placement ends the pending handle. Abort releases a successful reservation.
    pub fn reserve_start<F: Filesystem, E: Environment, C: Clock, R: Randomness, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        handle: u32,
    ) -> Vec<u8> {
        let Some(pending) = self.pending.remove(&handle) else {
            return refused_start(outcome::code(outcome::UNKNOWN_HANDLE));
        };
        let Stage::Identified(identity) = pending.stage else {
            self.pending.insert(handle, pending);
            return refused_start(outcome::code("bridge.start_phase"));
        };
        let env = pending.cache.reading(host.env);
        let asked = Asked::new(
            &env,
            &pending.declaration,
            &pending.configuration,
            &pending.spec,
        );
        match identity.reserve(
            host.fs,
            &env,
            host.clock,
            host.randomness,
            host.streams,
            &asked.config(),
        ) {
            Ok(reserved) => {
                self.pending.insert(
                    handle,
                    Pending {
                        stage: Stage::Reserved(Box::new(reserved)),
                        ..pending
                    },
                );
                progress("run.reserved", handle)
            }
            Err(e) => self.finish_start_outcome(
                Begun::Over(Box::new(not_started(
                    e,
                    human_requested(&pending.configuration.argv),
                ))),
                None,
            ),
        }
    }

    /// Applies the host's resolved values to the reserved run, then bootstraps or abandons it.
    pub fn complete_start<F: Filesystem, E: Environment, C: Clock, R: Randomness, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        handle: u32,
        resolution: &[u8],
    ) -> Vec<u8> {
        let resolution = match payload::read::<StartupResolution>(resolution, &STARTUP_RESOLUTION) {
            Ok(value) => value,
            Err(e) => return refused_start(e),
        };
        let Some(pending) = self.pending.remove(&handle) else {
            return refused_start(outcome::code(outcome::UNKNOWN_HANDLE));
        };
        let Stage::Reserved(reserved) = pending.stage else {
            self.pending.insert(handle, pending);
            return refused_start(outcome::code("bridge.start_phase"));
        };
        let mut config = pending.configuration.clone();
        if resolution.resolved.is_some() {
            config.resolved = resolution.resolved;
        }
        if resolution.inputs.is_some() {
            config.inputs = resolution.inputs;
        }
        if resolution.argument_failure.is_some() {
            config.argument_failure = resolution.argument_failure;
        }
        if resolution.present_sources.is_some() {
            config.present_sources = resolution.present_sources;
        }
        if let Some(entries) = resolution.captured {
            config.captured.get_or_insert_default().extend(entries);
        }
        let env = pending.cache.reading(host.env);
        let mut asked = Asked::new(&env, &pending.declaration, &config, &pending.spec);
        let mut invalid = asked.present_sources(&config, &pending.spec);
        invalid.extend(
            config
                .captured
                .iter()
                .flatten()
                .enumerate()
                .filter(|(_, entry)| !super::super::capture::method_valid(entry))
                .map(|(i, _)| format!("/captured/{i}/method")),
        );
        if !invalid.is_empty() {
            self.pending.insert(
                handle,
                Pending {
                    stage: Stage::Reserved(reserved),
                    ..pending
                },
            );
            return refused_start(outcome::pointing(outcome::PAYLOAD_INVALID, invalid));
        }
        let hooks = match Hooks::from_config(&config, self.callbacks.as_ref()) {
            Ok(value) => value,
            Err(e) => {
                self.pending.insert(
                    handle,
                    Pending {
                        stage: Stage::Reserved(reserved),
                        ..pending
                    },
                );
                return refused_start(*e);
            }
        };
        let start_config = asked.config();
        let human = human_requested(&config.argv);
        let started = if let Some(failure) = asked.early.clone() {
            Err(StartError::Failed(Box::new(reserved.abandon(
                host.fs,
                host.clock,
                host.streams,
                &start_config,
                failure,
            ))))
        } else {
            reserved.bootstrap(host.fs, host.clock, host.streams, &start_config)
        };
        let begun = match started {
            Err(e) => Begun::Over(Box::new(not_started(e, human))),
            Ok(started) => opened(
                host,
                &pending.cache,
                &pending.declaration,
                &config,
                &pending.spec,
                hooks.projection,
                asked,
                Run::new(started),
            ),
        };
        self.finish_start_outcome(begun, Some(handle))
    }
}

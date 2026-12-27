//! This module owns `start`: a tool's declaration and its arguments, to a run that is open under a
//! handle, or to a run that is already over (spec §3.1 to §3.4, §4.1 to §4.3, §5, §5.3).
//!
//! The composition is the writer's rules in their order, so that every package gets the same run
//! from the same arguments:
//!
//! 1. What the run is asked (`asked`): the writer's flags and the command, the declared secrets of
//!    every command and their values from `argv` and the environment, for a discovery run the
//!    discovery lines once, to refuse a declaration they cannot describe before any receipt exists
//!    (`startup.declaration_invalid`), `resolved` and `inv`. A failure here is reported by
//!    [`crate::write::reserve_run_with_output`] as the startup failure it is, after its own checks.
//! 2. The run id, the receipt and the bootstrap line ([`crate::write::reserve_run_with_output`], `Reserved::bootstrap`).
//! 3. The head ([`crate::write::build_head`], [`Run::write_head`]): `argv` is the tool's name and then the
//!    arguments. The caller's resolved object defaults to the chosen command and its arguments.
//!    The head lists declared inputs, whose content identity is determined at settlement.
//!    Discovery uses its own question, declares no inputs and reads or writes no subject matter.
//!    With no inputs, the configuration can supply `inv`; otherwise the chosen command's
//!    question determines it. Bookkeeping describes what placement did.
//! 4. Each schema document the tool declared is held by the run ([`Run::hold_schema`]), so a
//!    record redaction changes is held to it (spec §5.3).
//! 5. A discovery run writes its `command` and `schema` lines and ends (`discover`); any other run
//!    is open.

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value, json};

use super::asked::{Asked, REPOSITORY_PREFIX, tool_spec};
use super::callbacks::Hooks;
use super::discover::{Described, discover};
use super::generated::{StartConfiguration, StartOutcome, ToolDeclaration};
use super::once::ReadCache;
use super::outcome::{self, Outcome};
use super::payload::{self, START_CONFIGURATION, TOOL_DECLARATION};
use super::session::{Bridge, Host, OpenRun};
use crate::location::{Where, repo_receipt_dir, state_receipt_dir};
use crate::messages::HeadEffects;
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{
    Bookkeeping, Effects, HeadInput, InputDecl, Invocation, OutputMode, Place, Refusal, Retention,
    Run, SINK_FAILED_STATUS, StartError, Supplied, ToolSpec, build_head_with_order,
    human_requested, identify_run_with_producer,
};

/// What a start came to when the run is already over, before it is written as a [`StartOutcome`].
pub(super) struct Over {
    pub(super) outcome: Outcome,
    pub(super) status: u8,
    /// The first line the run wrote, once its stream took it.
    pub(super) line: Option<String>,
    /// The `startup.failed` line was built and stderr refused it.
    pub(super) stderr_refused: bool,
    pub(super) left: Option<Vec<String>>,
}

enum Begun {
    Invalid(Vec<String>),
    Open(Box<OpenRun>),
    Over(Box<Over>),
}

impl Bridge {
    /// Starts a run of the tool `declaration` describes, with `configuration`: the payloads are a
    /// [`ToolDeclaration`] and a [`StartConfiguration`], the result a [`StartOutcome`].
    ///
    /// | Outcome | When | `run` | `status` | `line` |
    /// | --- | --- | --- | --- | --- |
    /// | `run.started` | the run bootstrapped and its head is written | the new handle | absent | the bootstrap line when stdout took its JSON |
    /// | `run.discovered` | `--schema` or `--help`: the discovery lines are written and the run ended | absent | 0, or 4 when a sink failed | the bootstrap line when stdout took its JSON |
    /// | a `startup.` code | the run could not start (spec §3.2): nothing on stdout, no receipt; a startup failure is also how a declaration with two documents for one pair, or a declared variable that is not text, is refused | absent | 3 | the `startup.failed` object when stderr took its JSON; when stderr refused it, none, and `stderrRefused` is true |
    /// | `run.abandoned` | the head could not be built or written: the run is taken back, `left` naming what remains | absent | 4 | the bootstrap line when stdout took its JSON |
    /// | `port.clock_refused` | the clock read a time no line can hold, so no line could be written | absent | 4 | absent |
    /// | `bridge.payload_unreadable`, `bridge.payload_invalid`, `bridge.unknown_schema` | a payload is not one (pointers under the payload that is not) | absent | absent | absent |
    /// | `bridge.handles_exhausted` | every handle has been issued; nothing is started | absent | absent | absent |
    ///
    /// Human stream output carries prose or is silent, so the optional JSON object `line` is absent.
    /// A declaration with two commands of one name is `bridge.payload_invalid` naming the second.
    #[allow(
        clippy::result_large_err,
        reason = "the payload is read in one chain whose error is the call's answer, written once; allowed, not expected: on wasm32 the outcome is small enough not to trigger it"
    )]
    pub fn start<F, E, C, R, S>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        declaration: &[u8],
        configuration: &[u8],
    ) -> Vec<u8>
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
        R: Randomness,
        S: Streams,
    {
        let read = payload::read::<ToolDeclaration>(declaration, &TOOL_DECLARATION).and_then(
            |declaration| {
                let configuration = payload::read(configuration, &START_CONFIGURATION)?;
                let spec = tool_spec(&declaration)
                    .map_err(|pointers| outcome::pointing(outcome::PAYLOAD_INVALID, pointers))?;
                Ok((declaration, configuration, spec))
            },
        );
        let (declaration, configuration, spec) = match read {
            Ok(read) => read,
            Err(refused) => return refused_start(refused),
        };
        if !self.can_issue() {
            return refused_start(outcome::code(outcome::HANDLES_EXHAUSTED));
        }
        let hooks = match Hooks::from_config(&configuration, self.callbacks.as_ref()) {
            Ok(hooks) => hooks,
            Err(refused) => return refused_start(*refused),
        };
        let begun = begin(host, &declaration, &configuration, &spec, hooks);
        self.finish_start_outcome(begun, None)
    }

    fn finish_start_outcome(&mut self, begun: Begun, existing: Option<u32>) -> Vec<u8> {
        match begun {
            Begun::Invalid(pointers) => {
                refused_start(outcome::pointing(outcome::PAYLOAD_INVALID, pointers))
            }
            Begun::Open(run) => {
                let bootstrap = run
                    .run
                    .started()
                    .delivered_bootstrap()
                    .map(|line| line.text().to_owned());
                let started = run.run.started();
                let left = started.place.left_behind.clone();
                let run_id = started.writer.id().to_owned();
                let receipt_path = started.place.path.clone();
                let payload = StartOutcome {
                    outcome: outcome::code(outcome::RUN_STARTED),
                    run: if let Some(handle) = existing {
                        self.runs.insert(handle, *run);
                        Some(i64::from(handle))
                    } else {
                        self.issue(*run).map(i64::from)
                    },
                    run_id: Some(run_id),
                    receipt_path: Some(receipt_path),
                    status: None,
                    line: None,
                    stderr_refused: None,
                    left: Some(left),
                };
                let line = bootstrap.as_deref().map(|text| ("line", text));
                payload::write(&payload, line.as_slice())
            }
            Begun::Over(over) => {
                let over = *over;
                let payload = StartOutcome {
                    outcome: over.outcome,
                    run: None,
                    run_id: None,
                    receipt_path: None,
                    status: Some(i64::from(over.status)),
                    line: None,
                    stderr_refused: over.stderr_refused.then_some(true),
                    left: over.left,
                };
                let line = over.line.as_deref().map(|l| ("line", l));
                payload::write(&payload, line.as_slice())
            }
        }
    }
}

fn refused_start(outcome: Outcome) -> Vec<u8> {
    let payload = StartOutcome {
        outcome,
        run: None,
        run_id: None,
        receipt_path: None,
        status: None,
        line: None,
        stderr_refused: None,
        left: None,
    };
    payload::write(&payload, &[])
}

/// Steps 1 to 5.
fn begin<F, E, C, R, S>(
    host: &mut Host<'_, F, E, C, R, S>,
    declaration: &ToolDeclaration,
    configuration: &StartConfiguration,
    spec: &ToolSpec,
    hooks: Hooks,
) -> Begun
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    // One reading of the environment for the whole start: secrets and placement agree.
    let cache = ReadCache::default();
    let env = cache.reading(host.env);
    let mut asked = Asked::new(&env, declaration, configuration, spec);
    let mut invalid = asked.present_sources(configuration, spec);
    let captured = configuration.captured.as_deref().unwrap_or_default();
    invalid.extend(
        captured
            .iter()
            .enumerate()
            .filter(|(_, entry)| !super::capture::method_valid(entry))
            .map(|(i, _)| format!("/captured/{i}/method")),
    );
    if !invalid.is_empty() {
        return Begun::Invalid(invalid);
    }

    let config = asked.config();
    let human = asked.invocation.as_ref().map_or_else(
        || human_requested(&configuration.argv),
        |invocation| invocation.human,
    );
    let output = if human {
        hooks.human.unwrap_or_else(OutputMode::prose)
    } else {
        OutputMode::default()
    };
    let started = identify_run_with_producer(
        host.clock,
        host.randomness,
        host.streams,
        &config,
        output,
        Some(asked.producer()),
    )
    .and_then(|identified| {
        identified.with_history(hooks.history_sink).reserve(
            host.fs,
            &env,
            host.clock,
            host.randomness,
            host.streams,
            &config,
        )
    })
    .and_then(|reserved| reserved.bootstrap(host.fs, host.clock, host.streams, &config));
    let run = match started {
        Ok(started) => Run::new(started),
        Err(error) => return Begun::Over(Box::new(not_started(error, human))),
    };
    opened(
        host,
        &cache,
        declaration,
        configuration,
        spec,
        hooks.projection,
        asked,
        run,
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "internal start handoff carries host, reservation cache, and phased-start inputs"
)]
fn opened<F: Filesystem, E: Environment, C: Clock, R: Randomness, S: Streams>(
    host: &mut Host<'_, F, E, C, R, S>,
    cache: &ReadCache,
    declaration: &ToolDeclaration,
    configuration: &StartConfiguration,
    spec: &ToolSpec,
    projection: Option<super::callbacks::Projector>,
    asked: Asked,
    mut run: Run,
) -> Begun {
    let captured = configuration.captured.as_deref().unwrap_or_default();
    if let Some((identity, transform)) = projection {
        // A freshly bootstrapped run accepts its transform only before the head.
        if run.project_history(identity, transform).is_err() {
            return Begun::Over(Box::new(given_up(host.fs, run)));
        }
    }
    // `reserve_run` reports an early failure, so a run that bootstrapped had both.
    let (Some(invocation), Some(supplied)) = (&asked.invocation, &asked.supplied) else {
        return Begun::Over(Box::new(given_up(host.fs, run)));
    };
    // The generated schema admits only a positive count representable by the tool packages.
    let retention = declaration
        .retention
        .as_ref()
        .and_then(|policy| u64::try_from(policy.count).ok())
        .and_then(core::num::NonZeroU64::new)
        .map(Retention::by_count);
    let env = cache.reading(host.env);
    let mut bookkeeping = bookkeeping(host.fs, &env, &run.started().place, retention.is_some());
    bookkeeping.extend(
        configuration
            .capture_directories
            .iter()
            .flatten()
            .map(|scope| Bookkeeping {
                op: String::from("create"),
                scope: scope.clone(),
            }),
    );
    bookkeeping.extend(run.started().history_bookkeeping());
    if write_head(
        host,
        &mut run,
        &asked,
        (invocation, supplied),
        spec,
        &bookkeeping,
    )
    .is_err()
    {
        return Begun::Over(Box::new(given_up(host.fs, run)));
    }
    for command in &declaration.commands {
        for declared in command.emits.iter().chain(command.errors.iter().flatten()) {
            if let Some(document) = &declared.schema
                && !declared.id.starts_with(REPOSITORY_PREFIX)
            {
                run.hold_schema_with_provenance(
                    &declared.id,
                    &declared.version,
                    crate::schema::HeldSchema {
                        document: serde_json::Value::Object(document.clone()),
                        inexact_numbers: declared.inexact_numbers.clone().unwrap_or_default(),
                    },
                );
            }
        }
    }
    // Before the handle exists the package buffers captured text. Drain it in capture order
    // while even a discovery run is still open. As with a live capture, a sink failure is
    // recorded by the writer and its terminal status.
    for entry in captured {
        let _ = super::capture::write(&mut run, host, entry);
    }
    // Only the head may authorise retention, and a failed sink cannot record the pass.
    // Native retention records the outcome and keeps a step's port failure on the run for end.
    if let Some(policy) = retention
        && run.status_now() != SINK_FAILED_STATUS
    {
        let _ = run.retain(host.fs, host.clock, host.streams, host.randomness, policy);
    }
    if run.started().history_path().is_some() && run.status_now() != SINK_FAILED_STATUS {
        let _ = run.retain_history(host.fs, host.clock, host.streams, host.randomness);
    }
    match invocation.discovery {
        Some(discovery) => {
            let described = Described {
                unreadable_document: asked.unreadable_discovery,
                spec,
                discovery,
                command: invocation.command.as_deref(),
                bookkeeping: &bookkeeping,
            };
            Begun::Over(Box::new(discover(host, run, &described)))
        }
        None => Begun::Open(Box::new(OpenRun::new(run, asked))),
    }
}

/// Step 3: builds the head and writes it as the receipt's first line.
fn write_head<F, E, C, R, S>(
    host: &mut Host<'_, F, E, C, R, S>,
    run: &mut Run,
    asked: &Asked,
    (invocation, supplied): (&Invocation, &Supplied),
    spec: &ToolSpec,
    bookkeeping: &[Bookkeeping],
) -> Result<(), Refusal>
where
    F: Filesystem,
    C: Clock,
    S: Streams,
{
    let command = invocation
        .command
        .as_ref()
        .and_then(|name| spec.commands.iter().find(|(n, _)| n == name));
    let effects = match (invocation.discovery, command) {
        (None, Some((_, command))) => command.effects.clone(),
        // A discovery run reads and writes nothing of the subject matter, and can run again.
        _ => Effects {
            reads: Vec::new(),
            writes: Vec::new(),
            network: false,
            idempotent: true,
        },
    };
    let inputs: Vec<InputDecl<'_>> = asked
        .inputs
        .iter()
        .flat_map(crate::write::Inputs::declared)
        .map(|i| InputDecl {
            path: &i.path,
            role: i.role.as_deref(),
            sha256: None,
        })
        .collect();
    let input = HeadInput {
        tool: &asked.tool,
        version: &asked.version,
        inv: asked.inv.as_deref(),
        session: asked.session.as_deref(),
        argv: &asked.argv,
        resolved: &asked.resolved,
        inputs: &inputs,
        effects: head_effects(&effects, bookkeeping),
        dry_run: invocation.dry_run,
    };
    let head = build_head_with_order(&input, &asked.declared, supplied, asked.source_member_order)?;
    run.write_head(host.fs, host.clock, host.streams, &head, supplied)
}

/// A run that never reached its bootstrap line, or whose bootstrap line could not be written.
fn not_started(error: StartError, human: bool) -> Over {
    match error {
        StartError::Failed(failed) => {
            // The line is returned only when stderr took it; when it refused, the result says so.
            let refused = failed.stderr_failure.is_some();
            let built = failed.line.is_some();
            Over {
                outcome: outcome::code(failed.failure.code.as_str()),
                status: failed.status,
                line: failed
                    .line
                    .filter(|_| !refused && !human)
                    .map(|line| line.text().to_owned()),
                stderr_refused: refused && built,
                left: (!failed.receipt_left.is_empty()).then_some(failed.receipt_left),
            }
        }
        StartError::Refused { receipt_left, .. } => Over {
            outcome: outcome::code(outcome::CLOCK_REFUSED),
            status: SINK_FAILED_STATUS,
            line: None,
            stderr_refused: false,
            left: (!receipt_left.is_empty()).then_some(receipt_left),
        },
    }
}

/// A run taken back after its bootstrap line: its head could not be built or written.
fn given_up<F: Filesystem>(fs: &mut F, run: Run) -> Over {
    let line = run
        .started()
        .delivered_bootstrap()
        .map(|line| line.text().to_owned());
    let placement = run.started().place.left_behind.clone();
    let mut left = run.abort(fs);
    left.extend(placement);
    Over {
        outcome: outcome::code(outcome::RUN_ABANDONED),
        status: SINK_FAILED_STATUS,
        line,
        stderr_refused: false,
        left: Some(left),
    }
}

/// What the run writes of its own (spec §4.3): it creates its receipt in the directory placement
/// chose and appends to it, and creates `.parley-vous/.gitignore` exactly when placement made it.
/// A declared retention policy additionally covers deletion in the receipt directory.
fn bookkeeping(
    fs: &impl Filesystem,
    env: &impl Environment,
    place: &Place,
    retention: bool,
) -> Vec<Bookkeeping> {
    // Use the selected location verbatim. The other one is still a possible effect of this
    // command, even on a run which did not have to relocate or create its ignore file (§4.3).
    let repo = if place.kind == Where::Repo {
        Some(place.dir.clone())
    } else {
        repo_receipt_dir(env, None).ok()
    };
    let state = if place.kind == Where::State {
        Some(place.dir.clone())
    } else {
        state_receipt_dir(fs, env, None).ok().flatten()
    };
    let mut entries = Vec::new();
    let mut add = |op: &str, scope: String| {
        entries.push(Bookkeeping {
            op: op.into(),
            scope,
        });
    };
    let ignore = place.ignore_created.clone().or_else(|| {
        let parent = repo.as_deref()?.strip_suffix("/receipts")?;
        Some(format!("{parent}/.gitignore"))
    });
    if let Some(dir) = &repo {
        add("create", format!("{dir}/"));
    }
    if let Some(ignore) = ignore {
        add("create", ignore);
    }
    if retention && let Some(dir) = &repo {
        add("delete", format!("{dir}/"));
    }
    if let Some(dir) = &state {
        add("create", format!("{dir}/"));
        if retention {
            add("delete", format!("{dir}/"));
        }
    }
    add("append", format!("{}/", place.dir));
    entries
}

fn head_effects(effects: &Effects, bookkeeping: &[Bookkeeping]) -> HeadEffects {
    let entries = bookkeeping
        .iter()
        .map(|b| json!({"op": b.op, "scope": b.scope}))
        .collect();
    let mut extra = Map::new();
    extra.insert("bookkeeping".into(), Value::Array(entries));
    HeadEffects {
        reads: Some(effects.reads.clone()),
        writes: Some(effects.writes.clone()),
        network: Some(effects.network),
        idempotent: Some(effects.idempotent),
        extra,
    }
}

mod phased;
pub(super) use phased::Pending;

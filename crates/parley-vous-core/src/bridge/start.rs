//! This module owns `start`: a tool's declaration and its arguments, to a run that is open under a
//! handle, or to a run that is already over (spec §3.1 to §3.4, §4.1 to §4.3, §5, §5.3).
//!
//! The composition is the writer's rules in their order, so that every package gets the same run
//! from the same arguments:
//!
//! 1. The writer's flags and the command ([`parse_invocation`]); the declared secrets of every
//!    command and their values from `argv` and the environment ([`collect_secret_values`]); for a
//!    discovery run, the discovery lines once, to refuse a declaration they cannot describe before
//!    any receipt exists (`startup.declaration_invalid`). A failure here is reported by
//!    [`reserve_run`] as the startup failure it is, after its own checks.
//! 2. The run id, the receipt and the bootstrap line ([`reserve_run`], [`Reserved::bootstrap`]).
//! 3. The head ([`build_head`], [`Run::write_head`]): `argv` is the tool's name and then the
//!    arguments; `resolved` is `{"command", "args"}`, or `{"discovery", "command"}` for a
//!    discovery run; no input is declared; the effects are the command's (a discovery run reads
//!    and writes nothing) and the bookkeeping is what placement did, as a read's run declares it.
//!    `inv` is the configuration's, else derived from that question when a command is chosen.
//! 4. Each schema document the tool declared is held by the run ([`Run::hold_schema`]), so a
//!    record redaction changes is held to it (spec §5.3).
//! 5. A discovery run writes its `command` and `schema` lines and ends; any other run is open.

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value, json};

use super::generated::{DeclaredType, StartConfiguration, StartOutcome, ToolDeclaration};
use super::outcome::{self, Outcome};
use super::payload::{self, START_CONFIGURATION, TOOL_DECLARATION};
use super::session::{Bridge, Host};
use crate::messages::HeadEffects;
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{
    Bookkeeping, CommandSpec, DeclaredSecrets, Discovery, Effects, EmittedType, HeadInput,
    Invocation, Place, Question, Reserved, Route, Run, Scrub, SecretSet, StartConfig, StartError,
    StartupFailure, Supplied, ToolSpec, build_head, collect_secret_values, discovery_records,
    parse_invocation, reserve_run,
};

/// What a start came to, before it is written as a [`StartOutcome`].
struct Over {
    outcome: Outcome,
    status: u8,
    line: Option<String>,
    left: Option<Vec<String>>,
}

enum Begun {
    Open(Box<Run>),
    Over(Over),
}

impl Bridge {
    /// Starts a run of the tool `declaration` describes, with `configuration`: the payloads are a
    /// [`ToolDeclaration`] and a [`StartConfiguration`], the result a [`StartOutcome`].
    ///
    /// | Outcome | When | `run` | `status` | `line` |
    /// | --- | --- | --- | --- | --- |
    /// | `run.started` | the run bootstrapped and its head is written | the new handle | absent | the bootstrap line |
    /// | `run.discovered` | `--schema` or `--help`: the discovery lines are written and the run ended | absent | 0, or 4 when a sink failed | the bootstrap line |
    /// | a `startup.` code | the run could not start (spec §3.2): nothing on stdout, no receipt | absent | 3 | the `startup.failed` line, when stderr took it |
    /// | `run.abandoned` | the head could not be built or written: the run is taken back, `left` naming what remains | absent | 4 | the bootstrap line |
    /// | `port.clock_refused` | the clock read a time no line can hold, so no line could be written | absent | 4 | absent |
    /// | `bridge.payload_unreadable`, `bridge.payload_invalid`, `bridge.unknown_schema` | a payload is not one (pointers under the payload that is not) | absent | absent | absent |
    /// | `bridge.handles_exhausted` | every handle has been issued; nothing is started | absent | absent | absent |
    ///
    /// A declaration with two commands of one name is `bridge.payload_invalid` naming the second.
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
        let declaration: ToolDeclaration = match payload::read(declaration, &TOOL_DECLARATION) {
            Ok(declaration) => declaration,
            Err(refused) => return refused_start(refused),
        };
        let configuration: StartConfiguration =
            match payload::read(configuration, &START_CONFIGURATION) {
                Ok(configuration) => configuration,
                Err(refused) => return refused_start(refused),
            };
        let spec = match tool_spec(&declaration) {
            Ok(spec) => spec,
            Err(pointers) => {
                return refused_start(outcome::pointing(outcome::PAYLOAD_INVALID, pointers));
            }
        };
        if !self.can_issue() {
            return refused_start(outcome::code(outcome::HANDLES_EXHAUSTED));
        }
        match begin(host, &declaration, &configuration, &spec) {
            Begun::Open(run) => {
                let bootstrap = run.started().bootstrap.text().to_owned();
                let handle = self.issue(*run);
                let payload = StartOutcome {
                    outcome: outcome::code(outcome::RUN_STARTED),
                    run: handle.map(i64::from),
                    status: None,
                    line: None,
                    left: None,
                };
                payload::write(&payload, &[("line", &bootstrap)])
            }
            Begun::Over(over) => {
                let payload = StartOutcome {
                    outcome: over.outcome,
                    run: None,
                    status: Some(i64::from(over.status)),
                    line: None,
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
        status: None,
        line: None,
        left: None,
    };
    payload::write(&payload, &[])
}

/// The declaration as discovery describes it; the pointers of a command whose name repeats one
/// before it.
fn tool_spec(declaration: &ToolDeclaration) -> Result<ToolSpec, Vec<String>> {
    let mut commands: Vec<(String, CommandSpec)> = Vec::new();
    let mut repeated = Vec::new();
    for (i, command) in declaration.commands.iter().enumerate() {
        if commands.iter().any(|(name, _)| *name == command.name) {
            repeated.push(format!("/commands/{i}/name"));
            continue;
        }
        let spec = CommandSpec {
            intent: command.intent.clone(),
            effects: Effects {
                reads: command.effects.reads.clone(),
                writes: command.effects.writes.clone(),
                network: command.effects.network,
                idempotent: command.effects.idempotent,
            },
            secrets: command.secrets.clone(),
            emits: command.emits.iter().map(emitted).collect(),
            errors: command
                .errors
                .as_ref()
                .map(|errors| errors.iter().map(emitted).collect()),
        };
        commands.push((command.name.clone(), spec));
    }
    if repeated.is_empty() {
        Ok(ToolSpec { commands })
    } else {
        Err(repeated)
    }
}

fn emitted(declared: &DeclaredType) -> EmittedType {
    EmittedType {
        id: declared.id.clone(),
        version: declared.version.clone(),
        schema: declared.schema.clone().map(Value::Object),
    }
}

/// What the run is asked, before anything is written.
struct Asked {
    argv: Vec<String>,
    invocation: Option<Invocation>,
    declared: DeclaredSecrets,
    supplied: Option<Supplied>,
    resolved: Map<String, Value>,
    inv: Option<String>,
    early: Option<StartupFailure>,
}

/// Step 1: the flags, the command, the secrets and `inv`, and the first failure among them.
fn ask<E: Environment>(
    env: &E,
    declaration: &ToolDeclaration,
    configuration: &StartConfiguration,
    spec: &ToolSpec,
) -> Asked {
    let mut argv = vec![declaration.tool.clone()];
    argv.extend(configuration.argv.iter().cloned());
    let names: Vec<&str> = spec.commands.iter().map(|(n, _)| n.as_str()).collect();
    let declared = DeclaredSecrets::classify(
        spec.commands
            .iter()
            .flat_map(|(_, c)| c.secrets.iter().map(String::as_str)),
    );
    let mut early = None;
    let invocation = parse_invocation(&configuration.argv, &names)
        .map_err(|failure| early = Some(failure))
        .ok();
    let supplied = collect_secret_values(&argv, &declared, env)
        .map_err(|unreadable| {
            early.get_or_insert(StartupFailure::arguments_invalid(&unreadable.to_string()));
        })
        .ok();
    let resolved = invocation.as_ref().map_or_else(Map::new, resolved_of);
    if let Some(Invocation {
        discovery: Some(discovery),
        command,
        ..
    }) = &invocation
        && let Err(error) = discovery_records(spec, *discovery, command.as_deref(), &[])
    {
        early.get_or_insert(error.startup_failure());
    }
    let mut inv = configuration.inv.clone();
    if inv.is_none()
        && let (
            Some(Invocation {
                command: Some(command),
                ..
            }),
            Some(supplied),
        ) = (&invocation, &supplied)
    {
        let question = Question {
            tool: &declaration.tool,
            version: &declaration.version,
            command,
            resolved: &resolved,
        };
        match question.inv(supplied.values(), &[]) {
            Ok(derived) => inv = derived,
            Err(refusal) => {
                early.get_or_insert(StartupFailure::arguments_invalid(&refusal.to_string()));
            }
        }
    }
    Asked {
        argv,
        invocation,
        declared,
        supplied,
        resolved,
        inv,
        early,
    }
}

/// The head's `resolved`: what the writer's default interpretation says the run was asked.
fn resolved_of(invocation: &Invocation) -> Map<String, Value> {
    let mut resolved = Map::new();
    if let Some(discovery) = invocation.discovery {
        let name = match discovery {
            Discovery::Schema => "schema",
            Discovery::Help => "help",
        };
        resolved.insert("discovery".into(), Value::String(name.into()));
    }
    if let Some(command) = &invocation.command {
        resolved.insert("command".into(), Value::String(command.clone()));
    }
    if invocation.discovery.is_none() {
        let args = invocation.rest.iter().cloned().map(Value::String).collect();
        resolved.insert("args".into(), Value::Array(args));
    }
    resolved
}

/// Steps 2 to 5.
fn begin<F, E, C, R, S>(
    host: &mut Host<'_, F, E, C, R, S>,
    declaration: &ToolDeclaration,
    configuration: &StartConfiguration,
    spec: &ToolSpec,
) -> Begun
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    let asked = ask(host.env, declaration, configuration, spec);
    let config = StartConfig {
        tool: &declaration.tool,
        version: &declaration.version,
        session: configuration.session.as_deref(),
        inv: asked.inv.as_deref(),
        dry_run: asked.invocation.as_ref().is_some_and(|i| i.dry_run),
        secrets: asked.supplied.as_ref().map_or_else(
            || SecretSet::new(core::iter::empty::<&str>()),
            |s| s.values().clone(),
        ),
        early_failure: asked.early.clone(),
    };
    let reserved: Reserved = match reserve_run(
        host.fs,
        host.env,
        host.clock,
        host.randomness,
        host.streams,
        &config,
    ) {
        Ok(reserved) => reserved,
        Err(error) => return Begun::Over(not_started(error)),
    };
    let started = match reserved.bootstrap(host.fs, host.clock, host.streams, &config) {
        Ok(started) => started,
        Err(error) => return Begun::Over(not_started(error)),
    };
    // Reached only when every early check passed: `reserve_run` reports an early failure.
    let (Some(invocation), Some(supplied)) = (&asked.invocation, &asked.supplied) else {
        return Begun::Over(given_up(host.fs, Run::new(started)));
    };
    let mut run = Run::new(started);
    let bookkeeping = bookkeeping(&run.started().place);
    let command = invocation
        .command
        .as_ref()
        .and_then(|name| spec.commands.iter().find(|(n, _)| n == name));
    let effects = match (invocation.discovery, command) {
        (None, Some((_, command))) => head_effects(&command.effects, &bookkeeping),
        // A discovery run reads and writes nothing of the subject matter, and can run again.
        _ => head_effects(
            &Effects {
                reads: Vec::new(),
                writes: Vec::new(),
                network: false,
                idempotent: true,
            },
            &bookkeeping,
        ),
    };
    let input = HeadInput {
        tool: &declaration.tool,
        version: &declaration.version,
        inv: asked.inv.as_deref(),
        session: configuration.session.as_deref(),
        argv: &asked.argv,
        resolved: &asked.resolved,
        inputs: &[],
        effects,
        dry_run: invocation.dry_run,
    };
    let written = build_head(&input, &asked.declared, supplied)
        .and_then(|head| run.write_head(host.fs, host.clock, host.streams, &head, supplied));
    if written.is_err() {
        return Begun::Over(given_up(host.fs, run));
    }
    for (_, command) in &spec.commands {
        for declared in command.emits.iter().chain(command.errors.iter().flatten()) {
            if let Some(document) = &declared.schema {
                run.hold_schema(&declared.id, &declared.version, document.clone());
            }
        }
    }
    match invocation.discovery {
        Some(discovery) => Begun::Over(discover(
            host,
            run,
            spec,
            discovery,
            invocation.command.as_deref(),
            &bookkeeping,
        )),
        None => Begun::Open(Box::new(run)),
    }
}

/// A run that never reached its bootstrap line, or whose bootstrap line could not be written.
fn not_started(error: StartError) -> Over {
    match error {
        StartError::Failed(failed) => Over {
            outcome: outcome::code(failed.failure.code.as_str()),
            status: failed.status,
            line: failed.line.map(|line| line.text().to_owned()),
            left: failed.receipt_left.map(|path| vec![path]),
        },
        StartError::Refused { receipt_left, .. } => Over {
            outcome: outcome::code(outcome::CLOCK_REFUSED),
            status: crate::write::SINK_FAILED_STATUS,
            line: None,
            left: receipt_left.map(|path| vec![path]),
        },
    }
}

/// A run taken back after its bootstrap line: its head could not be built or written.
fn given_up<F: Filesystem>(fs: &mut F, run: Run) -> Over {
    let line = run.started().bootstrap.text().to_owned();
    Over {
        outcome: outcome::code(outcome::RUN_ABANDONED),
        status: crate::write::SINK_FAILED_STATUS,
        line: Some(line),
        left: Some(run.abort(fs)),
    }
}

/// Step 5 of a discovery run: its lines, then `end`. A line that cannot be built or written is the
/// writer's own failure, reported as `uncaught.exception`, and the run ends 2 (or 4).
fn discover<F, E, C, R, S>(
    host: &mut Host<'_, F, E, C, R, S>,
    mut run: Run,
    spec: &ToolSpec,
    discovery: Discovery,
    command: Option<&str>,
    bookkeeping: &[Bookkeeping],
) -> Over
where
    F: Filesystem,
    C: Clock,
    S: Streams,
{
    let line = run.started().bootstrap.text().to_owned();
    let mut status = 0;
    let written = discovery_records(spec, discovery, command, bookkeeping)
        .map_err(|error| error.startup_failure().problem)
        .and_then(|lines| {
            lines.iter().try_for_each(|line| {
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
                .map(|_| ())
                .map_err(|refusal| refusal.to_string())
            })
        });
    if let Err(problem) = written {
        let problem = format!("the tool's declaration could not be described: {problem}");
        if run
            .uncaught(host.fs, host.clock, host.streams, &problem)
            .is_ok()
        {
            status = crate::write::ERROR_STATUS;
        }
    }
    let (outcome, status) = match run.end(host.fs, host.clock, host.streams, status) {
        Ok(ended) => (outcome::code(outcome::RUN_DISCOVERED), ended.status),
        Err(refusal) => {
            run.release(host.fs);
            (
                outcome::refusal(&refusal, ""),
                crate::write::SINK_FAILED_STATUS,
            )
        }
    };
    Over {
        outcome,
        status,
        line: Some(line),
        left: None,
    }
}

/// What the run writes of its own (spec §4.3): it creates its receipt in the directory placement
/// chose and appends to it, and creates `.parley-vous/.gitignore` exactly when placement made it.
/// It deletes nothing: no retention is declared through the bridge.
fn bookkeeping(place: &Place) -> Vec<Bookkeeping> {
    let dir = format!("{}/", place.dir);
    let mut entries = vec![
        Bookkeeping {
            op: "create".to_owned(),
            scope: dir.clone(),
        },
        Bookkeeping {
            op: "append".to_owned(),
            scope: dir,
        },
    ];
    if let Some(ignore) = &place.ignore_created {
        entries.push(Bookkeeping {
            op: "create".to_owned(),
            scope: ignore.clone(),
        });
    }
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

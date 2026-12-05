//! This module owns what a run is asked before anything is written (step 1 of `start`): the tool as
//! discovery describes it, the writer's flags and the command, the declared secrets and their
//! values, `resolved` and `inv`, and the first failure among them, which [`reserve_run`] reports
//! as the startup failure it is, after its own checks.
//!
//! [`reserve_run`]: crate::write::reserve_run

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::generated::{DeclaredType, StartConfiguration, ToolDeclaration};
use crate::port::Environment;
use crate::write::{
    CommandSpec, DeclaredSecrets, Discovery, Effects, EmittedType, Invocation, Question, SecretSet,
    StartConfig, StartupFailure, Supplied, ToolSpec, collect_secret_values, discovery_records,
    parse_invocation,
};

/// The declaration as discovery describes it; the pointers of each command whose name repeats one
/// before it.
pub(super) fn tool_spec(declaration: &ToolDeclaration) -> Result<ToolSpec, Vec<String>> {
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
pub(super) struct Asked {
    /// The program's name and version, and the session.
    pub(super) tool: String,
    pub(super) version: String,
    pub(super) session: Option<String>,
    /// The tool's name, then the arguments: the head's `argv`.
    pub(super) argv: Vec<String>,
    /// The writer's flags and the command; `None` when no command could be chosen.
    pub(super) invocation: Option<Invocation>,
    pub(super) declared: DeclaredSecrets,
    /// The declared secrets' values; `None` when a declared variable could not be read.
    pub(super) supplied: Option<Supplied>,
    pub(super) resolved: Map<String, Value>,
    pub(super) inv: Option<String>,
    /// The first failure found before any receipt exists.
    pub(super) early: Option<StartupFailure>,
}

impl Asked {
    /// Step 1 of `start`.
    pub(super) fn new<E: Environment>(
        env: &E,
        declaration: &ToolDeclaration,
        configuration: &StartConfiguration,
        spec: &ToolSpec,
    ) -> Self {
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
        let mut asked = Self {
            tool: declaration.tool.clone(),
            version: declaration.version.clone(),
            session: configuration.session.clone(),
            resolved: invocation.as_ref().map_or_else(Map::new, resolved_of),
            argv,
            invocation,
            declared,
            supplied,
            inv: configuration.inv.clone(),
            early,
        };
        asked.check_discovery(spec);
        asked.derive_inv();
        asked
    }

    /// A discovery run's lines, built once before any receipt exists, so a declaration they cannot
    /// describe is `startup.declaration_invalid` and no run.
    fn check_discovery(&mut self, spec: &ToolSpec) {
        let Some(Invocation {
            discovery: Some(discovery),
            command,
            ..
        }) = &self.invocation
        else {
            return;
        };
        if let Err(error) = discovery_records(spec, *discovery, command.as_deref(), &[]) {
            self.early.get_or_insert(error.startup_failure());
        }
    }

    /// `inv`, derived from the question (spec §2.2) when the configuration names none and a
    /// command is chosen; no input is declared, so it is known before the bootstrap line.
    fn derive_inv(&mut self) {
        let (
            None,
            Some(Invocation {
                command: Some(command),
                ..
            }),
            Some(supplied),
        ) = (&self.inv, &self.invocation, &self.supplied)
        else {
            return;
        };
        let question = Question {
            tool: &self.tool,
            version: &self.version,
            command,
            resolved: &self.resolved,
        };
        match question.inv(supplied.values(), &[]) {
            Ok(derived) => self.inv = derived,
            Err(refusal) => {
                let failure = StartupFailure::arguments_invalid(&refusal.to_string());
                self.early.get_or_insert(failure);
            }
        }
    }

    /// What `reserve_run` and the bootstrap line are given.
    pub(super) fn config(&self) -> StartConfig<'_> {
        StartConfig {
            tool: &self.tool,
            version: &self.version,
            session: self.session.as_deref(),
            inv: self.inv.as_deref(),
            dry_run: self.invocation.as_ref().is_some_and(|i| i.dry_run),
            secrets: self.supplied.as_ref().map_or_else(
                || SecretSet::new(core::iter::empty::<&str>()),
                |s| s.values().clone(),
            ),
            early_failure: self.early.clone(),
        }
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

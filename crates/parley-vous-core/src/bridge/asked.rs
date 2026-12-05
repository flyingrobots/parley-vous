//! This module owns what a run is asked before anything is written (step 1 of `start`): the tool as
//! discovery describes it, the writer's flags and the command, the declared secrets and their
//! values, `resolved` and `inv`, and the first failure among them, which [`reserve_run`] reports
//! as the startup failure it is, after its own checks.
//!
//! [`reserve_run`]: crate::write::reserve_run

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::generated::{DeclaredType, StartConfiguration, ToolDeclaration};
use core::cell::RefCell;

use crate::port::{EnvError, Environment};
use crate::schema::values_equal;
use crate::write::{
    CommandSpec, DeclaredSecrets, Discovery, DiscoveryError, Effects, EmittedType, Invocation,
    Question, SecretSet, StartConfig, StartupFailure, Supplied, ToolSpec, collect_secret_values,
    discovery_records, parse_invocation,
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
    /// Every value known even then: from `argv` and every variable that could be read. A run that
    /// cannot start still never prints one.
    known: SecretSet,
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
        let (known, unreadable) = known_secrets(&argv, spec, env);
        let supplied = match unreadable {
            None => Some(known.clone()),
            Some(failure) => {
                early.get_or_insert(failure);
                None
            }
        };
        let mut asked = Self {
            tool: declaration.tool.clone(),
            version: declaration.version.clone(),
            session: configuration.session.clone(),
            resolved: invocation.as_ref().map_or_else(Map::new, resolved_of),
            argv,
            invocation,
            declared,
            supplied,
            known: known.values().clone(),
            inv: configuration.inv.clone(),
            early,
        };
        asked.check_documents(spec);
        asked.check_discovery(spec);
        asked.derive_inv();
        asked
    }

    /// Two different documents declared for one tool-owned pair (spec §4.5: exact pairs) are
    /// refused as discovery refuses them, `startup.declaration_invalid`, before any receipt
    /// exists: the run could hold only one of them. The repository's `parley-vous.*` pairs are the
    /// core's, and a tool's document for one is never held.
    fn check_documents(&mut self, spec: &ToolSpec) {
        let mut seen: Vec<(&str, &str, &Value)> = Vec::new();
        for (_, command) in &spec.commands {
            for declared in command.emits.iter().chain(command.errors.iter().flatten()) {
                let Some(document) = &declared.schema else {
                    continue;
                };
                if declared.id.starts_with(REPOSITORY_PREFIX) {
                    continue;
                }
                let known = seen
                    .iter()
                    .find(|(id, version, _)| *id == declared.id && *version == declared.version);
                match known {
                    None => seen.push((&declared.id, &declared.version, document)),
                    Some((_, _, first)) if !values_equal(first, document) => {
                        let conflict = DiscoveryError::ConflictingDocuments {
                            id: declared.id.clone(),
                            version: declared.version.clone(),
                        };
                        self.early.get_or_insert(conflict.startup_failure());
                        return;
                    }
                    Some(_) => {}
                }
            }
        }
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
            secrets: self.known.clone(),
            early_failure: self.early.clone(),
        }
    }
}

/// The prefix of the repository's own pairs, whose documents are the core's.
pub(super) const REPOSITORY_PREFIX: &str = "parley-vous.";

/// The values of every command's declared secrets that can be read, and the failure of the first
/// that cannot. A variable that is not text cannot be known, so the run cannot start; but every
/// value that is known (from `argv`, and from each variable that can be read) stays a secret of
/// the startup line that says so (spec §5.3), so each unreadable variable is set aside and the
/// rest collected again, from the answers already given: each variable is read once.
fn known_secrets<E: Environment>(
    argv: &[String],
    spec: &ToolSpec,
    env: &E,
) -> (Supplied, Option<StartupFailure>) {
    // Every lookup goes through one reading of each variable: a retry after a failure never asks
    // the host again, so a value it gave once is kept even if it would answer otherwise now.
    let env = &ReadOnce {
        env,
        seen: RefCell::new(BTreeMap::new()),
    };
    let mut names: Vec<&str> = spec
        .commands
        .iter()
        .flat_map(|(_, c)| c.secrets.iter().map(String::as_str))
        .collect();
    let mut first = None;
    // Each failure sets one declared name aside, so this ends within one pass per name.
    for _ in 0..=names.len() {
        match collect_secret_values(argv, &DeclaredSecrets::classify(names.iter().copied()), env) {
            Ok(known) => return (known, first),
            Err(unreadable) => {
                names.retain(|name| *name != unreadable.name());
                first.get_or_insert(StartupFailure::arguments_invalid(&unreadable.to_string()));
            }
        }
    }
    // Not reached: a failure always names a declared variable. Fail closed: nothing is known,
    // and the run does not start.
    (Supplied::default(), first)
}

/// The environment, each variable looked up at most once: the first answer, a value, absence or
/// an error, is the answer from then on.
struct ReadOnce<'e, E> {
    env: &'e E,
    seen: RefCell<BTreeMap<String, Result<Option<String>, EnvError>>>,
}

impl<E: Environment> Environment for ReadOnce<'_, E> {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        if let Some(answer) = self.seen.borrow().get(name) {
            return answer.clone();
        }
        let answer = self.env.var(name);
        self.seen
            .borrow_mut()
            .insert(name.to_owned(), answer.clone());
        answer
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        self.env.current_dir()
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        self.env.home_dir()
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

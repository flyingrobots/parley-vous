//! This module owns what a run is asked before anything is written (step 1 of `start`): the tool as
//! discovery describes it, the writer's flags and the command, the declared secrets and their
//! values, `resolved` and `inv`, and the first failure among them, which [`reserve_run`] reports
//! as the startup failure it is, after its own checks.
//!
//! [`reserve_run`]: crate::write::reserve_run

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::generated::{DeclaredType, StartConfiguration, ToolDeclaration};
use crate::location::resolve_cwd;
use crate::port::Environment;
use crate::schema::values_equal;
use crate::write::{
    CommandSpec, DeclaredInput, DeclaredSecrets, Discovery, DiscoveryError, Effects, EmittedType,
    Inputs, Invocation, Question, SecretSet, StartConfig, StartupFailure, Supplied, ToolSpec,
    collect_secret_values, discovery_preflight,
};

fn interactive_failure(kind: super::generated::InteractiveStartupFailure) -> StartupFailure {
    use super::generated::InteractiveStartupFailure;
    use crate::write::StartupCode;
    let (code, problem, remedy) = match kind {
        InteractiveStartupFailure::CaptureDirectory => (
            StartupCode::InteractiveSink,
            "private interactive captures could not be opened",
            "choose a writable log directory with trusted parent directories",
        ),
        InteractiveStartupFailure::Terminal => (
            StartupCode::InteractiveTerminal,
            "a controlling terminal could not be opened",
            "start the application from a terminal session",
        ),
        InteractiveStartupFailure::Notification => (
            StartupCode::InteractiveCaptureCallback,
            "the interactive capture path callback failed",
            "fix the application's capture path callback",
        ),
    };
    StartupFailure {
        code,
        problem: problem.into(),
        remedy: remedy.into(),
    }
}

/// The declaration as discovery describes it; the pointers of each command whose name repeats one
/// before it.
pub(super) fn tool_spec(declaration: &ToolDeclaration) -> Result<ToolSpec, Vec<String>> {
    let mut commands: Vec<(String, CommandSpec)> = Vec::new();
    let mut invalid = Vec::new();
    for (i, command) in declaration.commands.iter().enumerate() {
        if commands.iter().any(|(name, _)| *name == command.name) {
            invalid.push(format!("/commands/{i}/name"));
            continue;
        }
        for (field, types) in [
            ("emits", command.emits.as_slice()),
            ("errors", command.errors.as_deref().unwrap_or_default()),
        ] {
            for (j, declared) in types.iter().enumerate() {
                if declared.schema_unreadable == Some(true) && declared.schema.is_some() {
                    invalid.push(format!("/commands/{i}/{field}/{j}/schemaUnreadable"));
                }
            }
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
    if invalid.is_empty() {
        Ok(ToolSpec { commands })
    } else {
        Err(invalid)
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
    pub(super) source_member_order: bool,
    /// The program's name and version, and the session.
    pub(super) tool: String,
    pub(super) version: String,
    pub(super) session: Option<String>,
    pub(super) hostname: Option<String>,
    pub(super) pid: Option<i64>,
    pub(super) instance: Option<String>,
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
    pub(super) inputs: Option<Inputs>,
    /// The first failure found before any receipt exists.
    pub(super) early: Option<StartupFailure>,
    /// A discovery must end with a diagnostic when the host could not serialize a selected schema.
    pub(super) unreadable_discovery: bool,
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
        let declared = DeclaredSecrets::classify(
            spec.commands
                .iter()
                .flat_map(|(_, c)| c.secrets.iter().map(String::as_str)),
        );
        let mut early = configuration.interactive_failure.map(interactive_failure);
        let invocation = super::invocation::parse(&configuration.argv, spec)
            .map_err(|failure| {
                early.get_or_insert(failure);
            })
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
            source_member_order: configuration.source_member_order.unwrap_or(false),
            tool: declaration.tool.clone(),
            version: declaration.version.clone(),
            session: configuration.session.clone(),
            hostname: configuration.hostname.clone(),
            pid: configuration
                .pid
                .filter(|&p| (0..=crate::read::MAX_INTEGER).contains(&p)),
            instance: configuration.instance.clone(),
            resolved: invocation.as_ref().map_or_else(Map::new, |invocation| {
                if invocation.discovery.is_some() {
                    resolved_of(invocation)
                } else {
                    configuration
                        .resolved
                        .clone()
                        .unwrap_or_else(|| resolved_of(invocation))
                }
            }),
            inputs: None,
            argv,
            invocation,
            declared,
            supplied,
            known: known.values().clone(),
            inv: configuration.inv.clone(),
            early,
            unreadable_discovery: false,
        };
        asked.check_documents(spec);
        asked.check_discovery(spec, declaration);
        if let Some(problem) = &configuration.argument_failure
            && asked
                .invocation
                .as_ref()
                .is_some_and(|i| i.discovery.is_none())
        {
            asked
                .early
                .get_or_insert_with(|| StartupFailure::arguments_invalid(problem));
        }
        asked.configure_inputs(env, configuration);
        asked.derive_inv();
        asked
    }

    /// Only declared logical sources of the selected command may have resolved. Preserve
    /// declaration order independently of any asynchronous completion order in the package.
    pub(super) fn present_sources(
        &mut self,
        config: &StartConfiguration,
        spec: &ToolSpec,
    ) -> Vec<String> {
        let Some(names) = &config.present_sources else {
            return Vec::new();
        };
        let selected = self.invocation.as_ref().and_then(|i| i.command.as_ref());
        let declared = super::invocation::selected_secrets(selected, spec);
        let allowed: BTreeSet<_> = declared.sources().iter().collect();
        let invalid: Vec<_> = names
            .iter()
            .enumerate()
            .filter(|(_, name)| !allowed.contains(name))
            .map(|(i, _)| format!("/presentSources/{i}"))
            .collect();
        if invalid.is_empty()
            && let Some(supplied) = self.supplied.as_mut()
        {
            let present: BTreeSet<_> = names.iter().collect();
            supplied.set_present_sources(
                declared
                    .sources()
                    .iter()
                    .filter(|name| present.contains(name))
                    .cloned()
                    .collect(),
            );
        }
        invalid
    }

    fn configure_inputs(&mut self, env: &impl Environment, configuration: &StartConfiguration) {
        if self
            .invocation
            .as_ref()
            .is_none_or(|i| i.discovery.is_some())
        {
            return;
        }
        // Like the public adapter, reject an unwritable resolution before the first line,
        // even when a caller supplied an inv or declared inputs that defer its computation.
        if let Some(resolved) = &configuration.resolved
            && crate::write::render_value(&Value::Object(resolved.clone())).is_err()
        {
            self.early.get_or_insert_with(|| {
                StartupFailure::arguments_invalid(
                    "the resolved arguments cannot be written exactly",
                )
            });
        }
        let Some(declarations) = configuration
            .inputs
            .as_ref()
            .filter(|inputs| !inputs.is_empty())
        else {
            return;
        };
        // PE-2d: content still has to be acquired. The input-free inv hint cannot establish
        // the identity of this new question; the settled descriptors decide it.
        self.inv = None;
        let Ok(cwd) = resolve_cwd(env, None) else {
            // Placement reports its own working-directory failure using this cached answer.
            return;
        };
        let declared = declarations
            .iter()
            .map(|d| DeclaredInput {
                path: d.path.clone(),
                role: d.role.clone(),
                exclude: d.exclude.clone().unwrap_or_default(),
                digest_at_end: d.digest_at_end.unwrap_or(false),
            })
            .collect();
        match Inputs::new(&cwd, declared, self.known.clone()) {
            Ok(inputs) => self.inputs = Some(inputs),
            Err(error) => {
                self.early
                    .get_or_insert_with(|| StartupFailure::arguments_invalid(&error.to_string()));
            }
        }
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
    fn check_discovery(&mut self, spec: &ToolSpec, declaration: &ToolDeclaration) {
        let Some(invocation) = &self.invocation else {
            return;
        };
        let selected = |name: &str| {
            invocation.discovery != Some(Discovery::Help)
                || invocation
                    .command
                    .as_deref()
                    .is_none_or(|command| command == name)
        };
        let unreadable = declaration
            .commands
            .iter()
            .filter(|c| selected(&c.name))
            .flat_map(|c| c.emits.iter().chain(c.errors.iter().flatten()))
            .filter(|d| d.schema_unreadable == Some(true) && !d.id.starts_with(REPOSITORY_PREFIX))
            .map(|d| (d.id.as_str(), d.version.as_str()))
            .collect::<Vec<_>>();
        let Some(discovery) = invocation.discovery else {
            if !unreadable.is_empty() {
                self.early.get_or_insert_with(|| StartupFailure {
                    code: crate::write::StartupCode::DeclarationInvalid,
                    problem: String::from(
                        "a tool-owned schema document could not be serialized as JSON",
                    ),
                    remedy: String::from("supply a JSON document for each declared schema"),
                });
            }
            return;
        };
        self.unreadable_discovery = !unreadable.is_empty();
        if let Err(error) = discovery_preflight(
            spec,
            discovery,
            invocation.command.as_deref(),
            &[],
            &unreadable,
        ) {
            self.early.get_or_insert(error.startup_failure());
        }
    }

    /// `inv`, derived from the question (spec §2.2) when the configuration names none and a
    /// command is chosen. With declared inputs it is derived later, at settlement.
    fn derive_inv(&mut self) {
        if self.inputs.is_some() {
            return;
        }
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

    /// Producer metadata for this run's §1.3 envelope.
    pub(super) fn producer(&self) -> crate::messages::Producer {
        crate::messages::Producer {
            tool: self.tool.clone(),
            v: self.version.clone(),
            hostname: String::from(
                self.hostname
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("unknown"),
            ),
            pid: self.pid,
            instance: self.instance.clone(),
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
    // `env` is the start's read-once environment: a retry after a failure never asks the host
    // again, so a value it gave once is kept even if it would answer otherwise now.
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

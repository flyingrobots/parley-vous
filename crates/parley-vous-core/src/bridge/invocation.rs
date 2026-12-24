//! Select the host callbacks and handler arguments before the host starts resolving them.

use alloc::string::String;
use alloc::vec::Vec;

use super::asked::tool_spec;
use super::generated::{
    InvocationDiscovery, InvocationPlan, InvocationSelection, Outcome, StartConfiguration,
    ToolDeclaration,
};
use super::outcome;
use super::payload::{self, START_CONFIGURATION, TOOL_DECLARATION};
use super::session::Bridge;
use crate::write::{
    DeclaredSecrets, Discovery, Invocation, StartupFailure, ToolSpec, human_requested,
    parse_invocation,
};

pub(super) fn parse(argv: &[String], spec: &ToolSpec) -> Result<Invocation, StartupFailure> {
    let names: Vec<&str> = spec
        .commands
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    parse_invocation(argv, &names)
}

pub(super) fn selected_secrets(command: Option<&String>, spec: &ToolSpec) -> DeclaredSecrets {
    DeclaredSecrets::classify(
        spec.commands
            .iter()
            .filter(|(name, _)| Some(name) == command)
            .flat_map(|(_, command)| command.secrets.iter().map(String::as_str)),
    )
}

impl Bridge {
    /// Plan a tool invocation without reading a port, allocating a handle or writing a receipt.
    /// A host can safely await its argument and credential resolvers between this call and start.
    pub fn plan_invocation(declaration: &[u8], configuration: &[u8]) -> Vec<u8> {
        let plan = select(declaration, configuration).unwrap_or_else(|outcome| InvocationPlan {
            outcome,
            selection: None,
            human_on_failure: None,
        });
        payload::write(&plan, &[])
    }
}

#[allow(
    clippy::result_large_err,
    reason = "payload refusals are returned directly as the bridge outcome"
)]
fn select(declaration: &[u8], configuration: &[u8]) -> Result<InvocationPlan, Outcome> {
    let declaration: ToolDeclaration = payload::read(declaration, &TOOL_DECLARATION)?;
    let configuration: StartConfiguration = payload::read(configuration, &START_CONFIGURATION)?;
    let spec =
        tool_spec(&declaration).map_err(|p| outcome::pointing(outcome::PAYLOAD_INVALID, p))?;
    let invocation = match parse(&configuration.argv, &spec) {
        Ok(invocation) => invocation,
        Err(failure) => {
            return Ok(InvocationPlan {
                outcome: outcome::code(failure.code.as_str()),
                selection: None,
                human_on_failure: Some(human_requested(&configuration.argv)),
            });
        }
    };
    let sources = selected_secrets(invocation.command.as_ref(), &spec)
        .sources()
        .to_vec();
    let selection = InvocationSelection {
        command: invocation.command,
        args: invocation.rest,
        sources,
        human: invocation.human,
        dry_run: invocation.dry_run,
        discovery: invocation.discovery.map(|discovery| match discovery {
            Discovery::Help => InvocationDiscovery::Help,
            Discovery::Schema => InvocationDiscovery::Schema,
        }),
    };
    Ok(InvocationPlan {
        outcome: outcome::code("invocation.planned"),
        selection: Some(selection),
        human_on_failure: None,
    })
}

//! Discovery and command selection (spec §4.1 to §4.3).
//!
//! [`parse_invocation`] sets the writer's own flags aside, ends them at the first `--`, and chooses
//! the command by position. [`discovery_records`] builds the `command` and `schema` lines a
//! discovery run writes between its bootstrap line and its `end` (§4.1, §4.2). The run itself, its
//! bootstrap line, receipt and `end`, is the caller's: this module holds no port.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

use crate::write::place::StartupFailure;
use crate::write::record::Record;
use crate::write::refusal::Refusal;

/// Which discovery an invocation asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discovery {
    /// `--schema`: every command and every message schema.
    Schema,
    /// `--help` or `-h`: one command, or all of them when none is named.
    Help,
}

/// What the writer's own flags and the command said, once the writer's flags are set aside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// `--human` or `--humanize` was given before the first `--`.
    pub human: bool,
    /// `--dry-run` was given before the first `--`.
    pub dry_run: bool,
    /// `--schema`, else `--help` or `-h`, before the first `--`.
    pub discovery: Option<Discovery>,
    /// The command: the first argument left, when it names one; the only command, when the tool
    /// has one; otherwise none.
    pub command: Option<String>,
    /// The arguments the tool sees, in order.
    pub rest: Vec<String>,
}

/// A command and the types it emits.
#[derive(Debug, Clone, PartialEq)]
pub struct EmittedType {
    /// The schema's id.
    pub id: String,
    /// The schema's version.
    pub version: String,
    /// The JSON Schema document, for a type of the tool's own; none for a repository message.
    pub schema: Option<Value>,
}

/// What a command declares it may do (spec §4.3), apart from its bookkeeping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effects {
    /// What it reads.
    pub reads: Vec<String>,
    /// The subject-matter writes.
    pub writes: Vec<String>,
    /// Whether it uses the network.
    pub network: bool,
    /// Whether running it twice changes nothing more.
    pub idempotent: bool,
}

/// One command a tool has.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandSpec {
    /// A one-line intent.
    pub intent: String,
    /// The declared effects.
    pub effects: Effects,
    /// The secrets it declares (§5.3).
    pub secrets: Vec<String>,
    /// The result types it can emit.
    pub emits: Vec<EmittedType>,
    /// The error types it can produce; `None` is the writer's own two.
    pub errors: Option<Vec<EmittedType>>,
}

/// A bookkeeping write the run may perform (spec §4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookkeeping {
    /// `create`, `append` or `delete`.
    pub op: String,
    /// Where.
    pub scope: String,
}

/// A tool, as discovery describes it: its commands, in the order it declared them.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolSpec {
    /// The commands by name.
    pub commands: Vec<(String, CommandSpec)>,
}

/// A line of a discovery run: the record, and the members of it written as built.
#[derive(Debug, Clone)]
pub struct DiscoveryLine {
    /// What to write.
    pub record: Record,
    /// The top-level members to leave unscrubbed (the `schema` line's document).
    pub verbatim: &'static [&'static str],
}

/// Sets the writer's flags aside and chooses the command (a stub).
///
/// # Errors
///
/// A [`StartupFailure`] when no command is named.
pub fn parse_invocation(
    _args: &[String],
    _commands: &[&str],
) -> Result<Invocation, StartupFailure> {
    Ok(Invocation {
        human: false,
        dry_run: false,
        discovery: None,
        command: None,
        rest: Vec::new(),
    })
}

/// The lines of a discovery run, in order (a stub).
///
/// # Errors
///
/// A [`Refusal`] when a line cannot be built.
pub fn discovery_records(
    _tool: &ToolSpec,
    _discovery: Discovery,
    _command: Option<&str>,
    _bookkeeping: &[Bookkeeping],
) -> Result<Vec<DiscoveryLine>, Refusal> {
    Ok(Vec::new())
}

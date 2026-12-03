//! This module owns the secrets a run was handed (spec §5.3): which names a program declares, which
//! values the run holds because of them, and how `argv` is redacted.
//!
//! A program declares its secrets by name in the `secrets` list of every command: an argument by
//! its flag (`--token`), a variable by its name (`TOKEN`), a credential source by a logical name
//! (`netrc`). **A secret is declared when any command declares it, whichever command runs**: a
//! value passed to the wrong command is still a secret, so [`DeclaredSecrets`] is made from every
//! command's names, and the values are collected from them all. What is resolved is narrower: only
//! the running command's credential sources are resolved, and the adapter says which were present
//! ([`Supplied::with_credentials`]).

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use core::fmt;

use crate::port::Environment;
use crate::write::secrets::{REDACTED, SecretSet};

/// The names a program declares as secrets, told apart by their spelling: a name that starts with
/// `-` is a flag, an upper-case identifier (`[A-Z_][A-Z0-9_]*`) is an environment variable, and
/// anything else is a logical credential source. The spelling only sorts the names for the head:
/// [`collect_secret_values`] reads every name that is not a flag as a variable too, so a variable
/// spelt in lower case is still collected.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclaredSecrets {
    flags: Vec<String>,
    env: Vec<String>,
    sources: Vec<String>,
}

impl DeclaredSecrets {
    /// Sorts `names` (each once, in the order first met) into flags, variables and sources.
    pub fn classify<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        let mut out = Self::default();
        for name in names {
            let list = if name.starts_with('-') {
                &mut out.flags
            } else if is_variable_name(name) {
                &mut out.env
            } else {
                &mut out.sources
            };
            if !list.iter().any(|known| known == name) {
                list.push(String::from(name));
            }
        }
        out
    }

    /// The declared flags.
    pub fn flags(&self) -> &[String] {
        &self.flags
    }

    /// The declared environment variables.
    pub fn env(&self) -> &[String] {
        &self.env
    }

    /// The declared credential sources.
    pub fn sources(&self) -> &[String] {
        &self.sources
    }
}

fn is_variable_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_uppercase() || c == '_')
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// What a run holds because of what it declared: the values to replace, and which declared
/// variables were present.
///
/// Its `Debug` output names the variables that were present and counts the values; it never
/// prints a value.
#[derive(Clone, Default)]
pub struct Supplied {
    raw: Vec<String>,
    values: SecretSet,
    present_env: Vec<String>,
    present_sources: Vec<String>,
}

impl fmt::Debug for Supplied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Supplied")
            .field("values", &self.values)
            .field("present_env", &self.present_env)
            .field("present_sources", &self.present_sources)
            .finish_non_exhaustive()
    }
}

impl Supplied {
    /// The secret values: the flags' values from `argv` (the next argument, or the text after `=`)
    /// and the variables' values, in every spelling [`SecretSet`] holds. An empty value is supplied
    /// and replaces nothing.
    pub fn values(&self) -> &SecretSet {
        &self.values
    }

    /// The names of the declared variables that are set, whether or not their values are empty and
    /// whether or not the receipt carries them: the head lists them in `redacted.env`.
    pub fn present_env(&self) -> &[String] {
        &self.present_env
    }

    /// The names of the declared credential sources that supplied a credential (see
    /// [`Supplied::with_credentials`]): the head lists them in `redacted.sources`.
    pub fn present_sources(&self) -> &[String] {
        &self.present_sources
    }

    /// These supplied values and the credentials the running command resolved from its declared
    /// sources, each as `(source name, credential value)`: a credential's value is a secret
    /// wherever the receipt would carry it (§5.3), so it joins the set the head and every later
    /// line are scrubbed with, and the source's name is what the head lists in `redacted.sources`
    /// whether or not the value reaches the receipt. A source that supplied an empty credential is
    /// listed and replaces nothing. The adapter calls this once the command's sources are
    /// resolved and before it builds the head and the line writer.
    #[must_use]
    pub fn with_credentials<'a>(
        mut self,
        credentials: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Self {
        for (source, value) in credentials {
            if !self.present_sources.iter().any(|known| known == source) {
                self.present_sources.push(String::from(source));
            }
            self.raw.push(String::from(value));
        }
        self.values = SecretSet::new(self.raw.iter().map(String::as_str));
        self
    }
}

/// A declared variable the run could not read as text. It names the variable and nothing else: not
/// its value, and not the host's description of the failure, which may carry the value. An adapter
/// ends the run at startup (`startup.arguments_invalid`) with this text as the problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableVariable {
    name: String,
}

impl UnreadableVariable {
    /// The variable's name, which the program declared.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for UnreadableVariable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the declared secret variable {} cannot be read as text",
            self.name
        )
    }
}

impl core::error::Error for UnreadableVariable {}

/// Collects the values of the declared secrets from `argv` and the environment.
///
/// Every declared name that is not a flag is looked up as a variable, whatever its spelling: a
/// variable is declared by its name (§5.3) and no spelling may leave one out of the set. A name
/// that is only a credential source finds no variable and costs nothing.
///
/// # Errors
///
/// An [`UnreadableVariable`] when a declared variable cannot be read as text (it is set to bytes
/// that are not UTF-8): the run cannot know a value it cannot read, so it cannot promise to
/// replace it, and an adapter ends the run at startup (`startup.arguments_invalid`). The error
/// carries the variable's name only.
pub fn collect_secret_values<E: Environment>(
    argv: &[String],
    names: &DeclaredSecrets,
    env: &E,
) -> Result<Supplied, UnreadableVariable> {
    let mut values: Vec<String> = Vec::new();
    for (i, arg) in argv.iter().enumerate() {
        for flag in &names.flags {
            if arg == flag {
                if let Some(next) = argv.get(i + 1) {
                    values.push(next.clone());
                }
            } else if let Some(rest) = arg
                .strip_prefix(flag.as_str())
                .and_then(|r| r.strip_prefix('='))
            {
                values.push(String::from(rest));
            }
        }
    }
    let mut present_env = Vec::new();
    for name in names.env.iter().chain(&names.sources) {
        let found = env
            .var(name)
            .map_err(|_| UnreadableVariable { name: name.clone() })?;
        if let Some(value) = found {
            present_env.push(name.clone());
            values.push(value);
        }
    }
    Ok(Supplied {
        values: SecretSet::new(values.iter().map(String::as_str)),
        raw: values,
        present_env,
        present_sources: Vec::new(),
    })
}

/// `argv` after §5.3, and the indexes redacted. The element after a declared flag becomes
/// `[redacted]` even when it is empty (it was supplied), `--name=value` keeps its flag
/// (`--name=[redacted]`), and a secret inside any other element is replaced within it.
pub fn redact_argv(
    argv: &[String],
    secrets: &SecretSet,
    flags: &[String],
) -> (Vec<String>, Vec<usize>) {
    // A declared flag's own element, where it is a flag, is the program's public name and is left
    // as it is. An element that equals a flag but is positional (after `--`, or a flag's value) is
    // an ordinary element: a secret in it is replaced.
    let mut in_flag_position = alloc::vec![false; argv.len()];
    let mut after_double_dash = false;
    let mut previous_was_flag = false;
    for (i, arg) in argv.iter().enumerate() {
        if arg == "--" {
            after_double_dash = true;
        }
        let is_flag = !after_double_dash && !previous_was_flag && flags.iter().any(|f| f == arg);
        if let Some(slot) = in_flag_position.get_mut(i) {
            *slot = is_flag;
        }
        previous_was_flag = is_flag;
    }
    let mut out: Vec<String> = argv
        .iter()
        .zip(&in_flag_position)
        .map(|(arg, keep)| {
            if *keep {
                arg.clone()
            } else {
                secrets.replace(arg).unwrap_or_else(|| arg.clone())
            }
        })
        .collect();
    let mut changed: BTreeSet<usize> = BTreeSet::new();
    for (i, (was, now)) in argv.iter().zip(&out).enumerate() {
        if was != now {
            changed.insert(i);
        }
    }
    for (i, arg) in argv.iter().enumerate() {
        for flag in flags {
            if arg == flag {
                if let Some(slot) = out.get_mut(i + 1) {
                    *slot = String::from(REDACTED);
                    changed.insert(i + 1);
                }
            } else if arg
                .strip_prefix(flag.as_str())
                .is_some_and(|r| r.starts_with('='))
                && let Some(slot) = out.get_mut(i)
            {
                *slot = alloc::format!("{flag}={REDACTED}");
                changed.insert(i);
            }
        }
    }
    (out, changed.into_iter().collect())
}

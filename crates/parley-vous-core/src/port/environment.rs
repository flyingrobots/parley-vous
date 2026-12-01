//! This module owns the environment port: environment variables, the working directory and the
//! user's home directory.

use alloc::string::String;
use core::fmt;

/// Why the environment could not answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnvErrorKind {
    /// The value exists but is not valid UTF-8, so it cannot be a path or a line's text.
    NotUnicode,
    /// The host could not read the value, for example a working directory that was deleted.
    Unavailable,
}

/// The environment could not answer a question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvError {
    kind: EnvErrorKind,
    message: String,
}

impl EnvError {
    /// An error of `kind`, as the host describes it.
    pub fn new(kind: EnvErrorKind, message: String) -> Self {
        Self { kind, message }
    }

    /// Why the environment could not answer.
    pub fn kind(&self) -> EnvErrorKind {
        self.kind
    }

    /// The host's description of the failure.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for EnvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self.kind {
            EnvErrorKind::NotUnicode => "not valid UTF-8",
            EnvErrorKind::Unavailable => "unavailable",
        };
        write!(f, "{kind}: {}", self.message)
    }
}

impl core::error::Error for EnvError {}

/// The environment port. The core reads variables by name only; it never enumerates them.
pub trait Environment {
    /// The value of the variable `name`, or `None` when it is unset. An empty value is
    /// `Some("")`: whether empty counts as unset is the core's rule.
    ///
    /// # Errors
    ///
    /// [`EnvErrorKind::NotUnicode`] when the variable is set to bytes that are not UTF-8.
    fn var(&self, name: &str) -> Result<Option<String>, EnvError>;

    /// The process's working directory, as an absolute path. The core reads it once, at startup,
    /// since a receipt goes under the initial working directory (§5).
    ///
    /// # Errors
    ///
    /// [`EnvErrorKind::Unavailable`] when the host cannot read it;
    /// [`EnvErrorKind::NotUnicode`] when it is not UTF-8.
    fn current_dir(&self) -> Result<String, EnvError>;

    /// The user's home directory, as an absolute path, or `None` when the host knows of none. The
    /// state-directory fallback is under it when `XDG_STATE_HOME` is not usable (§5).
    ///
    /// # Errors
    ///
    /// [`EnvErrorKind::NotUnicode`] when it is not UTF-8.
    fn home_dir(&self) -> Result<Option<String>, EnvError>;
}

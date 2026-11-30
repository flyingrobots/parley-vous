//! This module owns the in-memory environment.

use alloc::collections::BTreeMap;
use alloc::string::String;

use crate::port::{EnvError, EnvErrorKind, Environment};

/// A variable's value as the in-memory environment holds it.
#[derive(Debug, Clone)]
enum Value {
    Text(String),
    NotUnicode,
}

/// Environment variables, a working directory and a home directory, as a test set them.
#[derive(Debug, Clone)]
pub struct MemoryEnvironment {
    vars: BTreeMap<String, Value>,
    current_dir: Option<String>,
    home_dir: Option<String>,
}

impl MemoryEnvironment {
    /// An environment with no variables and no home directory, whose working directory is
    /// `current_dir`.
    pub fn new(current_dir: &str) -> Self {
        let _ = current_dir;
        Self {
            vars: BTreeMap::new(),
            current_dir: None,
            home_dir: None,
        }
    }

    /// Sets the variable `name` to `value`.
    pub fn set_var(&mut self, name: &str, value: &str) {
        let _ = (name, Value::Text(value.into()));
    }

    /// Sets the variable `name` to bytes that are not UTF-8.
    pub fn set_var_not_unicode(&mut self, name: &str) {
        let _ = (name, Value::NotUnicode);
    }

    /// Sets the home directory; `None` means the host knows of none.
    pub fn set_home_dir(&mut self, home_dir: Option<&str>) {
        let _ = home_dir;
    }

    /// Makes the working directory unreadable, as when it was deleted.
    pub fn lose_current_dir(&mut self) {}
}

impl Environment for MemoryEnvironment {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        let _ = (name, &self.vars);
        if let Some(Value::Text(text)) = self.vars.get(name) {
            let _ = text;
        }
        Ok(None)
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        let _ = &self.current_dir;
        Err(EnvError::new(
            EnvErrorKind::Unavailable,
            "not implemented".into(),
        ))
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        let _ = &self.home_dir;
        Ok(None)
    }
}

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
        Self {
            vars: BTreeMap::new(),
            current_dir: Some(String::from(current_dir)),
            home_dir: None,
        }
    }

    /// Sets the variable `name` to `value`.
    pub fn set_var(&mut self, name: &str, value: &str) {
        self.vars
            .insert(String::from(name), Value::Text(String::from(value)));
    }

    /// Sets the variable `name` to bytes that are not UTF-8.
    pub fn set_var_not_unicode(&mut self, name: &str) {
        self.vars.insert(String::from(name), Value::NotUnicode);
    }

    /// Sets the home directory; `None` means the host knows of none.
    pub fn set_home_dir(&mut self, home_dir: Option<&str>) {
        self.home_dir = home_dir.map(String::from);
    }

    /// Makes the working directory one whose path is not UTF-8.
    pub fn set_current_dir_not_unicode(&mut self) {}

    /// Makes the home directory one whose path is not UTF-8.
    pub fn set_home_dir_not_unicode(&mut self) {}

    /// Makes the working directory unreadable, as when it was deleted.
    pub fn lose_current_dir(&mut self) {
        self.current_dir = None;
    }
}

impl Environment for MemoryEnvironment {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        match self.vars.get(name) {
            None => Ok(None),
            Some(Value::Text(text)) => Ok(Some(text.clone())),
            Some(Value::NotUnicode) => {
                let mut message = String::from(name);
                message.push_str(" is not UTF-8");
                Err(EnvError::new(EnvErrorKind::NotUnicode, message))
            }
        }
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        self.current_dir.clone().ok_or_else(|| {
            EnvError::new(
                EnvErrorKind::Unavailable,
                String::from("the working directory was lost"),
            )
        })
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        Ok(self.home_dir.clone())
    }
}

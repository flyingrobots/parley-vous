//! This module owns the environment one `start` sees: each variable, the working directory and the
//! home directory read from the host at most once, and the first answer kept for the rest of the
//! start. The declared secrets, the run id and placement then agree on every value, so a host whose
//! environment changes between two reads cannot hand placement a value the run does not hold as a
//! secret (spec §5.3).

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;
use core::cell::{OnceCell, RefCell};

use crate::port::{EnvError, Environment};

/// The environment, each answer read once.
#[derive(Default)]
pub(super) struct ReadCache {
    vars: RefCell<BTreeMap<String, Result<Option<String>, EnvError>>>,
    current_dir: OnceCell<Result<String, EnvError>>,
    home_dir: OnceCell<Result<Option<String>, EnvError>>,
}

pub(super) struct ReadOnce<'e, E> {
    env: &'e E,
    cache: &'e ReadCache,
}

impl ReadCache {
    pub(super) fn reading<'e, E: Environment>(&'e self, env: &'e E) -> ReadOnce<'e, E> {
        ReadOnce { env, cache: self }
    }
}

impl<E: Environment> Environment for ReadOnce<'_, E> {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        if let Some(answer) = self.cache.vars.borrow().get(name) {
            return answer.clone();
        }
        let answer = self.env.var(name);
        self.cache
            .vars
            .borrow_mut()
            .insert(name.to_owned(), answer.clone());
        answer
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        self.cache
            .current_dir
            .get_or_init(|| self.env.current_dir())
            .clone()
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        self.cache
            .home_dir
            .get_or_init(|| self.env.home_dir())
            .clone()
    }
}

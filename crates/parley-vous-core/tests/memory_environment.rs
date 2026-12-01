//! The in-memory environment against the environment port's contract.
//! Oracle: the contract each `Environment` method's documentation states
//! (src/port/environment.rs).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::MemoryEnvironment;
use parley_vous_core::port::{EnvErrorKind, Environment};

#[test]
fn var_returns_the_value_set() {
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    assert_eq!(
        env.var("XDG_STATE_HOME").unwrap().as_deref(),
        Some("/state")
    );
}

#[test]
fn var_returns_an_empty_value_as_set_and_not_as_unset() {
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("PARLEY_VOUS_HISTORY", "");
    assert_eq!(env.var("PARLEY_VOUS_HISTORY").unwrap().as_deref(), Some(""));
}

#[test]
fn var_of_an_unset_name_is_none() {
    let env = MemoryEnvironment::new("/work");
    assert_eq!(env.var("PARLEY_VOUS_SESSION").unwrap(), None);
}

#[test]
fn var_set_to_bytes_that_are_not_utf8_is_refused() {
    let mut env = MemoryEnvironment::new("/work");
    env.set_var_not_unicode("XDG_STATE_HOME");
    assert_eq!(
        env.var("XDG_STATE_HOME").unwrap_err().kind(),
        EnvErrorKind::NotUnicode
    );
}

#[test]
fn current_dir_returns_the_directory_set() {
    let env = MemoryEnvironment::new("/work/site");
    assert_eq!(env.current_dir().unwrap(), "/work/site");
}

#[test]
fn current_dir_that_was_lost_is_unavailable() {
    let mut env = MemoryEnvironment::new("/work/site");
    env.lose_current_dir();
    assert_eq!(
        env.current_dir().unwrap_err().kind(),
        EnvErrorKind::Unavailable
    );
}

#[test]
fn home_dir_returns_the_home_set() {
    let mut env = MemoryEnvironment::new("/work");
    env.set_home_dir(Some("/home/example"));
    assert_eq!(env.home_dir().unwrap().as_deref(), Some("/home/example"));
}

#[test]
fn home_dir_is_none_when_none_was_set() {
    let env = MemoryEnvironment::new("/work");
    assert_eq!(env.home_dir().unwrap(), None);
}

#[test]
fn current_dir_that_is_not_utf8_is_refused() {
    let mut env = MemoryEnvironment::new("/work/site");
    env.set_current_dir_not_unicode();
    assert_eq!(
        env.current_dir().unwrap_err().kind(),
        EnvErrorKind::NotUnicode
    );
}

#[test]
fn home_dir_that_is_not_utf8_is_refused() {
    let mut env = MemoryEnvironment::new("/work");
    env.set_home_dir_not_unicode();
    assert_eq!(env.home_dir().unwrap_err().kind(), EnvErrorKind::NotUnicode);
}

//! This module owns the bridge's handle table and its operations (ADR 0001, Decision 3).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::Run;

/// The five ports an operation of the bridge reaches the host through.
pub struct Host<'p, F, E, C, R, S> {
    /// The filesystem.
    pub fs: &'p mut F,
    /// The environment.
    pub env: &'p E,
    /// The clock.
    pub clock: &'p mut C,
    /// Randomness.
    pub randomness: &'p mut R,
    /// Standard output and standard error.
    pub streams: &'p mut S,
}

/// The runs a module instance holds open, by handle.
#[derive(Debug, Default)]
pub struct Bridge {
    runs: BTreeMap<u32, Run>,
    next: u32,
}

impl Bridge {
    /// A bridge that holds no run.
    pub const fn new() -> Self {
        Self {
            runs: BTreeMap::new(),
            next: 1,
        }
    }

    /// The core's identity.
    pub fn identity() -> Vec<u8> {
        Vec::new()
    }

    /// Starts a run.
    pub fn start<F, E, C, R, S>(
        &mut self,
        _host: &mut Host<'_, F, E, C, R, S>,
        _declaration: &[u8],
        _configuration: &[u8],
    ) -> Vec<u8>
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
        R: Randomness,
        S: Streams,
    {
        let _ = (&self.runs, self.next);
        Vec::new()
    }

    /// Emits a record.
    pub fn emit<F, E, C, R, S>(
        &mut self,
        _host: &mut Host<'_, F, E, C, R, S>,
        _run: u32,
        _request: &[u8],
    ) -> Vec<u8>
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
        R: Randomness,
        S: Streams,
    {
        Vec::new()
    }

    /// Ends a run.
    pub fn end<F, E, C, R, S>(
        &mut self,
        _host: &mut Host<'_, F, E, C, R, S>,
        _run: u32,
        _status: u8,
    ) -> Vec<u8>
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
        R: Randomness,
        S: Streams,
    {
        Vec::new()
    }

    /// Gives a run up.
    pub fn abort<F: Filesystem>(&mut self, _fs: &mut F, _run: u32) -> Vec<u8> {
        Vec::new()
    }

    /// Closes a handle.
    pub fn close(&mut self, _run: u32) -> Vec<u8> {
        Vec::new()
    }

    /// Makes a read.
    pub fn read<F, E, C, R, S>(_host: &mut Host<'_, F, E, C, R, S>, _request: &[u8]) -> Vec<u8>
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
        R: Randomness,
        S: Streams,
    {
        Vec::new()
    }
}

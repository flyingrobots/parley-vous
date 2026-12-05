//! Stream rendering for an opt-in human run (§1.2).

use alloc::string::String;
use serde_json::Value;

/// The host renderer could not render a line.
#[derive(Clone, Copy, Debug)]
pub struct RenderFailed;

/// The stream representation selected for a run.
#[derive(Default)]
pub struct OutputMode(());

impl OutputMode {
    /// Use a tool renderer, or the default prose when it returns `None`.
    pub fn human(
        _verbatim: bool,
        _renderer: impl FnMut(&Value) -> Result<Option<String>, RenderFailed> + Send + Sync + 'static,
    ) -> Self {
        Self(())
    }
}

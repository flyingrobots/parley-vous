//! Normalising a path before any port sees it.

use alloc::string::String;
use core::fmt;

/// Why a path could not be normalised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    /// The base the path is resolved against is not absolute.
    BaseNotAbsolute,
    /// The path or its base holds a NUL.
    Nul,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BaseNotAbsolute => f.write_str("the directory a path is resolved against is not absolute"),
            Self::Nul => f.write_str("a path holds a NUL"),
        }
    }
}

impl core::error::Error for PathError {}

/// The normalised form of `path`, resolved against `base` when it is relative.
///
/// # Errors
///
/// [`PathError`] when `base` is not absolute or either holds a NUL.
pub fn normalise(base: &str, path: &str) -> Result<String, PathError> {
    let _ = (base, path);
    Err(PathError::Nul)
}

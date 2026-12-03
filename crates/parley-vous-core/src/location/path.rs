//! Normalising a path before any port sees it.
//!
//! The port refuses a path that is not absolute, or that has an empty, `.` or `..` component, a
//! trailing `/` or a NUL (`port/filesystem.rs`), because on POSIX a trailing `/` or a final `/.`
//! follows a symbolic link. A caller's path may be any of those, so the core resolves it first,
//! lexically, against a directory it knows. A `..` is resolved by name, as the specification of
//! the port requires of the core; it does not follow a link to decide what `..` means.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// Why a path could not be normalised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    /// The directory a relative path is resolved against is not absolute.
    BaseNotAbsolute,
    /// The path or its base holds a NUL.
    Nul,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BaseNotAbsolute => {
                f.write_str("the directory a path is resolved against is not absolute")
            }
            Self::Nul => f.write_str("a path holds a NUL"),
        }
    }
}

impl core::error::Error for PathError {}

fn push_components<'a>(parts: &mut Vec<&'a str>, path: &'a str) {
    for component in path.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            name => parts.push(name),
        }
    }
}

/// The normalised form of `path`: absolute, with no empty, `.` or `..` component and no trailing
/// `/`. A relative `path` is resolved against `base`; `..` above the root stays at the root.
///
/// # Errors
///
/// [`PathError::Nul`] when either holds a NUL; [`PathError::BaseNotAbsolute`] when `path` is
/// relative and `base` is not absolute.
pub fn normalise(base: &str, path: &str) -> Result<String, PathError> {
    if base.contains('\0') || path.contains('\0') {
        return Err(PathError::Nul);
    }
    let mut parts: Vec<&str> = Vec::new();
    if !path.starts_with('/') {
        if !base.starts_with('/') {
            return Err(PathError::BaseNotAbsolute);
        }
        push_components(&mut parts, base);
    }
    push_components(&mut parts, path);
    let mut out = String::new();
    for part in &parts {
        out.push('/');
        out.push_str(part);
    }
    if out.is_empty() {
        out.push('/');
    }
    Ok(out)
}

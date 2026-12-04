//! This module owns the one rule for "inside the bundle": a path is inside a directory when its
//! canonical form, every symbolic link resolved, lies strictly under the directory's canonical
//! form. The reader applies it to a sidecar it reads and the writer to one it is about to create.

use alloc::format;
use alloc::string::String;

use crate::port::Filesystem;

/// Whether `canonical`, already a canonical path, lies strictly inside `dir` once `dir` is
/// canonical too (a `dir` that cannot be canonicalised stands as given).
pub(crate) fn strictly_inside<F: Filesystem + ?Sized>(fs: &F, dir: &str, canonical: &str) -> bool {
    let canonical_dir = fs.canonicalize(dir).unwrap_or_else(|_| String::from(dir));
    let prefix = if canonical_dir == "/" {
        String::from("/")
    } else {
        format!("{canonical_dir}/")
    };
    canonical != canonical_dir && canonical.starts_with(&prefix)
}

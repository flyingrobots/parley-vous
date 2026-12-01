//! This module owns path resolution for the in-memory filesystem: from a path as the core passes
//! it to the key of the node it names, through `.`, `..` and symbolic links.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;

use super::filesystem::Node;
use crate::port::{FsError, FsErrorKind};

/// How many symbolic links one resolution may expand before it is refused as a loop (Linux's
/// limit).
const MAX_EXPANSIONS: u32 = 40;

/// Whether a symbolic link named by the last component is followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Last {
    /// Followed, as reading, appending and listing do.
    Follow,
    /// Not followed: the link itself is named, as creating, linking to and removing do.
    NoFollow,
}

/// The key of the node `path` names: `/` and the components joined by `/`, with every `.` and
/// `..` and every symbolic link before the last component resolved. A component that does not
/// exist is kept as written, so the key of something not yet created can be found.
pub(super) fn resolve(
    nodes: &BTreeMap<String, Node>,
    path: &str,
    last: Last,
) -> Result<String, FsError> {
    if !path.starts_with('/') {
        return Err(FsError::new(
            FsErrorKind::Other,
            format_owned("not an absolute path: ", path),
        ));
    }
    let mut pending: VecDeque<String> = components(path);
    let mut resolved: Vec<String> = Vec::new();
    let mut expansions = 0u32;
    while let Some(component) = pending.pop_front() {
        if component == ".." {
            resolved.pop();
            continue;
        }
        resolved.push(component);
        let key = join(&resolved);
        let more = !pending.is_empty();
        match nodes.get(&key) {
            Some(Node::Symlink { target }) if more || last == Last::Follow => {
                expansions = expansions.saturating_add(1);
                if expansions > MAX_EXPANSIONS {
                    return Err(FsError::new(
                        FsErrorKind::Other,
                        format_owned("too many symbolic links: ", path),
                    ));
                }
                resolved.pop();
                if target.starts_with('/') {
                    resolved.clear();
                }
                let mut expanded = components(target);
                expanded.extend(pending.drain(..));
                pending = expanded;
            }
            Some(Node::File { .. } | Node::Other { .. }) if more => {
                return Err(FsError::new(
                    FsErrorKind::Other,
                    format_owned("not a directory: ", &key),
                ));
            }
            _ => {}
        }
    }
    Ok(join(&resolved))
}

/// The key of the directory holding `key`; the root's parent is the root.
pub(super) fn parent(key: &str) -> &str {
    match key.rsplit_once('/') {
        Some(("", _)) | None => "/",
        Some((dir, _)) => dir,
    }
}

/// The prefix every key under the directory `key` starts with.
pub(super) fn child_prefix(key: &str) -> String {
    if key == "/" {
        String::from("/")
    } else {
        let mut prefix = String::from(key);
        prefix.push('/');
        prefix
    }
}

/// The key of the entry `name` in the directory `key`.
pub(super) fn child(key: &str, name: &str) -> String {
    let mut path = child_prefix(key);
    path.push_str(name);
    path
}

/// The components of `path`, without empty ones or `.`; `..` is kept for the caller.
fn components(path: &str) -> VecDeque<String> {
    path.split('/')
        .filter(|c| !c.is_empty() && *c != ".")
        .map(String::from)
        .collect()
}

fn join(components: &[String]) -> String {
    if components.is_empty() {
        return String::from("/");
    }
    let mut key = String::new();
    for component in components {
        key.push('/');
        key.push_str(component);
    }
    key
}

pub(super) fn format_owned(what: &str, path: &str) -> String {
    let mut message = String::from(what);
    message.push_str(path);
    message
}

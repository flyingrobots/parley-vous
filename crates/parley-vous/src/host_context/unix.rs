//! Unix kernel-credential lookup and root-to-leaf trusted filesystem checks for `host.json`.

use super::config::{is_valid_absolute_path, parse_and_validate};
use super::{HostContextVerdict, HostIdentity, MAX_HOST_CONFIG_BYTES, NotEstablishedReason};
use nix::unistd::{Uid, User};
use rustix::fs::{self as sys, AtFlags, FileType, Mode, OFlags};
use rustix::io::Errno;
use std::collections::VecDeque;
use std::fs::File;
use std::io::Read as _;
use std::os::unix::fs::MetadataExt as _;

const DIR_FLAGS: OFlags = OFlags::DIRECTORY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC)
    .union(OFlags::RDONLY);

const FILE_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC)
    .union(OFlags::NONBLOCK);

const MAX_ANCESTOR_SYMLINKS: usize = 32;

pub(super) fn current_host_identity() -> Result<HostIdentity, NotEstablishedReason> {
    let real_user = rustix::process::getuid().as_raw();
    let effective_user = rustix::process::geteuid().as_raw();
    let real_group = rustix::process::getgid().as_raw();
    let effective_group = rustix::process::getegid().as_raw();

    if real_user != effective_user || real_group != effective_group {
        return Err(NotEstablishedReason::PrivilegeEscalated);
    }

    let entry = User::from_uid(Uid::from_raw(effective_user))
        .map_err(|_| NotEstablishedReason::PasswdUnavailable)?
        .ok_or(NotEstablishedReason::PasswdUnavailable)?;

    let home_dir = entry
        .dir
        .into_os_string()
        .into_string()
        .map_err(|_| NotEstablishedReason::InvalidHomeDirectory)?;

    Ok(HostIdentity {
        uid: real_user,
        euid: effective_user,
        gid: real_group,
        egid: effective_group,
        user_name: Some(entry.name),
        home_dir: Some(home_dir),
    })
}

pub(super) fn evaluate(identity: &HostIdentity) -> HostContextVerdict {
    match evaluate_inner(identity) {
        Ok(config) => HostContextVerdict::Established(config),
        Err(reason) => HostContextVerdict::NotEstablished(reason),
    }
}

fn evaluate_inner(
    identity: &HostIdentity,
) -> Result<super::TrustedHostConfig, NotEstablishedReason> {
    if identity.uid != identity.euid || identity.gid != identity.egid {
        return Err(NotEstablishedReason::PrivilegeEscalated);
    }

    let home_path = identity
        .home_dir
        .as_deref()
        .ok_or(NotEstablishedReason::PasswdUnavailable)?;
    if !is_valid_absolute_path(home_path) {
        return Err(NotEstablishedReason::InvalidHomeDirectory);
    }

    let home_dir = open_trusted_home(home_path, identity.euid)?;
    let dot_config = open_non_writable_owned_subdir(&home_dir, ".config", identity.euid)?;
    let parley_dir = open_private_owned_subdir(&dot_config, "parley-vous", identity.euid)?;
    let bytes = read_trusted_config_file(&parley_dir, "host.json", identity.euid)?;
    parse_and_validate(&bytes, identity)
}

fn open_root() -> Result<File, NotEstablishedReason> {
    sys::open("/", DIR_FLAGS, Mode::empty())
        .map(File::from)
        .map_err(|_| NotEstablishedReason::IoFailure)
}

fn check_ancestor(
    file: &File,
    euid: u32,
    below_sticky: bool,
) -> Result<bool, NotEstablishedReason> {
    let st = file
        .metadata()
        .map_err(|_| NotEstablishedReason::IoFailure)?;
    if st.uid() != euid && (below_sticky || st.uid() != 0) {
        return Err(NotEstablishedReason::UntrustedAncestor);
    }
    if st.mode() & 0o022 == 0 {
        return Ok(false);
    }
    if st.uid() == 0 && st.mode() & 0o1000 != 0 {
        return Ok(true);
    }
    Err(NotEstablishedReason::UntrustedAncestor)
}

/// Walk `/` down to `home_path`, verifying every ancestor directory.
///
/// System symlinks strictly above `home_path` (such as `/var -> private/var` on macOS) are
/// resolved only after verifying their parent and sticky-directory ownership. `home_path` itself
/// must be a real directory owned by `euid` and not writable by group or others (`mode & 0o022 == 0`).
fn open_trusted_home(home_path: &str, euid: u32) -> Result<File, NotEstablishedReason> {
    let mut parts: Vec<&str> = home_path
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let leaf = parts
        .pop()
        .ok_or(NotEstablishedReason::InvalidHomeDirectory)?;

    let mut remaining: VecDeque<String> = parts.into_iter().map(str::to_owned).collect();
    let mut dir = open_root()?;
    let mut below_sticky = false;
    let mut links: usize = 0;

    while let Some(name) = remaining.pop_front() {
        let sticky = check_ancestor(&dir, euid, below_sticky)?;
        match sys::openat(&dir, name.as_str(), DIR_FLAGS, Mode::empty()) {
            Ok(fd) => {
                dir = File::from(fd);
                below_sticky = sticky;
            }
            Err(Errno::NOENT) => return Err(NotEstablishedReason::ConfigAbsent),
            Err(_) => {
                let stat = sys::statat(&dir, name.as_str(), AtFlags::SYMLINK_NOFOLLOW)
                    .map_err(|_| NotEstablishedReason::UntrustedAncestor)?;
                if FileType::from_raw_mode(stat.st_mode) != FileType::Symlink {
                    return Err(NotEstablishedReason::UntrustedAncestor);
                }
                if sticky && stat.st_uid != euid && stat.st_uid != 0 {
                    return Err(NotEstablishedReason::UntrustedAncestor);
                }
                links = links
                    .checked_add(1)
                    .ok_or(NotEstablishedReason::UntrustedAncestor)?;
                if links > MAX_ANCESTOR_SYMLINKS {
                    return Err(NotEstablishedReason::UntrustedAncestor);
                }
                let target = sys::readlinkat(&dir, name.as_str(), Vec::new())
                    .map_err(|_| NotEstablishedReason::UntrustedAncestor)?;
                let target = target
                    .to_str()
                    .map_err(|_| NotEstablishedReason::UntrustedAncestor)?;
                if target.starts_with('/') {
                    dir = open_root()?;
                    below_sticky = false;
                }
                for segment in target.split('/').filter(|part| !part.is_empty()).rev() {
                    if segment == ".." {
                        return Err(NotEstablishedReason::UntrustedAncestor);
                    }
                    if segment != "." {
                        remaining.push_front(segment.to_owned());
                    }
                }
            }
        }
    }

    let _sticky = check_ancestor(&dir, euid, below_sticky)?;
    open_non_writable_owned_subdir(&dir, leaf, euid)
}

fn open_no_follow_subdir(parent: &File, name: &str) -> Result<File, NotEstablishedReason> {
    match sys::openat(parent, name, DIR_FLAGS, Mode::empty()) {
        Ok(fd) => Ok(File::from(fd)),
        Err(Errno::NOENT) => Err(NotEstablishedReason::ConfigAbsent),
        Err(Errno::LOOP) => Err(NotEstablishedReason::SymlinkNotAllowed),
        Err(Errno::NOTDIR) => {
            if let Ok(stat) = sys::statat(parent, name, AtFlags::SYMLINK_NOFOLLOW)
                && FileType::from_raw_mode(stat.st_mode) == FileType::Symlink
            {
                return Err(NotEstablishedReason::SymlinkNotAllowed);
            }
            Err(NotEstablishedReason::UntrustedAncestor)
        }
        Err(_) => Err(NotEstablishedReason::IoFailure),
    }
}

fn open_non_writable_owned_subdir(
    parent: &File,
    name: &str,
    euid: u32,
) -> Result<File, NotEstablishedReason> {
    let dir = open_no_follow_subdir(parent, name)?;
    let st = dir
        .metadata()
        .map_err(|_| NotEstablishedReason::IoFailure)?;
    if st.uid() != euid || st.mode() & 0o022 != 0 {
        return Err(NotEstablishedReason::UntrustedAncestor);
    }
    Ok(dir)
}

fn open_private_owned_subdir(
    parent: &File,
    name: &str,
    euid: u32,
) -> Result<File, NotEstablishedReason> {
    let dir = open_no_follow_subdir(parent, name)?;
    let st = dir
        .metadata()
        .map_err(|_| NotEstablishedReason::IoFailure)?;
    if st.uid() != euid {
        return Err(NotEstablishedReason::UntrustedOwner);
    }
    if st.mode() & 0o077 != 0 {
        return Err(NotEstablishedReason::UntrustedDirectoryPermissions);
    }
    Ok(dir)
}

fn read_trusted_config_file(
    dir: &File,
    name: &str,
    euid: u32,
) -> Result<Vec<u8>, NotEstablishedReason> {
    let file = match sys::openat(dir, name, FILE_FLAGS, Mode::empty()) {
        Ok(fd) => File::from(fd),
        Err(Errno::NOENT) => return Err(NotEstablishedReason::ConfigAbsent),
        Err(Errno::LOOP) => return Err(NotEstablishedReason::SymlinkNotAllowed),
        Err(_) => return Err(NotEstablishedReason::IoFailure),
    };

    let st = file
        .metadata()
        .map_err(|_| NotEstablishedReason::IoFailure)?;
    if !st.is_file() {
        return Err(NotEstablishedReason::NotRegularFile);
    }
    if st.uid() != euid {
        return Err(NotEstablishedReason::UntrustedOwner);
    }
    if st.mode() & 0o077 != 0 {
        return Err(NotEstablishedReason::UntrustedFilePermissions);
    }
    if st.nlink() != 1 {
        return Err(NotEstablishedReason::HardLinkNotAllowed);
    }
    let max_u64 = u64::try_from(MAX_HOST_CONFIG_BYTES).unwrap_or(u64::MAX);
    if st.len() > max_u64 {
        return Err(NotEstablishedReason::ConfigTooLarge);
    }

    let read_limit = max_u64
        .checked_add(1)
        .ok_or(NotEstablishedReason::ConfigTooLarge)?;
    let mut bytes = Vec::new();
    file.take(read_limit)
        .read_to_end(&mut bytes)
        .map_err(|_| NotEstablishedReason::IoFailure)?;
    if bytes.len() > MAX_HOST_CONFIG_BYTES {
        return Err(NotEstablishedReason::ConfigTooLarge);
    }
    Ok(bytes)
}

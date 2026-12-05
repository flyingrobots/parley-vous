//! Directory identity, secure ownership checks, and relative write operations.
use super::io::{self, err, io_err, other};
use parley_vous_core::port::{Access, FsError};
use rustix::fs::{self as sys, AtFlags, FileType, Mode, OFlags};
use rustix::io::Errno;
use std::collections::VecDeque;
use std::ffi::CStr;
use std::fs::File;
use std::os::unix::fs::MetadataExt as _;

const DIR: OFlags = OFlags::DIRECTORY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC)
    .union(OFlags::RDONLY);
#[cfg(any(target_os = "linux", target_os = "android"))]
const BENEATH_NO_LINKS: sys::ResolveFlags =
    sys::ResolveFlags::BENEATH.union(sys::ResolveFlags::NO_SYMLINKS);

#[derive(Debug)]
pub(super) struct Held {
    pub(super) file: File,
    pub(super) writable: bool,
}

fn owned(file: &File) -> Result<(), FsError> {
    let st = file.metadata().map_err(io_err)?;
    if st.uid() != rustix::process::geteuid().as_raw() || st.mode() & 0o022 != 0 {
        return Err(other("directory is not private to its owner"));
    }
    Ok(())
}
fn ancestor(file: &File, below_sticky: bool) -> Result<bool, FsError> {
    let st = file.metadata().map_err(io_err)?;
    let uid = rustix::process::geteuid().as_raw();
    if st.uid() != uid && (below_sticky || st.uid() != 0) {
        return Err(other("untrusted directory owner"));
    }
    if st.mode() & 0o022 == 0 {
        return Ok(false);
    }
    if st.uid() == 0 && st.mode() & 0o1000 != 0 {
        return Ok(true);
    }
    Err(other("directory is writable by another user"))
}
fn open_root() -> Result<File, FsError> {
    Ok(sys::open("/", DIR, Mode::empty()).map_err(err)?.into())
}

pub(super) fn secure_root(path: &str) -> Result<File, FsError> {
    // Resolve each link only after checking its parent, then check the link's target walk too.
    let mut remaining: VecDeque<String> = path
        .split('/')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let mut dir = open_root()?;
    let mut below_sticky = false;
    let mut links = 0;
    while let Some(name) = remaining.pop_front() {
        let sticky = ancestor(&dir, below_sticky)?;
        if name == "." {
            continue;
        }
        match sys::openat(&dir, name.as_str(), DIR, Mode::empty()) {
            Ok(fd) => {
                dir = fd.into();
                below_sticky = sticky;
            }
            Err(original) => {
                let stat =
                    sys::statat(&dir, name.as_str(), AtFlags::SYMLINK_NOFOLLOW).map_err(err)?;
                if FileType::from_raw_mode(stat.st_mode) != FileType::Symlink {
                    return Err(err(original));
                }
                if sticky && stat.st_uid != rustix::process::geteuid().as_raw() && stat.st_uid != 0
                {
                    return Err(other("untrusted symlink in sticky directory"));
                }
                links += 1;
                if links > 32 {
                    return Err(other("too many symbolic links"));
                }
                let target = sys::readlinkat(&dir, name.as_str(), Vec::new()).map_err(err)?;
                let target = target.to_str().map_err(|_| io::not_unicode())?;
                if target.starts_with('/') {
                    dir = open_root()?;
                    below_sticky = false;
                }
                for part in target.split('/').filter(|part| !part.is_empty()).rev() {
                    remaining.push_front(part.to_owned());
                }
            }
        }
    }
    owned(&dir)?;
    Ok(dir)
}

pub(super) fn directories(held: &Held, path: &str, make: bool) -> Result<File, FsError> {
    let mut dir = held.file.try_clone().map_err(io_err)?;
    if held.writable {
        owned(&dir)?;
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    let mut prefix = std::path::PathBuf::new();
    for part in path.split('/').filter(|s| !s.is_empty()) {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        let open = {
            prefix.push(part);
            || sys::openat2(&held.file, &prefix, DIR, Mode::empty(), BENEATH_NO_LINKS)
        };
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        let open = || sys::openat(&dir, part, DIR, Mode::empty());

        let opened = match open() {
            Err(Errno::NOENT) if make => {
                match sys::mkdirat(&dir, part, Mode::RWXU) {
                    Ok(()) | Err(Errno::EXIST) => (),
                    Err(e) => return Err(err(e)),
                }
                open()
            }
            other => other,
        };
        dir = opened.map_err(err)?.into();
        if held.writable {
            owned(&dir)?;
        }
    }
    Ok(dir)
}
pub(super) fn parent<'a>(
    held: &Held,
    path: &'a str,
    make: bool,
) -> Result<(File, &'a str), FsError> {
    let (dirs, name) = path.rsplit_once('/').unwrap_or(("", path));
    Ok((directories(held, dirs, make)?, name))
}

/// Keep an unnamed inode in the destination directory's filesystem until its contents are complete.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(super) fn publish(dir: &File, name: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
    use std::os::fd::AsRawFd as _;

    let inode = File::from(
        sys::openat2(
            dir,
            ".",
            OFlags::TMPFILE | OFlags::WRONLY | OFlags::CLOEXEC,
            io::mode(access, false),
            BENEATH_NO_LINKS,
        )
        .map_err(err)?,
    );
    // Keep the inode alive across the explicit checked close of the descriptor that wrote it.
    io::write_close(inode.try_clone().map_err(io_err)?, bytes, false)?;
    match sys::linkat(&inode, "", dir, name, AtFlags::EMPTY_PATH) {
        Ok(()) => Ok(()),
        // Older kernels require CAP_DAC_READ_SEARCH for AT_EMPTY_PATH. The procfs link
        // identifies our still-open inode and linkat refuses an occupied destination.
        Err(Errno::NOENT | Errno::PERM) => {
            let source = format!("/proc/self/fd/{}", inode.as_raw_fd());
            sys::linkat(
                sys::CWD,
                source.as_str(),
                dir,
                name,
                AtFlags::SYMLINK_FOLLOW,
            )
            .map_err(err)
        }
        Err(e) => Err(err(e)),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
pub(super) fn publish(dir: &File, name: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
    let mut random = [0u8; 16];
    getrandom::fill(&mut random).map_err(|_| other("could not generate a private staging name"))?;
    let stage = format!(".staging-{:032x}", u128::from_ne_bytes(random));
    sys::mkdirat(dir, stage.as_str(), Mode::RWXU).map_err(err)?;
    let result = (|| {
        let private =
            File::from(sys::openat(dir, stage.as_str(), DIR, Mode::empty()).map_err(err)?);
        owned(&private)?;
        let file =
            sys::openat(&private, "data", io::EXCLUSIVE, io::mode(access, false)).map_err(err)?;
        let written = io::write_close(file.into(), bytes, false);
        let published = written
            .and_then(|()| sys::linkat(&private, "data", dir, name, AtFlags::empty()).map_err(err));
        // Publication commits at linkat. A failed cleanup cannot undo another writer's success.
        let _ = sys::unlinkat(&private, "data", AtFlags::empty());
        published
    })();
    let _ = sys::unlinkat(dir, stage.as_str(), AtFlags::REMOVEDIR);
    result
}

pub(super) fn remove_tree(dir: &File, name: &str) -> Result<(), FsError> {
    let name = std::ffi::CString::new(name).map_err(|_| other("invalid name"))?;
    remove_entry(dir, &name, true)
}
fn remove_entry(dir: &File, name: &CStr, root: bool) -> Result<(), FsError> {
    let st = sys::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW).map_err(err)?;
    match FileType::from_raw_mode(st.st_mode) {
        FileType::Directory => {
            let child = File::from(sys::openat(dir, name, DIR, Mode::empty()).map_err(err)?);
            owned(&child)?;
            for entry in sys::Dir::read_from(&child).map_err(err)? {
                let entry = entry.map_err(err)?;
                if !matches!(entry.file_name().to_bytes(), b"." | b"..") {
                    remove_entry(&child, entry.file_name(), false)?;
                }
            }
            sys::unlinkat(dir, name, AtFlags::REMOVEDIR).map_err(err)
        }
        FileType::Symlink => sys::unlinkat(dir, name, AtFlags::empty()).map_err(err),
        _ if root => Err(other("not a directory")),
        _ => sys::unlinkat(dir, name, AtFlags::empty()).map_err(err),
    }
}

pub(super) const CAN_RENAME: bool = cfg!(any(
    target_os = "linux",
    target_os = "android",
    target_vendor = "apple"
));
pub(super) fn rename(from: &File, a: &str, to: &File, b: &str) -> Result<(), FsError> {
    #[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
    {
        sys::renameat_with(from, a, to, b, sys::RenameFlags::NOREPLACE).map_err(err)
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_vendor = "apple")))]
    {
        let _ = (from, a, to, b);
        Err(other("atomic no-replace rename unavailable"))
    }
}

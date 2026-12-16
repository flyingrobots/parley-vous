//! Path spelling, POSIX errors, metadata and descriptor I/O.
use parley_vous_core::port::{
    Access, ByteWindow, EntryKind, FsError, FsErrorKind, IfAbsent, Metadata, UnixNanos,
};
use rustix::fd::AsFd;
use rustix::fs::{self as sys, FileType, Mode, OFlags};
use rustix::io::Errno;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};

pub(super) const EXCLUSIVE: OFlags = OFlags::WRONLY
    .union(OFlags::CREATE)
    .union(OFlags::EXCL)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
pub(super) const APPEND: OFlags = OFlags::WRONLY
    .union(OFlags::APPEND)
    .union(OFlags::NONBLOCK)
    .union(OFlags::CLOEXEC);

pub(super) fn other(s: &str) -> FsError {
    FsError::new(FsErrorKind::Other, s.to_owned())
}
pub(super) fn err(e: Errno) -> FsError {
    io_err(e.into())
}
#[expect(clippy::needless_pass_by_value, reason = "used by Result::map_err")]
pub(super) fn io_err(e: io::Error) -> FsError {
    let kind = match e.kind() {
        io::ErrorKind::NotFound => FsErrorKind::NotFound,
        io::ErrorKind::AlreadyExists => FsErrorKind::AlreadyExists,
        _ => FsErrorKind::Other,
    };
    FsError::new(kind, e.to_string())
}
pub(super) fn not_unicode() -> FsError {
    FsError::new(
        FsErrorKind::NotUnicode,
        "filesystem name is not UTF-8".into(),
    )
}
pub(super) fn relative(path: &str, empty: bool) -> Result<&str, FsError> {
    if (empty && path.is_empty())
        || (!path.contains('\0') && path.split('/').all(|p| !matches!(p, "" | "." | "..")))
    {
        Ok(path)
    } else {
        Err(FsError::new(FsErrorKind::InvalidPath, path.into()))
    }
}
pub(super) fn absolute(path: &str) -> Result<&str, FsError> {
    let rest = path
        .strip_prefix('/')
        .ok_or_else(|| FsError::new(FsErrorKind::InvalidPath, path.into()))?;
    relative(rest, true)?;
    Ok(path)
}
pub(super) fn mode(access: Access, directory: bool) -> Mode {
    Mode::from_raw_mode(match (access, directory) {
        (Access::Default, false) => 0o666,
        (Access::Default, true) => 0o777,
        (Access::OwnerOnly, false) => 0o600,
        (Access::OwnerOnly, true) => 0o700,
    })
}
pub(super) fn metadata(stat: &sys::Stat) -> Result<Metadata, FsError> {
    let time = i128::from(stat.st_mtime) * 1_000_000_000 + i128::from(stat.st_mtime_nsec);
    let modified = UnixNanos::new(
        i64::try_from(time).map_err(|_| other("modification time is out of range"))?,
    );
    let kind = match FileType::from_raw_mode(stat.st_mode) {
        FileType::RegularFile => EntryKind::File,
        FileType::Directory => EntryKind::Directory,
        FileType::Symlink => return Ok(Metadata::link(modified)),
        _ => EntryKind::Other,
    };
    Ok(Metadata::new(
        kind,
        u64::try_from(stat.st_size).unwrap_or(0),
        modified,
    ))
}
pub(super) fn names(fd: &impl AsFd) -> Result<Vec<String>, FsError> {
    let mut result = Vec::new();
    for entry in sys::Dir::read_from(fd).map_err(err)? {
        let entry = entry.map_err(err)?;
        let name = entry.file_name().to_str().map_err(|_| not_unicode())?;
        if !matches!(name, "." | "..") {
            result.push(name.to_owned());
        }
    }
    Ok(result)
}
pub(super) fn open_read(dir: impl AsFd, name: &str, nofollow: bool) -> Result<File, FsError> {
    let mut flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK;
    if nofollow {
        flags |= OFlags::NOFOLLOW;
    }
    Ok(sys::openat(dir, name, flags, Mode::empty())
        .map_err(err)?
        .into())
}
pub(super) fn read_file(mut file: File, window: Option<ByteWindow>) -> Result<Vec<u8>, FsError> {
    if !file.metadata().map_err(io_err)?.is_file() {
        return Err(other("not a regular file"));
    }
    let mut bytes = Vec::new();
    if let Some(window) = window {
        if window.offset() > i64::MAX.unsigned_abs() {
            return Ok(bytes);
        }
        file.seek(SeekFrom::Start(window.offset()))
            .map_err(io_err)?;
        file.take(u64::from(window.max_len()))
            .read_to_end(&mut bytes)
            .map_err(io_err)?;
    } else {
        file.read_to_end(&mut bytes).map_err(io_err)?;
    }
    Ok(bytes)
}
pub(super) fn write_close(mut file: File, bytes: &[u8], append: bool) -> Result<(), FsError> {
    let result = if append {
        if !file.metadata().map_err(io_err)?.is_file() {
            return Err(other("not a regular file"));
        }
        match file.write(bytes) {
            Ok(n) if n == bytes.len() => Ok(()),
            Ok(n) => Err(FsError::new(
                FsErrorKind::ShortWrite {
                    written: u64::try_from(n).unwrap_or(u64::MAX),
                },
                "incomplete append".into(),
            )),
            Err(e) => Err(io_err(e)),
        }
    } else {
        file.write_all(bytes).map_err(io_err)
    };
    let closed = nix::unistd::close(file).map_err(|e| other(&e.to_string()));
    result.and(closed)
}
pub(super) fn append_path(path: &str, bytes: &[u8], absent: IfAbsent) -> Result<(), FsError> {
    for _ in 0..2 {
        if let IfAbsent::Create(access) = absent {
            match sys::open(path, EXCLUSIVE | OFlags::APPEND, mode(access, false)) {
                Ok(fd) => return write_close(fd.into(), bytes, true),
                Err(Errno::EXIST) => (),
                Err(e) => return Err(err(e)),
            }
        }
        match sys::open(path, APPEND, Mode::empty()) {
            Ok(fd) => return write_close(fd.into(), bytes, true),
            Err(Errno::NOENT) if matches!(absent, IfAbsent::Create(_)) => match sys::lstat(path) {
                Ok(st) if FileType::from_raw_mode(st.st_mode) == FileType::Symlink => {
                    return Err(err(Errno::EXIST));
                }
                Ok(_) | Err(Errno::NOENT) => (),
                Err(e) => return Err(err(e)),
            },
            Err(e) => return Err(err(e)),
        }
    }
    Err(other("the file changed twice before the append"))
}

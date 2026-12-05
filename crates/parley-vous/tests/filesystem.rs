//! The native adapter validates paths before the operating system interprets them.
#![cfg(unix)]

use parley_vous::NativeFilesystem;
use parley_vous_core::port::{Access, Filesystem, FsErrorKind};
use std::error::Error;
use std::fs;
use std::os::unix::fs::symlink;

#[test]
fn rejects_non_normalised_paths_before_accessing_the_filesystem() {
    let fs = NativeFilesystem::default();
    for path in [
        "",
        "relative",
        "/tmp//file",
        "/tmp/./file",
        "/tmp/../file",
        "/tmp/file/",
        "/tmp/a\0b",
    ] {
        assert_eq!(
            fs.metadata(path).err().map(|e| e.kind()),
            Some(FsErrorKind::InvalidPath),
            "{path:?}"
        );
    }
}

#[test]
fn a_trailing_slash_on_a_link_cannot_remove_the_target_tree() -> Result<(), Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    let target = root.path().join("target");
    fs::create_dir(&target)?;
    let marker = target.join("marker");
    fs::write(&marker, b"keep")?;
    let link = root.path().join("link");
    symlink(&target, &link)?;
    let mut host = NativeFilesystem::default();
    let invalid = format!("{}/", link.display());
    assert_eq!(
        host.remove_dir_all(&invalid).err().map(|e| e.kind()),
        Some(FsErrorKind::InvalidPath)
    );
    assert_eq!(fs::read(marker)?, b"keep");
    assert!(fs::symlink_metadata(link)?.is_symlink());
    Ok(())
}

#[test]
fn a_dangling_link_cannot_create_a_file_or_directory_at_its_target() -> Result<(), Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    let target = root.path().join("absent");
    let link = root.path().join("link");
    symlink(&target, &link)?;
    let name = link.to_str().ok_or("test directory is not UTF-8")?;
    let mut host = NativeFilesystem::default();
    assert!(
        host.create_new(name, b"content", Access::OwnerOnly)
            .is_err()
    );
    assert!(host.create_dir_all(name, Access::OwnerOnly).is_err());
    assert!(!target.try_exists()?);
    Ok(())
}

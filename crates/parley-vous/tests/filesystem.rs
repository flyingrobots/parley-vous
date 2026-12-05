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

#[test]
fn a_held_directory_survives_a_path_swap_and_never_follows_a_child_link()
-> Result<(), Box<dyn Error>> {
    use parley_vous_core::port::ByteWindow;
    let root = tempfile::tempdir()?;
    let base = fs::canonicalize(root.path())?;
    let bundle = base.join("bundle");
    let elsewhere = base.join("elsewhere");
    fs::create_dir(&bundle)?;
    fs::create_dir(&elsewhere)?;
    fs::write(elsewhere.join("keep"), b"outside")?;
    let mut host = NativeFilesystem::default();
    assert!(host.creates_anchored());
    let name = bundle.to_str().ok_or("non-UTF-8 path")?;
    let handle = host.open_dir(name)?;
    fs::rename(&bundle, base.join("original"))?;
    symlink(&elsewhere, &bundle)?;
    host.create_new_in(handle, "side/item", b"hello", Access::OwnerOnly)?;
    host.append_in(handle, "side/item", b"!")?;
    assert_eq!(
        host.read_at_in(handle, "side/item", ByteWindow::new(2, 3))?,
        b"llo"
    );
    assert!(!elsewhere.join("side").exists());
    symlink(&elsewhere, base.join("original/side/link"))?;
    assert!(host.metadata_in(handle, "side/link")?.is_link());
    assert!(host.read_in(handle, "side/link/keep").is_err());
    assert!(
        host.create_new_in(handle, "side/link/new", b"x", Access::Default)
            .is_err()
    );
    assert!(host.remove_in(handle, "side/link/keep").is_err());
    host.remove_dir_all_in(handle, "side")?;
    assert_eq!(fs::read(elsewhere.join("keep"))?, b"outside");
    host.close_dir(handle);
    assert!(host.list_dir_in(handle, "").is_err());
    Ok(())
}

#[test]
fn read_handles_never_write_and_retention_never_overwrites() -> Result<(), Box<dyn Error>> {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir()?;
    let base = fs::canonicalize(temp.path())?;
    let name = base.to_str().ok_or("non-UTF-8 path")?;
    let mut host = NativeFilesystem::default();
    let reader = host.open_dir_to_read(name)?;
    assert!(
        host.create_new_in(reader, "a", b"private", Access::Default)
            .is_err()
    );
    host.close_dir(reader);
    let writer = host.open_dir(name)?;
    host.create_new_in(writer, "a", b"first", Access::OwnerOnly)?;
    host.create_new_in(writer, "b", b"second", Access::OwnerOnly)?;
    assert_eq!(
        host.create_new_in(writer, "a", b"overwrite", Access::OwnerOnly)
            .err()
            .map(|e| e.kind()),
        Some(FsErrorKind::AlreadyExists)
    );
    assert_eq!(
        host.rename_in(writer, "a", "b").err().map(|e| e.kind()),
        Some(FsErrorKind::AlreadyExists)
    );
    assert_eq!(fs::read(base.join("a"))?, b"first");
    assert_eq!(fs::read(base.join("b"))?, b"second");
    host.rename_in(writer, "a", "c")?;
    host.close_dir(writer);
    fs::set_permissions(&base, fs::Permissions::from_mode(0o777))?;
    assert!(host.open_dir(name).is_err());
    let reader = host.open_dir_to_read(name)?;
    assert_eq!(host.read_in(reader, "c")?, b"first");
    host.close_dir(reader);
    Ok(())
}

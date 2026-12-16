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
    // POSIX hosts without an atomic no-replace rename must refuse the operation.
    let supports_rename = cfg!(any(
        target_os = "linux",
        target_os = "android",
        target_vendor = "apple"
    ));
    assert_eq!(host.supports_rename_in(), supports_rename);
    let occupied = if supports_rename {
        FsErrorKind::AlreadyExists
    } else {
        FsErrorKind::Other
    };
    assert_eq!(
        host.rename_in(writer, "a", "b").err().map(|e| e.kind()),
        Some(occupied)
    );
    assert_eq!(fs::read(base.join("a"))?, b"first");
    assert_eq!(fs::read(base.join("b"))?, b"second");
    let readable = if supports_rename {
        host.rename_in(writer, "a", "c")?;
        "c"
    } else {
        assert!(host.rename_in(writer, "a", "c").is_err());
        "a"
    };
    host.close_dir(writer);
    fs::set_permissions(&base, fs::Permissions::from_mode(0o777))?;
    assert!(host.open_dir(name).is_err());
    let reader = host.open_dir_to_read(name)?;
    assert_eq!(host.read_in(reader, readable)?, b"first");
    host.close_dir(reader);
    Ok(())
}

#[test]
fn a_directory_cannot_be_renamed_to_itself_or_beneath_itself() -> Result<(), Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    let base = fs::canonicalize(root.path())?;
    fs::create_dir(base.join("bundle"))?;
    let mut host = NativeFilesystem::default();
    let dir = host.open_dir(base.to_str().ok_or("non-UTF-8 path")?)?;
    for destination in ["bundle", "bundle/child"] {
        assert_eq!(
            host.rename_in(dir, "bundle", destination)
                .err()
                .map(|e| e.kind()),
            Some(FsErrorKind::Other),
            "{destination}"
        );
        assert!(base.join("bundle").is_dir());
    }
    Ok(())
}

#[test]
fn concurrent_exclusive_publication_preserves_whole_bytes_and_path_append_follows_only_existing_files()
-> Result<(), Box<dyn Error>> {
    use parley_vous_core::port::IfAbsent;
    let temp = tempfile::tempdir()?;
    let base = fs::canonicalize(temp.path())?;
    let root = base.to_str().ok_or("non-UTF-8 path")?;
    let contenders = std::sync::Barrier::new(2);
    let results = std::thread::scope(|scope| {
        let mut workers = Vec::new();
        for ch in *b"ab" {
            let barrier = &contenders;
            workers.push(scope.spawn(move || {
                let mut host = NativeFilesystem::default();
                let handle = host.open_dir(root)?;
                barrier.wait();
                host.create_new_in(handle, "published", &vec![ch; 32768], Access::OwnerOnly)
            }));
        }
        workers
            .into_iter()
            .map(|w| w.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter_map(|r| r.as_ref().err())
            .map(parley_vous_core::port::FsError::kind)
            .collect::<Vec<_>>(),
        [FsErrorKind::AlreadyExists]
    );
    let data = fs::read(base.join("published"))?;
    assert!(data == vec![b'a'; 32768] || data == vec![b'b'; 32768]);
    assert_eq!(fs::read_dir(&base)?.count(), 1);
    let mut host = NativeFilesystem::default();
    let path = base.join("link");
    let path = path.to_str().ok_or("non-UTF-8 path")?;
    symlink("missing", path)?;
    assert_eq!(
        host.append(path, b"new", IfAbsent::Create(Access::OwnerOnly))
            .err()
            .map(|e| e.kind()),
        Some(FsErrorKind::AlreadyExists)
    );
    assert!(!base.join("missing").exists());
    fs::write(base.join("missing"), b"first")?;
    host.append(path, b"second", IfAbsent::Create(Access::OwnerOnly))?;
    assert_eq!(fs::read(base.join("missing"))?, b"firstsecond");
    Ok(())
}

#[test]
fn rename_reports_a_missing_source_and_preserves_existing_non_directory_names()
-> Result<(), Box<dyn Error>> {
    let temp = tempfile::tempdir()?;
    let base = fs::canonicalize(temp.path())?;
    let mut host = NativeFilesystem::default();
    let dir = host.open_dir(base.to_str().ok_or("non-UTF-8 path")?)?;
    if !host.supports_rename_in() {
        return Ok(());
    }
    for dest in ["absent", "absent/child"] {
        assert_eq!(
            host.rename_in(dir, "absent", dest).err().map(|e| e.kind()),
            Some(FsErrorKind::NotFound)
        );
    }
    fs::write(base.join("file"), b"original")?;
    fs::hard_link(base.join("file"), base.join("another-name"))?;
    symlink("missing-target", base.join("link"))?;
    for (from, to) in [("file", "file"), ("file", "another-name"), ("link", "link")] {
        assert_eq!(
            host.rename_in(dir, from, to).err().map(|e| e.kind()),
            Some(FsErrorKind::AlreadyExists),
            "{from} to {to}"
        );
    }
    assert_eq!(fs::read(base.join("file"))?, b"original");
    assert_eq!(fs::read(base.join("another-name"))?, b"original");
    assert!(fs::symlink_metadata(base.join("link"))?.is_symlink());
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn linux_held_publication_creates_only_the_final_directory_entry() -> Result<(), Box<dyn Error>> {
    use rustix::fs::inotify::{self, CreateFlags, Reader, WatchFlags};
    use std::mem::MaybeUninit;

    let temporary = tempfile::tempdir()?;
    let path = fs::canonicalize(temporary.path())?;
    let watcher = inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?;
    inotify::add_watch(&watcher, &path, WatchFlags::CREATE)?;
    let mut host = NativeFilesystem::default();
    let directory = host.open_dir(path.to_str().ok_or("non-UTF-8 directory")?)?;
    host.create_new_in(directory, "receipt", b"complete", Access::OwnerOnly)?;
    let occupied = host.create_new_in(directory, "receipt", b"second", Access::OwnerOnly);
    assert_eq!(
        occupied.err().map(|e| e.kind()),
        Some(FsErrorKind::AlreadyExists)
    );
    host.close_dir(directory);
    assert_eq!(fs::read(path.join("receipt"))?, b"complete");

    // inotify retains even an entry created and removed within create_new_in.
    let mut buffer = [MaybeUninit::uninit(); 1024];
    let mut events = Reader::new(&watcher, &mut buffer);
    let mut created = Vec::new();
    loop {
        match events.next() {
            Ok(event) => created.push(
                event
                    .file_name()
                    .ok_or("missing name")?
                    .to_str()?
                    .to_owned(),
            ),
            Err(rustix::io::Errno::AGAIN) => break,
            Err(error) => return Err(error.into()),
        }
    }
    assert_eq!(created, ["receipt"]);
    Ok(())
}

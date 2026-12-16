//! Node-API directory adapter for Node and Bun.
#![deny(unsafe_op_in_unsafe_fn)]

use napi::bindgen_prelude::{BigInt, Either, Uint8Array};
use napi_derive::napi;
use parley_vous::{
    NativeFilesystem,
    port::{Access, ByteWindow, DirHandle, EntryKind, Filesystem, FsError, FsErrorKind},
};

/// Interface revision and compiled target. Check this before constructing a session.
#[napi]
pub fn identity() -> String {
    format!(
        "directories-1:{}:{}",
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

#[napi(object, object_from_js = false)]
pub struct Failure {
    pub failure: String,
    pub message: String,
    pub written: Option<BigInt>,
}

#[napi(object, object_from_js = false)]
pub struct Entry {
    pub kind: String,
    pub modified: BigInt,
    pub len: BigInt,
}

type Reply<T> = Either<T, Failure>;

fn reply<T>(result: Result<T, FsError>) -> Reply<T> {
    match result {
        Ok(value) => Either::A(value),
        Err(error) => {
            let (tag, written) = match error.kind() {
                FsErrorKind::AlreadyExists => ("already-exists", None),
                FsErrorKind::NotFound => ("not-found", None),
                FsErrorKind::NotUnicode => ("not-unicode", None),
                FsErrorKind::InvalidPath => ("invalid-path", None),
                FsErrorKind::ShortWrite { written } => ("short-write", Some(written.into())),
                FsErrorKind::Other => ("other", None),
            };
            Either::B(Failure {
                failure: tag.into(),
                message: error.message().into(),
                written,
            })
        }
    }
}

fn handle(id: u32) -> DirHandle {
    DirHandle::new(id.into())
}

/// A session owns its descriptors. Dropping the session closes any outstanding handles.
#[napi]
#[derive(Default)]
pub struct Directories {
    fs: NativeFilesystem,
}

#[napi]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Node-API converts JS strings and BigInts to owned Rust arguments"
)]
impl Directories {
    #[napi(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    #[napi]
    pub fn supports_rename_in(&self) -> bool {
        self.fs.supports_rename_in()
    }

    #[napi]
    pub fn supports_remove_dir_all_in(&self) -> bool {
        self.fs.supports_remove_dir_all_in()
    }

    #[napi]
    pub fn creates_anchored(&self) -> bool {
        self.fs.creates_anchored()
    }

    #[napi]
    pub fn open(&mut self, path: String, writable: bool) -> Reply<u32> {
        let result = if writable {
            self.fs.open_dir(&path)
        } else {
            self.fs.open_dir_to_read(&path)
        };
        reply(result.and_then(|dir| {
            u32::try_from(dir.get()).map_err(|_| {
                self.fs.close_dir(dir);
                FsError::new(
                    FsErrorKind::Other,
                    "Wasm directory handles exhausted".into(),
                )
            })
        }))
    }

    #[napi]
    pub fn close_dir(&mut self, dir: u32) {
        self.fs.close_dir(handle(dir));
    }

    #[napi]
    pub fn list_dir_in(&self, dir: u32, path: String) -> Reply<Vec<String>> {
        reply(self.fs.list_dir_in(handle(dir), &path))
    }

    #[napi]
    pub fn metadata_in(&self, dir: u32, path: String) -> Reply<Entry> {
        reply(self.fs.metadata_in(handle(dir), &path).map(|meta| {
            Entry {
                kind: match meta.kind() {
                    _ if meta.is_link() => "link",
                    EntryKind::File => "file",
                    EntryKind::Directory => "directory",
                    EntryKind::Other => "other",
                }
                .into(),
                modified: meta.modified().get().into(),
                len: meta.byte_len().into(),
            }
        }))
    }

    #[napi]
    pub fn read_in(&self, dir: u32, path: String) -> Reply<Uint8Array> {
        reply(self.fs.read_in(handle(dir), &path).map(Into::into))
    }

    #[napi]
    pub fn read_at_in(
        &self,
        dir: u32,
        path: String,
        offset: BigInt,
        length: u32,
    ) -> Reply<Uint8Array> {
        let (false, start, true) = offset.get_u64() else {
            return reply(Err(FsError::new(
                FsErrorKind::Other,
                "invalid read offset".into(),
            )));
        };
        reply(
            self.fs
                .read_at_in(handle(dir), &path, ByteWindow::new(start, length))
                .map(Into::into),
        )
    }

    #[napi]
    pub fn create_new_in(
        &mut self,
        dir: u32,
        path: String,
        bytes: &[u8],
        private: bool,
    ) -> Reply<()> {
        let access = if private {
            Access::OwnerOnly
        } else {
            Access::Default
        };
        reply(self.fs.create_new_in(handle(dir), &path, bytes, access))
    }

    #[napi]
    pub fn append_in(&mut self, dir: u32, path: String, bytes: &[u8]) -> Reply<()> {
        reply(self.fs.append_in(handle(dir), &path, bytes))
    }

    #[napi]
    pub fn remove_in(&mut self, dir: u32, path: String) -> Reply<()> {
        reply(self.fs.remove_in(handle(dir), &path))
    }

    #[napi]
    pub fn rename_in(&mut self, dir: u32, from: String, to: String) -> Reply<()> {
        reply(self.fs.rename_in(handle(dir), &from, &to))
    }

    #[napi]
    pub fn remove_dir_all_in(&mut self, dir: u32, path: String) -> Reply<()> {
        reply(self.fs.remove_dir_all_in(handle(dir), &path))
    }
}

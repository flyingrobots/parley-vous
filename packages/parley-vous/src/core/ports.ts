// Types for the host imports declared in wit/parley-vous.wit.
export type FsErrorKind =
  | { tag: "not-found" }
  | { tag: "already-exists" }
  | { tag: "short-write"; written: bigint }
  | { tag: "not-unicode" }
  | { tag: "invalid-path" }
  | { tag: "other" };
export type FsError = { kind: FsErrorKind; message: string };
export type EnvErrorKind = "not-unicode" | "unavailable";
export type EnvError = { kind: EnvErrorKind; message: string };
export type StreamName = "stdout" | "stderr";
export type StreamError = { stream: StreamName; message: string };
export type Access = "default" | "owner-only";
export type IfAbsent = { tag: "fail" } | { tag: "create"; access: Access };
export type EntryKind = "file" | "directory" | "other";
export type FileMetadata = { kind: EntryKind; len: bigint; modified: bigint };
/** What `metadata-in` reports: a symbolic link itself, or anything else. */
export type EntryMetadata = { tag: "entry"; metadata: FileMetadata } | { tag: "link"; modified: bigint };
/** A directory the host holds open: a `u32` the host issued, never 0. */
export type DirHandle = number;
export type ByteWindow = { offset: bigint; maxLen: number };
export type Result<T, E> = { ok: T } | { err: E };
export type Done = Result<null, FsError>;

/** What a host provides: one function per port operation, in the WIT's terms. */
export interface Ports {
  /** Invoke a registered package callback with the exact request bytes. */
  invokeCallback?(slot: number, request: Uint8Array): Uint8Array;
  read(path: string): Result<Uint8Array, FsError>;
  readAt(path: string, window: ByteWindow): Result<Uint8Array, FsError>;
  metadata(path: string): Result<FileMetadata, FsError>;
  listDir(path: string): Result<string[], FsError>;
  canonicalize(path: string): Result<string, FsError>;
  createDirAll(path: string, access: Access): Done;
  createNew(path: string, bytes: Uint8Array, access: Access): Done;
  append(path: string, bytes: Uint8Array, ifAbsent: IfAbsent): Done;
  hardLink(existing: string, created: string): Done;
  removeFile(path: string): Done;
  removeDirAll(path: string): Done;
  write(stream: StreamName, bytes: Uint8Array): Result<null, string>;
  wall(): bigint;
  monotonic(): bigint;
  var(name: string): Result<string | null, EnvError>;
  currentDir(): Result<string, EnvError>;
  homeDir(): Result<string | null, EnvError>;
  fill(len: number): Uint8Array;
  createsAnchored(): boolean;
  openDir(path: string): Result<DirHandle, FsError>;
  closeDir(dir: DirHandle): void;
  createNewIn(dir: DirHandle, relative: string, bytes: Uint8Array, access: Access): Done;
  removeIn(dir: DirHandle, relative: string): Done;
  metadataIn(dir: DirHandle, relative: string): Result<EntryMetadata, FsError>;
  openDirToRead(path: string): Result<DirHandle, FsError>;
  listDirIn(dir: DirHandle, relative: string): Result<string[], FsError>;
  readIn(dir: DirHandle, relative: string): Result<Uint8Array, FsError>;
  appendIn(dir: DirHandle, relative: string, bytes: Uint8Array): Done;
  readAtIn(dir: DirHandle, relative: string, window: ByteWindow): Result<Uint8Array, FsError>;
  renameIn(dir: DirHandle, from: string, to: string): Done;
  removeDirAllIn(dir: DirHandle, relative: string): Done;
  supportsRenameIn(): boolean;
  supportsRemoveDirAllIn(): boolean;
}

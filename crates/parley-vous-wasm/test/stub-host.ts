// Test-only lifts for the probe and conformance interfaces. The production bridge owns the runtime.
import { bindBridge, instantiateRuntime, type Bridge } from "../../../packages/parley-vous/src/core/bridge.ts";
import { ACCESSES, ENTRY_KINDS, ENTRY_METADATA_TAGS, ENV_ERROR_KINDS, FS_ERROR_TAGS, GuestMemory, PREFIX, STREAM_NAMES,
  caseAt, code, exportedFunction, handleBits, i32 } from "../../../packages/parley-vous/src/core/abi.ts";
export * from "../../../packages/parley-vous/src/core/abi.ts";
export type { Bridge } from "../../../packages/parley-vous/src/core/bridge.ts";
import type {
  Access, ByteWindow, DirHandle, Done, EntryMetadata, EnvError, EnvErrorKind,
  FileMetadata, FsError, FsErrorKind, IfAbsent, Ports, Result, StreamError, StreamName,
} from "../../../packages/parley-vous/src/core/ports.ts";
export type * from "../../../packages/parley-vous/src/core/ports.ts";
/** What the probe's `place-receipt` returns. */
export type Placed = { path: string; anchored: boolean };

/** The probe exports, lifted: each returns what the core's port trait returned. */
export interface Probe {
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
  write(stream: StreamName, bytes: Uint8Array): Result<null, StreamError>;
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
  digestTree(root: string): Result<string, FsError>;
  placeReceipt(run: string): Result<Placed, string>;
  /** One run of `tool` that retains the `keep` newest of its receipts: the core's outcome, as its `Debug` prints it. */
  retain(tool: string, keep: bigint, dryRun: boolean): Result<string, string>;
}

/** The conformance exports, lifted. */
export interface Conformance {
  sendKnown(): void;
  expectKnown(): string[];
  knownFsError(kind: string): Done;
  knownMetadata(kind: string): Result<FileMetadata, FsError>;
  knownEntryMetadata(kind: string): Result<EntryMetadata, FsError>;
  knownVar(name: string): Result<string | null, EnvError>;
  knownStreamError(stream: string): Result<null, StreamError>;
}

/** An instance of the module: its three exported interfaces and the size of its memory. */
export interface Core {
  probe: Probe;
  conformance: Conformance;
  bridge: Bridge;
  memoryBytes(): number;
}
function i64(value: unknown, what: string): bigint {
  if (typeof value !== "bigint") throw new Error(`${what} returned ${typeof value}, not an i64`);
  return value;
}

export function liftFsResult<T>(mem: GuestMemory, ret: number, liftOk: (at: number) => T): Result<T, FsError> {
  const v = mem.view();
  if (v.getUint8(ret) === 0) return { ok: liftOk(ret + 8) };
  const tag = caseAt(FS_ERROR_TAGS, v.getUint8(ret + 8), "fs-error-kind");
  const kind: FsErrorKind = tag === "short-write" ? { tag, written: v.getBigUint64(ret + 16, true) } : { tag };
  return { err: { kind, message: mem.stringAt(ret + 24) } };
}

// result<T, env-error>: discriminant at 0, ok payload or error kind at 4, error message at 8.
export function liftEnvResult<T>(mem: GuestMemory, ret: number, liftOk: (at: number) => T): Result<T, EnvError> {
  const v = mem.view();
  if (v.getUint8(ret) === 0) return { ok: liftOk(ret + 4) };
  return { err: { kind: caseAt(ENV_ERROR_KINDS, v.getUint8(ret + 4), "env-error-kind"), message: mem.stringAt(ret + 8) } };
}

export function liftOptionString(mem: GuestMemory, at: number): string | null {
  return mem.view().getUint8(at) === 0 ? null : mem.stringAt(at + 4);
}

export function liftMetadata(mem: GuestMemory, at: number): FileMetadata {
  const v = mem.view();
  return {
    kind: caseAt(ENTRY_KINDS, v.getUint8(at), "entry-kind"),
    len: v.getBigUint64(at + 8, true),
    modified: v.getBigInt64(at + 16, true),
  };
}

export function liftEntryMetadata(mem: GuestMemory, at: number): EntryMetadata {
  const tag = caseAt(ENTRY_METADATA_TAGS, mem.view().getUint8(at), "entry-metadata");
  if (tag === "entry") return { tag, metadata: liftMetadata(mem, at + 8) };
  return { tag, modified: mem.view().getBigInt64(at + 8, true) };
}

export function liftHandle(mem: GuestMemory, at: number): DirHandle {
  return mem.view().getUint32(at, true);
}

// result<placed, string>: discriminant at 0; ok's path at 4 and anchored at 12; err's string at 4.
export function liftPlacedResult(mem: GuestMemory, ret: number): Result<Placed, string> {
  const v = mem.view();
  if (v.getUint8(ret) === 0) return { ok: { path: mem.stringAt(ret + 4), anchored: v.getUint8(ret + 12) !== 0 } };
  return { err: mem.stringAt(ret + 4) };
}

// result<string, string>: discriminant at 0; ok's string and err's at 4.
export function liftStringResult(mem: GuestMemory, ret: number): Result<string, string> {
  const text = mem.stringAt(ret + 4);
  return mem.view().getUint8(ret) === 0 ? { ok: text } : { err: text };
}

export function liftStringList(mem: GuestMemory, at: number): string[] {
  const v = mem.view();
  const ptr = v.getUint32(at, true);
  const len = v.getUint32(at + 4, true);
  return Array.from({ length: len }, (_, i) => mem.stringAt(ptr + i * 8));
}

// result<_, stream-error>: discriminant at 0, stream at 4, message at 8.
export function liftStreamResult(mem: GuestMemory, ret: number): Result<null, StreamError> {
  const v = mem.view();
  if (v.getUint8(ret) === 0) return { ok: null };
  return { err: { stream: caseAt(STREAM_NAMES, v.getUint8(ret + 4), "stream-name"), message: mem.stringAt(ret + 8) } };
}


export function instantiate(module: WebAssembly.Module, ports: Ports): Core {
  const runtime = instantiateRuntime(module, ports);
  const { mem } = runtime;
  const fn = (name: string, iface = "probe") => (...args: (number | bigint)[]) =>
    runtime.enter((exports) => exportedFunction(exports, PREFIX + iface + "#" + name)(...args));
  const call = <T>(iface: string, name: string, args: (number | bigint)[], lift: (ret: number) => T) =>
    runtime.call(iface, name, () => args, lift);
  const viaReturnArea = <T>(name: string, args: (number | bigint)[], lift: (ret: number) => T): T => call("probe", name, args, lift);
  const known = <T>(name: string, args: (number | bigint)[], lift: (ret: number) => T): T => call("conformance", name, args, lift);
  const fsBytes = (ret: number): Result<Uint8Array, FsError> => liftFsResult(mem, ret, (at) => mem.bytesAt(at));
  const fsDone = (ret: number): Done => liftFsResult(mem, ret, () => null);
  const fsHandle = (ret: number): Result<DirHandle, FsError> => liftFsResult(mem, ret, (at) => liftHandle(mem, at));
  const envOption = (ret: number): Result<string | null, EnvError> => liftEnvResult(mem, ret, (at) => liftOptionString(mem, at));

  const probe: Probe = {
    read: (path) => viaReturnArea("read", mem.putString(path), fsBytes),
    readAt: (path, window) =>
      viaReturnArea("read-at", [...mem.putString(path), BigInt.asIntN(64, window.offset), window.maxLen | 0], fsBytes),
    metadata: (path) => viaReturnArea("metadata", mem.putString(path), (ret) => liftFsResult(mem, ret, (at) => liftMetadata(mem, at))),
    listDir: (path) => viaReturnArea("list-dir", mem.putString(path), (ret) => liftFsResult(mem, ret, (at) => liftStringList(mem, at))),
    canonicalize: (path) => viaReturnArea("canonicalize", mem.putString(path), (ret) => liftFsResult(mem, ret, (at) => mem.stringAt(at))),
    createDirAll: (path, access) =>
      viaReturnArea("create-dir-all", [...mem.putString(path), code(ACCESSES, access, "access")], fsDone),
    createNew: (path, bytes, access) =>
      viaReturnArea("create-new", [...mem.putString(path), ...mem.putBytes(bytes), code(ACCESSES, access, "access")], fsDone),
    append: (path, bytes, ifAbsent) => {
      const flat = ifAbsent.tag === "fail" ? [0, 0] : [1, code(ACCESSES, ifAbsent.access, "access")];
      return viaReturnArea("append", [...mem.putString(path), ...mem.putBytes(bytes), ...flat], fsDone);
    },
    hardLink: (existing, created) =>
      viaReturnArea("hard-link", [...mem.putString(existing), ...mem.putString(created)], fsDone),
    removeFile: (path) => viaReturnArea("remove-file", mem.putString(path), fsDone),
    removeDirAll: (path) => viaReturnArea("remove-dir-all", mem.putString(path), fsDone),
    write: (stream, bytes) =>
      viaReturnArea("write", [code(STREAM_NAMES, stream, "stream-name"), ...mem.putBytes(bytes)], (ret) => liftStreamResult(mem, ret)),
    wall: () => i64(fn("wall")(), "wall"),
    monotonic: () => BigInt.asUintN(64, i64(fn("monotonic")(), "monotonic")),
    var: (name) => viaReturnArea("var", mem.putString(name), envOption),
    currentDir: () => viaReturnArea("current-dir", [], (ret) => liftEnvResult(mem, ret, (at) => mem.stringAt(at))),
    homeDir: () => viaReturnArea("home-dir", [], envOption),
    fill: (len) => viaReturnArea("fill", [len | 0], (ret) => mem.bytesAt(ret)),
    createsAnchored: () => i32(fn("creates-anchored")(), "creates-anchored") !== 0,
    openDir: (path) => viaReturnArea("open-dir", mem.putString(path), fsHandle),
    closeDir: (dir) => {
      fn("close-dir")(handleBits(dir));
    },
    createNewIn: (dir, relative, bytes, access) =>
      viaReturnArea("create-new-in", [handleBits(dir), ...mem.putString(relative), ...mem.putBytes(bytes), code(ACCESSES, access, "access")], fsDone),
    removeIn: (dir, relative) => viaReturnArea("remove-in", [handleBits(dir), ...mem.putString(relative)], fsDone),
    metadataIn: (dir, relative) =>
      viaReturnArea("metadata-in", [handleBits(dir), ...mem.putString(relative)], (ret) => liftFsResult(mem, ret, (at) => liftEntryMetadata(mem, at))),
    openDirToRead: (path) => viaReturnArea("open-dir-to-read", mem.putString(path), fsHandle),
    listDirIn: (dir, relative) =>
      viaReturnArea("list-dir-in", [handleBits(dir), ...mem.putString(relative)], (ret) => liftFsResult(mem, ret, (at) => liftStringList(mem, at))),
    readIn: (dir, relative) => viaReturnArea("read-in", [handleBits(dir), ...mem.putString(relative)], fsBytes),
    appendIn: (dir, relative, bytes) =>
      viaReturnArea("append-in", [handleBits(dir), ...mem.putString(relative), ...mem.putBytes(bytes)], fsDone),
    readAtIn: (dir, relative, window) =>
      viaReturnArea("read-at-in", [handleBits(dir), ...mem.putString(relative), BigInt.asIntN(64, window.offset), window.maxLen | 0], fsBytes),
    renameIn: (dir, from, to) => viaReturnArea("rename-in", [handleBits(dir), ...mem.putString(from), ...mem.putString(to)], fsDone),
    removeDirAllIn: (dir, relative) => viaReturnArea("remove-dir-all-in", [handleBits(dir), ...mem.putString(relative)], fsDone),
    supportsRenameIn: () => i32(fn("supports-rename-in")(), "supports-rename-in") !== 0,
    supportsRemoveDirAllIn: () => i32(fn("supports-remove-dir-all-in")(), "supports-remove-dir-all-in") !== 0,
    digestTree: (root) => viaReturnArea("digest-tree", mem.putString(root), (ret) => liftFsResult(mem, ret, (at) => mem.stringAt(at))),
    placeReceipt: (run) => viaReturnArea("place-receipt", mem.putString(run), (ret) => liftPlacedResult(mem, ret)),
    retain: (tool, keep, dryRun) => {
      if (keep < 0n || keep > 0xffff_ffff_ffff_ffffn) throw new Error(`${keep} is not a u64 count`);
      return viaReturnArea("retain", [...mem.putString(tool), BigInt.asIntN(64, keep), dryRun ? 1 : 0], (ret) => liftStringResult(mem, ret));
    },
  };
  const conformance: Conformance = {
    sendKnown: () => {
      fn("send-known", "conformance")();
    },
    expectKnown: () => known("expect-known", [], (ret) => liftStringList(mem, ret)),
    knownFsError: (kind) => known("known-fs-error", mem.putString(kind), fsDone),
    knownMetadata: (kind) => known("known-metadata", mem.putString(kind), (ret) => liftFsResult(mem, ret, (at) => liftMetadata(mem, at))),
    knownEntryMetadata: (kind) =>
      known("known-entry-metadata", mem.putString(kind), (ret) => liftFsResult(mem, ret, (at) => liftEntryMetadata(mem, at))),
    knownVar: (name) => known("known-var", mem.putString(name), envOption),
    knownStreamError: (stream) => known("known-stream-error", mem.putString(stream), (ret) => liftStreamResult(mem, ret)),
  };
  return { probe, conformance, bridge: bindBridge(runtime), memoryBytes: () => mem.view().byteLength };
}

// A host for the core module built from wit/parley-vous.wit, for tests: it provides the 33
// port imports from a `Ports` object, calls the probe, conformance and bridge exports, and lifts and
// lowers the canonical ABI by hand, as an adapter does (flyingrobots/parley-vous#249). Its
// layouts and codes are Table 1f's and Table 1g's in docs/ARCHITECTURE.md. Three checks hold
// them: layout.test.ts compares each lowering and lifting with byte images transcribed from
// those tables; the conformance exports compare what crosses with values fixed in the core by
// name; and the probe round trips check transport and ownership. A round trip alone cannot
// catch a wrong code or two swapped fields, because the same wrong table lowers and lifts.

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
/** What the probe's `place-receipt` returns. */
export type Placed = { path: string; anchored: boolean };
export type ByteWindow = { offset: bigint; maxLen: number };
export type Result<T, E> = { ok: T } | { err: E };
export type Done = Result<null, FsError>;

/** What a host provides: one function per port operation, in the WIT's terms. */
export interface Ports {
  /** Invoke a versioned package callback. A missing slot returns an unreadable reply. */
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

/**
 * The bridge exports, lifted (flyingrobots/parley-vous#311): each takes its payloads and returns
 * its result as the bytes of one UTF-8 JSON object, which the host compares or reads with a reader
 * that keeps every number exact, never a lossy one. A run handle is a `u32` the core issued.
 */
export interface Bridge {
  identity(): Uint8Array;
  start(declaration: Uint8Array, configuration: Uint8Array): Uint8Array;
  capture(run: number, request: Uint8Array): Uint8Array;
  uncaught(run: number, request: Uint8Array): Uint8Array;
  input(run: number, request: Uint8Array): Uint8Array;
  emit(run: number, request: Uint8Array): Uint8Array;
  end(run: number, status: number): Uint8Array;
  abort(run: number): Uint8Array;
  close(run: number): Uint8Array;
  read(request: Uint8Array): Uint8Array;
}

/** An instance of the module: its three exported interfaces and the size of its memory. */
export interface Core {
  probe: Probe;
  conformance: Conformance;
  bridge: Bridge;
  memoryBytes(): number;
}

// Integer codes: a case's position in its WIT enum or variant.
export const FS_ERROR_TAGS = ["not-found", "already-exists", "short-write", "not-unicode", "invalid-path", "other"] as const;
export const ENV_ERROR_KINDS: readonly EnvErrorKind[] = ["not-unicode", "unavailable"];
export const STREAM_NAMES: readonly StreamName[] = ["stdout", "stderr"];
export const ACCESSES: readonly Access[] = ["default", "owner-only"];
export const ENTRY_KINDS: readonly EntryKind[] = ["file", "directory", "other"];
export const ENTRY_METADATA_TAGS = ["entry", "link"] as const;

const PREFIX = "parley-vous:core/";
const utf8 = new TextEncoder();
// A string that starts with U+FEFF keeps it: the default decoder would drop it as a byte-order mark.
const strictUtf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

type WasmFunction = (...args: (number | bigint)[]) => unknown;

function exportedFunction(exports: WebAssembly.Exports, name: string): WasmFunction {
  const value = exports[name];
  if (typeof value !== "function") throw new Error(`the module does not export the function ${name}`);
  return value as WasmFunction; // checked: typeof is "function"
}

function i32(value: unknown, what: string): number {
  if (typeof value !== "number") throw new Error(`${what} returned ${typeof value}, not an i32`);
  return value;
}

function i64(value: unknown, what: string): bigint {
  if (typeof value !== "bigint") throw new Error(`${what} returned ${typeof value}, not an i64`);
  return value;
}

export function code<T>(cases: readonly T[], value: T, what: string): number {
  const index = cases.indexOf(value);
  if (index < 0) throw new Error(`${String(value)} is not a ${what}`);
  return index;
}

export function caseAt<T>(cases: readonly T[], index: number, what: string): T {
  const value = cases[index];
  if (value === undefined) throw new Error(`${index} is not a ${what} code`);
  return value;
}

/** The guest's linear memory, re-read on every access because a call may grow it. */
export class GuestMemory {
  constructor(
    private readonly memory: () => WebAssembly.Memory,
    private readonly realloc: () => WasmFunction,
  ) {}

  view(): DataView {
    return new DataView(this.memory().buffer);
  }

  /** Allocates in the guest through `cabi_realloc`; size 0 returns a non-null aligned pointer. */
  alloc(size: number, align: number): number {
    return i32(this.realloc()(0, 0, align, size), "cabi_realloc");
  }

  putBytes(bytes: Uint8Array): [number, number] {
    const ptr = this.alloc(bytes.length, 1);
    new Uint8Array(this.memory().buffer).set(bytes, ptr);
    return [ptr, bytes.length];
  }

  putString(text: string): [number, number] {
    return this.putBytes(utf8.encode(text));
  }

  putStringList(items: string[]): [number, number] {
    const ptr = this.alloc(items.length * 8, 4);
    items.forEach((item, i) => {
      const [p, n] = this.putString(item);
      const v = this.view();
      v.setUint32(ptr + i * 8, p, true);
      v.setUint32(ptr + i * 8 + 4, n, true);
    });
    return [ptr, items.length];
  }

  bytes(ptr: number, len: number): Uint8Array {
    return new Uint8Array(this.memory().buffer).slice(ptr, ptr + len);
  }

  string(ptr: number, len: number): string {
    return strictUtf8.decode(this.bytes(ptr, len));
  }

  bytesAt(at: number): Uint8Array {
    const v = this.view();
    return this.bytes(v.getUint32(at, true), v.getUint32(at + 4, true));
  }

  stringAt(at: number): string {
    const v = this.view();
    return this.string(v.getUint32(at, true), v.getUint32(at + 4, true));
  }

  setPair(at: number, [ptr, len]: [number, number]): void {
    const v = this.view();
    v.setUint32(at, ptr, true);
    v.setUint32(at + 4, len, true);
  }
}

// result<T, fs-error>: 32 bytes, align 8. Discriminant at 0; the ok payload at 8; the error's
// kind code at 8, short-write's u64 at 16 and the message's pointer and length at 24 and 28.
export function lowerFsResult<T>(mem: GuestMemory, ret: number, result: Result<T, FsError>, lowerOk: (at: number, ok: T) => void): void {
  if ("ok" in result) {
    mem.view().setUint8(ret, 0);
    lowerOk(ret + 8, result.ok);
    return;
  }
  const message = mem.putString(result.err.message);
  const v = mem.view();
  v.setUint8(ret, 1);
  v.setUint8(ret + 8, code(FS_ERROR_TAGS, result.err.kind.tag, "fs-error-kind"));
  v.setBigUint64(ret + 16, result.err.kind.tag === "short-write" ? result.err.kind.written : 0n, true);
  mem.setPair(ret + 24, message);
}

export function liftFsResult<T>(mem: GuestMemory, ret: number, liftOk: (at: number) => T): Result<T, FsError> {
  const v = mem.view();
  if (v.getUint8(ret) === 0) return { ok: liftOk(ret + 8) };
  const tag = caseAt(FS_ERROR_TAGS, v.getUint8(ret + 8), "fs-error-kind");
  const kind: FsErrorKind = tag === "short-write" ? { tag, written: v.getBigUint64(ret + 16, true) } : { tag };
  return { err: { kind, message: mem.stringAt(ret + 24) } };
}

// result<T, env-error> and result<_, string>-like results: align 4. Discriminant at 0; the ok
// payload at 4; env-error's kind code at 4 and its message at 8.
export function lowerEnvResult<T>(mem: GuestMemory, ret: number, result: Result<T, EnvError>, lowerOk: (at: number, ok: T) => void): void {
  if ("ok" in result) {
    mem.view().setUint8(ret, 0);
    lowerOk(ret + 4, result.ok);
    return;
  }
  const message = mem.putString(result.err.message);
  const v = mem.view();
  v.setUint8(ret, 1);
  v.setUint8(ret + 4, code(ENV_ERROR_KINDS, result.err.kind, "env-error-kind"));
  mem.setPair(ret + 8, message);
}

export function liftEnvResult<T>(mem: GuestMemory, ret: number, liftOk: (at: number) => T): Result<T, EnvError> {
  const v = mem.view();
  if (v.getUint8(ret) === 0) return { ok: liftOk(ret + 4) };
  return { err: { kind: caseAt(ENV_ERROR_KINDS, v.getUint8(ret + 4), "env-error-kind"), message: mem.stringAt(ret + 8) } };
}

// option<string>: discriminant at 0, the string at 4.
export function lowerOptionString(mem: GuestMemory, at: number, value: string | null): void {
  if (value === null) {
    mem.view().setUint8(at, 0);
    return;
  }
  const pair = mem.putString(value);
  mem.view().setUint8(at, 1);
  mem.setPair(at + 4, pair);
}

export function liftOptionString(mem: GuestMemory, at: number): string | null {
  return mem.view().getUint8(at) === 0 ? null : mem.stringAt(at + 4);
}

export function lowerMetadata(mem: GuestMemory, at: number, ok: FileMetadata): void {
  const v = mem.view();
  v.setUint8(at, code(ENTRY_KINDS, ok.kind, "entry-kind"));
  v.setBigUint64(at + 8, ok.len, true);
  v.setBigInt64(at + 16, ok.modified, true);
}

export function liftMetadata(mem: GuestMemory, at: number): FileMetadata {
  const v = mem.view();
  return {
    kind: caseAt(ENTRY_KINDS, v.getUint8(at), "entry-kind"),
    len: v.getBigUint64(at + 8, true),
    modified: v.getBigInt64(at + 16, true),
  };
}

// entry-metadata, inside a result<entry-metadata, fs-error>'s ok at 8: its case at 0, `entry`'s
// file-metadata at 8 and `link`'s s64 at 8.
export function lowerEntryMetadata(mem: GuestMemory, at: number, ok: EntryMetadata): void {
  const v = mem.view();
  v.setUint8(at, code(ENTRY_METADATA_TAGS, ok.tag, "entry-metadata"));
  if (ok.tag === "entry") lowerMetadata(mem, at + 8, ok.metadata);
  else v.setBigInt64(at + 8, ok.modified, true);
}

export function liftEntryMetadata(mem: GuestMemory, at: number): EntryMetadata {
  const tag = caseAt(ENTRY_METADATA_TAGS, mem.view().getUint8(at), "entry-metadata");
  if (tag === "entry") return { tag, metadata: liftMetadata(mem, at + 8) };
  return { tag, modified: mem.view().getBigInt64(at + 8, true) };
}

/** A handle as the host lowers it: a `u32`, refused before it is lowered if it is not one. */
export function handleBits(dir: DirHandle): number {
  if (!Number.isInteger(dir) || dir < 0 || dir > 0xffff_ffff) throw new Error(`${dir} is not a u32 directory handle`);
  return dir | 0;
}

/** A run handle or an exit status as the host lowers it, refused before it is lowered if it is not a `u32` or a `u8`. */
export function unsignedBits(value: number, bits: 8 | 32, what: string): number {
  if (!Number.isInteger(value) || value < 0 || value > 2 ** bits - 1) throw new Error(`${value} is not a u${bits} ${what}`);
  return value | 0;
}

// dir-handle, inside a result<dir-handle, fs-error>'s ok at 8: a u32.
export function lowerHandle(mem: GuestMemory, at: number, dir: DirHandle): void {
  mem.view().setUint32(at, handleBits(dir) >>> 0, true);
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

// result<_, string>: discriminant at 0, the message at 4.
export function lowerStringErrorResult(mem: GuestMemory, ret: number, result: Result<null, string>): void {
  if ("ok" in result) {
    mem.view().setUint8(ret, 0);
    return;
  }
  const message = mem.putString(result.err);
  mem.view().setUint8(ret, 1);
  mem.setPair(ret + 4, message);
}

// result<_, stream-error>: discriminant at 0, the stream's code at 4, the message at 8.
export function liftStreamResult(mem: GuestMemory, ret: number): Result<null, StreamError> {
  const v = mem.view();
  if (v.getUint8(ret) === 0) return { ok: null };
  return { err: { stream: caseAt(STREAM_NAMES, v.getUint8(ret + 4), "stream-name"), message: mem.stringAt(ret + 8) } };
}

const lowerNothing = (): void => {};

export function ifAbsentFrom(tag: number, payload: number): IfAbsent {
  if (tag === 0) return { tag: "fail" };
  if (tag === 1) return { tag: "create", access: caseAt(ACCESSES, payload, "access") };
  throw new Error(`${tag} is not an if-absent code`);
}

function hostImports(mem: GuestMemory, ports: Ports): WebAssembly.Imports {
  const str = (ptr: number, len: number): string => mem.string(ptr, len);
  const fsDone = (ret: number, result: Done): void => lowerFsResult(mem, ret, result, lowerNothing);
  const fsBytes = (ret: number, result: Result<Uint8Array, FsError>): void =>
    lowerFsResult(mem, ret, result, (at, ok) => mem.setPair(at, mem.putBytes(ok)));
  return {
    [`${PREFIX}filesystem`]: {
      read: (p: number, n: number, ret: number) => fsBytes(ret, ports.read(str(p, n))),
      "read-at": (p: number, n: number, offset: bigint, maxLen: number, ret: number) =>
        fsBytes(ret, ports.readAt(str(p, n), { offset: BigInt.asUintN(64, offset), maxLen: maxLen >>> 0 })),
      metadata: (p: number, n: number, ret: number) =>
        lowerFsResult(mem, ret, ports.metadata(str(p, n)), (at, ok) => lowerMetadata(mem, at, ok)),
      "list-dir": (p: number, n: number, ret: number) =>
        lowerFsResult(mem, ret, ports.listDir(str(p, n)), (at, ok) => mem.setPair(at, mem.putStringList(ok))),
      canonicalize: (p: number, n: number, ret: number) =>
        lowerFsResult(mem, ret, ports.canonicalize(str(p, n)), (at, ok) => mem.setPair(at, mem.putString(ok))),
      "create-dir-all": (p: number, n: number, access: number, ret: number) =>
        fsDone(ret, ports.createDirAll(str(p, n), caseAt(ACCESSES, access, "access"))),
      "create-new": (p: number, n: number, bp: number, bn: number, access: number, ret: number) =>
        fsDone(ret, ports.createNew(str(p, n), mem.bytes(bp, bn), caseAt(ACCESSES, access, "access"))),
      append: (p: number, n: number, bp: number, bn: number, tag: number, payload: number, ret: number) =>
        fsDone(ret, ports.append(str(p, n), mem.bytes(bp, bn), ifAbsentFrom(tag, payload))),
      "hard-link": (ep: number, en: number, np: number, nn: number, ret: number) =>
        fsDone(ret, ports.hardLink(str(ep, en), str(np, nn))),
      "remove-file": (p: number, n: number, ret: number) => fsDone(ret, ports.removeFile(str(p, n))),
      "remove-dir-all": (p: number, n: number, ret: number) => fsDone(ret, ports.removeDirAll(str(p, n))),
      "creates-anchored": () => (ports.createsAnchored() ? 1 : 0),
      "open-dir": (p: number, n: number, ret: number) =>
        lowerFsResult(mem, ret, ports.openDir(str(p, n)), (at, ok) => lowerHandle(mem, at, ok)),
      "close-dir": (dir: number) => ports.closeDir(dir >>> 0),
      "create-new-in": (dir: number, p: number, n: number, bp: number, bn: number, access: number, ret: number) =>
        fsDone(ret, ports.createNewIn(dir >>> 0, str(p, n), mem.bytes(bp, bn), caseAt(ACCESSES, access, "access"))),
      "remove-in": (dir: number, p: number, n: number, ret: number) => fsDone(ret, ports.removeIn(dir >>> 0, str(p, n))),
      "metadata-in": (dir: number, p: number, n: number, ret: number) =>
        lowerFsResult(mem, ret, ports.metadataIn(dir >>> 0, str(p, n)), (at, ok) => lowerEntryMetadata(mem, at, ok)),
      "open-dir-to-read": (p: number, n: number, ret: number) =>
        lowerFsResult(mem, ret, ports.openDirToRead(str(p, n)), (at, ok) => lowerHandle(mem, at, ok)),
      "list-dir-in": (dir: number, p: number, n: number, ret: number) =>
        lowerFsResult(mem, ret, ports.listDirIn(dir >>> 0, str(p, n)), (at, ok) => mem.setPair(at, mem.putStringList(ok))),
      "read-in": (dir: number, p: number, n: number, ret: number) => fsBytes(ret, ports.readIn(dir >>> 0, str(p, n))),
      "append-in": (dir: number, p: number, n: number, bp: number, bn: number, ret: number) =>
        fsDone(ret, ports.appendIn(dir >>> 0, str(p, n), mem.bytes(bp, bn))),
      "read-at-in": (dir: number, p: number, n: number, offset: bigint, maxLen: number, ret: number) =>
        fsBytes(ret, ports.readAtIn(dir >>> 0, str(p, n), { offset: BigInt.asUintN(64, offset), maxLen: maxLen >>> 0 })),
      "rename-in": (dir: number, fp: number, fn: number, tp: number, tn: number, ret: number) =>
        fsDone(ret, ports.renameIn(dir >>> 0, str(fp, fn), str(tp, tn))),
      "remove-dir-all-in": (dir: number, p: number, n: number, ret: number) => fsDone(ret, ports.removeDirAllIn(dir >>> 0, str(p, n))),
      "supports-rename-in": () => (ports.supportsRenameIn() ? 1 : 0),
      "supports-remove-dir-all-in": () => (ports.supportsRemoveDirAllIn() ? 1 : 0),
    },
    [`${PREFIX}streams`]: {
      // result<_, string>: discriminant at 0, the message at 4.
      write: (stream: number, bp: number, bn: number, ret: number) =>
        lowerStringErrorResult(mem, ret, ports.write(caseAt(STREAM_NAMES, stream, "stream-name"), mem.bytes(bp, bn))),
    },
    [`${PREFIX}clock`]: {
      wall: () => BigInt.asIntN(64, ports.wall()),
      monotonic: () => BigInt.asIntN(64, ports.monotonic()),
    },
    [`${PREFIX}environment`]: {
      var: (p: number, n: number, ret: number) =>
        lowerEnvResult(mem, ret, ports.var(str(p, n)), (at, ok) => lowerOptionString(mem, at, ok)),
      "current-dir": (ret: number) =>
        lowerEnvResult(mem, ret, ports.currentDir(), (at, ok) => mem.setPair(at, mem.putString(ok))),
      "home-dir": (ret: number) =>
        lowerEnvResult(mem, ret, ports.homeDir(), (at, ok) => lowerOptionString(mem, at, ok)),
    },
    [`${PREFIX}callbacks`]: {
      invoke: (slot: number, ptr: number, len: number, ret: number) => {
        const reply = ports.invokeCallback?.(slot >>> 0, mem.bytes(ptr, len)) ?? new Uint8Array();
        mem.setPair(ret, mem.putBytes(reply));
      },
    },
    [`${PREFIX}randomness`]: {
      fill: (len: number, ret: number) => mem.setPair(ret, mem.putBytes(ports.fill(len >>> 0))),
    },
  };
}

/**
 * Instantiates `module` with `ports` as its imports. A trap, or a throw out of a port, leaves the
 * instance unusable: instantiate again.
 */
export function instantiate(module: WebAssembly.Module, ports: Ports): Core {
  let exports: WebAssembly.Exports | undefined;
  const live = (): WebAssembly.Exports => {
    if (exports === undefined) throw new Error("the instance is not ready");
    return exports;
  };
  const memory = (): WebAssembly.Memory => {
    const value = live().memory;
    if (!(value instanceof WebAssembly.Memory)) throw new Error("the module exports no memory");
    return value;
  };
  const mem = new GuestMemory(memory, () => exportedFunction(live(), "cabi_realloc"));
  exports = new WebAssembly.Instance(module, hostImports(mem, ports)).exports;

  const fn = (name: string, iface = "probe"): WasmFunction => exportedFunction(live(), `${PREFIX}${iface}#${name}`);
  // Calls an export that returns through a return area, lifts its result, then lets the guest
  // free what the result owns: post-return, exactly once, before any other call.
  const call = <T>(iface: string, name: string, args: (number | bigint)[], lift: (ret: number) => T): T => {
    const ret = i32(fn(name, iface)(...args), name);
    const value = lift(ret);
    exportedFunction(live(), `cabi_post_${PREFIX}${iface}#${name}`)(ret);
    return value;
  };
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
  // Every bridge export returns a list<u8> through a return area: its pointer at 0, its length at 4.
  const viaBridge = (name: string, args: (number | bigint)[]): Uint8Array => call("bridge", name, args, (ret) => mem.bytesAt(ret));
  const run = (handle: number): number => unsignedBits(handle, 32, "run handle");
  const bridge: Bridge = {
    identity: () => viaBridge("identity", []),
    start: (declaration, configuration) => viaBridge("start", [...mem.putBytes(declaration), ...mem.putBytes(configuration)]),
    capture: (handle, request) => viaBridge("capture", [run(handle), ...mem.putBytes(request)]),
    uncaught: (handle, request) => viaBridge("uncaught", [run(handle), ...mem.putBytes(request)]),
    input: (handle, request) => viaBridge("input", [run(handle), ...mem.putBytes(request)]),
    emit: (handle, request) => viaBridge("emit", [run(handle), ...mem.putBytes(request)]),
    end: (handle, status) => viaBridge("end", [run(handle), unsignedBits(status, 8, "exit status")]),
    abort: (handle) => viaBridge("abort", [run(handle)]),
    close: (handle) => viaBridge("close", [run(handle)]),
    read: (request) => viaBridge("read", mem.putBytes(request)),
  };
  return { probe, conformance, bridge, memoryBytes: () => memory().buffer.byteLength };
}

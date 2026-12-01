// A host for the core module built from wit/parley-vous.wit, for tests: it provides the 18
// port imports from a `Ports` object, calls the probe and conformance exports, and lifts and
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
export type ByteWindow = { offset: bigint; maxLen: number };
export type Result<T, E> = { ok: T } | { err: E };
export type Done = Result<null, FsError>;

/** What a host provides: one function per port operation, in the WIT's terms. */
export interface Ports {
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
}

/** The conformance exports, lifted. */
export interface Conformance {
  sendKnown(): void;
  expectKnown(): string[];
  knownFsError(kind: string): Done;
  knownMetadata(kind: string): Result<FileMetadata, FsError>;
  knownVar(name: string): Result<string | null, EnvError>;
  knownStreamError(stream: string): Result<null, StreamError>;
}

/** An instance of the module: its two exported interfaces and the size of its memory. */
export interface Core {
  probe: Probe;
  conformance: Conformance;
  memoryBytes(): number;
}

// Integer codes: a case's position in its WIT enum or variant.
export const FS_ERROR_TAGS = ["not-found", "already-exists", "short-write", "not-unicode", "invalid-path", "other"] as const;
export const ENV_ERROR_KINDS: readonly EnvErrorKind[] = ["not-unicode", "unavailable"];
export const STREAM_NAMES: readonly StreamName[] = ["stdout", "stderr"];
export const ACCESSES: readonly Access[] = ["default", "owner-only"];
export const ENTRY_KINDS: readonly EntryKind[] = ["file", "directory", "other"];

const PREFIX = "parley-vous:core/";
const utf8 = new TextEncoder();
const strictUtf8 = new TextDecoder("utf-8", { fatal: true });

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
  };
  const conformance: Conformance = {
    sendKnown: () => {
      fn("send-known", "conformance")();
    },
    expectKnown: () => known("expect-known", [], (ret) => liftStringList(mem, ret)),
    knownFsError: (kind) => known("known-fs-error", mem.putString(kind), fsDone),
    knownMetadata: (kind) => known("known-metadata", mem.putString(kind), (ret) => liftFsResult(mem, ret, (at) => liftMetadata(mem, at))),
    knownVar: (name) => known("known-var", mem.putString(name), envOption),
    knownStreamError: (stream) => known("known-stream-error", mem.putString(stream), (ret) => liftStreamResult(mem, ret)),
  };
  return { probe, conformance, memoryBytes: () => memory().buffer.byteLength };
}

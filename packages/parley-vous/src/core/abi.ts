// Canonical ABI memory and host imports for wit/parley-vous.wit.
import type { Access, DirHandle, Done, EntryKind, EntryMetadata, EnvError, EnvErrorKind, FileMetadata, FsError, IfAbsent, Ports, Result, StreamName } from "./ports.ts";

// Integer codes: a case's position in its WIT enum or variant.
export const FS_ERROR_TAGS = ["not-found", "already-exists", "short-write", "not-unicode", "invalid-path", "other"] as const;
export const ENV_ERROR_KINDS: readonly EnvErrorKind[] = ["not-unicode", "unavailable"];
export const STREAM_NAMES: readonly StreamName[] = ["stdout", "stderr"];
export const ACCESSES: readonly Access[] = ["default", "owner-only"];
export const ENTRY_KINDS: readonly EntryKind[] = ["file", "directory", "other"];
export const ENTRY_METADATA_TAGS = ["entry", "link"] as const;

export const PREFIX = "parley-vous:core/";
const utf8 = new TextEncoder();
// A string that starts with U+FEFF keeps it: the default decoder would drop it as a byte-order mark.
const strictUtf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

type WasmFunction = (...args: (number | bigint)[]) => unknown;

export function exportedFunction(exports: WebAssembly.Exports, name: string): WasmFunction {
  const value = exports[name];
  if (typeof value !== "function") throw new Error(`the module does not export the function ${name}`);
  return value as WasmFunction; // checked: typeof is "function"
}

export function i32(value: unknown, what: string): number {
  if (typeof value !== "number") throw new Error(`${what} returned ${typeof value}, not an i32`);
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
  private readonly memory: () => WebAssembly.Memory;
  private readonly realloc: () => WasmFunction;

  constructor(memory: () => WebAssembly.Memory, realloc: () => WasmFunction) {
    this.memory = memory;
    this.realloc = realloc;
  }

  view(): DataView {
    return new DataView(this.memory().buffer);
  }

  /** Allocates in the guest through `cabi_realloc`; size 0 returns a non-null aligned pointer. */
  alloc(size: number, align: number): number {
    return i32(this.realloc()(0, 0, align, size), "cabi_realloc") >>> 0;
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
    return new Uint8Array(this.memory().buffer, ptr >>> 0, len >>> 0).slice();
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
    at >>>= 0;
    const v = this.view();
    v.setUint32(at, ptr, true);
    v.setUint32(at + 4, len, true);
  }
}

// result<T, fs-error>: 32 bytes, align 8. Discriminant at 0; the ok payload at 8; the error's
// kind code at 8, short-write's u64 at 16 and the message's pointer and length at 24 and 28.
export function lowerFsResult<T>(mem: GuestMemory, ret: number, result: Result<T, FsError>, lowerOk: (at: number, ok: T) => void): void {
  ret >>>= 0;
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

// result<T, env-error>: discriminant at 0, ok payload or error kind at 4, error message at 8.
export function lowerEnvResult<T>(mem: GuestMemory, ret: number, result: Result<T, EnvError>, lowerOk: (at: number, ok: T) => void): void {
  ret >>>= 0;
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

export function lowerMetadata(mem: GuestMemory, at: number, ok: FileMetadata): void {
  const v = mem.view();
  v.setUint8(at, code(ENTRY_KINDS, ok.kind, "entry-kind"));
  v.setBigUint64(at + 8, ok.len, true);
  v.setBigInt64(at + 16, ok.modified, true);
}

// entry-metadata, inside a result<entry-metadata, fs-error>'s ok at 8: its case at 0, `entry`'s
// file-metadata at 8 and `link`'s s64 at 8.
export function lowerEntryMetadata(mem: GuestMemory, at: number, ok: EntryMetadata): void {
  const v = mem.view();
  v.setUint8(at, code(ENTRY_METADATA_TAGS, ok.tag, "entry-metadata"));
  if (ok.tag === "entry") lowerMetadata(mem, at + 8, ok.metadata);
  else v.setBigInt64(at + 8, ok.modified, true);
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

export function lowerStringErrorResult(mem: GuestMemory, ret: number, result: Result<null, string>): void {
  ret >>>= 0;
  if ("ok" in result) {
    mem.view().setUint8(ret, 0);
    return;
  }
  const message = mem.putString(result.err);
  mem.view().setUint8(ret, 1);
  mem.setPair(ret + 4, message);
}

const lowerNothing = (): void => {};

export function ifAbsentFrom(tag: number, payload: number): IfAbsent {
  if (tag === 0) return { tag: "fail" };
  if (tag === 1) return { tag: "create", access: caseAt(ACCESSES, payload, "access") };
  throw new Error(`${tag} is not an if-absent code`);
}

export function hostImports(mem: GuestMemory, ports: Ports): WebAssembly.Imports {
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

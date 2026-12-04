// The port implementation a stub host gives the module to act on a real filesystem through Bun's
// `node:fs` (flyingrobots/parley-vous#309). `node:fs` has no `openat`: it can open a directory but
// cannot resolve a name beneath the descriptor, so it cannot keep the containment obligation of
// the trait's directory-handle operations. So this host reports only what it can do: it answers
// `creates-anchored` with false, refuses `open-dir`, `open-dir-to-read` and every `-in` operation
// with `other`, as the trait's defaults do, and applies the secure-path rule in `create-new` and
// `append`, as `Filesystem::creates_anchored` requires of a host that creates by path. Its
// environment is what the test gives it, so a run's placement reads no real variable.

import {
  closeSync,
  constants,
  linkSync,
  lstatSync,
  mkdirSync,
  openSync,
  readdirSync,
  readFileSync,
  readSync,
  realpathSync,
  rmSync,
  statSync,
  unlinkSync,
  writeSync,
} from "node:fs";
import { randomFillSync } from "node:crypto";
import type { Access, ByteWindow, DirHandle, Done, EntryMetadata, FileMetadata, FsError, IfAbsent, Ports, Result } from "./stub-host.ts";

const strictUtf8 = new TextDecoder("utf-8", { fatal: true });
const FILE_MODE: Record<Access, number> = { default: 0o666, "owner-only": 0o600 };
const DIR_MODE: Record<Access, number> = { default: 0o777, "owner-only": 0o700 };
const STICKY = 0o1000;

/** An operation's refusal, carried out of a walk as the error it returns. */
class Refused extends Error {
  constructor(readonly error: FsError) {
    super(error.message);
  }
}

const other = (message: string): Refused => new Refused({ kind: { tag: "other" }, message });

function errnoCode(error: unknown): string | undefined {
  if (typeof error === "object" && error !== null && "code" in error && typeof error.code === "string") return error.code;
  return undefined;
}

/** The port's error for a thrown one: the kinds the trait names, else `other`. */
function fsError(error: unknown): FsError {
  if (error instanceof Refused) return error.error;
  const message = error instanceof Error ? error.message : String(error);
  const code = errnoCode(error);
  if (code === "ENOENT") return { kind: { tag: "not-found" }, message };
  if (code === "EEXIST") return { kind: { tag: "already-exists" }, message };
  return { kind: { tag: "other" }, message };
}

function normalised(path: string): boolean {
  if (path === "/") return true;
  if (!path.startsWith("/") || path.includes("\0")) return false;
  return path.slice(1).split("/").every((name) => name !== "" && name !== "." && name !== "..");
}

function byPath<T>(path: string, act: () => Result<T, FsError>): Result<T, FsError> {
  if (!normalised(path)) return { err: { kind: { tag: "invalid-path" }, message: path } };
  try {
    return act();
  } catch (error) {
    return { err: fsError(error) };
  }
}

function metadataOf(st: { isFile(): boolean; isDirectory(): boolean; size: bigint; mtimeNs: bigint }): FileMetadata {
  const kind = st.isFile() ? "file" : st.isDirectory() ? "directory" : "other";
  return { kind, len: st.size, modified: st.mtimeNs };
}

function parentOf(path: string): string {
  const at = path.lastIndexOf("/");
  return at <= 0 ? "/" : path.slice(0, at);
}

/** Every directory from `/` down to `dir`, each a prefix of it. */
function chain(dir: string): string[] {
  const prefixes = ["/"];
  let at = "";
  for (const name of dir.split("/").filter((n) => n !== "")) {
    at = `${at}/${name}`;
    prefixes.push(at);
  }
  return prefixes;
}

/**
 * The secure-path rule of `Filesystem::creates_anchored`, for a host that creates by path: every
 * directory from the one that holds `path` up to `/`, as named and as resolved, is this user's or
 * root's and not writable by group or other, except a root-owned sticky directory, below which the
 * next must be this user's. A link the path traverses is checked in the directory that holds it,
 * which the named chain covers; the resolved chain covers where the links lead.
 */
function checkSecurePath(path: string): void {
  const user = process.getuid?.() ?? -1;
  const dir = parentOf(path);
  for (const directories of [chain(dir), chain(realpathSync(dir))]) {
    let belowSticky = false;
    for (const at of directories) {
      const st = statSync(at);
      const owner = st.uid;
      const writable = (st.mode & 0o022) !== 0;
      const sticky = (st.mode & STICKY) !== 0;
      if (belowSticky && owner !== user) throw other(`${at} is below a shared directory and not this user's`);
      if (owner !== user && owner !== 0) throw other(`${at} belongs to another user`);
      if (writable && !(owner === 0 && sticky)) throw other(`${at} is writable by group or other`);
      belowSticky = writable;
    }
  }
}

function writeAll(fd: number, bytes: Uint8Array): void {
  let at = 0;
  while (at < bytes.length) at += writeSync(fd, bytes, at, bytes.length - at);
}

const cannot = (what: string): { err: FsError } => ({ err: { kind: { tag: "other" }, message: `this host cannot ${what}` } });

/** The ports over a real filesystem through `node:fs`, which cannot hold a directory open. */
export function nodePorts(options: { cwd: string; env?: Record<string, string>; home?: string | null }): Ports {
  const env = options.env ?? {};
  return {
    read: (path) => byPath(path, () => ({ ok: new Uint8Array(readFileSync(path)) })),
    readAt: (path, window: ByteWindow) =>
      byPath(path, () => {
        const fd = openSync(path, "r");
        try {
          const buffer = new Uint8Array(window.maxLen);
          let got = 0;
          while (got < buffer.length) {
            const n = readSync(fd, buffer, got, buffer.length - got, window.offset + BigInt(got));
            if (n === 0) break;
            got += n;
          }
          return { ok: buffer.slice(0, got) };
        } finally {
          closeSync(fd);
        }
      }),
    metadata: (path) => byPath(path, () => ({ ok: metadataOf(statSync(path, { bigint: true })) })),
    listDir: (path) =>
      byPath<string[]>(path, () => {
        const names: string[] = [];
        for (const raw of readdirSync(path, { encoding: "buffer" })) {
          try {
            names.push(strictUtf8.decode(raw));
          } catch {
            return { err: { kind: { tag: "not-unicode" }, message: path } };
          }
        }
        return { ok: names };
      }),
    canonicalize: (path) => byPath(path, () => ({ ok: realpathSync(path) })),
    createDirAll: (path, access) =>
      byPath(path, () => {
        // Anything in the way, a dangling link included, is `other`: `already-exists` would read
        // as "already a directory".
        try {
          for (const at of chain(path).slice(1)) {
            let exists = true;
            try {
              lstatSync(at);
            } catch (error) {
              if (errnoCode(error) !== "ENOENT") throw error;
              exists = false;
            }
            if (!exists) mkdirSync(at, DIR_MODE[access]);
            else if (!statSync(at).isDirectory()) throw other(`${at} is not a directory`);
          }
          return { ok: null };
        } catch (error) {
          throw error instanceof Refused ? error : other(fsError(error).message);
        }
      }),
    createNew: (path, bytes, access) =>
      byPath(path, () => {
        checkSecurePath(path);
        const fd = openSync(path, constants.O_WRONLY | constants.O_CREAT | constants.O_EXCL | constants.O_NOFOLLOW, FILE_MODE[access]);
        try {
          writeAll(fd, bytes);
        } finally {
          closeSync(fd);
        }
        return { ok: null };
      }),
    append: (path, bytes, ifAbsent: IfAbsent) =>
      byPath(path, () => {
        checkSecurePath(path);
        const write = (fd: number): Done => {
          let written: number;
          try {
            written = writeSync(fd, bytes);
          } finally {
            closeSync(fd);
          }
          return written === bytes.length ? { ok: null } : { err: { kind: { tag: "short-write", written: BigInt(written) }, message: path } };
        };
        const plain = constants.O_WRONLY | constants.O_APPEND;
        if (ifAbsent.tag === "fail") return write(openSync(path, plain));
        for (let attempt = 0; attempt < 2; attempt++) {
          try {
            return write(openSync(path, plain | constants.O_CREAT | constants.O_EXCL | constants.O_NOFOLLOW, FILE_MODE[ifAbsent.access]));
          } catch (error) {
            if (errnoCode(error) !== "EEXIST") throw error;
          }
          try {
            return write(openSync(path, plain));
          } catch (error) {
            if (errnoCode(error) !== "ENOENT") throw error;
            if (lstatSync(path).isSymbolicLink()) return { err: { kind: { tag: "already-exists" }, message: `${path} is a dangling link` } };
          }
        }
        throw other(`${path} changed twice while it was appended to`);
      }),
    hardLink: (existing, created) =>
      normalised(created)
        ? byPath(existing, () => {
            linkSync(existing, created);
            return { ok: null };
          })
        : { err: { kind: { tag: "invalid-path" }, message: created } },
    removeFile: (path) =>
      byPath(path, () => {
        if (lstatSync(path).isDirectory()) throw other(`${path} is a directory`);
        unlinkSync(path);
        return { ok: null };
      }),
    removeDirAll: (path) =>
      byPath(path, () => {
        if (path === "/") throw other("the root is never removed");
        const st = lstatSync(path);
        if (st.isSymbolicLink()) unlinkSync(path);
        else if (st.isDirectory()) rmSync(path, { recursive: true });
        else throw other(`${path} is not a directory`);
        return { ok: null };
      }),
    write: () => ({ ok: null }),
    wall: () => BigInt(Date.now()),
    monotonic: () => process.hrtime.bigint(),
    var: (name) => ({ ok: env[name] ?? null }),
    currentDir: () => ({ ok: options.cwd }),
    homeDir: () => ({ ok: options.home ?? null }),
    fill: (len) => randomFillSync(new Uint8Array(len)),
    createsAnchored: () => false,
    openDir: () => cannot("hold a directory open"),
    closeDir: () => {},
    createNewIn: () => cannot("create a file beneath an open directory"),
    removeIn: () => cannot("remove a file beneath an open directory"),
    metadataIn: (): Result<EntryMetadata, FsError> => cannot("look beneath an open directory"),
    openDirToRead: (): Result<DirHandle, FsError> => cannot("hold a directory open to read"),
    listDirIn: () => cannot("list beneath an open directory"),
    readIn: () => cannot("read beneath an open directory"),
    appendIn: () => cannot("append beneath an open directory"),
  };
}

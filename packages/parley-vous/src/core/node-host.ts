// Node and Bun use node:fs for path operations. When available, a Node-API session
// supplies held directories. Otherwise the host refuses directory-relative operations.
import { directories } from "../../native/directories.mjs";
import {
  closeSync,
  constants,
  fstatSync,
  linkSync,
  lstatSync,
  mkdirSync,
  openSync,
  readdirSync,
  readFileSync,
  readSync,
  readlinkSync,
  realpathSync,
  rmSync,
  statSync,
  unlinkSync,
  writeSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname } from "node:path";
import { writeWholeLine } from "./host-helpers.ts";
import { readClock } from "../write/ulid.ts";
import { fdSink } from "./fd-sink.ts";
import type { Sink } from "../write/run.ts";
import { randomFillSync } from "node:crypto";
import type { Access, ByteWindow, DirHandle, Done, EntryMetadata, FileMetadata, FsError, IfAbsent, Ports, Result } from "./ports.ts";

// A name or a link target is decoded keeping a leading U+FEFF, which is part of the name the
// system follows, where the default decoder would drop it as a byte-order mark.
const strictUtf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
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

function byPath<T>(path: string, act: () => Result<T, FsError>, onError?: (path: string, error: unknown) => void): Result<T, FsError> {
  if (!normalised(path)) return { err: { kind: { tag: "invalid-path" }, message: path } };
  try {
    return act();
  } catch (error) {
    onError?.(path, error);
    return { err: fsError(error) };
  }
}

function metadataOf(st: { isFile(): boolean; isDirectory(): boolean; size: bigint; mtimeNs: bigint }): FileMetadata {
  const kind = st.isFile() ? "file" : st.isDirectory() ? "directory" : "other";
  return { kind, len: st.size, modified: st.mtimeNs };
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

/** What the secure-path walk needs to know of one name, without following it. */
export type PathEntry = { uid: number; mode: number; kind: "directory" | "link" | "other"; dev?: bigint; ino?: bigint };

/** The filesystem as the secure-path walk sees it: injectable, so a test can give it owners. */
export interface PathView {
  /** This process's user. */
  user: number;
  /** What is at `path` itself, a link not followed, or null when nothing is. */
  lstat(path: string): PathEntry | null;
  /** The bytes of the link at `path`, which are what the system follows. */
  readlink(path: string): Uint8Array;
}

const realView = (): PathView => ({
  user: process.getuid?.() ?? -1,
  lstat: (path) => {
    let st;
    try {
      st = lstatSync(path, { bigint: true });
    } catch (error) {
      if (errnoCode(error) === "ENOENT") return null;
      throw error;
    }
    return {
      uid: Number(st.uid),
      mode: Number(st.mode),
      kind: st.isSymbolicLink() ? "link" : st.isDirectory() ? "directory" : "other",
      dev: st.dev,
      ino: st.ino,
    };
  },
  readlink: (path) => new Uint8Array(readlinkSync(path, { encoding: "buffer" })),
});

/** The link expansions one walk allows; the core never relies on more (the port's module docs). */
const MAX_LINKS = 32;

/**
 * Whether a directory passes the rule, given whether the one holding it is a shared sticky
 * directory; true when it is one itself, so the next entry must be this user's.
 */
function directoryPasses(at: string, entry: PathEntry, belowSticky: boolean, user: number): boolean {
  const writable = (entry.mode & 0o022) !== 0;
  if (belowSticky && entry.uid !== user) throw other(`${at} is in a shared directory and not this user's`);
  if (entry.uid !== user && entry.uid !== 0) throw other(`${at} belongs to another user`);
  if (writable && !(entry.uid === 0 && (entry.mode & STICKY) !== 0)) throw other(`${at} is writable by group or other`);
  return writable;
}

type AdmittedTarget = { shared: boolean; dev?: bigint | undefined; ino?: bigint | undefined };

/**
 * The secure-path rule of `Filesystem::creates_anchored`, for a host that creates by path. It walks
 * `path` from `/` one name at a time, as the operating system will resolve it, looking at each
 * name without following it: every directory it passes through is this user's or root's and not
 * writable by group or other, except a root-owned sticky directory (`/tmp`), in which every entry
 * it passes through, a link included, must be this user's (root's, for a link), since the owner
 * of an entry there can replace it. A link is judged in the directory that holds it, which the
 * walk has already checked, and then followed, so the directories it leads through are checked
 * too, however many links there are. With `followFinal`, a link at the last name is followed as
 * well (`append` writes through one); without it, the walk stops at the last name (`create-new`
 * never follows one). A missing last name passes, for an exclusive create; a missing directory on
 * the way is refused with `not-found` before anything is opened, since in a shared directory
 * another user could make it in between. A link target that is not UTF-8 is refused.
 */
export function secureWalk(path: string, followFinal: boolean, view: PathView): void {
  secureWalkTarget(path, followFinal, view);
}

function secureWalkTarget(path: string, followFinal: boolean, view: PathView): AdmittedTarget | null {
  const root = view.lstat("/");
  if (root === null) throw other("there is no /");
  const rootShared = directoryPasses("/", root, false, view.user);
  let at = "/";
  let shared = rootShared;
  const above: { at: string; shared: boolean }[] = [];
  let rest = path.split("/").filter((name) => name !== "");
  let links = 0;
  while (rest.length > 0) {
    const [name = "", ...tail] = rest;
    rest = tail;
    if (name === ".") continue;
    if (name === "..") {
      const up = above.pop();
      if (up !== undefined) ({ at, shared } = up);
      continue;
    }
    const here = at === "/" ? `/${name}` : `${at}/${name}`;
    const entry = view.lstat(here);
    const last = rest.length === 0;
    if (entry === null) {
      // A missing last name is what an exclusive create makes. A missing directory on the way is
      // refused now: in a shared directory another user could make it before the open.
      if (last) return null;
      throw new Refused({ kind: { tag: "not-found" }, message: `${here} does not exist` });
    }
    const owned = entry.uid === view.user || (entry.kind === "link" && entry.uid === 0);
    if (shared && !owned) throw other(`${here} is in a shared directory and not this user's`);
    if (entry.kind === "link") {
      if (last && !followFinal) return { shared, dev: entry.dev, ino: entry.ino };
      if (++links > MAX_LINKS) throw other(`${path} passes through more than ${MAX_LINKS} links`);
      // Read as bytes and refused unless UTF-8: text decoded with replacement would name another
      // path than the one the system follows.
      // A filesystem error reading the link (it vanished since lstat) reaches the error mapper as
      // it is; only the decoding is this walk's refusal.
      const bytes = view.readlink(here);
      let target: string;
      try {
        target = strictUtf8.decode(bytes);
      } catch {
        throw other(`${here} leads to a target that is not UTF-8`);
      }
      if (target.startsWith("/")) {
        above.length = 0;
        at = "/";
        shared = rootShared;
      }
      rest = [...target.split("/").filter((n) => n !== ""), ...rest];
      continue;
    }
    if (entry.kind !== "directory") return { shared, dev: entry.dev, ino: entry.ino };
    const nextShared = directoryPasses(here, entry, shared, view.user);
    if (last) return { shared: nextShared, dev: entry.dev, ino: entry.ino };
    above.push({ at, shared });
    shared = nextShared;
    at = here;
  }
  return { shared, dev: root.dev, ino: root.ino };
}

function checkSecurePath(path: string, followFinal: boolean): void {
  secureWalk(path, followFinal, realView());
}

/** Deliver a core-selected history line with the pathname trust checks used by the Node host. */
export function appendHistorySegment(path: string, line: string, createDirectory: boolean): void {
  if (!normalised(path)) throw new TypeError("invalid history segment path");
  const parent = dirname(path);
  if (createDirectory) {
    for (const directory of chain(parent).slice(1)) {
      checkSecurePath(directory, true);
      try {
        mkdirSync(directory, { mode: 0o700 });
      } catch (error) {
        if (errnoCode(error) !== "EEXIST" || !statSync(directory).isDirectory()) throw error;
      }
    }
  }
  checkSecurePath(path, false);
  const flags = constants.O_WRONLY | constants.O_APPEND | constants.O_CREAT
    | constants.O_NOFOLLOW | constants.O_NONBLOCK;
  const fd = openSync(path, flags, 0o600);
  try {
    if (!fstatSync(fd).isFile()) throw new TypeError("history segment is not a regular file");
    writeWholeLine(fd, line);
  } finally {
    closeSync(fd);
  }
}

function writeAll(fd: number, bytes: Uint8Array): void {
  let at = 0;
  while (at < bytes.length) {
    const remaining = bytes.length - at;
    const written = writeSync(fd, bytes, at, remaining);
    if (written <= 0 || written > remaining) {
      throw new Error(`incomplete write: wrote ${written} of ${remaining} remaining bytes (${at} of ${bytes.length} total)`);
    }
    at += written;
  }
}

const cannot = (what: string): { err: FsError } => ({ err: { kind: { tag: "other" }, message: `this host cannot ${what}` } });

/**
 * The ports over a real filesystem. Two
 * hooks let a test interleave another process with `append`'s create: `beforeCreate` is called
 * with the path before each exclusive create, and `beforeReopen` between that create finding a
 * name and the open of that name.
 */
export function pathPorts(options: {
  cwd: string;
  env?: Record<string, string | undefined>;
  stdout?: Sink;
  stderr?: Sink;
  home?: string | null;
  now?: () => number;
  /** Interleave a competing writer after an absent component was observed. */
  beforeMkdir?: (path: string) => void;
  beforeCreate?: (path: string) => void;
  onReadError?: (path: string, error: unknown) => void;
  beforeReopen?: (path: string) => void;
  /** Override the filesystem view used by secure-path checks (for tests). */
  pathView?: PathView;
}): Ports {
  const env = options.env ?? process.env;
  const sinks = { stdout: options.stdout ?? fdSink(1), stderr: options.stderr ?? fdSink(2) };
  return {
    read: (path) =>
      byPath(path, () => {
        const fd = openSync(path, constants.O_RDONLY | constants.O_NONBLOCK);
        try {
          if (!fstatSync(fd).isFile()) throw other(`${path} is not a regular file`);
          return { ok: new Uint8Array(readFileSync(fd)) };
        } finally {
          closeSync(fd);
        }
      }, options.onReadError),
    readAt: (path, window: ByteWindow) =>
      byPath(path, () => {
        const fd = openSync(path, constants.O_RDONLY | constants.O_NONBLOCK);
        try {
          if (!fstatSync(fd).isFile()) throw other(`${path} is not a regular file`);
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
      }, options.onReadError),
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
    canonicalize: (path) =>
      byPath<string>(path, () => {
        const raw = realpathSync.native(path, { encoding: "buffer" });
        try {
          return { ok: strictUtf8.decode(raw) };
        } catch {
          return { err: { kind: { tag: "not-unicode" }, message: path } };
        }
      }),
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
            if (!exists) {
              checkSecurePath(at, true);
              options.beforeMkdir?.(at);
              try {
                mkdirSync(at, DIR_MODE[access]);
              } catch (error) {
                // Another writer can create the same component between lstat and mkdir.
                if (errnoCode(error) !== "EEXIST" || !lstatSync(at).isDirectory()) throw error;
              }
            } else if (!statSync(at).isDirectory()) throw other(`${at} is not a directory`);
          }
          checkSecurePath(path, true);
          return { ok: null };
        } catch (error) {
          throw error instanceof Refused ? error : other(fsError(error).message);
        }
      }),
    createNew: (path, bytes, access) =>
      byPath(path, () => {
        checkSecurePath(path, false);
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
        // Both `if-absent` cases may open an existing file through a final link, so the walk
        // follows it and checks where it leads.
        const view = options.pathView ?? realView();
        secureWalkTarget(path, true, view);
        const write = (fd: number, verify?: (st: { uid: bigint; dev: bigint; ino: bigint }) => void): Done => {
          let written: number;
          try {
            const st = fstatSync(fd, { bigint: true });
            if (!st.isFile()) throw other(`${path} is not a regular file`);
            verify?.(st);
            written = writeSync(fd, bytes);
          } finally {
            closeSync(fd);
          }
          return written === bytes.length ? { ok: null } : { err: { kind: { tag: "short-write", written: BigInt(written) }, message: path } };
        };
        const plain = constants.O_WRONLY | constants.O_APPEND | constants.O_NONBLOCK;
        if (ifAbsent.tag === "fail") return write(openSync(path, plain));
        for (let attempt = 0; attempt < 2; attempt++) {
          options.beforeCreate?.(path);
          try {
            return write(openSync(path, plain | constants.O_CREAT | constants.O_EXCL | constants.O_NOFOLLOW, FILE_MODE[ifAbsent.access]));
          } catch (error) {
            if (errnoCode(error) !== "EEXIST") throw error;
          }
          options.beforeReopen?.(path);
          const admitted = secureWalkTarget(path, true, view);
          try {
            return write(openSync(path, plain), (st) => {
              if (admitted === null) throw other(`${path} changed while it was opened`);
              if (admitted.shared && Number(st.uid) !== view.user) {
                throw other(`${path} is in a shared directory and not this user's`);
              }
              if (admitted.dev !== undefined && admitted.ino !== undefined && (st.dev !== admitted.dev || st.ino !== admitted.ino)) {
                throw other(`${path} changed while it was opened`);
              }
            });
          } catch (error) {
            if (errnoCode(error) !== "ENOENT") throw error;
            let found;
            try {
              found = lstatSync(path);
            } catch (missing) {
              if (errnoCode(missing) !== "ENOENT") throw missing;
              continue; // removed between the two opens: start again, once
            }
            if (found.isSymbolicLink()) return { err: { kind: { tag: "already-exists" }, message: `${path} is a dangling link` } };
          }
        }
        throw other(`${path} changed twice while it was appended to`);
      }),
    hardLink: (existing, created) =>
      normalised(created)
        ? byPath(existing, () => {
            checkSecurePath(existing, false);
            checkSecurePath(created, false);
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
    write(stream, bytes) {
      try {
        sinks[stream].write(strictUtf8.decode(bytes));
        return { ok: null };
      } catch (error) {
        return { err: error instanceof Error ? error.message : String(error) };
      }
    },
    wall: () => BigInt(readClock(options.now ?? Date.now)),
    monotonic: () => process.hrtime.bigint(),
    var: (name) => ({ ok: env[name] ?? null }),
    currentDir: () => ({ ok: options.cwd }),
    homeDir: () => ({ ok: options.home === undefined ? homedir() : options.home }),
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
    readAtIn: () => cannot("read beneath an open directory"),
    renameIn: () => cannot("rename beneath an open directory"),
    removeDirAllIn: () => cannot("remove a directory beneath an open directory"),
    supportsRenameIn: () => false,
    supportsRemoveDirAllIn: () => false,
  };
}

/** A held-directory session per host, with path-only ports when loading fails. */
export function nodePorts(options: Parameters<typeof pathPorts>[0]): Ports {
  return { ...pathPorts(options), ...directories() };
}

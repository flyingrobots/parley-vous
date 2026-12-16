// The ports a stub host gives the module to run the bridge's transcript (flyingrobots/parley-vous#311):
// the same host `crates/parley-vous-core/tests/bridge_world` gives the core natively, so the core
// takes the same paths and writes the same bytes through both.
//
// - The filesystem is held in memory and path-based: `creates-anchored` is false and every
//   directory-handle operation is refused with `other`, as the trait's defaults do; it answers
//   false to `supports-rename-in` and `supports-remove-dir-all-in`, so it has no retention. It starts with
//   `/` and `/work`; every file and directory is modified at 0.
// - The clock reads WALL and monotonic 0, always.
// - Randomness is xorshift32 (shifts 13, 17, 5) from the state 0x2545F491, one step per byte, each
//   byte the state's low eight bits after its step.
// - The environment has the working directory `/work`, `XDG_STATE_HOME` `/state`, no home, and
//   `PV_UNREADABLE` set to bytes that are not text (`not-unicode`).

import type { Access, ByteWindow, Done, FileMetadata, FsError, IfAbsent, Ports, Result, StreamName } from "./stub-host.ts";

export const WALL = 1_796_181_228_333n;

type Node = { kind: "directory" } | { kind: "file"; bytes: Uint8Array };

const fail = (tag: "not-found" | "already-exists" | "other", message: string): { err: FsError } => ({ err: { kind: { tag }, message } });
const done: Done = { ok: null };
const noHandle = fail("other", "this host cannot hold a directory open");

function parentOf(path: string): string {
  const at = path.lastIndexOf("/");
  return at <= 0 ? "/" : path.slice(0, at);
}

/** The memory host: its ports, and what it holds once a run of calls is over. */
export class MemoryHost {
  readonly nodes = new Map<string, Node>([["/", { kind: "directory" }], ["/work", { kind: "directory" }]]);
  readonly streams: Record<StreamName, Uint8Array[]> = { stdout: [], stderr: [] };
  private state = 0x2545f491;

  /** Every file, as [path, text] sorted by path. */
  files(): [string, string][] {
    const decoder = new TextDecoder("utf-8", { fatal: true });
    return [...this.nodes.entries()]
      .flatMap(([path, node]): [string, string][] => (node.kind === "file" ? [[path, decoder.decode(node.bytes)]] : []))
      .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
  }

  written(stream: StreamName): Uint8Array {
    return Buffer.concat(this.streams[stream]);
  }

  private file(path: string): Result<Uint8Array, FsError> {
    const node = this.nodes.get(path);
    if (node === undefined) return fail("not-found", `${path} does not exist`);
    if (node.kind !== "file") return fail("other", `${path} is a directory`);
    return { ok: node.bytes };
  }

  private creatable(path: string): FsError | null {
    if (this.nodes.has(path)) return { kind: { tag: "already-exists" }, message: `${path} exists` };
    const parent = this.nodes.get(parentOf(path));
    if (parent === undefined) return { kind: { tag: "not-found" }, message: `${parentOf(path)} does not exist` };
    if (parent.kind !== "directory") return { kind: { tag: "other" }, message: `${parentOf(path)} is not a directory` };
    return null;
  }

  ports(): Ports {
    return {
      read: (path) => this.file(path),
      readAt: (path: string, window: ByteWindow) => {
        const bytes = this.file(path);
        if ("err" in bytes) return bytes;
        const start = Number(window.offset);
        return { ok: bytes.ok.slice(start, start + window.maxLen) };
      },
      metadata: (path): Result<FileMetadata, FsError> => {
        const node = this.nodes.get(path);
        if (node === undefined) return fail("not-found", `${path} does not exist`);
        return { ok: { kind: node.kind, len: node.kind === "file" ? BigInt(node.bytes.length) : 0n, modified: 0n } };
      },
      listDir: (path) => {
        const node = this.nodes.get(path);
        if (node === undefined) return fail("not-found", `${path} does not exist`);
        if (node.kind !== "directory") return fail("other", `${path} is not a directory`);
        const prefix = path === "/" ? "/" : `${path}/`;
        const names = [...this.nodes.keys()].filter((p) => p !== path && p.startsWith(prefix) && !p.slice(prefix.length).includes("/"));
        return { ok: names.map((p) => p.slice(prefix.length)) };
      },
      canonicalize: (path) => (this.nodes.has(path) ? { ok: path } : fail("not-found", `${path} does not exist`)),
      createDirAll: (path: string, _access: Access) => {
        const parts = path.split("/").filter((p) => p !== "");
        let at = "";
        for (const part of parts) {
          at = `${at}/${part}`;
          const node = this.nodes.get(at);
          if (node === undefined) this.nodes.set(at, { kind: "directory" });
          else if (node.kind !== "directory") return fail("already-exists", `${at} is a file`);
        }
        return done;
      },
      createNew: (path: string, bytes: Uint8Array, _access: Access) => {
        const refused = this.creatable(path);
        if (refused !== null) return { err: refused };
        this.nodes.set(path, { kind: "file", bytes: bytes.slice() });
        return done;
      },
      append: (path: string, bytes: Uint8Array, ifAbsent: IfAbsent) => {
        const node = this.nodes.get(path);
        if (node === undefined) {
          if (ifAbsent.tag === "fail") return fail("not-found", `${path} does not exist`);
          const refused = this.creatable(path);
          if (refused !== null) return { err: refused };
          this.nodes.set(path, { kind: "file", bytes: bytes.slice() });
          return done;
        }
        if (node.kind !== "file") return fail("other", `${path} is a directory`);
        node.bytes = Buffer.concat([node.bytes, bytes]);
        return done;
      },
      hardLink: (existing, created) => {
        const node = this.nodes.get(existing);
        if (node === undefined) return fail("not-found", `${existing} does not exist`);
        if (node.kind !== "file") return fail("other", `${existing} is a directory`);
        const refused = this.creatable(created);
        if (refused !== null) return { err: refused };
        this.nodes.set(created, node);
        return done;
      },
      removeFile: (path) => {
        const node = this.nodes.get(path);
        if (node === undefined) return fail("not-found", `${path} does not exist`);
        if (node.kind !== "file") return fail("other", `${path} is a directory`);
        this.nodes.delete(path);
        return done;
      },
      removeDirAll: (path) => {
        if (!this.nodes.has(path)) return fail("not-found", `${path} does not exist`);
        for (const p of [...this.nodes.keys()]) if (p === path || p.startsWith(`${path}/`)) this.nodes.delete(p);
        return done;
      },
      write: (stream, bytes) => {
        this.streams[stream].push(bytes.slice());
        return { ok: null };
      },
      wall: () => WALL,
      monotonic: () => 0n,
      var: (name) =>
        name === "PV_UNREADABLE"
          ? { err: { kind: "not-unicode", message: "PV_UNREADABLE is not text" } }
          : { ok: name === "XDG_STATE_HOME" ? "/state" : null },
      currentDir: () => ({ ok: "/work" }),
      homeDir: () => ({ ok: null }),
      fill: (len) => {
        const out = new Uint8Array(len);
        for (let i = 0; i < len; i++) {
          let s = this.state;
          s = (s ^ (s << 13)) >>> 0;
          s = (s ^ (s >>> 17)) >>> 0;
          s = (s ^ (s << 5)) >>> 0;
          this.state = s;
          out[i] = s & 0xff;
        }
        return out;
      },
      createsAnchored: () => false,
      openDir: () => noHandle,
      closeDir: () => {},
      createNewIn: () => noHandle,
      removeIn: () => noHandle,
      metadataIn: () => noHandle,
      openDirToRead: () => noHandle,
      listDirIn: () => noHandle,
      readIn: () => noHandle,
      appendIn: () => noHandle,
      readAtIn: () => noHandle,
      renameIn: () => noHandle,
      removeDirAllIn: () => noHandle,
      supportsRenameIn: () => false,
      supportsRemoveDirAllIn: () => false,
    };
  }
}

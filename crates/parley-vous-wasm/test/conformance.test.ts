// The conformance exports, seen from Bun (flyingrobots/parley-vous#249): known answers fixed in
// the core by Rust variant and field name, which a host whose codes or field order are wrong
// cannot reproduce even when it agrees with itself. Every expected value below is a literal
// transcribed from docs/ARCHITECTURE.md's known-answer tables (Tables 1h, 1i and 1j), never
// computed by the stub host. An adapter runs the same checks through its own lifting and
// lowering, with a recording implementation of its ports.
//
// Runs only when PARLEY_VOUS_WASM_MODULE names the built module (see boundary.test.ts).

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { envPath, missingInput } from "./required.ts";
import { asked, EXPECTED, FIXTURE_CANONICAL, FIXTURE_CURRENT_DIR, FIXTURE_HOME_DIR, FIXTURE_LIST, FIXTURE_METADATA, FIXTURE_METADATA_IN, FIXTURE_MONOTONIC, FIXTURE_OPEN_DIR, FIXTURE_OPEN_DIR_TO_READ, FIXTURE_READ_BYTES, FIXTURE_VAR_SET, FIXTURE_WALL, KNOWN_ENTRY_METADATA, KNOWN_METADATA, KNOWN_VAR_SET, SENT, WRITTEN } from "./known.ts";
import { instantiate, type ByteWindow, type EntryMetadata, type FsError, type FsErrorKind, type Ports } from "./stub-host.ts";

const modulePath = envPath("PARLEY_VOUS_WASM_MODULE");
/** A host that records every call and answers the expect-known fixture of Table 1i. */
function knownHost(): { ports: Ports; calls: unknown[][] } {
  const calls: unknown[][] = [];
  const record = <A extends unknown[], R>(name: string, answer: (...args: A) => R) => (...args: A): R => {
    calls.push([name, ...args]);
    return answer(...args);
  };
  const kinds: Record<string, FsErrorKind> = {
    "not-found": { tag: "not-found" },
    "already-exists": { tag: "already-exists" },
    "short-write": { tag: "short-write", written: WRITTEN },
    "not-unicode": { tag: "not-unicode" },
    "invalid-path": { tag: "invalid-path" },
    other: { tag: "other" },
  };
  const fsErrorFor = (tag: string): FsError => ({ kind: kinds[tag] ?? { tag: "other" }, message: tag });
  // Table 1i: a path under /known/err/ is answered with an error of the kind it names, by every
  // filesystem operation; any other path is answered ok.
  const failing = (path: string): { err: FsError } | null =>
    path.startsWith("/known/err/") ? { err: fsErrorFor(path.slice("/known/err/".length)) } : null;
  const unit = (path: string) => failing(path) ?? { ok: null };
  // Table 1i: a relative name under err/ beneath a handle is answered as a path under /known/err/.
  const failingIn = (relative: string): { err: FsError } | null => failing(`/known/${relative}`);
  const unitIn = (_dir: number, relative: string) => failingIn(relative) ?? { ok: null };
  let currentDirCalls = 0;
  let homeDirCalls = 0;
  let anchoredCalls = 0;
  const ports: Ports = {
    read: record("read", (path: string) => {
      if (path === "/known/bytes") return { ok: new Uint8Array(FIXTURE_READ_BYTES) };
      return failing(path) ?? { ok: new Uint8Array() };
    }),
    readAt: record("readAt", (path: string) => failing(path) ?? { ok: new Uint8Array() }),
    metadata: record("metadata", (path: string) => {
      const error = failing(path);
      if (error !== null) return error;
      const found = (FIXTURE_METADATA as Record<string, { kind: "file" | "directory" | "other"; len: bigint; modified: bigint }>)[path];
      return { ok: found ?? FIXTURE_METADATA["/known/other"] };
    }),
    listDir: record("listDir", (path: string) => failing(path) ?? { ok: FIXTURE_LIST }),
    canonicalize: record("canonicalize", (path: string) => failing(path) ?? { ok: FIXTURE_CANONICAL }),
    createDirAll: record("createDirAll", unit),
    createNew: record("createNew", unit),
    append: record("append", unit),
    hardLink: record("hardLink", (existing: string) => unit(existing)),
    removeFile: record("removeFile", unit),
    removeDirAll: record("removeDirAll", unit),
    write: record("write", (stream: string) => (stream === "stderr" ? { err: "refused" } : { ok: null })),
    wall: record("wall", () => FIXTURE_WALL),
    monotonic: record("monotonic", () => FIXTURE_MONOTONIC),
    var: record("var", (name: string) => {
      if (name === "SET") return { ok: FIXTURE_VAR_SET };
      if (name === "NOT-UNICODE") return { err: { kind: "not-unicode" as const, message: "not-unicode" } };
      if (name === "UNAVAILABLE") return { err: { kind: "unavailable" as const, message: "unavailable" } };
      return { ok: null };
    }),
    // Table 1i: no argument tells these apart, so the answer follows the order of the calls.
    currentDir: record("currentDir", () => {
      const call = currentDirCalls++;
      if (call === 0) return { ok: FIXTURE_CURRENT_DIR };
      if (call === 1) return { err: { kind: "not-unicode" as const, message: "not-unicode" } };
      return { err: { kind: "unavailable" as const, message: "unavailable" } };
    }),
    homeDir: record("homeDir", () => {
      const call = homeDirCalls++;
      if (call === 0) return { ok: null };
      if (call === 1) return { ok: FIXTURE_HOME_DIR };
      if (call === 2) return { err: { kind: "not-unicode" as const, message: "not-unicode" } };
      return { err: { kind: "unavailable" as const, message: "unavailable" } };
    }),
    fill: record("fill", (len: number) => Uint8Array.from({ length: len }, (_, i) => (i + 1) & 255)),
    // Table 1i: true, then false, by the order of the calls.
    createsAnchored: record("createsAnchored", () => anchoredCalls++ === 0),
    openDir: record("openDir", (path: string) => failing(path) ?? { ok: FIXTURE_OPEN_DIR }),
    openDirToRead: record("openDirToRead", (path: string) => failing(path) ?? { ok: FIXTURE_OPEN_DIR_TO_READ }),
    closeDir: record("closeDir", () => {}),
    createNewIn: record("createNewIn", unitIn),
    appendIn: record("appendIn", unitIn),
    removeIn: record("removeIn", unitIn),
    metadataIn: record("metadataIn", (_dir: number, relative: string) => {
      const error = failingIn(relative);
      if (error !== null) return error;
      const found: EntryMetadata = relative === "link" ? FIXTURE_METADATA_IN.link : FIXTURE_METADATA_IN.file;
      return { ok: found };
    }),
    listDirIn: record("listDirIn", (_dir: number, relative: string) => failingIn(relative) ?? { ok: FIXTURE_LIST }),
    readIn: record("readIn", (_dir: number, relative: string) => failingIn(relative) ?? { ok: new Uint8Array(FIXTURE_READ_BYTES) }),
    readAtIn: record("readAtIn", (_dir: number, relative: string, _window: ByteWindow) =>
      failingIn(relative) ?? { ok: new Uint8Array(FIXTURE_READ_BYTES) },
    ),
    // Table 1i: `rename-in` is answered by its `from`.
    renameIn: record("renameIn", (_dir: number, from: string, _to: string) => failingIn(from) ?? { ok: null }),
    removeDirAllIn: record("removeDirAllIn", unitIn),
    // Table 1i: opposite answers, so one bound to the other, or a bool lowered inverted, fails.
    supportsRenameIn: record("supportsRenameIn", () => true),
    supportsRemoveDirAllIn: record("supportsRemoveDirAllIn", () => false),
  };
  return { ports, calls };
}

if (modulePath === undefined) {
  missingInput("PARLEY_VOUS_WASM_MODULE", "the conformance exports");
} else {
  const module = new WebAssembly.Module(readFileSync(modulePath));
  const core = () => {
    const host = knownHost();
    return { ...instantiate(module, host.ports), calls: host.calls };
  };

  describe("send-known: the host lifts each argument the core sends as Table 1h says", () => {
    test("every call arrives with the documented arguments, in order", () => {
      const { conformance, calls } = core();
      conformance.sendKnown();
      // Table 1h: each path names the value the call carries.
      expect(calls).toEqual(SENT);
    });
  });

  describe("expect-known: the core receives each answer of Table 1i as the host meant it", () => {
    test("the core reports no mismatch", () => {
      const { conformance } = core();
      expect(conformance.expectKnown()).toEqual([]);
    });

    test("it asks the documented questions, error branches included, in order", () => {
      const { conformance, calls } = core();
      conformance.expectKnown();
      expect(calls.map(asked)).toEqual(EXPECTED);
    });
  });

  describe("known-*: the host lifts each answer of Table 1j as the core meant it", () => {
    test.each([
      ["not-found", { tag: "not-found" }],
      ["already-exists", { tag: "already-exists" }],
      ["short-write", { tag: "short-write", written: WRITTEN }],
      ["not-unicode", { tag: "not-unicode" }],
      ["invalid-path", { tag: "invalid-path" }],
      ["other", { tag: "other" }],
    ] as [string, FsErrorKind][])("known-fs-error %s", (name, kind) => {
      expect(core().conformance.knownFsError(name)).toEqual({ err: { kind, message: `known ${name}` } });
    });

    test.each(Object.entries(KNOWN_METADATA))("known-metadata %s", (name, metadata) => {
      expect(core().conformance.knownMetadata(name)).toEqual({ ok: metadata });
    });

    test.each(Object.entries(KNOWN_ENTRY_METADATA))("known-entry-metadata %s", (name, metadata) => {
      expect(core().conformance.knownEntryMetadata(name)).toEqual({ ok: metadata });
    });

    test.each([
      ["unset", { ok: null }],
      ["set", { ok: KNOWN_VAR_SET }],
      ["not-unicode", { err: { kind: "not-unicode", message: "known not-unicode" } }],
      ["unavailable", { err: { kind: "unavailable", message: "known unavailable" } }],
    ] as const)("known-var %s", (name, answer) => {
      expect(core().conformance.knownVar(name)).toEqual(answer);
    });

    test.each(["stdout", "stderr"] as const)("known-stream-error %s", (stream) => {
      expect(core().conformance.knownStreamError(stream)).toEqual({ err: { stream, message: `known ${stream}` } });
    });
  });
}

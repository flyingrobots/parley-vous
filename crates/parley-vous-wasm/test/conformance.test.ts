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
import { instantiate, type FsError, type FsErrorKind, type Ports } from "./stub-host.ts";

const modulePath = process.env.PARLEY_VOUS_WASM_MODULE;
const utf8 = new TextEncoder();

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
    "short-write": { tag: "short-write", written: 0x1122334455667788n },
    "not-unicode": { tag: "not-unicode" },
    "invalid-path": { tag: "invalid-path" },
    other: { tag: "other" },
  };
  const fsErrorFor = (tag: string): FsError => ({ kind: kinds[tag] ?? { tag: "other" }, message: tag });
  const ports: Ports = {
    read: record("read", (path: string) => {
      if (path === "/known/bytes") return { ok: new Uint8Array([0, 1, 2, 255]) };
      const tag = path.replace("/known/err/", "");
      return { err: fsErrorFor(tag) };
    }),
    readAt: record("readAt", () => ({ ok: new Uint8Array() })),
    metadata: record("metadata", (path: string) => {
      if (path === "/known/file") return { ok: { kind: "file" as const, len: 0x0102030405060708n, modified: -2n } };
      if (path === "/known/directory") return { ok: { kind: "directory" as const, len: 0x1112131415161718n, modified: -3n } };
      return { ok: { kind: "other" as const, len: 7n, modified: 9n } };
    }),
    listDir: record("listDir", () => ({ ok: ["a", "", "é"] })),
    canonicalize: record("canonicalize", () => ({ ok: "/canonical/é" })),
    createDirAll: record("createDirAll", () => ({ ok: null })),
    createNew: record("createNew", () => ({ ok: null })),
    append: record("append", () => ({ ok: null })),
    hardLink: record("hardLink", () => ({ ok: null })),
    removeFile: record("removeFile", () => ({ ok: null })),
    removeDirAll: record("removeDirAll", () => ({ ok: null })),
    write: record("write", (stream: string) => (stream === "stderr" ? { err: "refused" } : { ok: null })),
    wall: record("wall", () => -9223372036854775807n),
    monotonic: record("monotonic", () => 18446744073709551614n),
    var: record("var", (name: string) => {
      if (name === "SET") return { ok: "v — é" };
      if (name === "NOT-UNICODE") return { err: { kind: "not-unicode" as const, message: "not-unicode" } };
      if (name === "UNAVAILABLE") return { err: { kind: "unavailable" as const, message: "unavailable" } };
      return { ok: null };
    }),
    currentDir: record("currentDir", () => ({ ok: "/cwd/é" })),
    homeDir: record("homeDir", () => ({ ok: null })),
    fill: record("fill", (len: number) => Uint8Array.from({ length: len }, (_, i) => (i + 1) & 255)),
  };
  return { ports, calls };
}

if (modulePath === undefined) {
  test.skip("the conformance exports: PARLEY_VOUS_WASM_MODULE is not set", () => {});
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
      expect(calls).toEqual([
        ["createDirAll", "/known/access/default", "default"],
        ["createDirAll", "/known/access/owner-only", "owner-only"],
        ["createNew", "/known/access/default", utf8.encode("default"), "default"],
        ["createNew", "/known/access/owner-only", utf8.encode("owner-only"), "owner-only"],
        ["append", "/known/if-absent/fail", utf8.encode("fail"), { tag: "fail" }],
        ["append", "/known/if-absent/create-default", utf8.encode("create-default"), { tag: "create", access: "default" }],
        ["append", "/known/if-absent/create-owner-only", utf8.encode("create-owner-only"), { tag: "create", access: "owner-only" }],
        ["write", "stdout", utf8.encode("stdout")],
        ["write", "stderr", utf8.encode("stderr")],
        ["readAt", "/known/window", { offset: 0x0102030405060708n, maxLen: 0x80000001 }],
        ["fill", 33],
      ]);
    });
  });

  describe("expect-known: the core receives each answer of Table 1i as the host meant it", () => {
    test("the core reports no mismatch", () => {
      const { conformance } = core();
      expect(conformance.expectKnown()).toEqual([]);
    });
  });

  describe("known-*: the host lifts each answer of Table 1j as the core meant it", () => {
    test.each([
      ["not-found", { tag: "not-found" }],
      ["already-exists", { tag: "already-exists" }],
      ["short-write", { tag: "short-write", written: 0x1122334455667788n }],
      ["not-unicode", { tag: "not-unicode" }],
      ["invalid-path", { tag: "invalid-path" }],
      ["other", { tag: "other" }],
    ] as [string, FsErrorKind][])("known-fs-error %s", (name, kind) => {
      expect(core().conformance.knownFsError(name)).toEqual({ err: { kind, message: `known ${name}` } });
    });

    test.each([
      ["file", { kind: "file", len: 0x0a0b0c0d0e0f1011n, modified: -4n }],
      ["directory", { kind: "directory", len: 0x2122232425262728n, modified: -5n }],
      ["other", { kind: "other", len: 11n, modified: 13n }],
    ] as const)("known-metadata %s", (name, metadata) => {
      expect(core().conformance.knownMetadata(name)).toEqual({ ok: metadata });
    });

    test.each([
      ["unset", { ok: null }],
      ["set", { ok: "known — é" }],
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

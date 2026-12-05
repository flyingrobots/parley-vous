// The core module's WebAssembly boundary (flyingrobots/parley-vous#249), seen from Bun: the
// module imports exactly the port operations docs/ARCHITECTURE.md lists and exports exactly what
// it lists, and every port operation round-trips through the probe, the core's port trait and a
// stub host, including each error kind and an empty, a large and a non-ASCII value. A round trip
// proves transport and ownership, not codes or field order: the stub lowers the import's answer
// and lifts the probe's result with the same tables, so a wrong code cancels out. The codes and
// layouts are held by conformance.test.ts (values fixed in the core) and layout.test.ts (byte
// images from docs/ARCHITECTURE.md).
//
// The module is built by `cargo build -p parley-vous-wasm --target wasm32-unknown-unknown
// --profile wasm`, and this suite runs only when PARLEY_VOUS_WASM_MODULE names it: the cargo
// job in CI sets it, with PARLEY_VOUS_REQUIRE_WASM=1, which makes a missing variable a failure; the
// repository-wide `bun test` has no Rust toolchain and skips the suite.

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { envPath, missingInput } from "./required.ts";
import {
  instantiate,
  type EnvError,
  type FsError,
  type FsErrorKind,
  type Ports,
  type Probe,
  type Result,
} from "./stub-host.ts";

const modulePath = envPath("PARLEY_VOUS_WASM_MODULE");
const architecture = new URL("../../../docs/ARCHITECTURE.md", import.meta.url);

const utf8 = new TextEncoder();
const NON_ASCII = "/tmp/réçu — 日本語 🎉";
const LARGE = 16 << 20;
const U64_MAX = (1n << 64n) - 1n;
const I64_MIN = -(1n << 63n);
const I64_MAX = (1n << 63n) - 1n;

function pattern(len: number): Uint8Array {
  const bytes = new Uint8Array(len);
  for (let i = 0; i < len; i++) bytes[i] = (i * 31 + 7) & 255;
  return bytes;
}

function sameBytes(actual: Uint8Array, expected: Uint8Array): boolean {
  return Buffer.from(actual).equals(Buffer.from(expected));
}

/** Rows of the Markdown table whose header starts with `header`, as cells without backticks. */
function tableRows(markdown: string, header: string): string[][] {
  const lines = markdown.split("\n");
  const start = lines.findIndex((line) => line.startsWith(header));
  if (start < 0) throw new Error(`docs/ARCHITECTURE.md has no table headed "${header}"`);
  const rows: string[][] = [];
  for (const line of lines.slice(start + 2)) {
    if (!line.startsWith("|")) break;
    rows.push(line.split("|").slice(1, -1).map((cell) => cell.trim().replaceAll("`", "")));
  }
  return rows;
}

/** A host whose every operation fails the test unless the test gives it one; it records calls. */
function stubHost(overrides: Partial<Ports>): { ports: Ports; calls: unknown[][] } {
  const calls: unknown[][] = [];
  const names: (keyof Ports)[] = [
    "read", "readAt", "metadata", "listDir", "canonicalize", "createDirAll", "createNew", "append",
    "hardLink", "removeFile", "removeDirAll", "write", "wall", "monotonic", "var", "currentDir",
    "homeDir", "fill", "createsAnchored", "openDir", "closeDir", "createNewIn", "removeIn",
    "metadataIn", "openDirToRead", "listDirIn", "readIn", "appendIn", "readAtIn", "renameIn",
    "removeDirAllIn", "supportsRenameIn", "supportsRemoveDirAllIn",
  ];
  const ports = Object.fromEntries(
    names.map((name) => [
      name,
      (...args: unknown[]) => {
        calls.push([name, ...args]);
        const given = overrides[name];
        if (given === undefined) throw new Error(`the stub host was not given ${name}`);
        return (given as (...a: unknown[]) => unknown)(...args); // checked: a Ports member
      },
    ]),
  ) as unknown as Ports; // checked: every member of Ports is defined above
  return { ports, calls };
}

const FS_ERROR_KINDS: FsErrorKind[] = [
  { tag: "not-found" },
  { tag: "already-exists" },
  { tag: "short-write", written: U64_MAX },
  { tag: "short-write", written: 0n },
  { tag: "not-unicode" },
  { tag: "invalid-path" },
  { tag: "other" },
];

/** Each filesystem operation: how a stub host answers it, and how the probe calls it. */
const FS_OPERATIONS: { op: keyof Ports; call: (probe: Probe) => Result<unknown, FsError> }[] = [
  { op: "read", call: (p) => p.read("/a") },
  { op: "readAt", call: (p) => p.readAt("/a", { offset: 1n, maxLen: 2 }) },
  { op: "metadata", call: (p) => p.metadata("/a") },
  { op: "listDir", call: (p) => p.listDir("/a") },
  { op: "canonicalize", call: (p) => p.canonicalize("/a") },
  { op: "createDirAll", call: (p) => p.createDirAll("/a", "default") },
  { op: "createNew", call: (p) => p.createNew("/a", new Uint8Array([1]), "default") },
  { op: "append", call: (p) => p.append("/a", new Uint8Array([1]), { tag: "fail" }) },
  { op: "hardLink", call: (p) => p.hardLink("/a", "/b") },
  { op: "removeFile", call: (p) => p.removeFile("/a") },
  { op: "removeDirAll", call: (p) => p.removeDirAll("/a") },
  { op: "openDir", call: (p) => p.openDir("/a") },
  { op: "createNewIn", call: (p) => p.createNewIn(1, "a", new Uint8Array([1]), "default") },
  { op: "removeIn", call: (p) => p.removeIn(1, "a") },
  { op: "metadataIn", call: (p) => p.metadataIn(1, "a") },
  { op: "openDirToRead", call: (p) => p.openDirToRead("/a") },
  { op: "listDirIn", call: (p) => p.listDirIn(1, "a") },
  { op: "readIn", call: (p) => p.readIn(1, "a") },
  { op: "appendIn", call: (p) => p.appendIn(1, "a", new Uint8Array([1])) },
  { op: "readAtIn", call: (p) => p.readAtIn(1, "a", { offset: 1n, maxLen: 2 }) },
  { op: "renameIn", call: (p) => p.renameIn(1, "a", "b") },
  { op: "removeDirAllIn", call: (p) => p.removeDirAllIn(1, "a") },
];

/** Handles at the edges of a `u32`: the least, the first a signed read gets wrong, the greatest. */
const HANDLES = [1, 0x8000_0000, 0xffff_ffff];
const RELATIVE = "réçu/日本語 🎉";

const ENV_ERRORS: EnvError[] = [
  { kind: "not-unicode", message: "名前 is not UTF-8" },
  { kind: "unavailable", message: "" },
];

if (modulePath === undefined) {
  missingInput("PARLEY_VOUS_WASM_MODULE", "the core module's WebAssembly boundary");
} else {
  const module = new WebAssembly.Module(readFileSync(modulePath));
  const probeOf = (overrides: Partial<Ports>) => {
    const host = stubHost(overrides);
    return { probe: instantiate(module, host.ports).probe, calls: host.calls };
  };

  describe("the module's imports and exports", () => {
    test("it imports exactly the 33 port operations docs/ARCHITECTURE.md lists, each a function", () => {
      const documented = tableRows(readFileSync(architecture, "utf8"), "| Import module |")
        .map(([mod, name]) => `${mod}#${name}`)
        .sort();
      const actual = WebAssembly.Module.imports(module)
        .map((i) => `${i.module}#${i.name}${i.kind === "function" ? "" : ` (${i.kind})`}`)
        .sort();
      expect(documented).toHaveLength(33);
      expect(actual).toEqual(documented);
    });

    test("it exports exactly what docs/ARCHITECTURE.md lists, each post-return function included", () => {
      const rows = tableRows(readFileSync(architecture, "utf8"), "| Export |");
      const documented = rows
        .flatMap(([name, , post]) => (post === undefined || post === "none" ? [name] : [name, post]))
        .filter((name): name is string => name !== undefined)
        .sort();
      const actual = WebAssembly.Module.exports(module).map((e) => e.name).sort();
      expect(actual).toEqual(documented);
    });
  });

  describe("filesystem", () => {
    test.each([
      ["an empty file", new Uint8Array()],
      ["binary bytes", new Uint8Array([0, 1, 255, 10, 0])],
      ["a 16 MiB file", pattern(LARGE)],
    ])("read returns %s as the host gave it", (_, bytes) => {
      const { probe, calls } = probeOf({ read: () => ({ ok: bytes }) });
      const result = probe.read(NON_ASCII);
      expect(calls).toEqual([["read", NON_ASCII]]);
      expect("ok" in result && sameBytes(result.ok, bytes)).toBe(true);
    });

    test.each([
      { offset: 0n, maxLen: 0 },
      { offset: U64_MAX, maxLen: 0xffff_ffff },
      { offset: 4096n, maxLen: 512 },
    ])("read_at passes the window $offset +$maxLen to the host unchanged", (window) => {
      const bytes = utf8.encode("ü");
      const { probe, calls } = probeOf({ readAt: () => ({ ok: bytes }) });
      const result = probe.readAt("/r", window);
      expect(calls).toEqual([["readAt", "/r", window]]);
      expect("ok" in result && sameBytes(result.ok, bytes)).toBe(true);
    });

    test.each([
      { kind: "file" as const, len: U64_MAX, modified: I64_MIN },
      { kind: "directory" as const, len: 0n, modified: I64_MAX },
      { kind: "other" as const, len: 7n, modified: -1n },
    ])("metadata returns a $kind of $len bytes modified at $modified", (metadata) => {
      const { probe, calls } = probeOf({ metadata: () => ({ ok: metadata }) });
      expect(probe.metadata(NON_ASCII)).toEqual({ ok: metadata });
      expect(calls).toEqual([["metadata", NON_ASCII]]);
    });

    test.each([
      ["no entries", [] as string[]],
      ["non-ASCII and empty names", ["", "réçu", "日本語", "🎉"]],
      ["10,000 entries", Array.from({ length: 10_000 }, (_, i) => `entry-${i}`)],
    ])("list_dir returns %s", (_, names) => {
      const { probe, calls } = probeOf({ listDir: () => ({ ok: names }) });
      expect(probe.listDir("/d")).toEqual({ ok: names });
      expect(calls).toEqual([["listDir", "/d"]]);
    });

    test.each([["/"], [NON_ASCII], [`/${"x".repeat(LARGE)}`]])("canonicalize returns %#", (path) => {
      const { probe, calls } = probeOf({ canonicalize: () => ({ ok: path }) });
      expect(probe.canonicalize("/c")).toEqual({ ok: path });
      expect(calls).toEqual([["canonicalize", "/c"]]);
    });

    test.each(["default" as const, "owner-only" as const])("create_dir_all passes access %s", (access) => {
      const { probe, calls } = probeOf({ createDirAll: () => ({ ok: null }) });
      expect(probe.createDirAll(NON_ASCII, access)).toEqual({ ok: null });
      expect(calls).toEqual([["createDirAll", NON_ASCII, access]]);
    });

    test.each([
      ["no bytes", new Uint8Array(), "default" as const],
      ["16 MiB", pattern(LARGE), "owner-only" as const],
    ])("create_new passes %s with access %s", (_, bytes, access) => {
      let seen: Uint8Array | undefined;
      const { probe } = probeOf({ createNew: (path, b, a) => {
        seen = b;
        expect([path, a]).toEqual([NON_ASCII, access]);
        return { ok: null };
      } });
      expect(probe.createNew(NON_ASCII, bytes, access)).toEqual({ ok: null });
      expect(seen !== undefined && sameBytes(seen, bytes)).toBe(true);
    });

    test.each([
      { tag: "fail" as const },
      { tag: "create" as const, access: "default" as const },
      { tag: "create" as const, access: "owner-only" as const },
    ])("append passes if_absent $tag $access and the bytes", (ifAbsent) => {
      const line = utf8.encode('{"t":"ü"}\n');
      const { probe, calls } = probeOf({ append: () => ({ ok: null }) });
      expect(probe.append("/h", line, ifAbsent)).toEqual({ ok: null });
      expect(calls).toEqual([["append", "/h", line, ifAbsent]]);
    });

    test("append passes an empty line", () => {
      const { probe, calls } = probeOf({ append: () => ({ ok: null }) });
      expect(probe.append("/h", new Uint8Array(), { tag: "fail" })).toEqual({ ok: null });
      expect(calls).toEqual([["append", "/h", new Uint8Array(), { tag: "fail" }]]);
    });

    test("hard_link passes the existing name and the new one, in that order", () => {
      const { probe, calls } = probeOf({ hardLink: () => ({ ok: null }) });
      expect(probe.hardLink(NON_ASCII, "/new")).toEqual({ ok: null });
      expect(calls).toEqual([["hardLink", NON_ASCII, "/new"]]);
    });

    test.each(["removeFile" as const, "removeDirAll" as const])("%s passes the path", (op) => {
      const { probe, calls } = probeOf({ [op]: () => ({ ok: null }) });
      expect(probe[op](NON_ASCII)).toEqual({ ok: null });
      expect(calls).toEqual([[op, NON_ASCII]]);
    });

    const errorCases = FS_OPERATIONS.flatMap(({ op, call }) =>
      FS_ERROR_KINDS.map((kind) => ({ op, call, kind, label: kind.tag === "short-write" ? `short-write ${kind.written}` : kind.tag })),
    );
    test.each(errorCases)("$op returns the host's $label error with its message", ({ op, call, kind }) => {
      const err: FsError = { kind, message: `${op} failed: ${NON_ASCII}` };
      const { probe } = probeOf({ [op]: () => ({ err }) });
      expect(call(probe)).toEqual({ err });
    });

    test.each([[true], [false]])("creates_anchored returns the host's %p", (anchored) => {
      const { probe, calls } = probeOf({ createsAnchored: () => anchored });
      expect(probe.createsAnchored()).toBe(anchored);
      expect(calls).toEqual([["createsAnchored"]]);
    });

    test.each(HANDLES.flatMap((dir) => [["openDir" as const, dir], ["openDirToRead" as const, dir]]))(
      "%s returns the host's handle %p",
      (op, dir) => {
        const { probe, calls } = probeOf({ [op]: () => ({ ok: dir }) });
        expect(probe[op](NON_ASCII)).toEqual({ ok: dir });
        expect(calls).toEqual([[op, NON_ASCII]]);
      },
    );

    test.each(["openDir" as const, "openDirToRead" as const])("%s: a host that issues handle 0 traps the call", (op) => {
      const { probe } = probeOf({ [op]: () => ({ ok: 0 }) });
      expect(() => probe[op]("/d")).toThrow(WebAssembly.RuntimeError);
    });

    test.each(HANDLES)("close_dir passes the handle %p", (dir) => {
      const { probe, calls } = probeOf({ closeDir: () => {} });
      probe.closeDir(dir);
      expect(calls).toEqual([["closeDir", dir]]);
    });

    test.each([
      ["no bytes", new Uint8Array(), "default" as const],
      ["16 MiB", pattern(LARGE), "owner-only" as const],
    ])("create_new_in passes the handle, the name, %s and its access", (_, bytes, access) => {
      let seen: unknown[] = [];
      const { probe } = probeOf({ createNewIn: (...args) => {
        seen = args;
        return { ok: null };
      } });
      expect(probe.createNewIn(0xffff_ffff, RELATIVE, bytes, access)).toEqual({ ok: null });
      expect([seen[0], seen[1], seen[3]]).toEqual([0xffff_ffff, RELATIVE, access]);
      expect(seen[2] instanceof Uint8Array && sameBytes(seen[2], bytes)).toBe(true);
    });

    test.each([["an empty line", new Uint8Array()], ["a line", utf8.encode('{"t":"ü"}\n')]])("append_in passes the handle, the name and %s", (_, bytes) => {
      const { probe, calls } = probeOf({ appendIn: () => ({ ok: null }) });
      expect(probe.appendIn(0x8000_0000, RELATIVE, bytes)).toEqual({ ok: null });
      expect(calls).toEqual([["appendIn", 0x8000_0000, RELATIVE, bytes]]);
    });

    test.each(HANDLES)("remove_in passes the handle %p and the name", (dir) => {
      const { probe, calls } = probeOf({ removeIn: () => ({ ok: null }) });
      expect(probe.removeIn(dir, RELATIVE)).toEqual({ ok: null });
      expect(calls).toEqual([["removeIn", dir, RELATIVE]]);
    });

    test.each([
      { tag: "entry" as const, metadata: { kind: "file" as const, len: U64_MAX, modified: I64_MIN } },
      { tag: "entry" as const, metadata: { kind: "directory" as const, len: 0n, modified: I64_MAX } },
      { tag: "entry" as const, metadata: { kind: "other" as const, len: 7n, modified: -1n } },
      { tag: "link" as const, modified: I64_MIN },
      { tag: "link" as const, modified: I64_MAX },
    ])("metadata_in returns %p", (entry) => {
      const { probe, calls } = probeOf({ metadataIn: () => ({ ok: entry }) });
      expect(probe.metadataIn(0x8000_0000, RELATIVE)).toEqual({ ok: entry });
      expect(calls).toEqual([["metadataIn", 0x8000_0000, RELATIVE]]);
    });

    test.each([
      ["the held directory, named by the empty string", ""],
      ["a name beneath it", RELATIVE],
    ])("list_dir_in lists %s", (_, relative) => {
      const names = ["", "réçu", "日本語", "🎉"];
      const { probe, calls } = probeOf({ listDirIn: () => ({ ok: names }) });
      expect(probe.listDirIn(0xffff_ffff, relative)).toEqual({ ok: names });
      expect(calls).toEqual([["listDirIn", 0xffff_ffff, relative]]);
    });

    test.each([["an empty file", new Uint8Array()], ["a 16 MiB file", pattern(LARGE)]])("read_in returns %s as the host gave it", (_, bytes) => {
      const { probe, calls } = probeOf({ readIn: () => ({ ok: bytes }) });
      const result = probe.readIn(1, RELATIVE);
      expect(calls).toEqual([["readIn", 1, RELATIVE]]);
      expect("ok" in result && sameBytes(result.ok, bytes)).toBe(true);
    });

    test.each([
      { offset: 0n, maxLen: 0 },
      { offset: U64_MAX, maxLen: 0xffff_ffff },
      { offset: 4096n, maxLen: 512 },
    ])("read_at_in passes the handle, the name and the window $offset +$maxLen unchanged", (window) => {
      const bytes = utf8.encode("ü");
      const { probe, calls } = probeOf({ readAtIn: () => ({ ok: bytes }) });
      const result = probe.readAtIn(0x8000_0000, RELATIVE, window);
      expect(calls).toEqual([["readAtIn", 0x8000_0000, RELATIVE, window]]);
      expect("ok" in result && sameBytes(result.ok, bytes)).toBe(true);
    });

    test.each([["an empty file", new Uint8Array()], ["16 MiB", pattern(LARGE)]])("read_at_in returns %s as the host gave it", (_, bytes) => {
      const { probe } = probeOf({ readAtIn: () => ({ ok: bytes }) });
      const result = probe.readAtIn(1, RELATIVE, { offset: 0n, maxLen: 0xffff_ffff });
      expect("ok" in result && sameBytes(result.ok, bytes)).toBe(true);
    });

    test.each(HANDLES)("rename_in passes the handle %p, then from, then to", (dir) => {
      const { probe, calls } = probeOf({ renameIn: () => ({ ok: null }) });
      expect(probe.renameIn(dir, RELATIVE, ".retention-é")).toEqual({ ok: null });
      expect(calls).toEqual([["renameIn", dir, RELATIVE, ".retention-é"]]);
    });

    test.each(HANDLES)("remove_dir_all_in passes the handle %p and the name", (dir) => {
      const { probe, calls } = probeOf({ removeDirAllIn: () => ({ ok: null }) });
      expect(probe.removeDirAllIn(dir, RELATIVE)).toEqual({ ok: null });
      expect(calls).toEqual([["removeDirAllIn", dir, RELATIVE]]);
    });

    test.each([
      ["supportsRenameIn" as const, true],
      ["supportsRenameIn" as const, false],
      ["supportsRemoveDirAllIn" as const, true],
      ["supportsRemoveDirAllIn" as const, false],
    ])("%s returns the host's %p", (op, answer) => {
      const { probe, calls } = probeOf({ [op]: () => answer });
      expect(probe[op]()).toBe(answer);
      expect(calls).toEqual([[op]]);
    });

    test("a name that starts with U+FEFF crosses with it", () => {
      const { probe } = probeOf({ listDir: () => ({ ok: ["\uFEFFa"] }), canonicalize: () => ({ ok: "/\uFEFFb" }) });
      expect([probe.listDir("/d"), probe.canonicalize("/c")]).toEqual([{ ok: ["\uFEFFa"] }, { ok: "/\uFEFFb" }]);
    });

    test("an empty error message crosses", () => {
      const err: FsError = { kind: { tag: "other" }, message: "" };
      const { probe } = probeOf({ read: () => ({ err }) });
      expect(probe.read("/a")).toEqual({ err });
    });
  });

  describe("place-receipt", () => {
    // A run id is a ULID: 26 characters of Crockford base32, the first at most 7. Anything else
    // would become part of a receipt's name, so it is refused before the core asks the host for
    // anything (the stub host fails any call it was not given).
    test.each([
      ["a path", "../../etc/x"],
      ["a separator", "01ARZ3NDEKTSV4RRFFQ69G5F/V"],
      ["empty", ""],
      ["too short", "01ARZ3NDEKTSV4RRFFQ69G5FA"],
      ["too long", "01ARZ3NDEKTSV4RRFFQ69G5FAVX"],
      ["lowercase", "01arz3ndektsv4rrffq69g5fav"],
      ["a letter Crockford leaves out", "01ARZ3NDEKTSV4RRFFQ69G5FAU"],
      ["a time beyond 48 bits", "81ARZ3NDEKTSV4RRFFQ69G5FAV"],
      ["a NUL", "01ARZ3NDEKTSV4RRFFQ69G5FA\0"],
    ])("a run that is %s is refused with no call to the host", (_, run) => {
      const { probe, calls } = probeOf({});
      const placed = probe.placeReceipt(run);
      expect("err" in placed && placed.err).toContain("not a run id");
      expect(calls).toEqual([]);
    });
  });

  describe("retain", () => {
    test("a keep of 0 is refused with no call to the host", () => {
      const { probe, calls } = probeOf({});
      expect(probe.retain("tool", 0n, false)).toEqual({ err: "keep is at least 1" });
      expect(calls).toEqual([]);
    });
  });

  describe("streams", () => {
    test.each([
      ["stdout" as const, new Uint8Array()],
      ["stderr" as const, utf8.encode('{"_schema":["parley-vous.error","1.0.0"],"msg":"ü"}\n')],
      ["stdout" as const, pattern(LARGE)],
    ])("write passes %s and its bytes", (stream, bytes) => {
      let seen: Uint8Array | undefined;
      const { probe } = probeOf({ write: (s, b) => {
        expect(s).toBe(stream);
        seen = b;
        return { ok: null };
      } });
      expect(probe.write(stream, bytes)).toEqual({ ok: null });
      expect(seen !== undefined && sameBytes(seen, bytes)).toBe(true);
    });

    test.each(["stdout" as const, "stderr" as const])("a refused write to %s is a StreamError naming it", (stream) => {
      const { probe } = probeOf({ write: () => ({ err: "broken pipe — ü" }) });
      expect(probe.write(stream, utf8.encode("x"))).toEqual({ err: { stream, message: "broken pipe — ü" } });
    });
  });

  describe("clock", () => {
    test.each([[0n], [1_764_547_200_000n], [-1n], [I64_MIN], [I64_MAX]])("wall returns %p", (millis) => {
      const { probe } = probeOf({ wall: () => millis });
      expect(probe.wall()).toBe(millis);
    });

    test.each([[0n], [123_456_789n], [U64_MAX]])("monotonic returns %p", (nanos) => {
      const { probe } = probeOf({ monotonic: () => nanos });
      expect(probe.monotonic()).toBe(nanos);
    });

    test("a clock that throws traps the call, and the error reaches the adapter", () => {
      const { probe } = probeOf({ wall: () => {
        throw new Error("clock unavailable");
      } });
      expect(() => probe.wall()).toThrow("clock unavailable");
    });
  });

  describe("environment", () => {
    test.each([
      ["set", "value — ü"],
      ["set to the empty string", ""],
      ["unset", null],
    ])("var returns a variable that is %s", (_, value) => {
      const { probe, calls } = probeOf({ var: () => ({ ok: value }) });
      expect(probe.var("PARLEY_VOUS_ü")).toEqual({ ok: value });
      expect(calls).toEqual([["var", "PARLEY_VOUS_ü"]]);
    });

    test("current_dir returns the host's directory", () => {
      const { probe } = probeOf({ currentDir: () => ({ ok: NON_ASCII }) });
      expect(probe.currentDir()).toEqual({ ok: NON_ASCII });
    });

    test.each([["/home/ü"], [null]])("home_dir returns %p", (home) => {
      const { probe } = probeOf({ homeDir: () => ({ ok: home }) });
      expect(probe.homeDir()).toEqual({ ok: home });
    });

    test.each(ENV_ERRORS)("each operation returns the host's $kind error", (err) => {
      const { probe } = probeOf({ var: () => ({ err }), currentDir: () => ({ err }), homeDir: () => ({ err }) });
      expect([probe.var("X"), probe.currentDir(), probe.homeDir()]).toEqual([{ err }, { err }, { err }]);
    });
  });

  describe("post-return", () => {
    test("64 reads of 1 MiB leave memory no larger than one read did, plus a page: each result is freed", () => {
      const bytes = pattern(1 << 20);
      const host = stubHost({ read: () => ({ ok: bytes }) });
      const core = instantiate(module, host.ports);
      core.probe.read("/a");
      const afterOne = core.memoryBytes();
      for (let i = 0; i < 63; i++) core.probe.read("/a");
      // Without post-return each read would keep its 1 MiB: 63 MiB more.
      expect(core.memoryBytes()).toBeLessThanOrEqual(afterOne + 65536);
    });
  });

  describe("randomness", () => {
    test.each([[0], [32], [1 << 20]])("fill asks for %p bytes and returns the host's", (len) => {
      const bytes = pattern(len);
      const { probe, calls } = probeOf({ fill: () => bytes });
      const result = probe.fill(len);
      expect(calls).toEqual([["fill", len]]);
      expect(sameBytes(result, bytes)).toBe(true);
    });

    test("a host that returns the wrong number of bytes traps the call", () => {
      const { probe } = probeOf({ fill: () => new Uint8Array(3) });
      expect(() => probe.fill(4)).toThrow(WebAssembly.RuntimeError);
    });
  });
}

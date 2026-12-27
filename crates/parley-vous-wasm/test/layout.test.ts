// The stub host's lifting and lowering against byte images transcribed from docs/ARCHITECTURE.md
// Table 1f (layouts) and Table 1g (codes), with no module: each value is lowered into memory
// filled with a nonzero sentinel (0xa5) through a fake allocator and compared byte for byte
// (with `xx` wildcards for padding), then lifted back (flyingrobots/parley-vous#249, #471).
// Filling with 0xa5 makes an omitted zero write (discriminant 0, code 0, non-short-write written)
// fail instead of reading zeroed memory. This is the only check that catches a host lowering an
// invalid code the guest would silently misread (an option discriminant of 2, say), and it pins
// the stub's alignment. The images are only as right as the tables; docs.test.ts holds the tables
// to the WIT.

import { beforeEach, describe, expect, test } from "bun:test";
import {
  ACCESSES,
  ENTRY_KINDS,
  ENV_ERROR_KINDS,
  FS_ERROR_TAGS,
  GuestMemory,
  STREAM_NAMES,
  ifAbsentFrom,
  ENTRY_METADATA_TAGS,
  liftEntryMetadata,
  liftEnvResult,
  liftFsResult,
  liftHandle,
  liftMetadata,
  liftPlacedResult,
  liftOptionString,
  liftStreamResult,
  liftStringList,
  liftStringResult,
  lowerEntryMetadata,
  lowerEnvResult,
  lowerFsResult,
  lowerHandle,
  lowerMetadata,
  lowerOptionString,
  lowerStringErrorResult,
  type FsErrorKind,
  type IfAbsent,
} from "./stub-host.ts";

let memory: WebAssembly.Memory;
let mem: GuestMemory;

const SENTINEL = 0xa5;

// A bump allocator that starts at 1025, an odd address, so an allocation's alignment shows in the
// pointer it returns: align 4 from 1025 is 1028, align 1 is 1025.
beforeEach(() => {
  memory = new WebAssembly.Memory({ initial: 1 });
  new Uint8Array(memory.buffer).fill(SENTINEL);
  let next = 1025;
  const realloc = (...args: (number | bigint)[]): unknown => {
    const align = Number(args[2]);
    const size = Number(args[3]);
    const ptr = Math.ceil(next / align) * align;
    next = ptr + size;
    return ptr;
  };
  mem = new GuestMemory(() => memory, () => realloc);
});

function hex(at: number, len: number): string {
  return Array.from(new Uint8Array(memory.buffer, at, len), (b) => b.toString(16).padStart(2, "0")).join(" ");
}

function expectImage(at: number, expected: string): void {
  const wanted = expected.split(" ");
  const actual = hex(at, wanted.length).split(" ");
  const masked = actual.map((byte, i) => (wanted[i] === "xx" ? "xx" : byte));
  expect(masked.join(" ")).toBe(expected);
}

function put(at: number, image: string): void {
  new Uint8Array(memory.buffer).set(image.split(" ").map((b) => parseInt(b, 16)), at);
}

const P3 = "xx xx xx";
const P7 = "xx xx xx xx xx xx xx";
const Z8 = "00 00 00 00 00 00 00 00";

describe("Table 1g: the integer codes", () => {
  test("each code table lists its cases in WIT order", () => {
    expect([...STREAM_NAMES]).toEqual(["stdout", "stderr"]);
    expect([...ACCESSES]).toEqual(["default", "owner-only"]);
    expect([...ENTRY_KINDS]).toEqual(["file", "directory", "other"]);
    expect([...FS_ERROR_TAGS]).toEqual(["not-found", "already-exists", "short-write", "not-unicode", "invalid-path", "other"]);
    expect([...ENV_ERROR_KINDS]).toEqual(["not-unicode", "unavailable"]);
    expect([...ENTRY_METADATA_TAGS]).toEqual(["entry", "link"]);
  });

  test.each([
    [0, 0, { tag: "fail" }],
    [1, 0, { tag: "create", access: "default" }],
    [1, 1, { tag: "create", access: "owner-only" }],
  ] as [number, number, IfAbsent][])("if-absent (%p, %p) lifts as %p", (tag, payload, expected) => {
    expect(ifAbsentFrom(tag, payload)).toEqual(expected);
  });
});

describe("Table 1f: result<T, fs-error>, 32 bytes, align 8", () => {
  test("a short-write error lowers to its image and lifts back", () => {
    const kind: FsErrorKind = { tag: "short-write", written: 0x1122334455667788n };
    const err = { kind, message: "ab" };
    lowerFsResult(mem, 0, { err }, () => {});
    expectImage(0, `01 ${P7} 02 ${P7} 88 77 66 55 44 33 22 11 01 04 00 00 02 00 00 00`);
    expectImage(1025, "61 62");
    expect(liftFsResult(mem, 0, () => null)).toEqual({ err });
  });

  test.each([
    ["not-found", "00"],
    ["already-exists", "01"],
    ["not-unicode", "03"],
    ["invalid-path", "04"],
    ["other", "05"],
  ] as const)("a %s error carries code %s at byte 8 and nothing at 16", (tag, codeByte) => {
    lowerFsResult(mem, 0, { err: { kind: { tag }, message: "" } }, () => {});
    expectImage(0, `01 ${P7} ${codeByte} ${P7} ${Z8}`);
    expect(liftFsResult(mem, 0, () => null)).toEqual({ err: { kind: { tag }, message: "" } });
  });

  test("ok bytes put the pointer at 8 and the length at 12", () => {
    lowerFsResult(mem, 0, { ok: new Uint8Array([1, 2, 3]) }, (at, ok) => mem.setPair(at, mem.putBytes(ok)));
    expectImage(0, `00 ${P7} 01 04 00 00 03 00 00 00`);
    expectImage(1025, "01 02 03");
    expect(liftFsResult(mem, 0, (at) => mem.bytesAt(at))).toEqual({ ok: new Uint8Array([1, 2, 3]) });
  });

  test("ok metadata puts the entry-kind code at 8, len at 16 and modified at 24", () => {
    const metadata = { kind: "directory" as const, len: 0x0102030405060708n, modified: -2n };
    lowerFsResult(mem, 0, { ok: metadata }, (at, ok) => lowerMetadata(mem, at, ok));
    expectImage(0, `00 ${P7} 01 ${P7} 08 07 06 05 04 03 02 01 fe ff ff ff ff ff ff ff`);
    expect(liftFsResult(mem, 0, (at) => liftMetadata(mem, at))).toEqual({ ok: metadata });
  });

  test.each([
    ["file", "00"],
    ["other", "02"],
  ] as const)("entry-kind %s is code %s", (kind, codeByte) => {
    lowerMetadata(mem, 8, { kind, len: 0n, modified: 0n });
    expectImage(8, codeByte);
    expect(liftMetadata(mem, 8).kind).toBe(kind);
  });

  test("ok list<string> points at 8-byte (pointer, length) pairs allocated at align 4", () => {
    lowerFsResult(mem, 0, { ok: ["a", "é"] }, (at, ok) => mem.setPair(at, mem.putStringList(ok)));
    expectImage(0, `00 ${P7} 04 04 00 00 02 00 00 00`);
    expectImage(1028, "14 04 00 00 01 00 00 00 15 04 00 00 02 00 00 00");
    expectImage(1044, "61 c3 a9");
    expect(liftFsResult(mem, 0, (at) => liftStringList(mem, at))).toEqual({ ok: ["a", "é"] });
  });
});

describe("Table 1f: result<dir-handle, fs-error> and result<entry-metadata, fs-error>", () => {
  test("an ok handle is a u32 at 8, read unsigned", () => {
    lowerFsResult(mem, 0, { ok: 0xf0000001 }, (at, ok) => lowerHandle(mem, at, ok));
    expectImage(0, `00 ${P7} 01 00 00 f0`);
    expect(liftFsResult(mem, 0, (at) => liftHandle(mem, at))).toEqual({ ok: 0xf0000001 });
  });

  test("a handle that is not a u32 is refused before it is lowered", () => {
    expect(() => lowerHandle(mem, 8, 2 ** 32)).toThrow("not a u32");
    expect(() => lowerHandle(mem, 8, -1)).toThrow("not a u32");
    expectImage(8, "a5 a5 a5 a5");
  });

  test("an entry is case 0 at 8 and its file-metadata at 16: kind 16, len 24, modified 32", () => {
    const entry = { tag: "entry" as const, metadata: { kind: "other" as const, len: 0x0102030405060708n, modified: -2n } };
    lowerFsResult(mem, 0, { ok: entry }, (at, ok) => lowerEntryMetadata(mem, at, ok));
    expectImage(0, `00 ${P7} 00 ${P7} 02 ${P7} 08 07 06 05 04 03 02 01 fe ff ff ff ff ff ff ff`);
    expect(liftFsResult(mem, 0, (at) => liftEntryMetadata(mem, at))).toEqual({ ok: entry });
  });

  test("a link is case 1 at 8 and its modified at 16", () => {
    const link = { tag: "link" as const, modified: -7n };
    lowerFsResult(mem, 0, { ok: link }, (at, ok) => lowerEntryMetadata(mem, at, ok));
    expectImage(0, `00 ${P7} 01 ${P7} f9 ff ff ff ff ff ff ff`);
    expect(liftFsResult(mem, 0, (at) => liftEntryMetadata(mem, at))).toEqual({ ok: link });
  });
});

describe("Table 1f: result<placed, string>, 16 bytes, align 4", () => {
  test("ok is the path at 4 and anchored at 12", () => {
    put(1025, "2f 72");
    put(0, "00 00 00 00 01 04 00 00 02 00 00 00 01 00 00 00");
    expect(liftPlacedResult(mem, 0)).toEqual({ ok: { path: "/r", anchored: true } });
    put(12, "00");
    expect(liftPlacedResult(mem, 0)).toEqual({ ok: { path: "/r", anchored: false } });
  });

  test("err is the problem at 4", () => {
    put(1025, "6e 6f");
    put(0, "01 00 00 00 01 04 00 00 02 00 00 00");
    expect(liftPlacedResult(mem, 0)).toEqual({ err: "no" });
  });
});

describe("Table 1f: result<string, string>, 12 bytes, align 4", () => {
  test("ok is the string at 4", () => {
    put(1025, "6f 6b");
    put(0, "00 00 00 00 01 04 00 00 02 00 00 00");
    expect(liftStringResult(mem, 0)).toEqual({ ok: "ok" });
  });

  test("err is the string at 4 too", () => {
    put(1025, "6e 6f");
    put(0, "01 00 00 00 01 04 00 00 02 00 00 00");
    expect(liftStringResult(mem, 0)).toEqual({ err: "no" });
  });
});

describe("Table 1f: result<T, env-error> and result<_, string>, align 4", () => {
  test.each([
    ["not-unicode", "00"],
    ["unavailable", "01"],
  ] as const)("an env-error %s puts code %s at 4 and the message at 8", (kind, codeByte) => {
    lowerEnvResult(mem, 0, { err: { kind, message: "x" } }, () => {});
    expectImage(0, `01 ${P3} ${codeByte} ${P3} 01 04 00 00 01 00 00 00`);
    expect(liftEnvResult(mem, 0, () => null)).toEqual({ err: { kind, message: "x" } });
  });

  test("some string is option code 1 at 4 and the string at 8", () => {
    lowerEnvResult(mem, 0, { ok: "v" }, (at, ok) => lowerOptionString(mem, at, ok));
    expectImage(0, `00 ${P3} 01 ${P3} 01 04 00 00 01 00 00 00`);
    expect(liftEnvResult(mem, 0, (at) => liftOptionString(mem, at))).toEqual({ ok: "v" });
  });

  test("none is option code 0 at 4", () => {
    lowerEnvResult(mem, 0, { ok: null }, (at, ok) => lowerOptionString(mem, at, ok));
    expectImage(0, `00 ${P3} 00 ${P3}`);
    expect(liftEnvResult(mem, 0, (at) => liftOptionString(mem, at))).toEqual({ ok: null });
  });

  test("an ok string puts the pointer at 4 and the length at 8", () => {
    lowerEnvResult(mem, 0, { ok: "abc" }, (at, ok) => mem.setPair(at, mem.putString(ok)));
    expectImage(0, `00 ${P3} 01 04 00 00 03 00 00 00`);
    expect(liftEnvResult(mem, 0, (at) => mem.stringAt(at))).toEqual({ ok: "abc" });
  });

  test("a refused write is result<_, string>: 1 at 0 and the message at 4", () => {
    lowerStringErrorResult(mem, 0, { err: "no" });
    expectImage(0, `01 ${P3} 01 04 00 00 02 00 00 00`);
  });

  test("an ok write is result<_, string>: 0 at 0", () => {
    lowerStringErrorResult(mem, 0, { ok: null });
    expectImage(0, "00");
  });

  test("omitted zero writes are caught by the nonzero sentinel", () => {
    expect(() => expectImage(0, "00")).toThrow();
    put(0, "00");
    expectImage(0, `00 ${P3}`);
  });

  test.each([
    ["stdout", "00"],
    ["stderr", "01"],
  ] as const)("a stream-error for %s has code %s at 4 and the message at 8", (stream, codeByte) => {
    put(1025, "6e 6f");
    put(0, `01 00 00 00 ${codeByte} 00 00 00 01 04 00 00 02 00 00 00`);
    expect(liftStreamResult(mem, 0)).toEqual({ err: { stream, message: "no" } });
  });
});

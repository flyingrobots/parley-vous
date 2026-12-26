// The member order of `inv`'s preimage (spec §2.2; flyingrobots/parley-vous#339): property names in
// unsigned UTF-16 code-unit order (RFC 8785 §3.2.3 property ordering), in every object, nested ones
// and those inside arrays, with array order kept. The cases are `conformance/inv/key-order.jsonl`,
// which the Rust core runs too; each pins the preimage's UTF-8 text, written by hand from the
// owner's ruling, and its SHA-256.
import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { canonical, computeInv, sha256 } from "../../../../scripts/lib/inv.ts";
import { canonical as pkgCanonical, computeInv as pkgComputeInv, sha256 as pkgSha256 } from "../../src/write/inv.ts";

const ROOT = resolve(import.meta.dir, "../../../..");
const HAS_CORE_WASM = existsSync(join(ROOT, "packages/parley-vous/core/parley-vous.wasm"));
interface Case { name: string; tool: string; v: string; command: string; resolved: string; preimage: string; inv: string }
const cases = readFileSync(join(ROOT, "conformance/inv/key-order.jsonl"), "utf8").trimEnd().split("\n").map((l) => JSON.parse(l) as Case);

// `𐀀` (U+10000) and `～` (U+FF5E): UTF-16 puts the first before the second (0xD800 < 0xFF5E).
const FIXED_TEXT = '{"command":"run","inputs":[],"resolved":{"𐀀":1,"～":2},"tool":"key-order-test","v":"1.0.0"}';
const FIXED_SHA256 = "060e0f97a04547a9eed33d5b6fe16ea175fb9fab1997105d81224debb8cd44de";

/** The preimage `computeInv` hashes, for a question with no inputs: the same object, through `canonical`. */
const preimageOf = (c: Case) => ({ tool: c.tool, v: c.v, command: c.command, resolved: JSON.parse(c.resolved) as unknown, inputs: [] });

describe("inv: RFC 8785 property ordering (conformance/inv/key-order.jsonl)", () => {
  test("the fixed vector is in the file with its text and digest", () => {
    const fixed = cases.find((c) => c.name === "the-fixed-vector");
    expect(fixed?.preimage).toBe(FIXED_TEXT);
    expect(fixed?.inv).toBe(FIXED_SHA256);
    // Oracle: the SHA-256 of the literal UTF-8 bytes, no trailing newline.
    expect(sha256(new TextEncoder().encode(FIXED_TEXT))).toBe(FIXED_SHA256);
  });

  test("the writer's canonical text of every case is the file's preimage, byte for byte", () => {
    expect(cases.length).toBeGreaterThanOrEqual(14);
    const got = cases.map((c) => [c.name, Buffer.from(canonical(preimageOf(c)), "utf8").toString("hex")]);
    expect(got).toEqual(cases.map((c) => [c.name, Buffer.from(c.preimage, "utf8").toString("hex")]));
  });

  test("the writer gives every case the inv the file pins", () => {
    expect(cases.map((c) => [c.name, computeInv(preimageOf(c))])).toEqual(cases.map((c) => [c.name, c.inv]));
  });

  test("array order stays significant", () => {
    const inv = (name: string) => computeInv(preimageOf(cases.find((c) => c.name === name)!));
    expect(inv("array-order-1-2")).not.toBe(inv("array-order-2-1"));
  });

  test.skipIf(!HAS_CORE_WASM)("computeInv handles non-object resolved values via canonical + sha256", () => {
    const date = new Date("2026-01-02T03:04:05.678Z");
    const inputs = [{ path: "in.txt", role: "file", sha256: "a".repeat(64) }];
    const nonObjects: unknown[] = ["hello", 42, true, 9007199254740993n, null, undefined, [1, { b: 2, a: 3 }], date];
    for (const resolved of nonObjects) {
      const pre = { tool: "non-obj", v: "1.0.0", command: "run", resolved, inputs };
      expect(pkgComputeInv(pre)).toBe(pkgSha256(pkgCanonical(pre)));
    }
  });
});

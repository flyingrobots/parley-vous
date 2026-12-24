// The ADR 0001, Decision 3 proof is ordered: no instantiation of different bytes and no usable
// bridge after a disagreement between the package and the core's first export.
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { loadVerifiedCore } from "../src/core-loader.ts";

const wasm = Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0); // An empty, valid Wasm module.
const wanted = { core: "0.1.0", schemaSetDigest: "1".repeat(64), bridgeSetDigest: "2".repeat(64) };
const pins = { ...wanted, coreSha256: createHash("sha256").update(wasm).digest("hex") };
const response = (identity: unknown) => ({ identity: () => new TextEncoder().encode(JSON.stringify(identity)) });

test("different module bytes are refused before the host instantiates them", () => {
  let instantiated = false;
  expect(() => loadVerifiedCore(Uint8Array.of(...wasm, 0), pins, () => {
    instantiated = true;
    return response(wanted);
  })).toThrow(expect.objectContaining({ code: "bridge.core_digest_mismatch" }));
  expect(instantiated).toBe(false);
});

test("a loader compares both generated schema identities and the core version", () => {
  for (const wrong of [
    { ...wanted, core: "0.2.0" }, { ...wanted, schemaSetDigest: pins.bridgeSetDigest },
    { ...wanted, bridgeSetDigest: pins.schemaSetDigest }, {}, null,
  ]) {
    expect(() => loadVerifiedCore(wasm, pins, () => response(wrong)))
      .toThrow(expect.objectContaining({ code: "bridge.schema_set_mismatch" }));
  }
  const good = response(wanted);
  expect(loadVerifiedCore(wasm, pins, () => good)).toBe(good);
});

test("a malformed or repeated identity field cannot supply the proof", () => {
  const valid = JSON.stringify(wanted);
  for (const raw of [
    new TextEncoder().encode(valid.replace("{", '{"core":"other",')),
    new TextEncoder().encode(valid.replace("{", '{"extra":"unrecognised",')),
    Uint8Array.of(255),
  ]) {
    expect(() => loadVerifiedCore(wasm, pins, () => ({ identity: () => raw })))
      .toThrow(expect.objectContaining({ code: "bridge.schema_set_mismatch" }));
  }
});

test("repeated reads reuse verified code but instantiate and check a fresh bridge each time", () => {
  const modules: WebAssembly.Module[] = [];
  const load = (identity: unknown) => loadVerifiedCore(wasm.slice(), pins, module => {
    modules.push(module);
    return response(identity);
  });
  const first = load(wanted);
  expect(load(wanted)).not.toBe(first);
  expect(modules).toHaveLength(2);
  expect(modules[1]).toBe(modules[0]);
  expect(() => load({ ...wanted, core: "wrong" })).toThrow(expect.objectContaining({ code: "bridge.schema_set_mismatch" }));
  expect(() => loadVerifiedCore(new Uint8Array(wasm.length), pins, () => response(wanted)))
    .toThrow(expect.objectContaining({ code: "bridge.core_digest_mismatch" }));
});

test("prototype-inherited pin properties are refused even with four own keys", () => {
  const inherited = Object.assign(Object.create(pins), { a: 1, b: 2, c: 3, d: 4 });
  expect(() => loadVerifiedCore(wasm, inherited, () => response(wanted)))
    .toThrow(expect.objectContaining({ code: "bridge.core_digest_mismatch" }));
});

// Read the same original receipt bytes as the native bridge and wasmtime-py.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { MemoryHost } from "./memory-host.ts";
import { envPath, missingInput } from "./required.ts";
import { instantiate } from "./stub-host.ts";

const fixture = new URL("../../parley-vous-core/tests/fixtures/bridge/", import.meta.url);
const receipt = readFileSync(new URL("boundary-receipt.jsonl", fixture));
const query = readFileSync(new URL("boundary-query.json", fixture));
const run = "01M8TBWYSD0000000000000000";
const dir = "/work/.parley-vous/receipts";
const path = dir + "/" + run + ".jsonl";
const modulePath = envPath("PARLEY_VOUS_WASM_MODULE");
if (modulePath === undefined) {
  missingInput("PARLEY_VOUS_WASM_MODULE", "receipt byte fidelity");
} else {
  const wasm = new WebAssembly.Module(readFileSync(modulePath));
  for (const malformed of [false, true]) {
    test(`read preserves source bytes and classifies malformed UTF-8 (malformed=${malformed})`, () => {
      const bytes = Buffer.from(receipt);
      if (malformed) {
        const at = bytes.indexOf("é");
        expect(at).toBeGreaterThanOrEqual(0);
        bytes[at] = 0xff;
      }
      const ports = new MemoryHost().ports();
      ports.createDirAll(dir, "default");
      ports.createNew(path, bytes, "default");
      const response = instantiate(wasm, ports).bridge.read(query);
      const expected = malformed ? "read-malformed.json" : "read-valid.json";
      expect(Buffer.from(response)).toEqual(readFileSync(new URL(expected, fixture)));
      const answer = JSON.parse(new TextDecoder("utf-8", {fatal: true}).decode(response));
      expect([answer.outcome.code, answer.status, answer.recorded]).toEqual(["read.recorded", 0, true]);
      const events = answer.answer.records.filter((r: {run: string}) => r.run === run).map((r: {event: string}) => r.event);
      expect(events).toContain("receipt.head");
      expect(events).toContain("end");
      expect(events.includes("result")).toBe(!malformed);
      expect(ports.read(path)).toEqual({ok: bytes});
    });
  }
  test("an unconfirmed query append returns read.unrecorded", () => {
    const ports = new MemoryHost().ports();
    const append = ports.append;
    ports.append = (path, bytes, flags) => new TextDecoder().decode(bytes).includes('"event":"query"')
      ? {err: {kind: {tag: "other"}, message: "fixture append failure"}}
      : append(path, bytes, flags);
    const response = instantiate(wasm, ports).bridge.read(query);
    expect(Buffer.from(response)).toEqual(readFileSync(new URL("read-append-fault.json", fixture)));
    const answer = JSON.parse(new TextDecoder("utf-8", {fatal: true}).decode(response));
    expect([answer.outcome.code, answer.status, answer.recorded]).toEqual(["read.unrecorded", 4, false]);
  });
}

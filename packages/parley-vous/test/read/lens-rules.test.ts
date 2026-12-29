// Reader-side legal-combinations checks for `parley-vous.lens` (issue #566, OG-46) and
// multi-version scoping of `invocationPairErrors` / `checkLensRules` (issue #812).
import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { validator } from "../../src/read/validate.ts";
import { SCHEMAS } from "../../src/schemas.ts";

const ROOT = resolve(import.meta.dir, "../../../..");
const HAS_CORE_WASM = existsSync(join(ROOT, "packages/parley-vous/core/parley-vous.wasm"));

interface CorpusCase {
  id: string;
  expect: "valid" | "invalid" | "invalid_reader_check";
  because: string;
  line: Record<string, unknown>;
}

function loadCorpus(relPath: string): CorpusCase[] {
  const text = readFileSync(resolve(import.meta.dir, "../../../..", relPath), "utf8");
  return text
    .split(/\r?\n/)
    .filter((line) => line.trim().length > 0)
    .map((line) => JSON.parse(line) as CorpusCase);
}

// Test the non-default JS/Ajv validator path (passing a shallow copy of SCHEMAS bypasses the
// core WASM delegation so both reader implementations are exercised independently).
const jsValidator = validator([...SCHEMAS]);

for (const [name, relPath] of [
  ["OG-09", "conformance/og/OG-09/validation-lines.jsonl"],
  ["OG-46", "conformance/og/OG-46/validation-lines.jsonl"],
] as const) {
  describe(`${name} validation lines (TS/Ajv reader path)`, () => {
    for (const entry of loadCorpus(relPath)) {
      test(entry.id, () => {
        const result = jsValidator.validate(entry.line);
        if (entry.expect === "valid") {
          expect(result.state).toBe("validated");
        } else {
          expect(result.state).toBe("invalid");
        }
      });
    }
  });
}

const FROZEN_LENS_1_0_0: Record<string, unknown> = {
  event: "lens",
  t: 1767225600000,
  seq: 2,
  run: "01M81NYC9E28S33150VJB09002",
  query: { run: "01M81NYC9E28S33150VJB09002", seq: 1 },
  asker: { tool: "check", cwd: "/work" },
  view: "everything",
  budget: { records: 100 },
  window: { from: 0, to: 1767312000000 },
  loss: { bound: "none", excluded: 0, folded: 0 },
  runs: [
    {
      run: "01M81NYC9E28S33150VJB09001",
      tool: "count",
      v: "0.1.0",
      argv: ["count", "files"],
      resolved: { command: "files" },
      inv: "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
      outcome: "succeeded",
    },
  ],
  records: [{ run: "01M81NYC9E28S33150VJB09001", seq: 2 }],
  _schema: { id: "parley-vous.lens", version: "1.0.0" },
  producer: { tool: "parley-vous", v: "0.4.0", hostname: "localhost" },
};

const LENS_2_0_0_BASE: Record<string, unknown> = {
  event: "lens",
  t: 1767225600000,
  seq: 2,
  run: "01M81NYC9E28S33150VJB09002",
  query: { run: "01M81NYC9E28S33150VJB09002", seq: 1 },
  asker: { tool: "check" },
  authority: {
    policy: { id: "local-user", version: "1.0.0" },
    disclosure: "authorized_scope",
    narrowing: "none",
  },
  evidence: {
    identity: "unidentified",
    stable: "unknown",
    sources: [{ key: "repository", kind: "receipts", location: "repository" }],
  },
  coverage: {
    scope: "window",
    basis: "listing",
    inventory: "established",
    examined: "whole",
  },
  validation: { unvalidated: 0 },
  view: "everything",
  budget: { records: 100 },
  window: { axis: "writer_t", from: 0, to: 1767312000000 },
  loss: { bound: "none_in_scope", by: [], excluded: 0, folded: 0 },
  records: [{ run: "01M81NYC9E28S33150VJB09001", seq: 2 }],
  _schema: { id: "parley-vous.lens", version: "2.0.0" },
  producer: { tool: "parley-vous", v: "0.4.0", hostname: "localhost" },
};

describe("version-scoped invocationPairErrors and checkLensRules (#812)", () => {
  test("frozen parley-vous.lens@1.0.0 with runs[].inv and no inv_derivation validates (TS/Ajv path)", () => {
    const result = jsValidator.validate(FROZEN_LENS_1_0_0);
    expect(result).toEqual({
      state: "validated",
      schema: { id: "parley-vous.lens", version: "1.0.0" },
    });
  });

  test("frozen parley-vous.lens@1.0.0 with runs[].inv and bigint extension validates (TS/exact path)", () => {
    const result = jsValidator.validate({
      ...FROZEN_LENS_1_0_0,
      extra_id: 9007199254740993n,
    });
    expect(result).toEqual({
      state: "validated",
      schema: { id: "parley-vous.lens", version: "1.0.0" },
    });
  });

  test("frozen parley-vous.lens@1.0.0 does not apply 2.0.0 checkLensRules to open extension fields", () => {
    const result = jsValidator.validate({
      ...FROZEN_LENS_1_0_0,
      loss: { bound: "count-only", excluded: 1, folded: 0 },
      coverage: { inventory: "unknown", examined: "unknown" },
      runs: [
        {
          run: "01M81NYC9E28S33150VJB09001",
          inv: "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
          outcome: "succeeded",
          reported: { terminal: "end" },
          assessment: { status: "not_assessed", support: [] },
        },
      ],
    });
    expect(result).toEqual({
      state: "validated",
      schema: { id: "parley-vous.lens", version: "1.0.0" },
    });
  });

  test("parley-vous.lens@2.0.0 still rejects runs[].inv without inv_derivation (TS/Ajv path)", () => {
    const result = jsValidator.validate({
      ...LENS_2_0_0_BASE,
      runs: [
        {
          run: "01M81NYC9E28S33150VJB09001",
          inv: "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
          reported: { terminal: "end", code: 0, source: { run: "01M81NYC9E28S33150VJB09001", seq: 2 } },
          assessment: { status: "succeeded" },
        },
      ],
    });
    expect(result.state).toBe("invalid");
    if (result.state === "invalid") {
      expect(result.errors).toContain("/runs/0/inv_derivation is required when inv is present");
    }
  });

  test("parley-vous.lens@2.0.0 still rejects runs[].inv_derivation without inv (TS/Ajv path)", () => {
    const result = jsValidator.validate({
      ...LENS_2_0_0_BASE,
      runs: [
        {
          run: "01M81NYC9E28S33150VJB09001",
          inv_derivation: "core/1",
          reported: { terminal: "end", code: 0, source: { run: "01M81NYC9E28S33150VJB09001", seq: 2 } },
          assessment: { status: "succeeded" },
        },
      ],
    });
    expect(result.state).toBe("invalid");
    if (result.state === "invalid") {
      expect(result.errors).toContain("/runs/0/inv_derivation is invalid without inv");
    }
  });

  test("parley-vous.lens@2.0.0 accepts runs[] when inv and inv_derivation are paired (TS/Ajv path)", () => {
    const result = jsValidator.validate({
      ...LENS_2_0_0_BASE,
      runs: [
        {
          run: "01M81NYC9E28S33150VJB09001",
          inv: "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
          inv_derivation: "core/1",
          reported: { terminal: "end", code: 0, source: { run: "01M81NYC9E28S33150VJB09001", seq: 2 } },
          assessment: { status: "succeeded" },
        },
      ],
    });
    expect(result).toEqual({
      state: "validated",
      schema: { id: "parley-vous.lens", version: "2.0.0" },
    });
  });

  test("frozen parley-vous.cache.hit@1.0.0 with bare inv validates", () => {
    const result = jsValidator.validate({
      event: "cache.hit",
      t: 1767225600000,
      seq: 2,
      run: "01M81NYC9E28S33150VJB09002",
      inv: "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
      served_run: "01M81NYC9E28S33150VJB09001",
      receipt: "/work/.parley-vous/receipts/01M81NYC9E28S33150VJB09001.jsonl",
      _schema: { id: "parley-vous.cache.hit", version: "1.0.0" },
      producer: { tool: "parley-vous", v: "0.4.0", hostname: "localhost" },
    });
    expect(result).toEqual({
      state: "validated",
      schema: { id: "parley-vous.cache.hit", version: "1.0.0" },
    });
  });

  test("1.0.0 Table 5 carriers (run.bootstrap, receipt.head, receipt.inputs) still enforce invocation-pair", () => {
    const carriers: ReadonlyArray<Record<string, unknown>> = [
      {
        event: "run",
        t: 1767225600000,
        seq: 0,
        tool: "t",
        v: "0.1.0",
        run: "01M81NYC9E28S33150VJB09001",
        paths: { receipt: "/work/r.jsonl" },
        _schema: { id: "parley-vous.run.bootstrap", version: "1.0.0" },
        producer: { tool: "t", v: "0.1.0", hostname: "h" },
      },
      {
        event: "receipt.head",
        t: 1767225600000,
        seq: 1,
        run: "01M81NYC9E28S33150VJB09001",
        tool: "t",
        v: "0.1.0",
        argv: ["t"],
        resolved: {},
        inputs: [],
        _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
        producer: { tool: "t", v: "0.1.0", hostname: "h" },
      },
      {
        event: "receipt.inputs",
        t: 1767225600000,
        seq: 2,
        run: "01M81NYC9E28S33150VJB09001",
        inputs: [],
        _schema: { id: "parley-vous.receipt.inputs", version: "1.0.0" },
        producer: { tool: "t", v: "0.1.0", hostname: "h" },
      },
    ];
    for (const base of carriers) {
      const bareInv = jsValidator.validate({ ...base, inv: "a".repeat(64) });
      expect(bareInv.state).toBe("invalid");
      const bareDeriv = jsValidator.validate({ ...base, inv_derivation: "core/1" });
      expect(bareDeriv.state).toBe("invalid");
      const paired = jsValidator.validate({ ...base, inv: "a".repeat(64), inv_derivation: "core/1" });
      expect(paired.state).toBe("validated");
    }
  });

  test.skipIf(!HAS_CORE_WASM)(
    "validator(SCHEMAS) core path accepts frozen lens@1.0.0 with bare inv and rejects lens@2.0.0 with bare inv",
    () => {
      const coreValidator = validator(SCHEMAS);
      expect(coreValidator.validate(FROZEN_LENS_1_0_0)).toEqual({
        state: "validated",
        schema: { id: "parley-vous.lens", version: "1.0.0" },
      });
      const v2 = coreValidator.validate({
        ...LENS_2_0_0_BASE,
        runs: [
          {
            run: "01M81NYC9E28S33150VJB09001",
            inv: "638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16",
            reported: { terminal: "end", code: 0, source: { run: "01M81NYC9E28S33150VJB09001", seq: 2 } },
            assessment: { status: "succeeded" },
          },
        ],
      });
      expect(v2.state).toBe("invalid");
    },
  );
});

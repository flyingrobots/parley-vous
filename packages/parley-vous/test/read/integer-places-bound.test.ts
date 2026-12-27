// Issue #465: bound numeric field classification work in the TypeScript receipt reader.
//
// `validator(customSchemas).integerPlaces` previously copied the entire container array/object
// for every candidate numeric path and re-ran full schema validation for each one, which is
// quadratic on a wide array of numbers such as `error.measured`.
import { expect, test } from "bun:test";
import { validator } from "../../src/read/validate.ts";
import { SCHEMAS } from "../../src/schemas.ts";

const errorSchema = SCHEMAS.find((s) => s.id === "parley-vous.error" && s.version === "1.0.0")!;
const customErrorValidator = validator([errorSchema]);

function errorRecord(measured: unknown[]): Record<string, unknown> {
  return {
    event: "error",
    t: 1,
    seq: 2,
    run: "01M81NYC9E28S33150VJB00001",
    code: "test.fail",
    problem: "threshold exceeded",
    measured,
    producer: { tool: "test", v: "1.0.0", hostname: "localhost", pid: 42 },
    _schema: { id: "parley-vous.error", version: "1.0.0" },
  };
}

test("integerPlaces preserves field-specific outcomes on non-branching schemas", () => {
  const record = errorRecord([0.5, 1.5, 2.5]);
  const places = [
    ["t"],
    ["seq"],
    ["producer", "pid"],
    ["measured", 0],
    ["measured", 1],
    ["measured", 2],
  ] as const;

  const found = customErrorValidator.integerPlaces(record, places);
  expect(found).toEqual([["t"], ["seq"], ["producer", "pid"]]);
  // Original record and array are not mutated.
  expect(record.t).toBe(1);
  expect(record.measured).toEqual([0.5, 1.5, 2.5]);
});

test("integerPlaces returns empty when a schema has no integer type anywhere", () => {
  const v = validator([
    {
      id: "custom.floats",
      version: "1.0.0",
      schema: {
        type: "object",
        properties: {
          values: { type: "array", items: { type: "number" } },
        },
      },
    },
  ]);
  const record = {
    values: Array.from({ length: 1_000 }, () => 0.5),
    _schema: { id: "custom.floats", version: "1.0.0" },
  };
  const places = Array.from({ length: 1_000 }, (_, i) => ["values", i] as const);
  expect(v.integerPlaces(record, places)).toEqual([]);
});

test("integerPlaces preserves per-place outcomes on branching schemas (if/then)", () => {
  const v = validator([
    {
      id: "custom.branching",
      version: "1.0.0",
      schema: {
        type: "object",
        if: { properties: { a: { type: "integer" } } },
        then: { properties: { b: { type: "integer" } } },
      },
    },
  ]);
  const record = {
    a: 1,
    b: 1,
    _schema: { id: "custom.branching", version: "1.0.0" },
  };
  // Setting `a` and `b` to 0.5 simultaneously would make `if` fail and hide `b`.
  expect(v.integerPlaces(record, [["a"], ["b"]])).toEqual([["b"]]);
});

test("integerPlaces preserves outcomes when the record holds a bigint", () => {
  const record = errorRecord([0.5, 1.5]);
  record.t = 9007199254740993n;
  const found = customErrorValidator.integerPlaces(record, [
    ["t"],
    ["seq"],
    ["producer", "pid"],
    ["measured", 0],
    ["measured", 1],
  ]);
  expect(found).toEqual([["t"], ["seq"], ["producer", "pid"]]);
});

test("integerPlaces bounds work across a wide free numeric array", () => {
  const run = (n: number): number => {
    const measured = Array.from({ length: n }, () => 0.5);
    const record = errorRecord(measured);
    const places = [
      ["t"] as const,
      ...Array.from({ length: n }, (_, i) => ["measured", i] as const),
    ];
    const start = performance.now();
    const found = customErrorValidator.integerPlaces(record, places);
    const elapsed = performance.now() - start;
    expect(found).toEqual([["t"]]);
    return elapsed;
  };

  // Warm up schema compilation once.
  run(100);

  const small = run(2_000);
  const large = run(8_000);
  // Linear work grows ~4x when n grows 4x; quadratic work grows ~16x.
  // Keep a generous ceiling so CI jitter never flakes while quadratic fails decisively.
  expect(large).toBeLessThan(Math.max(small * 9, 250));
});

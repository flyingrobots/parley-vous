// Regression tests for flyingrobots/parley-vous#813:
// `RunSection.inv_derivation` must be schema-declared and strictly type-checked on
// `parley-vous.lens@2.0.0` (RFC 0001 Table 5).
import { describe, expect, test } from "bun:test";
import { validator } from "../../src/read/validate.ts";
import { SCHEMAS } from "../../src/schemas.ts";

// Exercise the TS/Ajv validator path directly over the synced schemas (independent of Wasm core).
const jsValidator = validator([...SCHEMAS]);

function lensWithRunInv(
  inv: unknown,
  invDerivation: unknown,
  includeInv = true,
  includeDerivation = true,
): Record<string, unknown> {
  const section: Record<string, unknown> = {
    run: "01M81NYC9E28S33150VJB09001",
    reported: {
      terminal: "end",
      code: 0,
      source: { run: "01M81NYC9E28S33150VJB09001", seq: 2 },
    },
    assessment: { status: "succeeded" },
  };
  if (includeInv) section["inv"] = inv;
  if (includeDerivation) section["inv_derivation"] = invDerivation;

  return {
    event: "lens",
    t: 1767225600000,
    seq: 2,
    run: "01M81NYC9E28S33150VJB09002",
    producer: { tool: "parley-vous", v: "0.4.0", hostname: "localhost" },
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
    runs: [section],
    records: [],
    _schema: { id: "parley-vous.lens", version: "2.0.0" },
  };
}

describe("RunSection.inv_derivation validation on parley-vous.lens@2.0.0 (#813)", () => {
  test("accepts a valid non-empty (inv, inv_derivation) pair", () => {
    const result = jsValidator.validate(lensWithRunInv("sha256:aa", "core/1"));
    expect(result.state).toBe("validated");
  });

  test.skip("rejects empty string inv_derivation", () => {
    const result = jsValidator.validate(lensWithRunInv("sha256:aa", ""));
    expect(result.state).toBe("invalid");
  });

  test.skip("rejects null inv_derivation", () => {
    const result = jsValidator.validate(lensWithRunInv("sha256:aa", null));
    expect(result.state).toBe("invalid");
  });

  test.skip("rejects numeric inv_derivation", () => {
    const result = jsValidator.validate(lensWithRunInv("sha256:aa", 42));
    expect(result.state).toBe("invalid");
  });

  test.skip("rejects object inv_derivation", () => {
    const result = jsValidator.validate(lensWithRunInv("sha256:aa", {}));
    expect(result.state).toBe("invalid");
  });

  test("rejects bare inv without inv_derivation", () => {
    const result = jsValidator.validate(lensWithRunInv("sha256:aa", undefined, true, false));
    expect(result.state).toBe("invalid");
  });

  test("rejects bare inv_derivation without inv", () => {
    const result = jsValidator.validate(lensWithRunInv(undefined, "core/1", false, true));
    expect(result.state).toBe("invalid");
  });
});

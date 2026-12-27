// Regression tests for flyingrobots/parley-vous#624:
// `validator(schemas)` must validate tool-owned records against a caller-supplied schema
// matching the exact `(id, version)` pair before falling back to `unvalidated` (`tool_owned`).
import { describe, expect, test } from "bun:test";
import { validator } from "../../src/read/validate.ts";

const toolSchema = {
  id: "gh-profile.result",
  version: "1.0.0",
  schema: {
    type: "object",
    required: ["login", "count", "_schema"],
    properties: {
      login: { type: "string", minLength: 1 },
      count: { type: "integer", minimum: 0 },
      digest: { type: "string", format: "parley-vous-sha256" },
      _schema: { type: "object" },
    },
  },
};

const baseEnvelope = {
  event: "result",
  t: 1,
  seq: 1,
  run: "01J00000000000000000000000",
  producer: { tool: "gh-profile", v: "1.0.0", hostname: "h" },
};

describe("validator(schemas) with tool-owned records (#624)", () => {
  test("valid tool record with supplied schema is validated", () => {
    const v = validator([toolSchema]);
    const result = v.validate({
      ...baseEnvelope,
      login: "flyingrobots",
      count: 42,
      digest: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
      _schema: { id: "gh-profile.result", version: "1.0.0" },
    });
    expect(result).toEqual({
      state: "validated",
      schema: { id: "gh-profile.result", version: "1.0.0" },
    });
  });

  test("invalid tool record with supplied schema is invalid with errors", () => {
    const v = validator([toolSchema]);
    const result = v.validate({
      ...baseEnvelope,
      _schema: { id: "gh-profile.result", version: "1.0.0" },
    });
    expect(result.state).toBe("invalid");
    if (result.state !== "invalid") return;
    expect(result.schema).toEqual({ id: "gh-profile.result", version: "1.0.0" });
    expect(result.errors.some((e) => e.includes("login"))).toBe(true);
    expect(result.errors.some((e) => e.includes("count"))).toBe(true);
  });

  test("tool record enforces parley-vous formats from supplied schema", () => {
    const v = validator([toolSchema]);
    const result = v.validate({
      ...baseEnvelope,
      login: "flyingrobots",
      count: 1,
      digest: "NOT-A-SHA256",
      _schema: { id: "gh-profile.result", version: "1.0.0" },
    });
    expect(result.state).toBe("invalid");
    if (result.state !== "invalid") return;
    expect(result.errors.some((e) => e.includes("/digest") && e.includes("parley-vous-sha256"))).toBe(true);
  });

  test("tool record without supplied schema is still unvalidated (tool_owned)", () => {
    const v = validator([toolSchema]);
    const result = v.validate({
      ...baseEnvelope,
      _schema: { id: "other-tool.result", version: "1.0.0" },
    });
    expect(result).toEqual({
      state: "unvalidated",
      schema: { id: "other-tool.result", version: "1.0.0" },
      why: "tool_owned",
    });
  });

  test("tool record with different version than supplied schema is unvalidated (tool_owned)", () => {
    const v = validator([toolSchema]);
    const result = v.validate({
      ...baseEnvelope,
      login: "flyingrobots",
      count: 1,
      _schema: { id: "gh-profile.result", version: "2.0.0" },
    });
    expect(result).toEqual({
      state: "unvalidated",
      schema: { id: "gh-profile.result", version: "2.0.0" },
      why: "tool_owned",
    });
  });

  test("tool record with bigint beyond safe range is decided exactly", () => {
    const bigSchema = {
      id: "gh-profile.counter",
      version: "1.0.0",
      schema: {
        type: "object",
        required: ["value", "_schema"],
        properties: {
          value: { type: "integer", minimum: 0, maximum: 9007199254740991 },
          _schema: { type: "object" },
        },
      },
    };
    const unboundedSchema = {
      id: "gh-profile.unbounded",
      version: "1.0.0",
      schema: {
        type: "object",
        required: ["value", "_schema"],
        properties: {
          value: { type: "integer", minimum: 0 },
          _schema: { type: "object" },
        },
      },
    };
    const v = validator([bigSchema, unboundedSchema]);

    const ok = v.validate({
      ...baseEnvelope,
      value: 9007199254740993n,
      _schema: { id: "gh-profile.unbounded", version: "1.0.0" },
    });
    expect(ok).toEqual({
      state: "validated",
      schema: { id: "gh-profile.unbounded", version: "1.0.0" },
    });

    const bad = v.validate({
      ...baseEnvelope,
      value: 9007199254740993n,
      _schema: { id: "gh-profile.counter", version: "1.0.0" },
    });
    expect(bad.state).toBe("invalid");
    if (bad.state !== "invalid") return;
    expect(bad.errors.some((e) => e.includes("/value"))).toBe(true);
  });

  test("enforces envelope t and seq bounds before selecting a supplied tool schema", () => {
    const looseToolSchema = {
      id: "gh-profile.loose",
      version: "1.0.0",
      schema: {
        type: "object",
        required: ["_schema"],
        properties: {
          _schema: { type: "object" },
        },
      },
    };
    const v = validator([looseToolSchema]);

    const overBigint = v.validate({
      ...baseEnvelope,
      t: 9007199254740992n,
      seq: 1n,
      _schema: { id: "gh-profile.loose", version: "1.0.0" },
    });
    expect(overBigint).toEqual({
      state: "invalid",
      schema: { id: "gh-profile.loose", version: "1.0.0" },
      errors: ["/t must be <= 9007199254740991"],
    });

    const overNumber = v.validate({
      ...baseEnvelope,
      t: 1,
      seq: 9007199254740992,
      _schema: { id: "gh-profile.loose", version: "1.0.0" },
    });
    expect(overNumber).toEqual({
      state: "invalid",
      schema: { id: "gh-profile.loose", version: "1.0.0" },
      errors: ["/seq must be <= 9007199254740991"],
    });
  });
});

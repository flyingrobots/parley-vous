// Regression tests for flyingrobots/parley-vous#624:
// `validator(schemas)` must validate tool-owned records against a caller-supplied schema
// matching the exact `(id, version)` pair before falling back to `unvalidated` (`tool_owned`).
import { describe, expect, test } from "bun:test";
import { validator } from "../../src/read/validate.ts";
import { SCHEMAS } from "../../src/schemas.ts";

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

// Regression tests for flyingrobots/parley-vous#825:
// Oracle: spec §1.3 / §1.5 and Rust `Validator::validate` (`crates/parley-vous-core/src/read/validate.rs`).
describe("envelopeBound negative bounds and merged schema errors (#825)", () => {
  const validToolPayload = {
    login: "flyingrobots",
    count: 1,
    _schema: { id: "gh-profile.result", version: "1.0.0" },
  };

  const validShippedEnd = {
    ...baseEnvelope,
    event: "end",
    status: 0,
    receipt: "/tmp/parley.jsonl",
    redacted: false,
    _schema: { id: "parley-vous.end", version: "2.0.0" },
  };

  test.skip("rejects negative number t on a supplied custom schema", () => {
    const v = validator([toolSchema]);
    expect(v.validate({ ...baseEnvelope, ...validToolPayload, t: -1, seq: 0 })).toEqual({
      state: "invalid",
      schema: { id: "gh-profile.result", version: "1.0.0" },
      errors: ["/t must be >= 0"],
    });
  });

  test.skip("rejects negative number seq on a supplied custom schema", () => {
    const v = validator([toolSchema]);
    expect(v.validate({ ...baseEnvelope, ...validToolPayload, t: 0, seq: -1 })).toEqual({
      state: "invalid",
      schema: { id: "gh-profile.result", version: "1.0.0" },
      errors: ["/seq must be >= 0"],
    });
  });

  test.skip("rejects negative bigint t and seq on a supplied custom schema", () => {
    const v = validator([toolSchema]);
    expect(v.validate({ ...baseEnvelope, ...validToolPayload, t: -1n, seq: 0n })).toEqual({
      state: "invalid",
      schema: { id: "gh-profile.result", version: "1.0.0" },
      errors: ["/t must be >= 0"],
    });
    expect(v.validate({ ...baseEnvelope, ...validToolPayload, t: 0n, seq: -1n })).toEqual({
      state: "invalid",
      schema: { id: "gh-profile.result", version: "1.0.0" },
      errors: ["/seq must be >= 0"],
    });
  });

  test.skip("reports both envelope bound and matched custom schema errors together for numbers", () => {
    const v = validator([toolSchema]);
    const result = v.validate({
      ...baseEnvelope,
      t: -1,
      seq: 9007199254740992,
      count: -5,
      _schema: { id: "gh-profile.result", version: "1.0.0" },
    });
    expect(result.state).toBe("invalid");
    if (result.state !== "invalid") return;
    expect(result.schema).toEqual({ id: "gh-profile.result", version: "1.0.0" });
    expect(result.errors).toContain("/t must be >= 0");
    expect(result.errors).toContain("/seq must be <= 9007199254740991");
    expect(result.errors.some((e) => e.includes("login"))).toBe(true);
    expect(result.errors.some((e) => e.includes("/count"))).toBe(true);
  });

  test.skip("reports both envelope bound and matched custom schema errors together for bigints", () => {
    const v = validator([toolSchema]);
    const result = v.validate({
      ...baseEnvelope,
      t: 9007199254740992n,
      seq: -1n,
      count: -5,
      _schema: { id: "gh-profile.result", version: "1.0.0" },
    });
    expect(result.state).toBe("invalid");
    if (result.state !== "invalid") return;
    expect(result.schema).toEqual({ id: "gh-profile.result", version: "1.0.0" });
    expect(result.errors).toContain("/t must be <= 9007199254740991");
    expect(result.errors).toContain("/seq must be >= 0");
    expect(result.errors.some((e) => e.includes("login"))).toBe(true);
    expect(result.errors.some((e) => e.includes("/count"))).toBe(true);
  });

  test.skip("reports both envelope bound and payload schema errors on shipped schemas (TS path)", () => {
    const jsValidator = validator([...SCHEMAS]);
    const { status: _omit, ...missingStatus } = validShippedEnd;

    for (const bad of [
      { ...missingStatus, t: 9007199254740992n, seq: 1n },
      { ...missingStatus, t: -1, seq: 1 },
      { ...missingStatus, t: -1n, seq: 1n },
      { ...missingStatus, t: 1, seq: -1 },
      { ...missingStatus, t: 1n, seq: -1n },
    ]) {
      const tsResult = jsValidator.validate(bad);
      expect(tsResult.state).toBe("invalid");
      if (tsResult.state !== "invalid") return;
      const expectedBound = bad.t === -1 || bad.t === -1n
        ? "/t must be >= 0"
        : bad.t === 9007199254740992n
          ? "/t must be <= 9007199254740991"
          : "/seq must be >= 0";
      expect(tsResult.errors).toContain(expectedBound);
      expect(tsResult.errors.filter((e) => e === expectedBound).length).toBe(1);
      expect(tsResult.errors.some((e) => e.includes("status"))).toBe(true);
    }
  });

  test.skip("returns invalid (not partial) when an unknown protocol schema has out-of-range t or seq", () => {
    const v = validator([toolSchema]);
    for (const bad of [
      { ...baseEnvelope, t: -1, seq: 0, _schema: { id: "parley-vous.future.event", version: "9.0.0" } },
      { ...baseEnvelope, t: 0n, seq: -1n, _schema: { id: "parley-vous.future.event", version: "9.0.0" } },
      { ...baseEnvelope, t: 9007199254740992n, seq: 0n, _schema: { id: "parley-vous.future.event", version: "9.0.0" } },
    ]) {
      const result = v.validate(bad);
      expect(result.state).toBe("invalid");
      if (result.state !== "invalid") return;
      expect(result.schema).toEqual({ id: "parley-vous.future.event", version: "9.0.0" });
      expect(result.errors.length).toBe(1);
    }
  });

  test.skip("returns invalid (not unvalidated) when an unknown tool schema or missing _schema has negative t or seq", () => {
    const v = validator([toolSchema]);
    expect(
      v.validate({ ...baseEnvelope, t: -1, seq: 0, _schema: { id: "other-tool.result", version: "1.0.0" } }),
    ).toEqual({
      state: "invalid",
      schema: { id: "other-tool.result", version: "1.0.0" },
      errors: ["/t must be >= 0"],
    });
    expect(v.validate({ ...baseEnvelope, t: 0, seq: -1n })).toEqual({
      state: "invalid",
      schema: { id: "", version: "" },
      errors: ["/seq must be >= 0"],
    });
  });

  test.skip("returns invalid (not partial) when bigint schema verdict is undecided alongside an envelope bound error", () => {
    const undecidedSchema = {
      id: "gh-profile.undecided",
      version: "1.0.0",
      schema: {
        type: "object",
        properties: {
          value: { type: "integer", format: "int64" },
          _schema: { type: "object" },
        },
      },
    };
    const v = validator([undecidedSchema]);
    expect(
      v.validate({
        ...baseEnvelope,
        t: -1n,
        value: 9007199254740993n,
        _schema: { id: "gh-profile.undecided", version: "1.0.0" },
      }),
    ).toEqual({
      state: "invalid",
      schema: { id: "gh-profile.undecided", version: "1.0.0" },
      errors: ["/t must be >= 0"],
    });
  });
});

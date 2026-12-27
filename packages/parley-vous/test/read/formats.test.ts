// Regression tests for flyingrobots/parley-vous#623:
// `validator(schemas)` (the Ajv path when `schemas !== SCHEMAS`) must enforce all seven
// Parley-vous string formats defined in spec §4.7, not accept any string.
import { describe, expect, test } from "bun:test";
import { validator } from "../../src/read/validate.ts";
import { SCHEMAS } from "../../src/schemas.ts";

const errorSchema = SCHEMAS.find((s) => s.id === "parley-vous.error" && s.version === "1.0.0")!;

const baseEnvelope = {
  event: "error",
  t: 1,
  seq: 1,
  run: "01J00000000000000000000000",
  producer: { tool: "t", v: "1.0.0", hostname: "h" },
};

describe("reader format validation (spec §4.7, #623)", () => {
  test("parley-vous.error with code 'NOT A CODE' is invalid naming /code and parley-vous-code", () => {
    const v = validator([errorSchema]);
    const result = v.validate({
      ...baseEnvelope,
      code: "NOT A CODE",
      problem: "boom",
      _schema: { id: "parley-vous.error", version: "1.0.0" },
    });
    expect(result.state).toBe("invalid");
    if (result.state !== "invalid") return;
    expect(result.errors.some((e) => e.includes("/code") && e.includes("parley-vous-code"))).toBe(true);
  });

  const cases: ReadonlyArray<{
    format: string;
    accepted: string;
    rejected: string;
  }> = [
    {
      format: "parley-vous-sha256",
      accepted: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
      rejected: "0123456789ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef",
    },
    {
      format: "parley-vous-hex",
      accepted: "deadbeef",
      rejected: "abc",
    },
    {
      format: "parley-vous-code",
      accepted: "io.read_failed",
      rejected: "NOT A CODE",
    },
    {
      format: "parley-vous-startup-code",
      accepted: "startup.bad_config",
      rejected: "runtime.bad_config",
    },
    {
      format: "parley-vous-semver",
      accepted: "1.2.3",
      rejected: "01.2.3",
    },
    {
      format: "parley-vous-absolute-path",
      accepted: "/tmp/receipt.jsonl",
      rejected: "tmp/receipt.jsonl",
    },
    {
      format: "parley-vous-relative-path",
      accepted: "blobs/a.bin",
      rejected: "../blobs/a.bin",
    },
  ];

  for (const { format, accepted, rejected } of cases) {
    test(`${format}: accepts valid string and rejects invalid string`, () => {
      const id = `parley-vous.test_format_${format.replaceAll("-", "_")}`;
      const v = validator([
        {
          id,
          version: "1.0.0",
          schema: {
            type: "object",
            required: ["value", "_schema"],
            properties: {
              value: { type: "string", format },
              _schema: { type: "object" },
            },
          },
        },
      ]);

      const ok = v.validate({
        ...baseEnvelope,
        value: accepted,
        _schema: { id, version: "1.0.0" },
      });
      expect(ok.state).toBe("validated");

      const bad = v.validate({
        ...baseEnvelope,
        value: rejected,
        _schema: { id, version: "1.0.0" },
      });
      expect(bad.state).toBe("invalid");
      if (bad.state !== "invalid") return;
      expect(bad.errors.some((e) => e.includes("/value") && e.includes(format))).toBe(true);
    });
  }
});

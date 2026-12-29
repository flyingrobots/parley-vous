import { describe, expect, test } from "bun:test";
import { QUERY_SCHEMA, queryRecord, validator, type AcceptedQuery } from "../../src/read/index.ts";

describe("parley-vous.query@2.0.0 record construction (#814)", () => {
  test.skip("queryRecord emits a schema-valid parley-vous.query@2.0.0 payload with window.axis and authority", () => {
    const accepted: AcceptedQuery = {
      asker: { tool: "agent", cwd: "/work", task: "flyingrobots/parley-vous#814", on_behalf_of: "alice" },
      view: "what-ran",
      budget: { records: 20 },
      window: { axis: "writer_t", from: 0, to: 100 },
      budgetDefaulted: true,
    };
    const body = queryRecord(accepted);
    expect(body["authority"]).toEqual({ source: "none" });
    expect((body["window"] as Record<string, unknown>)["axis"]).toBe("writer_t");
    expect((body["asker"] as Record<string, unknown>)["on_behalf_of"]).toBe("alice");

    const fullLine: Record<string, unknown> = {
      ...body,
      t: 1_796_181_228_333,
      seq: 2,
      run: "01M81NYC9E28S33150VJB00001",
      producer: { tool: "parley-vous", v: "0.4.0", hostname: "localhost" },
      _schema: QUERY_SCHEMA,
    };
    const verdict = validator().validate(fullLine);
    expect(verdict.state).toBe("validated");
  });
});

import { describe, expect, test } from "bun:test";
import { QUERY_SCHEMA, planQuery, queryRecord, validator, type AcceptedQuery } from "../../src/read/index.ts";

function withEnvelope(body: Record<string, unknown>): Record<string, unknown> {
  return {
    ...body,
    t: 1_796_181_228_333,
    seq: 2,
    run: "01M81NYC9E28S33150VJB00001",
    producer: { tool: "parley-vous", v: "0.4.0", hostname: "localhost" },
    _schema: QUERY_SCHEMA,
  };
}

describe("parley-vous.query@2.0.0 record construction (#814)", () => {
  test("queryRecord emits a schema-valid parley-vous.query@2.0.0 payload with window.axis and authority", () => {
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

    const verdict = validator().validate(withEnvelope(body));
    expect(verdict.state).toBe("validated");
  });

  test("queryRecord carries an explicit named authority and fills writer_t when axis is absent", () => {
    const accepted = {
      asker: { tool: "agent" },
      view: "everything",
      budget: { records: 5 },
      window: { from: 0, to: 10 } as AcceptedQuery["window"],
      budgetDefaulted: false,
    } satisfies AcceptedQuery;
    const named = { source: "named", policy: { id: "local-user", version: "1.0.0" } } as const;
    const body = queryRecord(accepted, named);
    expect(body["authority"]).toEqual(named);
    expect(body["window"]).toEqual({ axis: "writer_t", from: 0, to: 10 });

    const verdict = validator().validate(withEnvelope(body));
    expect(verdict.state).toBe("validated");
  });

  test("planQuery preserves asker.on_behalf_of and refuses empty on_behalf_of or invalid window.axis", () => {
    const ok = planQuery({
      asker: { tool: "agent", on_behalf_of: "alice" },
      view: "what-ran",
      window: { axis: "writer_t", from: 0, to: 100 },
    });
    expect(ok.refused).toBe(false);
    if (ok.refused) throw new Error("expected accepted plan");
    expect(ok.query.asker.on_behalf_of).toBe("alice");
    expect(ok.query.window).toEqual({ axis: "writer_t", from: 0, to: 100 });

    const emptyPrincipal = planQuery({
      asker: { tool: "agent", on_behalf_of: "" },
      view: "what-ran",
      window: { axis: "writer_t", from: 0, to: 100 },
    });
    expect(emptyPrincipal.refused).toBe(true);
    if (!emptyPrincipal.refused) throw new Error("expected refusal");
    expect(emptyPrincipal.refusals.map((r) => r.code)).toEqual(["query.asker_invalid"]);

    for (const axis of ["bogus", "", 123, null, true] as unknown[]) {
      const badWindow = planQuery({
        asker: { tool: "agent" },
        view: "what-ran",
        window: { axis: axis as string, from: 0, to: 100 },
      });
      expect(badWindow.refused).toBe(true);
      if (!badWindow.refused) throw new Error(`expected refusal for axis=${String(axis)}`);
      expect(badWindow.refusals.map((r) => r.code)).toEqual(["query.window_invalid"]);
    }
  });
});

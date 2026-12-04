// The generated bridge payload types (flyingrobots/parley-vous#330), `src/bridge.generated.ts`. Two
// runners, as in messages.types.test.ts: `bun run typecheck` for the type tests (each
// `@ts-expect-error` line must be a compile error), and `bun test` for the runtime ones.
//
// An embedded protocol message is a JSON object the payload carries as it is (owner decision of
// 2026-12-04, ADR 0001 Decision 2): its type is `Record<string, unknown>`, so it takes a message
// whatever its numbers are (a `bigint`, a source-text wrapper), with a `null` member kept apart from
// an absent one, and with any `_schema` pair. The module is types only: it has no runtime export,
// so nothing in it parses, converts or validates a message.
import { describe, expect, test } from "bun:test";
import type * as Bridge from "../src/bridge.generated.ts";

// Oracle: ADR 0001, Table 8: a TypeScript `bigint` is how an integer beyond 2^53-1 is held.
const record = {
  event: "result",
  count: 123456789012345678901234567890n,
  ratio: { source: "0.1000000000000000000000000000000000000001" },
  note: null,
  _schema: { id: "count.result", version: "1.0.0" },
};
const request: Bridge.EmitRequest = { record, route: "stdout" };
const answer: Bridge.ReadAnswer = { outcome: { code: "read.answered" }, answer: { event: "lens", _schema: { id: "parley-vous.lens", version: "9.9.9" } } };
const ended: Bridge.EndOutcome = { outcome: { code: "write.ended" }, status: 0 };
const declared: Bridge.ToolDeclaration = {
  tool: "count", version: "1.0.0",
  commands: [{ name: "files", intent: "count files", effects: { reads: ["."], writes: [], network: false, idempotent: true }, secrets: [], emits: [{ id: "count.result", version: "1.0.0", schema: { type: "object" } }] }],
};
const started: Bridge.StartConfiguration = { argv: ["files", "."] };
const asked: Bridge.ReadRequest = { query: { event: "query", _schema: { id: "parley-vous.query", version: "1.0.0" } } };
const emitted: Bridge.EmitOutcome = { outcome: { code: "write.written" }, line: { ...record, t: 1, seq: 2, run: "r" } };
void [answer, ended, declared, started, asked, emitted];

describe("the generated bridge payload types", () => {
  test("the module is types only: it has no runtime export", async () => {
    expect(Object.keys(await import("../src/bridge.generated.ts"))).toEqual([]);
  });
  test("a payload holds the caller's message object, unconverted", () => {
    expect(request.record).toBe(record);
    expect(request.record["count"]).toBe(123456789012345678901234567890n);
    expect("note" in request.record && request.record["note"] === null).toBe(true);
    expect("remedy" in request.record).toBe(false);
  });
});

// --- What the payload itself refuses is a compile error; what the message holds is not. ---

// @ts-expect-error an embedded message is a JSON object, not its text.
export const asText: Bridge.EmitRequest = { record: JSON.stringify(record), route: "stdout" };
// @ts-expect-error a route is one of stdout, stderr and receipt.
export const badRoute: Bridge.EmitRequest = { record, route: "stdin" };
// @ts-expect-error every outcome payload names its outcome.
export const noOutcome: Bridge.ReadAnswer = { answer: {} };
// @ts-expect-error a payload has no `_schema`: it is identified by the operation that takes it (ADR 0001, Table 7).
export const withSchema: Bridge.StartConfiguration = { argv: [], _schema: { id: "x.y", version: "1.0.0" } };

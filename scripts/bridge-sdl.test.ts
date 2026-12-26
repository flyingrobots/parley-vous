// The bridge SDL and what it generates (ADR 0001, Decision 1; flyingrobots/parley-vous#330). The
// bridge payloads are written in spec/parley-vous-bridge.graphql, apart from the protocol, and
// generated into one JSON Schema per payload under generated/bridge/ and three modules. This file
// holds the generated files to what the bridge needs of them; scripts/generate.test.ts holds them
// to the manifest.
//
// The owner's decision of 2026-12-04 on flyingrobots/parley-vous#330 is binding here: an embedded
// protocol message is typed as a JSON object (`@parley_vous_scalar(json: "object")`), carried as it
// is, and a payload that is valid against its schema says nothing about the message inside it.
import { describe, expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { PARLEY_VOUS_FORMATS } from "./lib/check.ts";
import { BRIDGE_MODULES, BRIDGE_SCHEMAS, BRIDGE_SDL, BUNDLE, MANIFEST, schemaSetDigest } from "./generate.ts";

const sdl = readFileSync(BRIDGE_SDL, "utf8");
/** Each payload type the SDL declares, by name, read from the SDL's text. */
const payloads = [...sdl.matchAll(/^type (\w+) @parley_vous_payload\b/gm)].map((m) => m[1]!).sort();
/** Each field typed ProtocolMessage, as `<Payload>.<field>`, read from the SDL's text. */
const embedded: string[] = [];
let current = "";
for (const line of sdl.split("\n")) {
  const t = /^type (\w+)/.exec(line);
  if (t) current = t[1]!;
  const f = /^\s+(\w+): ProtocolMessage!?(\s|$)/.exec(line);
  if (f) embedded.push(`${current}.${f[1]}`);
}
const schemaOf = (name: string) => JSON.parse(readFileSync(`${BRIDGE_SCHEMAS}/${name}.schema.json`, "utf8"));
const ajv = () => {
  const a = new Ajv2020({ strict: false, allErrors: true });
  addFormats(a);
  for (const name of PARLEY_VOUS_FORMATS) a.addFormat(name, true); // spec §4.7: the core decides them
  return a;
};

describe("the bridge SDL is apart from the protocol", () => {
  test("it declares the payloads of ADR 0001 and the bridge's exports, and no message", () => {
    // Oracle: ADR 0001 Decision 1's seven, and what the exports of wit/parley-vous.wit's `bridge`
    // interface return besides them: the start, abort and close outcomes and `identity`.
    expect(payloads).toEqual(["AbortOutcome", "CanonicalOutcome", "CanonicalRequest", "CaptureRequest", "CloseOutcome", "ComputeInvOutcome", "ComputeInvRequest", "DigestTreeOutcome", "DigestTreeRequest", "DirectRunRequest", "EmitOutcome", "EmitRequest", "EndOutcome", "HookReply", "HookRequest", "Identity", "InputOutcome", "InputRequest", "InvocationPlan", "OpenPlanOutcome", "OpenPlanRequest", "OpenStandaloneOutcome", "OpenStandaloneRequest", "QueryPlanOutcome", "QueryPlanRequest", "ReadAnswer", "ReadLoadOutcome", "ReadLoadRequest", "ReadRequest", "ReaderValidationReply", "ReaderValidationRequest", "RedactSecretsOutcome", "RedactSecretsRequest", "RetainHistoryOutcome", "RetainHistoryRequest", "RunState", "ScrubOutcome", "ScrubRequest", "StandaloneRankOutcome", "StandaloneRankRequest", "StartConfiguration", "StartOutcome", "StartupResolution", "ToolDeclaration", "UncaughtRequest", "ValidateRecordOutcome", "ValidateRecordRequest", "WriterOperationRequest"]);
    expect(schemaOf("InputOutcome").properties.inputs.items).toEqual({ type: "object" });
    expect(sdl).not.toContain("@parley_vous_message(");
    expect(sdl).not.toContain("@parley_vous_message_ref");
  });
  test("each payload has one schema file under generated/bridge, and nothing else is there", () => {
    expect(readdirSync(BRIDGE_SCHEMAS).sort()).toEqual(payloads.map((p) => `${p}.schema.json`));
  });
  test("a payload schema has no $id and names no message schema: a payload has no identity", () => {
    for (const p of payloads) {
      const text = readFileSync(`${BRIDGE_SCHEMAS}/${p}.schema.json`, "utf8");
      expect(JSON.parse(text).$id, p).toBeUndefined();
      expect(text, p).not.toContain("$ref");
      expect(text, p).not.toContain("flyingrobots.dev/parley-vous/schemas");
      expect(JSON.parse(text).title, p).toBe(p);
    }
  });
  test("no payload is in the bundle, which holds the 20 messages", () => {
    const defs = Object.keys(JSON.parse(readFileSync(BUNDLE, "utf8")).$defs);
    expect(defs).toHaveLength(20);
    for (const p of payloads) expect(defs).not.toContain(p);
  });
  test("the manifest pins the payload schemas by bridgeSetDigest, apart from schemaSetDigest", () => {
    const m = JSON.parse(readFileSync(MANIFEST, "utf8"));
    expect(Object.keys(m.bridge.schemas).sort()).toEqual(payloads.map((p) => `${BRIDGE_SCHEMAS}/${p}.schema.json`));
    expect(m.bridge.bridgeSetDigest).toBe(schemaSetDigest(m.bridge.schemas));
    expect(m.bridge.bridgeSetDigest).not.toBe(m.bundle.schemaSetDigest);
    expect(m.bridge.sdl).toEqual({ path: BRIDGE_SDL, sha256: expect.stringMatching(/^[0-9a-f]{64}$/) });
  });
  test("the modules carry no schema identity and no Line", () => {
    const text = (key: string) => readFileSync(BRIDGE_MODULES.find((m) => m.key === key)!.path, "utf8");
    expect(text("rust")).not.toContain("SCHEMA_ID");
    expect(text("rust")).not.toContain("SCHEMA_VERSION");
    expect(text("typescript")).not.toMatch(/\bLine\b/);
    expect(text("python")).not.toMatch(/\bLine\b/);
    // No field is `_schema`: the descriptions may name a message's `_schema` pair, a declaration may not.
    expect(text("rust")).not.toContain('"_schema"');
    expect(text("typescript")).not.toMatch(/^\s+_schema\??:/m);
    expect(text("python")).not.toContain("'_schema'");
  });
});

describe("an embedded protocol message is a JSON object and nothing more (owner decision, 2026-12-04)", () => {
  test("the SDL carries protocol messages and open tool objects as JSON objects", () => {
    // Oracle: ADR 0001 Decision 1: the emitted record and line, the sidecar line, the end line, the
    // query record and the reader's answer are protocol messages carried by a payload; so is the
    // first line a start wrote, the bootstrap or startup.failed line.
    expect(embedded.sort()).toEqual(["CompleteOpenRead.counts", "CompleteOpenRead.decline", "CompleteOpenRead.load", "CompleteOpenRead.question", "CompleteRankedRead.counts", "CompleteRankedRead.decline", "CompleteRankedRead.load", "CompleteRankedRead.question", "CompleteRankedRead.ranking", "ComputeInvRequest.resolved", "EmitOutcome.line", "EmitOutcome.receiptCopy", "EmitOutcome.sidecar", "EmitRequest.receiptExtra", "EmitRequest.record", "EndOutcome.line", "HookReply.record", "HookRequest.record", "OpenPlanOutcome.query", "OpenPlanRequest.request", "OpenedRecord.held", "OpenedRecord.record", "QueryPlanOutcome.query", "QueryPlanRequest.request", "ReadAnswer.answer", "ReadLoadOutcome.load", "ReadRequest.query", "ReaderValidationReply.validation", "ReaderValidationRequest.record", "StandaloneRankOutcome.folding", "StandaloneRankOutcome.outcomes", "StandaloneRankOutcome.ranking", "StandaloneRankRecord.record", "StandaloneRankRequest.outcomes", "StartConfiguration.resolved", "StartOutcome.line", "StartupResolution.resolved", "ValidateRecordOutcome.validation", "WriterOperationRequest.receiptExtra", "WriterOperationRequest.record"]);
    expect(sdl).toMatch(/^scalar ProtocolMessage @parley_vous_scalar\(json: "object"\)$/m);
  });
  test("each embedded field's schema is `type: object` with its description, and no other keyword", () => {
    // Harvested from every payload schema: any property that is a bare object, wherever it sits, must
    // be declared as an embedded object, or as the schema document checked below.
    const bare: string[] = [];
    const walk = (node: unknown, payload: string): void => {
      if (Array.isArray(node)) return node.forEach((n) => walk(n, payload));
      if (node === null || typeof node !== "object") return;
      const o = node as Record<string, unknown>;
      if (o.properties && typeof o.properties === "object") {
        for (const [k, v] of Object.entries(o.properties as Record<string, Record<string, unknown>>)) {
          if (v.type === "object" && !("properties" in v)) {
            bare.push(`${payload}.${k}`);
            expect(Object.keys(v).sort(), `${payload}.${k}`).toEqual(["description", "type"]);
          }
        }
      }
      for (const v of Object.values(o)) walk(v, payload);
    };
    for (const p of payloads) walk(schemaOf(p), p);
    // The tool's declared schema document is the one other bare object, typed SchemaDocument: in a
    // command's emits and errors and in the list held by a directly constructed writer.
    expect(bare.sort()).toEqual([...embedded.map(e => e.replace(/^StandaloneRankRecord\./, "StandaloneRankRequest.").replace(/^(OpenedRecord|CompleteOpenRead|CompleteRankedRead)\./, "ReadAnswer.")), "ToolDeclaration.schema", "ToolDeclaration.schema", "DirectRunRequest.document"].sort());
    for (const e of embedded) {
      const [p, f] = e.split(".") as [string, string];
      const fields = p === "StandaloneRankRecord" ? schemaOf("StandaloneRankRequest").properties.records.items.properties : p === "OpenedRecord" ? schemaOf("ReadAnswer").properties.opened.items.properties : p === "CompleteOpenRead" ? schemaOf("ReadAnswer").properties.complete.properties : p === "CompleteRankedRead" ? schemaOf("ReadAnswer").properties.ranked.properties : schemaOf(p).properties;
      const s = fields[f];
      expect(Object.keys(s).sort(), e).toEqual(["description", "type"]);
      expect(s.type, e).toBe("object");
    }
  });
  test("a payload valid against its schema does not make the message inside it valid", () => {
    // A lens line its own shipped schema refuses: no envelope, no lens field, an unknown version.
    const lens = { event: "lens", _schema: { id: "parley-vous.lens", version: "9.9.9" } };
    const a = ajv();
    const lensSchema = JSON.parse(readFileSync("schemas/parley-vous.lens.schema.json", "utf8"));
    expect(a.validate(lensSchema, lens)).toBe(false);
    const outcome = { code: "read.answered" };
    const opened = { id: { run: "run-1", seq: 1 }, outcome: "opened" };
    const complete = { run: "run-1", receipt: "receipt.jsonl", query: opened.id, records: [], question: {}, load: {} };
    const cases: Record<string, unknown> = {
      "CompleteOpenRead.counts": { outcome, complete: { ...complete, counts: lens } },
      "CompleteOpenRead.decline": { outcome, complete: { ...complete, decline: lens } },
      "CompleteOpenRead.load": { outcome, complete: { ...complete, load: lens } },
      "CompleteOpenRead.question": { outcome, complete: { ...complete, question: lens } },
      ...Object.fromEntries(["counts","decline","load","question","ranking"].map(field => [
        "CompleteRankedRead." + field, {outcome,ranked:{run:"run-1",receipt:"receipt.jsonl",query:opened.id,question:{},load:{},[field]:lens}},
      ])),
      "QueryPlanRequest.request": {request:lens},
      "ComputeInvRequest.resolved": { tool: "tool", v: "1.0.0", command: "run", resolved: lens, inputs: [] },
      "QueryPlanOutcome.query": {outcome,query:lens},
      "OpenPlanRequest.request": { request: lens },
      "OpenPlanOutcome.query": { outcome, query: lens },
      "OpenedRecord.record": { outcome, opened: [{ ...opened, record: lens }] },
      "OpenedRecord.held": { outcome, opened: [{ ...opened, held: lens }] },
      "EmitRequest.receiptExtra": { record: {}, route: "stdout", receiptExtra: lens },
      "EmitOutcome.receiptCopy": { outcome, receiptCopy: lens },
      "EmitRequest.record": { record: lens, route: "stdout" },
      "StartConfiguration.resolved": { argv: [], resolved: lens },
      "StartupResolution.resolved": { resolved: lens },
      "EmitOutcome.line": { outcome, line: lens },
      "EmitOutcome.sidecar": { outcome, sidecar: lens },
      "HookRequest.record": { contract: "human_v1", record: lens },
      "HookReply.record": { contract: "history_v1", action: "project", record: lens },
      "EndOutcome.line": { outcome, line: lens },
      "ReadLoadOutcome.load": {outcome,load:lens},
      "ReadRequest.query": { query: lens },
      "ReaderValidationRequest.record": { contract: "validate_v1", record: lens },
      "ReaderValidationReply.validation": { contract: "validate_v1", validation: lens },
      "ReadAnswer.answer": { outcome, answer: lens },
      "StandaloneRankRecord.record": { operation: "rank", records: [{ run: "a", seq: 1, record: lens }] },
      "StandaloneRankRequest.outcomes": { operation: "fold", records: [], outcomes: lens },
      "StandaloneRankOutcome.outcomes": { outcome, outcomes: lens },
      "StandaloneRankOutcome.ranking": { outcome, ranking: lens },
      "StandaloneRankOutcome.folding": { outcome, folding: lens },
      "ValidateRecordOutcome.validation": { outcome, validation: lens },
      "WriterOperationRequest.record": { operation: "describe", record: lens },
      "WriterOperationRequest.receiptExtra": { operation: "writer_error", receiptExtra: lens },
      "StartOutcome.line": { outcome, line: lens },
    };
    expect(Object.keys(cases).sort()).toEqual([...embedded].sort());
    for (const [e, payload] of Object.entries(cases)) {
      const validate = a.compile(schemaOf(e.startsWith("StandaloneRankRecord.") ? "StandaloneRankRequest" : /^(OpenedRecord|CompleteOpenRead|CompleteRankedRead)\./.test(e) ? "ReadAnswer" : e.split(".")[0]!));
      expect(validate(payload), `${e}: ${JSON.stringify(validate.errors)}`).toBe(true);
    }
  });
  test("the payload refuses only its own shape: a message that is not an object, a null, an unknown member", () => {
    const a = ajv();
    const validate = a.compile(schemaOf("EmitRequest"));
    expect(validate({ record: "{}", route: "stdout" })).toBe(false);
    expect(validate({ record: null, route: "stdout" })).toBe(false);
    expect(validate({ record: {}, route: "stdout", _schema: { id: "x.y", version: "1.0.0" } })).toBe(false);
    expect(validate({ record: {}, route: "stdout" })).toBe(true);
  });
});

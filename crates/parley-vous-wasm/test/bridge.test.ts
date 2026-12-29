// The bridge exports (flyingrobots/parley-vous#311, ADR 0001), seen from Bun: a stub host runs the
// call script `crates/parley-vous-core/tests/fixtures/bridge/calls.jsonl` through the module (start,
// emit, end, abort, close and read among them) and gets, byte for byte, the results, streams and
// files the core's native test `bridge_api.rs` gets running the same script on the same host
// natively. The fixtures are that test's; nothing here computes an expected value.
//
// Runs only when PARLEY_VOUS_WASM_MODULE names the built module (required.ts).

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { MemoryHost } from "./memory-host.ts";
import { envPath, missingInput } from "./required.ts";
import { instantiateBridge, type Bridge } from "../../../packages/parley-vous/src/core/bridge.ts";

const modulePath = envPath("PARLEY_VOUS_WASM_MODULE");
const fixtures = new URL("../../parley-vous-core/tests/fixtures/bridge/", import.meta.url);
const fixture = (name: string): string => readFileSync(new URL(name, fixtures), "utf8");
const utf8 = new TextEncoder();
const strict = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

type Payload = string | { hex: string };
type Call = { op: string; run?: number; status?: number; declaration?: Payload; configuration?: Payload; request?: Payload };

/** A call's argument: the exact text, or `{"hex": …}` for bytes that are not UTF-8. */
function payload(value: Payload | undefined): Uint8Array {
  if (value === undefined) throw new Error("a call is missing its payload");
  if (typeof value === "string") return utf8.encode(value);
  return Uint8Array.from(value.hex.match(/../g) ?? [], (pair) => Number.parseInt(pair, 16));
}

function handle(call: Call): number {
  if (call.run === undefined) throw new Error(`${call.op} needs a run`);
  return call.run;
}

/** Makes one call of the script; the result is the bytes the module returned, decoded strictly. */
function make(bridge: Bridge, call: Call): string {
  const bytes = (() => {
    switch (call.op) {
      case "identity": return bridge.identity();
      case "start": return bridge.start(payload(call.declaration), payload(call.configuration));
      case "capture": return bridge.capture(handle(call), payload(call.request));
      case "uncaught": return bridge.uncaught(handle(call), payload(call.request));
      case "input": return bridge.input(handle(call), payload(call.request));
      case "emit": return bridge.emit(handle(call), payload(call.request));
      case "end": return bridge.end(handle(call), call.status ?? -1);
      case "abort": return bridge.abort(handle(call));
      case "close": return bridge.close(handle(call));
      case "read": return bridge.read(payload(call.request));
      default: throw new Error(`no op ${call.op}`);
    }
  })();
  return strict.decode(bytes);
}

if (modulePath === undefined) {
  missingInput("PARLEY_VOUS_WASM_MODULE", "the bridge exports");
} else {
  const module = new WebAssembly.Module(readFileSync(modulePath));
  // The script's arguments are strings and small integers: JSON.parse reads them exactly. A
  // result is never parsed here, only compared as text.
  const calls: Call[] = fixture("calls.jsonl").trimEnd().split("\n").map((line) => JSON.parse(line) as Call); // checked: the script's own shape

  describe("the call script through the module gives the core's native bytes", () => {
    const host = new MemoryHost();
    const ports = host.ports();
    ports.invokeCallback = (slot, request) => {
      const text = strict.decode(request);
      expect(slot).toBe(17);
      if (text.includes('"event":"count.result"')) {
        expect(text).toContain('"n":9007199254740993123');
        return new TextEncoder().encode('{"contract":"human_v1","action":"render","text":"answer hunter2"}');
      }
      return new TextEncoder().encode('{"contract":"human_v1","action":"default_prose"}');
    };
    const bridge = instantiateBridge(module, ports);
    const results = calls.map((call) => make(bridge, call));

    test("each result, byte for byte", () => {
      expect(results.length).toBe(62);
      expect(results.map((r) => `${r}\n`).join("")).toBe(fixture("results.jsonl"));
    });
    test("stdout and stderr", () => {
      expect(strict.decode(host.written("stdout"))).toBe(fixture("stdout.jsonl"));
      expect(strict.decode(host.written("stderr"))).toBe(fixture("stderr.jsonl"));
    });
    test("every file the host holds: the receipts and the ignore file", () => {
      const expected = fixture("files.jsonl").trimEnd().split("\n").map((line): [string, string] => {
        const { path, text } = JSON.parse(line) as { path: string; text: string }; // checked: two strings
        return [path, text];
      });
      expect(host.files()).toEqual(expected);
    });
  });

  test("all 64 numeric corpus texts cross the bridge with their exact spelling or refusal", () => {
    // The corpus JSON contains strings, including the input and expected rendering. Neither
    // number under test passes through JSON.parse. The templates describe the shared host.
    type NumericCase =
      | { id: string; text: string; outcome: "exact"; emit: string }
      | { id: string; text: string; outcome: "unrepresentable"; tokens: string[] };
    const rows = (name: string): NumericCase[] => readFileSync(
      new URL(`../../../conformance/numbers/${name}.jsonl`, import.meta.url), "utf8",
    ).trimEnd().split("\n").map((row) => JSON.parse(row) as NumericCase);
    const cases = rows("cases");
    const ties = rows("ties");
    expect([cases.length, ties.length]).toEqual([50, 14]);
    const [request, written, refused] = fixture("number-templates.jsonl").trimEnd().split("\n");
    if (!request || !written || !refused || !calls[1]) throw new Error("missing numeric fixture");
    const started = fixture("results.jsonl").split("\n")[1];
    if (!started) throw new Error("missing start outcome");
    for (const item of [...cases, ...ties]) {
      const host = new MemoryHost();
      const bridge = instantiateBridge(module, host.ports());
      expect(make(bridge, calls[1]), item.id).toBe(started); // run handle 1
      const before = strict.decode(host.written("stdout"));
      const input = request.replace('"<value>"', () => item.text);
      const actual = strict.decode(bridge.emit(1, utf8.encode(input)));
      if (item.outcome === "exact") {
        const line = written.replace('"<value>"', () => item.emit);
        expect(actual, item.id).toBe(`{"outcome":{"code":"write.written"},"line":${line}}`);
        expect(strict.decode(host.written("stdout")), item.id).toBe(`${before}${line}\n`);
      } else {
        expect(actual, item.id).toBe(refused.replace('"<tokens>"', () => JSON.stringify(item.tokens)));
        expect(strict.decode(host.written("stdout")), item.id).toBe(before);
      }
    }
  });

  test("planning a drill-down returns its full plan and ordered refusals without touching a host", () => {
    const ports = new Proxy(new MemoryHost().ports(), {
      get(_target, key) { return () => { throw new Error(`planning invoked ${String(key)}`); }; },
    });
    const bridge = instantiateBridge(module, ports);
    const question = { asker: { tool: "fixture" }, view: "what-failed", window: { from: 0, to: 5 }, records: [{ run: "r", seq: 0 }] };
    const plan = (request: object) => JSON.parse(strict.decode(bridge.planOpen(utf8.encode(JSON.stringify({ request })))));
    expect(plan(question)).toEqual({
      outcome: { code: "open.planned" },
      query: { asker: question.asker, view: "what-failed", window: { axis: "writer_t", ...question.window }, budget: { records: 1 }, budgetDefaulted: false },
      records: question.records,
    });
    const invalid = plan({});
    expect(invalid.refusals.map((r: { code: string }) => r.code)).toEqual([
      "query.asker_unnamed", "query.view_missing", "query.window_missing", "open.records_missing",
    ]);
    expect(invalid.refusals.every((r: Record<string, string>) => r.field && r.problem && r.remedy && r.section)).toBe(true);
  });

  test("a complete drill-down returns the recorded identity, load and ordered references", () => {
    const host = new MemoryHost();
    const bridge = instantiateBridge(module, host.ports());
    const id = { run: "missing", seq: 0 };
    const query = { event: "query", _schema: { id: "parley-vous.query", version: "2.0.0" },
      asker: { tool: "fixture" }, view: "what-failed", window: { axis: "writer_t", from: 0, to: 5 }, records: [id, id] };
    const authority = {
      selection: { kind: "named", id: "local-user", version: "1.0.0" },
      host: { kind: "established", sources: [], allowEnvVars: [], allowBuiltinDiscovery: true },
      sources: { explicitSources: [], builtinDiscovery: true },
    };
    const result = JSON.parse(strict.decode(bridge.read(utf8.encode(JSON.stringify({
      query, load: { history: ["absent.jsonl"], sidecars: false }, complete: true, authority,
    })))));
    expect(result.outcome.code).toBe("read.recorded");
    const detail = result.complete;
    expect(detail.records).toEqual([id, id]);
    expect(detail.query.run).toBe(detail.run);
    expect(detail.opened.map((r: { outcome: string }) => r.outcome)).toEqual(["run_not_found", "run_not_found"]);
    expect(detail.load.defects.some((d: { code: string }) => d.code === "history.unreadable")).toBe(true);
    expect(detail.counts.runNotFound).toBe(2);
    expect(host.files().some(([path]) => path === detail.receipt)).toBe(true);
  });

  test("the JavaScript reader profile keeps an inexact line as raw evidence and preserves a bigint exactly once", () => {
    const host = new MemoryHost();
    const raw = '{"event":"thing","seq":0,"run":"seen","x":1e-400}';
    const exact = '{"event":"thing","seq":1,"run":"seen","x":9007199254740993123,"nullable":null}';
    host.nodes.set("/work/profile.jsonl", { kind: "file", bytes: utf8.encode(raw + "\n" + exact + "\n") });
    const bridge = instantiateBridge(module, host.ports());
    const query = { event: "query", _schema: { id: "parley-vous.query", version: "2.0.0" },
      asker: { tool: "fixture" }, view: "what-failed", window: { axis: "writer_t", from: 0, to: 5 },
      records: [{ run: "seen", seq: 0 }, { run: "seen", seq: 1 }, { run: "seen", seq: 1 }] };
    const authority = {
      selection: { kind: "named", id: "local-user", version: "1.0.0" },
      host: { kind: "established", sources: [], allowEnvVars: [], allowBuiltinDiscovery: true },
      sources: { explicitSources: [], builtinDiscovery: true },
    };
    const text = strict.decode(bridge.read(utf8.encode(JSON.stringify({
      query, load: { history: ["profile.jsonl"], javascriptNumbers: true }, complete: true, authority,
    }))));
    const result = JSON.parse(text);
    expect(result.outcome.code).toBe("read.recorded");
    expect(result.complete.load.quarantined).toContainEqual(expect.objectContaining({ code: "line.number_unrepresentable", raw, seq: 0 }));
    expect(result.complete.opened.map((r: { outcome: string }) => r.outcome)).toEqual(["seq_not_found", "opened", "opened"]);
    expect(text.match(/"x":9007199254740993123/g)?.length).toBe(1);
    expect(text).toContain('"nullable":null');
  });

  describe("identity", () => {
    test("is the core's version and the two digests of generated/manifest.json", () => {
      // Oracle: the manifest the generation pipeline wrote, read here.
      const manifest = JSON.parse(readFileSync(new URL("../../../generated/manifest.json", import.meta.url), "utf8"));
      const identity = strict.decode(instantiateBridge(module, new MemoryHost().ports()).identity());
      expect(identity).toBe(
        `{"core":"0.4.0","schemaSetDigest":"${manifest.bundle.schemaSetDigest}","bridgeSetDigest":"${manifest.bridge.bridgeSetDigest}"}`,
      );
    });
  });

  describe("outcomes are values, and a host failure is a trap", () => {
    const declaration = payload(calls[1]?.declaration); // the script's first start
    test("a handle the module does not hold is an outcome", () => {
      const bridge = instantiateBridge(module, new MemoryHost().ports());
      expect(strict.decode(bridge.close(0xffff_ffff))).toBe('{"outcome":{"code":"bridge.unknown_handle"}}');
    });
    test("a complete _schema pair on a payload names the type expected and the pair given", () => {
      // Oracle: ADR 0001 Table 7, schema identity.
      const bridge = instantiateBridge(module, new MemoryHost().ports());
      const configuration = utf8.encode('{"argv":[],"_schema":{"id":"x.config","version":"1.0.0"}}');
      expect(strict.decode(bridge.start(declaration, configuration))).toBe(
        '{"outcome":{"code":"bridge.unknown_schema","pointers":["/_schema"],"expected":"StartConfiguration","given":{"id":"x.config","version":"1.0.0"}}}',
      );
    });
    for (const reply of [
      '{"contract":"human_v1","action":"failed"}',
      '{"contract":"human_v1","action":"default_prose","text":"unexpected"}',
      '{"contract":"history_v1","action":"withhold"}',
    ]) {
      test(`renderer failure disables the slot once for ${reply}`, () => {
        const host = new MemoryHost();
        let invoked = 0;
        const bridge = instantiateBridge(module, { ...host.ports(), invokeCallback: () => {
          invoked++;
          return utf8.encode(reply);
        } });
        const start = strict.decode(bridge.start(declaration, utf8.encode('{"argv":["count","--human"],"humanRenderer":{"slot":1}}')));
        expect(start).toContain('"code":"run.started"');
        for (let i = 0; i < 2; i++) {
          const request = utf8.encode('{"route":"stdout","record":{"event":"count.result","_schema":{"id":"count.result","version":"1.0.0"}}}');
          expect(strict.decode(bridge.emit(1, request))).toContain('"code":"write.written"');
        }
        bridge.end(1, 0);
        expect(invoked).toBe(1);
        const receipt = host.files().find(([path]) => path.endsWith(".jsonl"))?.[1] ?? "";
        expect(receipt.split('"code":"human.renderer_failed"').length - 1).toBe(1);
        expect(receipt).not.toContain("unexpected");
      });
    }
    test("an outer package failure is a writer diagnostic with a receipt-only JS stack", () => {
      const bridge = instantiateBridge(module, new MemoryHost().ports());
      bridge.start(declaration, utf8.encode('{"argv":["count","--token","hunter2"]}'));
      const describe = () => { throw new Error("while formatting hunter2"); };
      let reply: string;
      try {
        describe();
        throw new Error("unexpected successful description");
      } catch (failure) {
        if (!(failure instanceof Error)) throw failure;
        reply = strict.decode(bridge.uncaught(1, utf8.encode(JSON.stringify({
          contract: "reporting_failure_v1", problem: failure.message, stack: failure.stack,
        }))));
      }
      expect(reply).not.toContain("hunter2");
      const result = JSON.parse(reply);
      expect(result.line.code).toBe("uncaught.writer_failure");
      expect(result.line.problem).toBe("while formatting [redacted]");
      expect(result.line.detail).toBeUndefined();
      expect(Object.keys(result.receiptCopy.detail)).toEqual(["stack"]);
      expect(result.receiptCopy.detail.stack).toContain("Error: while formatting [redacted]");
      expect(strict.decode(bridge.end(1, 4))).toContain('"status":4');
    });
    test("a host dispatcher that throws traps its calling export", () => {
      const ports = { ...new MemoryHost().ports(), invokeCallback: (): Uint8Array => {
        throw new Error("host dispatch unavailable");
      } };
      const bridge = instantiateBridge(module, ports);
      const config = utf8.encode('{"argv":["count","--human"],"humanRenderer":{"slot":1}}');
      expect(() => bridge.start(declaration, config)).toThrow("host dispatch unavailable");
    });
    test("a clock that throws during start traps the call, and the error reaches the adapter", () => {
      const host = new MemoryHost();
      const ports = { ...host.ports(), wall: (): bigint => { throw new Error("the clock failed"); } };
      const bridge = instantiateBridge(module, ports);
      expect(() => bridge.start(declaration, utf8.encode('{"argv":["count"]}'))).toThrow("the clock failed");
      expect(() => bridge.identity()).toThrow(/discarded/i);
      const fresh = instantiateBridge(module, host.ports());
      expect(fresh.identity().length).toBeGreaterThan(0);
    });
    test("a handle or a status that does not fit its type is refused before it is lowered", () => {
      const bridge = instantiateBridge(module, new MemoryHost().ports());
      expect(() => bridge.close(-1)).toThrow("not a u32 run handle");
      expect(() => bridge.end(1, 256)).toThrow("not a u8 exit status");
      expect(bridge.identity().length).toBeGreaterThan(0);
    });
  });
}

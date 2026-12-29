import { createHash } from "node:crypto";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { instantiateBridge } from "../../../packages/parley-vous/src/core/bridge.ts";
import { ABORT, CLOSE, OpenedRun } from "../../../packages/parley-vous/src/core/opened-run.ts";
import { ParleyClosed } from "../../../packages/parley-vous/src/write/run.ts";
import { MemoryHost } from "./memory-host.ts";
import { envPath, missingInput } from "./required.ts";

const modulePath = envPath("PARLEY_VOUS_WASM_MODULE");
if (!modulePath) {
  missingInput("PARLEY_VOUS_WASM_MODULE", "opened writer run");
} else {
  const module = new WebAssembly.Module(readFileSync(modulePath));
  const calls = readFileSync(new URL("../../parley-vous-core/tests/fixtures/bridge/calls.jsonl", import.meta.url), "utf8");
  const { declaration, configuration } = JSON.parse(calls.split("\n")[1]!);
  const schema = { id: "count.result", version: "1.0.0" };
  function open(refuseResult?: "stdout" | "receipt", declarationText: string = declaration) {
    const host = new MemoryHost();
    const ports = host.ports();
    const bridge = instantiateBridge(module, {
      ...ports,
      append(path, bytes, ifAbsent) {
        if (refuseResult === "receipt" && Buffer.from(bytes).toString().includes('"event":"result"')) {
          return { err: { kind: { tag: "other" }, message: "receipt refused the result" } };
        }
        return ports.append(path, bytes, ifAbsent);
      },
      write(stream, bytes) {
        if (refuseResult === "stdout" && stream === "stdout" && Buffer.from(bytes).toString().includes('"event":"result"')) {
          return { err: "sink refused the result" };
        }
        return ports.write(stream, bytes);
      },
    });
    const started = JSON.parse(Buffer.from(bridge.start(Buffer.from(declarationText), Buffer.from(configuration))).toString());
    expect(started.outcome.code).toBe("run.started");
    return { run: new OpenedRun(bridge, started), host, bridge, handle: started.run as number };
  }

  test("opened run records supplied binary inputs, failed reads and repeated finalisation", () => {
    const config = JSON.stringify({ argv: ["count"], inputs: [
      { path: "-", role: "stdin" }, { path: "missing" }, { path: ".parley-vous/.gitignore" }, { path: "late.txt" }, { path: "observed.txt" },
    ] });
    const host = new MemoryHost();
    const bridge = instantiateBridge(module, host.ports());
    const started = JSON.parse(Buffer.from(bridge.start(Buffer.from(declaration), Buffer.from(config))).toString());
    expect(started.outcome.code).toBe("run.started");
    const run = new OpenedRun(bridge, started);
    run.input("-", "discarded");
    run.input("-", Uint8Array.of(255, 0, 128));
    expect(() => run.readInput("missing")).toThrow(expect.objectContaining({ code: "ENOENT", path: "missing" }));
    expect(() => run.readInput("-")).toThrow("input.is_stdin");
    run.input("observed.txt", "earlier");
    run.digestAtEnd("observed.txt");
    run.digestAtEnd("late.txt");
    host.nodes.set("/work/late.txt", { kind: "file", bytes: Buffer.from("changed") });
    run.inputUnreadable("missing", "input.gone");
    const read = run.readInput(".parley-vous/.gitignore");
    expect(Buffer.isBuffer(read)).toBe(true);
    expect(read.length).toBeGreaterThan(0);
    const values = run.finaliseInputs();
    expect(values.map(item => item.path)).toEqual(["-", "missing", ".parley-vous/.gitignore", "late.txt", "observed.txt"]);
    expect(values[4]?.sha256).toBe(createHash("sha256").update("earlier").digest("hex"));
    expect(values[3]?.sha256).toBe(createHash("sha256").update("changed").digest("hex"));
    expect(values[0]?.sha256).toBe(createHash("sha256").update(Uint8Array.of(255, 0, 128)).digest("hex"));
    expect(values[1]?.error).toBe("input.gone");
    expect(values[2]?.sha256).toBe(createHash("sha256").update(read).digest("hex"));
    expect(run.finaliseInputs()).toEqual([]);
    expect(() => run.input("-", "late")).toThrow();
    expect(run.end()).toBe(0);
    run[CLOSE]();
  });
  test("the handle returns the core's seq and carries exact callback values to the intended sinks", () => {
    const { run, host } = open();
    const value = 123456789012345678901234567890n;
    let reads = 0;
    expect(run.result({ event: "result", get n() { reads++; return value; }, note: null, absent: undefined }, schema)).toBe(2);
    expect(reads).toBe(1);
    expect(run.page("next", true)).toBe(3);
    expect(run.step("keep", "needed", { value })).toBe(4);
    expect(run.warning({ code: "tool.warn", problem: "warning", measured: value })).toBe(5);
    expect(run.error({ code: "tool.err", problem: "error" })).toBe(6);
    const stdout = Buffer.from(host.written("stdout")).toString();
    expect(stdout).toContain('"n":123456789012345678901234567890');
    expect(stdout).toContain('"note":null');
    expect(stdout).not.toContain('"absent"');
    expect(stdout).not.toContain('"decision":"keep"');
    expect(Buffer.from(host.written("stderr")).toString()).toContain('"measured":123456789012345678901234567890');
    expect(() => run.end(0)).toThrow(/write.status_contradicts_error/);
    expect(run.end()).toBe(2);
    expect(run.end()).toBe(2);
    expect(() => run.step("late", "late")).toThrow(ParleyClosed);
    run[CLOSE]();
    run[CLOSE]();
  });
  test("a JS serialization exception leaves the run open, and a later refused sink fixes end status at 4", () => {
    const { run } = open("stdout");
    const failure = new Error("callback failed");
    expect(() => run.result({ get event() { throw failure; } }, schema)).toThrow(failure);
    expect(() => run.result({ event: "result", n: Number.POSITIVE_INFINITY }, schema)).toThrow(TypeError);
    expect(run.result({ event: "result", n: 3 }, schema)).toBe(2);
    expect(run.end()).toBe(4);
    run[CLOSE]();
  });
  test("an unconfirmed receipt still has a seq and ends with status 4", () => {
    const { run } = open("receipt");
    expect(run.result({ event: "result", n: 4 }, schema)).toBe(2);
    expect(run.end()).toBe(4);
    run[CLOSE]();
  });
  test("result, page and error preserve the core's exact stream and receipt bytes", () => {
    const { run, host } = open();
    const reference = open();
    const encode = (text: string) => Buffer.from(text, "utf8");
    const raw = (json: string) => {
      const bytes = reference.bridge.emit(reference.handle, encode(json));
      const reply = JSON.parse(Buffer.from(bytes).toString("utf8"));
      expect(reply.outcome.code).toBe("write.written");
      return reply.line.seq;
    };

    let reads = 0;
    const receiptExtra = {
      toJSON() {
        reads++;
        return { debug: "detail hunter2", exact: 123456789012345678901234567890n, omitted: undefined, literal: null };
      },
    };
    const resultSeq = raw('{"route":"stdout","record":{"event":"result","_schema":{"id":"count.result","version":"1.0.0"}},"receiptExtra":{"debug":"detail hunter2","exact":123456789012345678901234567890,"literal":null}}');
    expect(run.result({ event: "result" }, schema, receiptExtra)).toBe(resultSeq);
    expect(reads).toBe(1);
    const pageSeq = raw('{"route":"stdout","record":{"event":"page","has_more":false,"_schema":{"id":"parley-vous.page","version":"1.0.0"}},"receiptExtra":{"rows":["receipt row"]}}');
    expect(run.page(null, false, {}, { rows: ["receipt row"] })).toBe(pageSeq);
    const errorSeq = raw('{"route":"stderr","record":{"event":"error","code":"tool.err","problem":"failed","_schema":{"id":"parley-vous.error","version":"1.0.0"}},"receiptExtra":{"detail":{"stack":"receipt stack"}}}');
    expect(run.error({ code: "tool.err", problem: "failed" }, { detail: { stack: "receipt stack" } })).toBe(errorSeq);

    expect(run.end()).toBe(reference.run.end());
    run[CLOSE]();
    reference.run[CLOSE]();
    for (const stream of ["stdout", "stderr"] as const) {
      expect(host.written(stream)).toEqual(reference.host.written(stream));
      expect(Buffer.from(host.written(stream)).toString("utf8")).not.toMatch(/receipt row|receipt stack|detail hunter2|123456789012345678901234567890/);
    }
    expect(host.files()).toEqual(reference.host.files());
    const receipt = host.files().find(([path]) => path.endsWith(".jsonl"))?.[1];
    expect(receipt).toContain('"exact":123456789012345678901234567890');
    expect(receipt).toContain('"literal":null');
    expect(receipt).toContain('detail [redacted]');
    expect(receipt).toContain('receipt row');
    expect(receipt).toContain('receipt stack');
    expect(receipt).not.toMatch(/hunter2|"omitted"/);
  });
  test("a redaction conflict reports the pointer within the public receipt copy", () => {
    const limited = JSON.parse(declaration);
    limited.commands[0].emits[0].schema.properties["x/y~z"] = { type: "string", maxLength: 7 };
    const { run } = open(undefined, JSON.stringify(limited));
    let refusal: unknown;
    try {
      run.result({ event: "result" }, schema, { "x/y~z": "hunter2" });
    } catch (error) {
      refusal = error;
    }
    expect(refusal).toMatchObject({ name: "ParleyRedactionConflict", pointers: ["/x~1y~0z"] });
    expect(run.end()).toBe(4);
    run[CLOSE]();
  });
  test("unwritable and conflicting receipt extras do not emit, and abort reports core cleanup", () => {
    const { run, host } = open();
    const before = host.written("stdout");
    const files = host.files();
    expect(() => run.page(null, false, {}, { sample: Infinity })).toThrow(TypeError);
    expect(() => run.result({ event: "result", same: 1 }, schema, { same: 2 })).toThrow(/write.copies_disagree.*\/receiptExtra\/same/);
    expect(host.written("stdout")).toEqual(before);
    expect(host.files()).toEqual(files);
    expect(run.result({ event: "result" }, schema, {})).toBe(2);
    expect(() => run[CLOSE]()).toThrow(/bridge.run_open/);
    expect(run[ABORT]()).toEqual([]);
    expect(run[ABORT]()).toEqual([]);
  });
  // RED: DirectBootstrap::record omits inv_derivation (#822)
  test.skip("direct OpenedRun.bootstrap(inv) emits inv_derivation core/1 in canonical order matching receipt.inputs", () => {
    const host = new MemoryHost();
    const inputBytes = Buffer.from("hello direct bootstrap\n", "utf8");
    host.nodes.set("/work/data.txt", { kind: "file", bytes: inputBytes });
    const receiptPath = "/work/receipt.jsonl";
    host.nodes.set(receiptPath, { kind: "file", bytes: Buffer.alloc(0) });
    const inputSha = createHash("sha256").update(inputBytes).digest("hex");
    const preimage = JSON.stringify({
      command: "count",
      inputs: [{ path: "data.txt", role: "file", sha256: inputSha }],
      resolved: { command: "count", file: "data.txt" },
      tool: "count",
      v: "0.1.0",
    });
    const expectedInv = createHash("sha256").update(preimage, "utf8").digest("hex");

    const bridge = instantiateBridge(module, host.ports());
    const directReq = {
      tool: "count",
      version: "0.1.0",
      runId: "01M81NYC9E28S33150VJB8ZP7E",
      session: "ses-direct",
      dryRun: true,
      cwd: "/work",
      receiptPath,
      receiptDir: "/work",
      command: "count",
      resolvedJson: '{"command":"count","file":"data.txt"}',
      inputs: [{ path: "data.txt", role: "file" }],
      secretValues: [],
      headRedacted: false,
      schemas: [],
    };
    const started = JSON.parse(Buffer.from(bridge.directRun(Buffer.from(JSON.stringify(directReq)))).toString("utf8"));
    expect(started.outcome.code).toBe("run.started");
    const run = new OpenedRun(bridge, started);
    run.bootstrap(expectedInv);
    run.head({
      tool: "count",
      v: "0.1.0",
      inv: expectedInv,
      inv_derivation: "core/1",
      session: "ses-direct",
      argv: ["count", "data.txt"],
      resolved: { command: "count", file: "data.txt" },
      inputs: [{ path: "data.txt", role: "file" }],
      effects: { reads: ["<cwd>/**"], writes: [], network: false, idempotent: true },
      dry_run: true,
    });
    expect(run.readInput("data.txt")).toEqual(inputBytes);
    run.finaliseInputs();
    expect(run.end(0)).toBe(0);
    run[CLOSE]();

    const bootstrapRaw = Buffer.from(host.written("stdout")).toString("utf8").trim().split("\n")[0]!;
    const bootstrap = JSON.parse(bootstrapRaw) as Record<string, unknown>;
    expect(bootstrap["event"]).toBe("run");
    expect(bootstrap["inv"]).toBe(expectedInv);
    expect(bootstrap["inv_derivation"]).toBe("core/1");

    const orderedKeys = ["event", "t", "seq", "run", "producer", "tool", "v", "inv", "inv_derivation", "session", "paths", "dry_run", "_schema"];
    const offsets = orderedKeys.map(key => bootstrapRaw.indexOf(`"${key}":`));
    for (let i = 0; i < offsets.length; i++) {
      expect(offsets[i], `missing ${orderedKeys[i]} in ${bootstrapRaw}`).toBeGreaterThanOrEqual(0);
      if (i > 0) expect(offsets[i - 1]!, `${orderedKeys[i - 1]} before ${orderedKeys[i]}`).toBeLessThan(offsets[i]!);
    }

    const receiptText = host.files().find(([path]) => path === receiptPath)?.[1] ?? "";
    const receiptInputs = receiptText
      .trim()
      .split("\n")
      .map(line => JSON.parse(line) as Record<string, unknown>)
      .find(line => line["event"] === "receipt.inputs");
    expect(receiptInputs).toBeDefined();
    expect(bootstrap["inv"]).toBe(receiptInputs?.["inv"]);
    expect(bootstrap["inv_derivation"]).toBe(receiptInputs?.["inv_derivation"]);
  });
  test("direct OpenedRun.bootstrap(undefined) omits both inv and inv_derivation", () => {
    const host = new MemoryHost();
    const receiptPath = "/work/receipt-none.jsonl";
    host.nodes.set(receiptPath, { kind: "file", bytes: Buffer.alloc(0) });
    const bridge = instantiateBridge(module, host.ports());
    const directReq = {
      tool: "count",
      version: "0.1.0",
      runId: "01M81NYC9E28S33150VJB8ZP7F",
      dryRun: false,
      cwd: "/work",
      receiptPath,
      receiptDir: "/work",
      command: "count",
      resolvedJson: '{"command":"count"}',
      inputs: [],
      secretValues: [],
      headRedacted: false,
      schemas: [],
    };
    const started = JSON.parse(Buffer.from(bridge.directRun(Buffer.from(JSON.stringify(directReq)))).toString("utf8"));
    expect(started.outcome.code).toBe("run.started");
    const run = new OpenedRun(bridge, started);
    run.bootstrap(undefined);
    expect(run.end(0)).toBe(0);
    run[CLOSE]();

    const bootstrapRaw = Buffer.from(host.written("stdout")).toString("utf8").trim().split("\n")[0]!;
    const bootstrap = JSON.parse(bootstrapRaw) as Record<string, unknown>;
    expect(bootstrap["event"]).toBe("run");
    expect("inv" in bootstrap).toBe(false);
    expect("inv_derivation" in bootstrap).toBe(false);
  });
}

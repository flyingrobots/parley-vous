import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { instantiateBridge } from "../../../packages/parley-vous/src/core/bridge.ts";
import { OpenedRun } from "../../../packages/parley-vous/src/core/opened-run.ts";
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
  function open(refuseResult?: "stdout" | "receipt") {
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
    const started = JSON.parse(Buffer.from(bridge.start(Buffer.from(declaration), Buffer.from(configuration))).toString());
    expect(started.outcome.code).toBe("run.started");
    return { run: new OpenedRun(bridge, started.run), host };
  }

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
    run.close();
    run.close();
  });
  test("a JS serialization exception leaves the run open, and a later refused sink fixes end status at 4", () => {
    const { run } = open("stdout");
    const failure = new Error("callback failed");
    expect(() => run.result({ get event() { throw failure; } }, schema)).toThrow(failure);
    expect(() => run.result({ event: "result", n: Number.POSITIVE_INFINITY }, schema)).toThrow(TypeError);
    expect(run.result({ event: "result", n: 3 }, schema)).toBe(2);
    expect(run.end()).toBe(4);
    run.close();
  });
  test("an unconfirmed receipt still has a seq and ends with status 4", () => {
    const { run } = open("receipt");
    expect(run.result({ event: "result", n: 4 }, schema)).toBe(2);
    expect(run.end()).toBe(4);
    run.close();
  });
  test("unsupported receipt copies are refused before emission and abort reports core cleanup", () => {
    const { run, host } = open();
    const before = host.written("stdout");
    expect(() => run.result({ event: "result" }, schema, { private: "receipt only" })).toThrow(/receiptExtra/);
    expect(host.written("stdout")).toEqual(before);
    expect(() => run.close()).toThrow(/bridge.run_open/);
    expect(run.abort()).toEqual([]);
    expect(run.abort()).toEqual([]);
  });
}

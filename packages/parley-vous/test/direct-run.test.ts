import { expect, test } from "bun:test";
import { closeSync, fstatSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { ABORT, CLOSE } from "../src/core/opened-run.ts";
import { ParleyRedactionUnchecked, Run } from "../src/write/index.ts";
import { computeInv } from "../../../scripts/lib/inv.ts";

const fixture = join(import.meta.dir, "fixtures/direct-writer.ts");

function runFixture(mode?: "observe-core" | "projection") {
  const cwd = mkdtempSync(join(tmpdir(), "direct-writer-"));
  const home = join(cwd, "home");
  const state = join(cwd, "state");
  mkdirSync(home);
  mkdirSync(state);
  try {
    return spawnSync(process.execPath, [fixture, cwd, ...(mode ? [mode] : [])], {
      cwd,
      encoding: "utf8",
      env: { ...process.env, HOME: home, XDG_STATE_HOME: state, PARLEY_VOUS_HISTORY: "off" },
    });
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}

test("constructing Run must load the shared core before writing to the supplied receipt", () => {
  const result = runFixture("observe-core");
  expect(result.status, result.stderr).toBe(0);
  expect(result.stdout).toContain("direct run entered the core");
});

test("the shared-core direct constructor writes to and closes the supplied descriptor", () => {
  const result = runFixture();
  expect(result.status, result.stderr).toBe(0);
});

test("the shared-core direct constructor orders projection announcement, head, note, result, and end", () => {
  const result = runFixture("projection");
  expect(result.status, result.stderr).toBe(0);
});

test("direct Run preserves inexactNumbers schema provenance on redaction", () => {
  const cwd = mkdtempSync(join(tmpdir(), "direct-inexact-"));
  const receiptPath = join(cwd, "receipt.jsonl");
  const receiptFd = openSync(receiptPath, "wx", 0o600);
  const stdout: string[] = [];
  const stderr: string[] = [];
  try {
    const run = new Run({
      id: "01M81NYC9E28S33150VJB8ZP7E",
      cwd,
      receiptDir: cwd,
      receiptPath,
      receiptFd,
      tool: "t",
      v: "0.1.0",
      dryRun: false,
      command: "run",
      resolved: { command: "run" },
      inputs: [],
      headRedacted: false,
      now: () => 1,
      secretValues: new Set(["9007199254740993"]),
      schemas: new Map([
        [
          "t.big@1.0.0",
          {
            type: "object",
            properties: {
              count: { type: "integer", minimum: 18446744073709551616 },
              secret: { type: "string" },
            },
          },
        ],
      ]),
      stdout: { write: (line) => { stdout.push(line); } },
      stderr: { write: (line) => { stderr.push(line); } },
    });
    expect("capture" in run).toBe(false);
    expect("report" in run).toBe(false);
    expect("close" in run).toBe(false);
    expect("abort" in run).toBe(false);
    run.bootstrap(undefined);
    expect(() =>
      run.result(
        { event: "result", count: 9007199254740995n, secret: "9007199254740993" },
        { id: "t.big", version: "1.0.0" },
      ),
    ).toThrow(ParleyRedactionUnchecked);
    expect(run.end(0)).toBe(4);
    expect(stderr.join("")).toContain('"code":"redaction.schema_unchecked"');
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("direct Run refuses non-finite resolved numbers and normalizes Date even with BigInt.prototype.toJSON", () => {
  const cwd = mkdtempSync(join(tmpdir(), "direct-resolved-"));
  const badPath = join(cwd, "bad.jsonl");
  const badFd = openSync(badPath, "wx", 0o600);
  const okPath = join(cwd, "ok.jsonl");
  const okFd = openSync(okPath, "wx", 0o600);
  const prevToJSON = (BigInt.prototype as unknown as { toJSON?: unknown }).toJSON;
  try {
    expect(() =>
      new Run({
        id: "01M81NYC9E28S33150VJB8ZP7F",
        cwd,
        receiptDir: cwd,
        receiptPath: badPath,
        receiptFd: badFd,
        tool: "t",
        v: "0.1.0",
        dryRun: false,
        command: "run",
        resolved: { command: "run", bad: Number.NaN },
        inputs: [],
        headRedacted: false,
        secretValues: new Set(),
        now: () => 1,
        stdout: { write() {} },
        stderr: { write() {} },
      }),
    ).toThrow(TypeError);
    closeSync(badFd);

    const when = new Date("2026-12-18T12:00:00.000Z");
    const expectedInv = computeInv({ tool: "t", v: "0.1.0", command: "run", resolved: { command: "run", when }, inputs: [] });
    (BigInt.prototype as unknown as { toJSON?: () => string }).toJSON = function (this: bigint) {
      return this.toString();
    };
    const run = new Run({
      id: "01M81NYC9E28S33150VJB8ZP7G",
      cwd,
      receiptDir: cwd,
      receiptPath: okPath,
      receiptFd: okFd,
      tool: "t",
      v: "0.1.0",
      dryRun: false,
      command: "run",
      resolved: { command: "run", when },
      inputs: [],
      headRedacted: false,
      secretValues: new Set(),
      now: () => 1,
      stdout: { write() {} },
      stderr: { write() {} },
    });
    run.bootstrap(expectedInv);
    run.head({
      event: "receipt.head",
      tool: "t",
      v: "0.1.0",
      argv: ["t", "run"],
      resolved: { command: "run", when },
      inputs: [],
      effects: { reads: [], writes: [], network: false, idempotent: true, bookkeeping: [] },
      ...(expectedInv === undefined ? {} : { inv: expectedInv }),
    });
    expect(run.end(0)).toBe(0);
    const receipt = readFileSync(okPath, "utf8");
    expect(receipt).toContain(`"when":"${when.toISOString()}"`);
    expect(receipt).toContain(`"inv":"${expectedInv}"`);
  } finally {
    if (prevToJSON === undefined) delete (BigInt.prototype as unknown as { toJSON?: unknown }).toJSON;
    else (BigInt.prototype as unknown as { toJSON?: unknown }).toJSON = prevToJSON;
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("direct Run closes receiptFd on internal abort and close", () => {
  const cwd = mkdtempSync(join(tmpdir(), "direct-fd-"));
  try {
    for (const op of [ABORT, CLOSE] as const) {
      const receiptPath = join(cwd, `${String(op)}.jsonl`);
      const receiptFd = openSync(receiptPath, "wx", 0o600);
      const run = new Run({
        id: "01M81NYC9E28S33150VJB8ZP7H",
        cwd,
        receiptDir: cwd,
        receiptPath,
        receiptFd,
        tool: "t",
        v: "0.1.0",
        dryRun: false,
        command: "run",
        resolved: { command: "run" },
        inputs: [],
        headRedacted: false,
        secretValues: new Set(),
        now: () => 1,
        stdout: { write() {} },
        stderr: { write() {} },
      });
      if (op === CLOSE) {
        run.bootstrap(undefined);
        run.end(0);
      } else {
        run[op]();
      }
      expect(() => fstatSync(receiptFd)).toThrow();
    }
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("direct Run [CLOSE]() before end() throws bridge.run_open without closing receiptFd", () => {
  const cwd = mkdtempSync(join(tmpdir(), "direct-early-close-"));
  const receiptPath = join(cwd, "early-close.jsonl");
  const receiptFd = openSync(receiptPath, "wx", 0o600);
  try {
    const run = new Run({
      id: "01M81NYC9E28S33150VJB8ZP7J",
      cwd,
      receiptDir: cwd,
      receiptPath,
      receiptFd,
      tool: "t",
      v: "0.1.0",
      dryRun: false,
      command: "run",
      resolved: { command: "run" },
      inputs: [],
      headRedacted: false,
      secretValues: new Set(),
      now: () => 1,
      stdout: { write() {} },
      stderr: { write() {} },
    });
    run.bootstrap(undefined);
    run.head({
      event: "receipt.head",
      tool: "t",
      v: "0.1.0",
      argv: ["t", "run"],
      resolved: { command: "run" },
      inputs: [],
      effects: { reads: [], writes: [], network: false, idempotent: true, bookkeeping: [] },
    });
    expect(() => run[CLOSE]()).toThrow(/bridge\.run_open/);
    run.step("still-open", "receiptFd stayed open");
    expect(run.end(0)).toBe(0);
    const receipt = readFileSync(receiptPath, "utf8");
    expect(receipt).toContain("still-open");
    expect(receipt).toContain('"event":"end"');
    expect(() => fstatSync(receiptFd)).toThrow();
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
});

test("direct Run rejects >4096-digit BigInt in init.resolved immediately and survives Object.prototype.toJSON", () => {
  const cwd = mkdtempSync(join(tmpdir(), "direct-limit-tojson-"));
  const bigPath = join(cwd, "big.jsonl");
  const bigFd = openSync(bigPath, "wx", 0o600);
  const okPath = join(cwd, "ok.jsonl");
  const okFd = openSync(okPath, "wx", 0o600);
  const prevToJSON = (Object.prototype as unknown as { toJSON?: unknown }).toJSON;
  try {
    expect(() =>
      new Run({
        id: "01M81NYC9E28S33150VJB8ZP7K",
        cwd,
        receiptDir: cwd,
        receiptPath: bigPath,
        receiptFd: bigFd,
        tool: "t",
        v: "0.1.0",
        dryRun: false,
        command: "run",
        resolved: { command: "run", huge: 10n ** 4096n },
        inputs: [],
        headRedacted: false,
        secretValues: new Set(),
        now: () => 1,
        stdout: { write() {} },
        stderr: { write() {} },
      }),
    ).toThrow(TypeError);
    closeSync(bigFd);

    (Object.prototype as unknown as { toJSON?: () => unknown }).toJSON = () => ({ polluted: true });
    const run = new Run({
      id: "01M81NYC9E28S33150VJB8ZP7M",
      cwd,
      receiptDir: cwd,
      receiptPath: okPath,
      receiptFd: okFd,
      tool: "t",
      v: "0.1.0",
      dryRun: false,
      command: "run",
      resolved: { command: "run", ok: 1 },
      inputs: [],
      headRedacted: false,
      secretValues: new Set(),
      now: () => 1,
      stdout: { write() {} },
      stderr: { write() {} },
    });
    run.bootstrap(undefined);
    run.head({
      event: "receipt.head",
      tool: "t",
      v: "0.1.0",
      argv: ["t", "run"],
      resolved: { command: "run", ok: 1 },
      inputs: [],
      effects: { reads: [], writes: [], network: false, idempotent: true, bookkeeping: [] },
    });
    run.result({ event: "item", ok: 1 }, { id: "t.item", version: "1.0.0" });
    expect(run.end(0)).toBe(0);
    const receipt = readFileSync(okPath, "utf8");
    expect(receipt).not.toContain("polluted");
    expect(receipt).toContain('"event":"item"');
  } finally {
    if (prevToJSON === undefined) delete (Object.prototype as unknown as { toJSON?: unknown }).toJSON;
    else (Object.prototype as unknown as { toJSON?: unknown }).toJSON = prevToJSON;
    rmSync(cwd, { recursive: true, force: true });
  }
});

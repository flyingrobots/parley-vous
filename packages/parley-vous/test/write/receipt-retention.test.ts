import { describe, expect, test } from "bun:test";
import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  symlinkSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { nodePorts, pathPorts } from "../../src/core/node-host.ts";
import { response } from "../../src/core/opened-run.ts";
import { declareTool, loadWriterBridge, planInvocation } from "../../src/core/writer-plan.ts";
import { exactNoHooks } from "../../src/write/exact.ts";
import { ulid } from "../../src/write/ulid.ts";
import type { Outcome, StartOutcome } from "../../src/bridge.generated.ts";
import { main, type ToolSpec } from "../../src/write/index.ts";

const SPEC: ToolSpec = {
  name: "t",
  version: "0.0.1",
  retention: { count: 1 },
  commands: {
    count: {
      intent: "Count items",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      emits: [{ id: "t.count", version: "1.0.0" }],
    },
  },
};

function makeScratch() {
  const dir = mkdtempSync(join(tmpdir(), "pv-609-retention-"));
  const state = join(dir, "state");
  mkdirSync(state);
  return { dir, env: { XDG_STATE_HOME: state } };
}

function makeSink() {
  const lines: string[] = [];
  return {
    lines,
    write(line: string) {
      lines.push(line);
    },
    objs() {
      return lines.join("").split("\n").filter(Boolean).map((l) => JSON.parse(l) as Record<string, unknown>);
    },
  };
}

function plantBundle(rdir: string, id: string, tool: string, ended: boolean, mtimeMs: number): string {
  const path = join(rdir, `${id}.jsonl`);
  const head = {
    event: "receipt.head",
    t: 1,
    seq: 1,
    run: id,
    tool,
    v: "0.0.1",
    argv: [],
    resolved: {},
    inputs: [],
    _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
  };
  const end = {
    event: "end",
    t: 2,
    seq: 2,
    run: id,
    status: 0,
    receipt: path,
    redacted: false,
    _schema: { id: "parley-vous.end", version: "1.0.0" },
  };
  writeFileSync(path, JSON.stringify(head) + "\n" + (ended ? JSON.stringify(end) + "\n" : ""));
  const sec = Math.floor(mtimeMs / 1000);
  utimesSync(path, sec, sec);
  return path;
}

function receiptRecords(path: string): Record<string, unknown>[] {
  return readFileSync(path, "utf8")
    .trimEnd()
    .split("\n")
    .filter(Boolean)
    .map((l) => JSON.parse(l) as Record<string, unknown>);
}

function retentionSteps(records: Record<string, unknown>[]): Record<string, unknown>[] {
  return records.filter(
    (r) => r.event === "receipt.step" && /^retention:/.test(String(r.decision ?? "")),
  );
}

describe("TypeScript adapter receipt-bundle retention (#609)", () => {
  test("pathPorts without directory-relative deletion preserves all bundles and reports retention: not performed", () => {
    const { dir, env } = makeScratch();
    const rdir = join(dir, ".parley-vous", "receipts");
    mkdirSync(rdir, { recursive: true });
    const oldMs = Date.now() - 10 * 86_400_000;
    const oldest = plantBundle(rdir, ulid(1), "t", true, oldMs);
    const second = plantBundle(rdir, ulid(2), "t", true, oldMs + 1000);

    const stdout = makeSink();
    const stderr = makeSink();
    const ports = pathPorts({ cwd: dir, env, stdout, stderr });
    expect(ports.supportsRemoveDirAllIn()).toBe(false);

    const bridge = loadWriterBridge(ports);
    const declaration = declareTool(SPEC);
    const plan = planInvocation(bridge, declaration, ["count"]);
    expect(plan.selection).toBeDefined();

    const start = response<StartOutcome>(
      bridge.start(
        declaration,
        Buffer.from(exactNoHooks({ argv: ["count"], hostname: "test", pid: 1 })),
      ),
    );
    expect(start.outcome.code).toBe("run.started");
    expect(start.run).toBeDefined();
    expect(start.receiptPath).toBeDefined();
    const run = start.run!;
    const receiptPath = start.receiptPath!;
    try {
      const endResult = response<{ outcome: Outcome; status?: number }>(bridge.end(run, 0));
      expect(endResult.status).toBe(0);
    } finally {
      bridge.close(run);
    }

    expect(existsSync(oldest)).toBe(true);
    expect(existsSync(second)).toBe(true);
    expect(readdirSync(rdir).filter((f) => f.endsWith(".jsonl")).length).toBe(3);

    const steps = retentionSteps(receiptRecords(receiptPath));
    expect(steps.length).toBe(1);
    expect(steps[0]!.decision).toBe("retention: not performed");
    expect(String(steps[0]!.because)).toContain("cannot hold the receipt directory open");
  });

  const hasNative = nodePorts({ cwd: "/" }).supportsRemoveDirAllIn();

  test.skipIf(!hasNative)("symlink receipt pointing outside the store is preserved and its target is untouched", async () => {
    const { dir, env } = makeScratch();
    const outsideDir = mkdtempSync(join(tmpdir(), "pv-609-outside-"));
    const outsideFile = join(outsideDir, "precious.jsonl");
    const linkId = ulid(1);
    const rdir = join(dir, ".parley-vous", "receipts");
    mkdirSync(rdir, { recursive: true });
    writeFileSync(
      outsideFile,
      JSON.stringify({
        event: "receipt.head",
        t: 1,
        seq: 1,
        run: linkId,
        tool: "t",
        v: "0.0.1",
        argv: [],
        resolved: {},
        inputs: [],
        _schema: { id: "parley-vous.receipt.head", version: "1.0.0" },
      }) +
        "\n" +
        JSON.stringify({
          event: "end",
          t: 2,
          seq: 2,
          run: linkId,
          status: 0,
          receipt: outsideFile,
          redacted: false,
          _schema: { id: "parley-vous.end", version: "1.0.0" },
        }) +
        "\n",
    );
    const linkPath = join(rdir, `${linkId}.jsonl`);
    symlinkSync(outsideFile, linkPath);

    const realOld = plantBundle(rdir, ulid(2), "t", true, Date.now() - 86_400_000);
    const stdout = makeSink();
    const stderr = makeSink();
    const status = await main(SPEC, ["t", "count"], async () => {}, { cwd: dir, env, stdout, stderr });
    expect(status).toBe(0);

    expect(existsSync(outsideFile)).toBe(true);
    expect(lstatSync(linkPath).isSymbolicLink()).toBe(true);
    expect(existsSync(realOld)).toBe(false);
  });

  test.skipIf(!hasNative)("completed bundle with a symlinked sidecar directory never deletes the outside target", async () => {
    const { dir, env } = makeScratch();
    const outsideDir = mkdtempSync(join(tmpdir(), "pv-609-sidecar-target-"));
    const outsideSecret = join(outsideDir, "keep.json");
    writeFileSync(outsideSecret, '{"keep":true}');

    const rdir = join(dir, ".parley-vous", "receipts");
    mkdirSync(rdir, { recursive: true });
    const oldId = ulid(1);
    const oldReceipt = plantBundle(rdir, oldId, "t", true, Date.now() - 86_400_000);
    const sidecarLink = join(rdir, oldId);
    symlinkSync(outsideDir, sidecarLink);

    const stdout = makeSink();
    const stderr = makeSink();
    const status = await main(SPEC, ["t", "count"], async () => {}, { cwd: dir, env, stdout, stderr });
    expect(status).toBe(0);

    expect(existsSync(outsideSecret)).toBe(true);
    expect(existsSync(outsideDir)).toBe(true);
    // The receipt itself may be deleted or preserved safely depending on the core's refusal policy,
    // but the outside directory contents must remain intact.
    if (!existsSync(oldReceipt)) {
      expect(existsSync(sidecarLink)).toBe(false);
    }
  });

  test.skipIf(!hasNative)("eligible bundle with real sidecar directory is deleted while another tool's bundle is preserved", async () => {
    const { dir, env } = makeScratch();
    const rdir = join(dir, ".parley-vous", "receipts");
    mkdirSync(rdir, { recursive: true });
    const oldMs = Date.now() - 86_400_000;
    const ownId = ulid(1);
    const ownReceipt = plantBundle(rdir, ownId, "t", true, oldMs);
    const ownSidecarDir = join(rdir, ownId);
    mkdirSync(ownSidecarDir);
    writeFileSync(join(ownSidecarDir, "2.json"), '{"large":true}');

    const otherReceipt = plantBundle(rdir, ulid(2), "other-tool", true, oldMs - 1000);

    const stdout = makeSink();
    const stderr = makeSink();
    const status = await main(SPEC, ["t", "count"], async () => {}, { cwd: dir, env, stdout, stderr });
    expect(status).toBe(0);

    expect(existsSync(ownReceipt)).toBe(false);
    expect(existsSync(ownSidecarDir)).toBe(false);
    expect(existsSync(otherReceipt)).toBe(true);

    const newPath = (stdout.objs()[0] as { paths: { receipt: string } }).paths.receipt;
    const steps = retentionSteps(receiptRecords(newPath));
    expect(steps.length).toBe(1);
    expect(steps[0]!.decision).toBe("retention: deleted 1 receipt bundle(s)");
  });
});

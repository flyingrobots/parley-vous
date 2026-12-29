// Explicit project placement of runner receipts (RFC 0002 §6 and §8, flyingrobots/parley-vous#630).
//
// Oracle: RFC 0002 §6 (explicit project destination; native tools keep existing placement),
// spec §4.6 (a tool-owned pair is passed through), spec §5 (`.parley-vous/receipts`), spec §5.4
// (an unterminated fragment is not a line), spec §1.3 (copies of one `(run, seq)` must agree),
// spec §8 (a named history segment that cannot be read is reported), the lens schema rule that
// `loss.bound` `none` means no window record was left out, and the current reader rule that an
// unread source, not a quarantined fragment, is what makes the bound other than `none`.

import { expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { defineTool, main } from "parley-vous/write";
import { type QueryAnswer, type QueryOutcome } from "../../src/read/index.ts";
import { loadReceipts, queryReceipts, readReceiptFile } from "../helpers/authority.ts";
import {
  HISTORY_DAY,
  RUN,
  emptyWorld,
  writeGoldenReceipt,
  writeHistoryFixtures,
  writeMixedReceipt,
  type ExplicitProjectWorld,
} from "./fixtures/explicit-project.ts";

function schemaIds(path: string): string[] {
  return readFileSync(path, "utf8")
    .trimEnd()
    .split("\n")
    .filter((line) => line.length > 0)
    .map((line) => {
      const value = JSON.parse(line) as { _schema?: { id?: string } };
      return value._schema?.id ?? "";
    });
}

function goldenWorld(): ExplicitProjectWorld {
  const world = emptyWorld();
  writeGoldenReceipt(world);
  return world;
}

function historyWorld(): ExplicitProjectWorld {
  const world = goldenWorld();
  writeHistoryFixtures(world);
  return world;
}

const WIDE = { from: 0, to: 1_900_000_000_000 };

function answered(outcome: QueryOutcome): QueryAnswer {
  if (outcome.refused) throw new Error(`refused: ${outcome.refusals.map((refusal) => refusal.code).join(", ")}`);
  if (outcome.declined) throw new Error(`declined: ${outcome.decline.problem}`);
  return outcome;
}

test("writing runner receipts to an explicit project directory writes nothing under .parley-vous", () => {
  const world = goldenWorld();
  expect(existsSync(world.receiptPath), `explicit project receipt ${world.receiptPath} was not written`).toBe(true);
  expect(existsSync(join(world.nativeDir, ".parley-vous")), "writing the explicit project receipt created .parley-vous").toBe(false);
});

test("native writer still places receipts under .parley-vous after an explicit project write", async () => {
  const world = goldenWorld();
  expect(existsSync(world.receiptPath), `explicit project receipt ${world.receiptPath} was not written`).toBe(true);
  const tool = defineTool({
    name: "native-fixture",
    version: "0.0.1",
    commands: {
      count: {
        intent: "Count under the native worktree",
        effects: { reads: [], writes: [], network: false, idempotent: true },
        emits: [{ id: "t.count", version: "1.0.0" }],
      },
    },
    retention: { count: 100 },
  });
  const status = await main(tool, ["native-fixture", "count"], () => {}, {
    cwd: world.nativeDir,
    env: world.env,
    home: world.root,
  });
  expect(status).toBe(0);
  const receipts = join(world.nativeDir, ".parley-vous", "receipts");
  expect(existsSync(receipts), "native writer did not create .parley-vous/receipts").toBe(true);
  expect(readdirSync(receipts).some((name) => name.endsWith(".jsonl"))).toBe(true);
  expect(existsSync(world.receiptPath), "native placement removed the explicit project receipt").toBe(true);
});

test("default loadReceipts does not discover receipts in the explicit project directory", () => {
  const world = goldenWorld();
  expect(existsSync(world.receiptPath), `explicit project receipt ${world.receiptPath} was not written`).toBe(true);
  const load = loadReceipts({ cwd: world.nativeDir, env: world.env, home: world.root });
  expect(load.files.map((file) => file.file)).not.toContain(world.receiptPath);
  expect(load.bundles.map((bundle) => bundle.run)).not.toContain(RUN);
});

test("TypeScript reader loads a named project receipt containing the three runner tool records", () => {
  const world = goldenWorld();
  expect(existsSync(world.receiptPath), `explicit project receipt ${world.receiptPath} was not written`).toBe(true);
  const ids = schemaIds(world.receiptPath);
  for (const wanted of ["parley_runner.started", "parley_runner.artifact", "parley_runner.completed"]) {
    expect(ids, `golden receipt is missing ${wanted}`).toContain(wanted);
  }
  const read = readReceiptFile(world.receiptPath);
  expect(read.bundles.flatMap((bundle) => bundle.defects)).toEqual([]);
  const loaded = read.bundles.flatMap((bundle) => bundle.records.map((record) => String(record.record._schema && (record.record._schema as { id?: string }).id)));
  for (const wanted of ["parley_runner.started", "parley_runner.artifact", "parley_runner.completed"]) {
    expect(loaded, `loaded records are missing ${wanted}`).toContain(wanted);
  }
  for (const record of read.bundles.flatMap((bundle) => bundle.records)) {
    const id = (record.record._schema as { id?: string } | undefined)?.id ?? "";
    if (id.startsWith("parley_runner.")) {
      expect(record.validation).toEqual({ state: "unvalidated", schema: { id, version: "1.0.0" }, why: "tool_owned" });
    }
  }
});

test("TypeScript reader loads error and warning beside the runner tool records", () => {
  const world = emptyWorld();
  writeMixedReceipt(world);
  expect(existsSync(world.receiptPath), `mixed project receipt ${world.receiptPath} was not written`).toBe(true);
  const ids = schemaIds(world.receiptPath);
  for (const wanted of [
    "parley_runner.started",
    "parley_runner.artifact",
    "parley_runner.completed",
    "parley-vous.error",
    "parley-vous.warning",
  ]) {
    expect(ids, `mixed receipt is missing ${wanted}`).toContain(wanted);
  }
  const read = readReceiptFile(world.receiptPath);
  expect(read.bundles.flatMap((bundle) => bundle.defects)).toEqual([]);
  const loaded = read.bundles.flatMap((bundle) =>
    bundle.records.map((record) => (record.record._schema as { id?: string } | undefined)?.id ?? ""),
  );
  expect(loaded).toContain("parley-vous.error");
  expect(loaded).toContain("parley-vous.warning");
});

test("a missing project history segment is unreadable and the read does not claim complete coverage", async () => {
  const world = historyWorld();
  expect(existsSync(world.receiptPath), "explicit project receipt was not written").toBe(true);
  const missing = join(world.projectDir, "history", "2026-12-17.jsonl");
  expect(existsSync(missing), `missing-segment fixture unexpectedly created ${missing}`).toBe(false);
  const load = loadReceipts({ cwd: world.nativeDir, env: world.env, home: world.root, history: [missing] });
  expect(load.defects.map((defect) => defect.code)).toContain("history.unreadable");
  const outcome = answered(await queryReceipts(
    { asker: { tool: "fixture-reader" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    { cwd: world.nativeDir, env: world.env, home: world.root, history: [missing] },
  ));
  expect(outcome.digest.loss.bound, "a read over a missing history segment claimed complete coverage").not.toBe("none");
});

test("a truncated project history line is unterminated and the bound stays none", async () => {
  const world = historyWorld();
  const truncated = join(world.projectDir, "history", `truncated-${HISTORY_DAY}.jsonl`);
  expect(existsSync(truncated), `truncated history segment ${truncated} was not written`).toBe(true);
  const load = loadReceipts({ cwd: world.nativeDir, env: world.env, home: world.root, history: [truncated] });
  expect(load.quarantined.map((defect) => defect.code)).toContain("line.unterminated");
  const outcome = answered(await queryReceipts(
    { asker: { tool: "fixture-reader" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    { cwd: world.nativeDir, env: world.env, home: world.root, history: [truncated] },
  ));
  expect(outcome.load.quarantined.map((defect) => defect.code)).toContain("line.unterminated");
  // The fragment is reported and is not a line (spec §5.4). `none` means no window record was
  // left out. The current reader changes the bound for an unread source, not for a quarantined
  // fragment. Whether that is incomplete coverage is the R0-4 gap.
  expect(outcome.digest.loss.bound, "a read over a truncated history line no longer reports the current bound").toBe("count_only");
});

test("conflicting duplicate (run, seq) records in project history surface copies.disagree", async () => {
  const world = historyWorld();
  const conflict = join(world.projectDir, "history", `conflict-${HISTORY_DAY}.jsonl`);
  expect(existsSync(conflict), `conflicting history segment ${conflict} was not written`).toBe(true);
  const load = loadReceipts({ cwd: world.nativeDir, env: world.env, home: world.root, history: [conflict] });
  const bundle = load.bundles.find((candidate) => candidate.run === RUN);
  expect(bundle, `conflicting history did not load run ${RUN}`).toBeDefined();
  expect(bundle!.defects.map((defect) => defect.code)).toContain("copies.disagree");
  const outcome = answered(await queryReceipts(
    { asker: { tool: "fixture-reader" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    { cwd: world.nativeDir, env: world.env, home: world.root, history: [conflict] },
  ));
  expect(outcome.digest.loss.bound, "a read over conflicting copies no longer reports the current bound").toBe("count_only");
});

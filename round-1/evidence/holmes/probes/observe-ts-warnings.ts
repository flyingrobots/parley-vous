// Capture TypeScript query stderr warnings and reuse rulings for the three history defect cases.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { loadReceipts, queryReceipts } from "$TMPDIR/…";
import {
  HISTORY_DAY,
  RUN,
  emptyWorld,
  writeGoldenReceipt,
  writeHistoryFixtures,
} from "$TMPDIR/…";

const wasmSha = createHash("sha256")
  .update(readFileSync("$TMPDIR/…"))
  .digest("hex");
console.log(`WASM_SHA256 ${wasmSha}`);

class Collect {
  readonly lines: string[] = [];
  write(line: string): void {
    this.lines.push(line);
  }
}

const WIDE = { from: 0, to: 1_900_000_000_000 };
const world = emptyWorld();
writeGoldenReceipt(world);
writeHistoryFixtures(world);

const cases: Array<[string, string]> = [
  ["complete", world.historyPath],
  ["missing", join(world.projectDir, "history", "2026-12-17.jsonl")],
  ["truncated", join(world.projectDir, "history", `truncated-${HISTORY_DAY}.jsonl`)],
  ["conflict", join(world.projectDir, "history", `conflict-${HISTORY_DAY}.jsonl`)],
];

for (const [label, segment] of cases) {
  const stderr = new Collect();
  const stdout = new Collect();
  const load = loadReceipts({
    cwd: world.nativeDir,
    env: world.env,
    home: world.root,
    history: [segment],
  });
  const bundle = load.bundles.find((candidate) => candidate.run === RUN);
  const outcome = await queryReceipts(
    { asker: { tool: "holmes-probe" }, view: "everything", window: WIDE, budget: { records: 1000 } },
    { cwd: world.nativeDir, env: world.env, home: world.root, history: [segment], stdout, stderr },
  );
  const stderrRecords = stderr.lines.map((line) => {
    try {
      return JSON.parse(line) as { event?: string; code?: string; problem?: string };
    } catch {
      return { event: "unparsed", code: "", problem: line };
    }
  });
  if (outcome.refused || outcome.declined) {
    console.log(JSON.stringify({ label, refused: outcome.refused, declined: outcome.declined, stderrRecords }));
    continue;
  }
  console.log(
    JSON.stringify({
      label,
      bound: outcome.digest.loss.bound,
      excluded: outcome.digest.loss.excluded,
      status: outcome.status,
      loadDefects: load.defects.map((d) => d.code),
      quarantined: load.quarantined.map((d) => d.code),
      bundleDefects: bundle?.defects.map((d) => d.code) ?? null,
      reuse: bundle?.reuse ?? null,
      stderrWarnings: stderrRecords
        .filter((rec) => rec.event === "warning")
        .map((rec) => ({ code: rec.code, problem: rec.problem })),
      stderrEvents: stderrRecords.map((rec) => rec.event),
    }),
  );
}

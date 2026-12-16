// Exercise both automatic passes with the installed writer, a fixed clock and real files.
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const entry = process.versions.bun ? "src/write/index.ts" : "dist/write.js";
const { defineTool, main } = await import(pathToFileURL(resolve(process.argv[2], entry)).href);
const tool = defineTool({
  name: "retain", version: "1", retention: { count: 1 },
  commands: { go: { intent: "Check retention", effects: { reads: [], writes: [], network: false, idempotent: true }, emits: [] } },
});
const cwd = mkdtempSync(join(realpathSync(tmpdir()), "parley-retain-"));
const history = join(cwd, "history");
const stale = join(history, "2026-01-01.jsonl");
const current = join(history, "2026-01-08.jsonl");
const recent = join(history, "2026-01-07.jsonl");
async function run(second, dry) {
  const lines = [];
  const status = await main(tool, dry ? ["retain", "go", "--dry-run"] : ["retain", "go"], () => {}, {
    cwd, env: { PARLEY_VOUS_HISTORY: history, PARLEY_VOUS_HISTORY_DAYS: "2" },
    now: () => Date.UTC(2026, 0, 8, 12, 0, second),
    stdout: { write: line => lines.push(JSON.parse(line)) },
    stderr: { write: line => assert.fail(line) },
  });
  assert.equal(status, 0);
  const path = lines[0].paths.receipt;
  const steps = readFileSync(path, "utf8").trim().split("\n").map(line => JSON.parse(line))
    .filter(record => record.event === "receipt.step").map(step => step.decision);
  return { path, steps };
}
try {
  mkdirSync(history);
  const first = await run(0, false);
  const original = readFileSync(first.path);
  writeFileSync(stale, "{}\n");
  writeFileSync(recent, "{}\n");
  const old = new Date(Date.UTC(2026, 0, 1));
  utimesSync(stale, old, old);
  const dry = await run(1, true);
  assert.deepEqual(readFileSync(first.path), original);
  assert.equal(readFileSync(stale, "utf8"), "{}\n");
  assert.ok(dry.steps.includes("retention: would delete 1 receipt bundle(s)"), JSON.stringify(dry.steps));
  assert.ok(dry.steps.includes("history retention: would delete 1 segment(s)"), JSON.stringify(dry.steps));
  const live = await run(2, false);
  assert.ok(live.steps.includes("retention: deleted 2 receipt bundle(s)"), JSON.stringify(live.steps));
  assert.ok(live.steps.includes("history retention: deleted 1 segment(s)"), JSON.stringify(live.steps));
  for (const expired of [first.path, dry.path, stale]) assert.equal(existsSync(expired), false);
  assert.equal(readFileSync(recent, "utf8"), "{}\n");
  assert.ok(existsSync(current) && existsSync(live.path));
} finally {
  rmSync(cwd, { recursive: true, force: true });
}

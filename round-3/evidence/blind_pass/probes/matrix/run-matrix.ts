// Blind-pass probe: exercise hello-typescript CLI argv, receipts, inv, and startup failures.
// Oracle is the intended behavior and spec §§2.2, 3.2, 5, not the implementation's own comments.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { computeInv } from "$TMPDIR/…";

const TOOL = "$TMPDIR/…";
const ROOT = "$TMPDIR/…";
const OUT = "round-3/evidence/blind_pass/probes/matrix";
const ENV = {
  ...process.env,
  HOME: "$TMPDIR/…",
  TMPDIR: "$TMPDIR/…",
  PARLEY_VOUS_HISTORY: "off",
};

type Case = { id: string; argv: string[]; runtime?: "bun" | "node" };

const cases: Case[] = [
  { id: "greet-name-world", argv: ["greet", "--name", "world"] },
  { id: "greet-default-omitted-name", argv: ["greet"] },
  { id: "greet-name-eq-world", argv: ["greet", "--name=world"] },
  { id: "omit-command-name-world", argv: ["--name", "world"] },
  { id: "omit-command-no-args", argv: [] },
  { id: "greet-name-mars", argv: ["greet", "--name", "mars"] },
  { id: "greet-nope", argv: ["greet", "--nope"] },
  { id: "greet-name-missing", argv: ["greet", "--name"] },
  { id: "greet-name-eq-empty", argv: ["greet", "--name="] },
  { id: "greet-name-empty-token", argv: ["greet", "--name", ""] },
  { id: "greet-extra-positional", argv: ["greet", "world"] },
  { id: "greet-world-extra", argv: ["greet", "--name", "world", "extra"] },
  { id: "unknown-command", argv: ["nope"] },
  { id: "greet-name-flaglike", argv: ["greet", "--name", "--nope"] },
  { id: "duplicate-name-last-wins", argv: ["greet", "--name", "world", "--name", "mars"] },
  { id: "discovery-schema", argv: ["--schema"] },
  { id: "greet-help", argv: ["greet", "--help"] },
  { id: "help-then-greet", argv: ["--help", "greet"] },
  { id: "greet-nope-help", argv: ["greet", "--nope", "--help"] },
  { id: "greet-name-help-as-value", argv: ["greet", "--name", "--help"] },
  { id: "greet-name-schema-as-value", argv: ["greet", "--name", "--schema"] },
  { id: "double-dash-name", argv: ["greet", "--", "--name", "world"] },
  { id: "greet-dry-run", argv: ["greet", "--dry-run"] },
  { id: "greet-human", argv: ["greet", "--human"] },
  { id: "node-greet-name-world", argv: ["greet", "--name", "world"], runtime: "node" },
];

function receiptsIn(dir: string): string[] {
  const rec = join(dir, ".parley-vous", "receipts");
  if (!existsSync(rec)) return [];
  return readdirSync(rec).filter((n) => n.endsWith(".jsonl")).map((n) => join(rec, n)).sort();
}

function parseLines(text: string): unknown[] {
  return text
    .split("\n")
    .filter((l) => l.length)
    .map((l) => {
      try {
        return JSON.parse(l);
      } catch {
        return { parse_error: true, raw: l };
      }
    });
}

mkdirSync(ROOT, { recursive: true });
mkdirSync(OUT, { recursive: true });

const summaries: Record<string, unknown>[] = [];

for (const c of cases) {
  const cwd = join(ROOT, c.id);
  mkdirSync(cwd, { recursive: true });
  const before = receiptsIn(cwd);
  const runtime = c.runtime ?? "bun";
  const bin = runtime === "node" ? "node" : "bun";
  const args = runtime === "node" ? [TOOL, ...c.argv] : ["run", TOOL, ...c.argv];
  const result = spawnSync(bin, args, {
    cwd,
    env: ENV,
    encoding: "utf8",
    timeout: 30_000,
  });
  const after = receiptsIn(cwd);
  const stdout = result.stdout ?? "";
  const stderr = result.stderr ?? "";
  const caseDir = join(OUT, c.id);
  mkdirSync(caseDir, { recursive: true });
  writeFileSync(join(caseDir, "stdout.txt"), stdout);
  writeFileSync(join(caseDir, "stderr.txt"), stderr);
  writeFileSync(
    join(caseDir, "meta.json"),
    JSON.stringify(
      {
        id: c.id,
        argv: c.argv,
        runtime,
        command: [bin, ...args],
        cwd,
        status: result.status,
        signal: result.signal,
        error: result.error ? String(result.error) : null,
        receipts_before: before,
        receipts_after: after,
      },
      null,
      2,
    ) + "\n",
  );
  for (const r of after) {
    const name = r.split("/").pop()!;
    writeFileSync(join(caseDir, name), readFileSync(r));
  }

  const stdoutLines = parseLines(stdout) as Record<string, unknown>[];
  const stderrLines = parseLines(stderr) as Record<string, unknown>[];
  let invRecomputed: string | null = null;
  let invMatch: boolean | null = null;
  let resolved: unknown = null;
  if (after.length === 1) {
    const receipt = readFileSync(after[0]!, "utf8");
    const head = JSON.parse(receipt.split("\n")[0]!) as {
      tool?: string;
      v?: string;
      inv?: string;
      resolved?: { command?: string };
    };
    resolved = head.resolved ?? null;
    if (head.tool && head.v && head.resolved && typeof head.resolved.command === "string") {
      invRecomputed =
        computeInv({
          tool: head.tool,
          v: head.v,
          command: head.resolved.command,
          resolved: head.resolved,
          inputs: [],
        }) ?? null;
      invMatch = invRecomputed === head.inv;
    }
  }

  summaries.push({
    id: c.id,
    argv: c.argv,
    runtime,
    status: result.status,
    stdout_events: stdoutLines.map((l) => l.event ?? l.parse_error ?? null),
    stderr_events: stderrLines.map((l) => l.event ?? l.parse_error ?? null),
    stderr_code: (stderrLines[0] as { code?: string } | undefined)?.code ?? null,
    stderr_problem: (stderrLines[0] as { problem?: string } | undefined)?.problem ?? null,
    stdout_bytes: stdout.length,
    stderr_bytes: stderr.length,
    receipt_count: after.length,
    resolved,
    inv: after.length === 1 ? (JSON.parse(readFileSync(after[0]!, "utf8").split("\n")[0]!) as { inv?: string }).inv ?? null : null,
    inv_recomputed: invRecomputed,
    inv_match: invMatch,
    result_greeting: (stdoutLines.find((l) => l.event === "result") as { greeting?: string } | undefined)?.greeting ?? null,
    result_target: (stdoutLines.find((l) => l.event === "result") as { target?: string } | undefined)?.target ?? null,
    result_schema: (stdoutLines.find((l) => l.event === "result") as { _schema?: unknown } | undefined)?._schema ?? null,
    schema_ids: stdoutLines.filter((l) => l.event === "schema").map((l) => `${l.id}@${l.version}`),
  });
}

writeFileSync(join(OUT, "summary.json"), JSON.stringify(summaries, null, 2) + "\n");

// Identity comparisons the inv claim needs.
const byId = Object.fromEntries(summaries.map((s) => [s.id, s]));
const comparisons = {
  default_vs_explicit_world: byId["greet-default-omitted-name"]?.inv === byId["greet-name-world"]?.inv,
  equals_vs_space_world: byId["greet-name-eq-world"]?.inv === byId["greet-name-world"]?.inv,
  omitted_command_vs_named: byId["omit-command-name-world"]?.inv === byId["greet-name-world"]?.inv,
  mars_differs_from_world: byId["greet-name-mars"]?.inv !== byId["greet-name-world"]?.inv,
  rejected_has_no_inv: byId["greet-nope"]?.inv == null && byId["greet-nope"]?.receipt_count === 0,
};
writeFileSync(join(OUT, "comparisons.json"), JSON.stringify(comparisons, null, 2) + "\n");
writeFileSync(
  join(OUT, "oracle-note.txt"),
  "Independent oracle: spec §3.2 usage error before bootstrap is exit 3, one startup.failed line, no receipt; spec §5 head.resolved is interpretation after defaults; spec §2.2 inv follows normalised interpretation. Tool README: omitted --name defaults to world; unrecognised argument or --name with no target fails before bootstrap.\n",
);

console.log(JSON.stringify({ cases: summaries.length, comparisons }, null, 2));

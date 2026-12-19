#!/usr/bin/env bun
// Bounded CLI probes of the packed hello-typescript greet binary.
// Oracle is independent of the example's parseTarget: spec §3.2 / §5 / §2.2 and the README claims.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
  rmSync,
} from "node:fs";
import { join } from "node:path";

const CASE = "$TMPDIR/…";
const ROOT = join(CASE, "scratch/moriarty/consumer-root");
const ENTRY = join(ROOT, "tool/dist/hello.js");
const REPO = join(CASE, "scratch/repo");
const OUT = join(CASE, "evidence/moriarty/cli");
const TIMEOUT = 60_000;

mkdirSync(OUT, { recursive: true });

type Probe = {
  id: string;
  argv: string[];
  expect: "success" | "startup" | "discovery" | "any";
};

const probes: Probe[] = [
  { id: "greet-default-omitted-name", argv: ["greet"], expect: "success" },
  { id: "greet-name-world", argv: ["greet", "--name", "world"], expect: "success" },
  { id: "greet-name-eq-world", argv: ["greet", "--name=world"], expect: "success" },
  { id: "greet-name-mars", argv: ["greet", "--name", "mars"], expect: "success" },
  { id: "omit-command-no-args", argv: [], expect: "any" },
  { id: "omit-command-name-mars", argv: ["--name", "mars"], expect: "any" },
  { id: "greet-nope", argv: ["greet", "--nope"], expect: "startup" },
  { id: "greet-name-missing", argv: ["greet", "--name"], expect: "startup" },
  { id: "greet-name-eq-empty", argv: ["greet", "--name="], expect: "startup" },
  { id: "greet-name-empty-token", argv: ["greet", "--name", ""], expect: "startup" },
  { id: "greet-world-extra", argv: ["greet", "--name", "world", "extra"], expect: "startup" },
  { id: "greet-extra-positional", argv: ["greet", "world"], expect: "startup" },
  { id: "unknown-command", argv: ["salute"], expect: "startup" },
  { id: "greet-name-flaglike", argv: ["greet", "--name", "--nope"], expect: "any" },
  { id: "discovery-schema", argv: ["--schema"], expect: "discovery" },
  { id: "discovery-help", argv: ["--help"], expect: "discovery" },
  { id: "greet-help", argv: ["greet", "--help"], expect: "any" },
  { id: "greet-schema", argv: ["greet", "--schema"], expect: "any" },
];

function receipts(dir: string): string[] {
  const d = join(dir, ".parley-vous", "receipts");
  if (!existsSync(d)) return [];
  return readdirSync(d).filter((n) => n.endsWith(".jsonl")).map((n) => join(d, n));
}

const summary: Record<string, unknown>[] = [];

for (const probe of probes) {
  const dir = join(ROOT, "runs", probe.id);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const env = {
    ...process.env,
    HOME: join(ROOT, "home"),
    XDG_STATE_HOME: join(ROOT, "state"),
    PARLEY_VOUS_HISTORY: "off",
  };
  const started = new Date().toISOString();
  const result = spawnSync("bun", ["run", ENTRY, ...probe.argv], {
    cwd: dir,
    env,
    encoding: "utf8",
    timeout: TIMEOUT,
  });
  const rec = receipts(dir);
  const art = join(OUT, probe.id);
  mkdirSync(art, { recursive: true });
  writeFileSync(join(art, "argv.json"), JSON.stringify(probe.argv));
  writeFileSync(join(art, "stdout"), result.stdout ?? "");
  writeFileSync(join(art, "stderr"), result.stderr ?? "");
  writeFileSync(join(art, "exit"), String(result.status));
  writeFileSync(join(art, "error"), result.error ? String(result.error) : "");
  writeFileSync(join(art, "receipts.json"), JSON.stringify(rec, null, 2));
  if (rec[0] && existsSync(rec[0])) {
    writeFileSync(join(art, "receipt.jsonl"), readFileSync(rec[0]));
  }

  const stdout = result.stdout ?? "";
  const stderr = result.stderr ?? "";
  const stdoutLines = stdout.trimEnd() ? stdout.trimEnd().split("\n") : [];
  const stderrLines = stderr.trimEnd() ? stderr.trimEnd().split("\n") : [];
  let parsedStdout: unknown[] = [];
  let parsedStderr: unknown[] = [];
  try { parsedStdout = stdoutLines.map((l) => JSON.parse(l)); } catch { parsedStdout = ["UNPARSEABLE"]; }
  try { parsedStderr = stderrLines.map((l) => JSON.parse(l)); } catch { parsedStderr = ["UNPARSEABLE"]; }

  let head: Record<string, unknown> | undefined;
  if (rec[0] && existsSync(rec[0])) {
    const first = readFileSync(rec[0], "utf8").split("\n")[0];
    if (first) head = JSON.parse(first) as Record<string, unknown>;
  }

  const row = {
    id: probe.id,
    argv: probe.argv,
    expect: probe.expect,
    started,
    exit: result.status,
    signal: result.signal,
    timedOut: Boolean(result.error && String(result.error).includes("TIMEDOUT")),
    stdoutEmpty: stdout === "",
    stderrLineCount: stderrLines.length,
    stdoutEvents: Array.isArray(parsedStdout) ? parsedStdout.map((o) => (o as { event?: string }).event) : parsedStdout,
    stderrEvents: Array.isArray(parsedStderr) ? parsedStderr.map((o) => (o as { event?: string }).event) : parsedStderr,
    startup: parsedStderr[0] ?? null,
    bootstrap: parsedStdout[0] ?? null,
    receiptCount: rec.length,
    receiptHead: head ?? null,
    inv: (head?.inv as string | undefined) ?? ((parsedStdout[0] as { inv?: string } | undefined)?.inv ?? null),
    resolved: head?.resolved ?? null,
  };
  writeFileSync(join(art, "observed.json"), JSON.stringify(row, null, 2));
  summary.push(row);

  // Doctor: success and startup and discovery when streams exist.
  const stdoutFile = join(art, "stdout");
  const stderrFile = join(art, "stderr");
  const receiptFile = join(art, "receipt.jsonl");
  const doctorArgs = ["run", join(REPO, "scripts/doctor.ts"), "--stdout", stdoutFile, "--stderr", stderrFile];
  if (existsSync(receiptFile)) doctorArgs.push("--receipt", receiptFile);
  const doctor = spawnSync("bun", doctorArgs, {
    cwd: REPO,
    env,
    encoding: "utf8",
    timeout: TIMEOUT,
  });
  writeFileSync(join(art, "doctor.stdout"), doctor.stdout ?? "");
  writeFileSync(join(art, "doctor.stderr"), doctor.stderr ?? "");
  writeFileSync(join(art, "doctor.exit"), String(doctor.status));
}

writeFileSync(join(OUT, "summary.json"), JSON.stringify(summary, null, 2));

// Independent inv recomputation using the installed package derivation, if a success head exists.
const success = summary.find((r) => r.id === "greet-name-world") as {
  receiptHead?: { tool?: string; v?: string; resolved?: unknown; inv?: string };
} | undefined;
if (success?.receiptHead?.resolved) {
  const { computeInv } = await import(join(ROOT, "tool/node_modules/parley-vous/src/write/inv.ts"));
  const head = success.receiptHead;
  const recomputed = computeInv({
    tool: String(head.tool),
    v: String(head.v),
    command: "greet",
    resolved: head.resolved,
    inputs: [],
  });
  writeFileSync(join(OUT, "inv-recompute.json"), JSON.stringify({
    headInv: head.inv,
    recomputed,
    match: recomputed === head.inv,
    resolved: head.resolved,
  }, null, 2));
}

console.log(JSON.stringify({ probes: summary.length, out: OUT }, null, 2));

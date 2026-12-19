// Bounded CLI probes for examples/hello/typescript at sealed head 074d2cec.
// Packs the workspace artifacts, installs them outside the workspace, builds,
// then exercises greet success, rejection, defaults, discovery, and inv.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { doctor } from "$TMPDIR/…";

const REPO = realpathSync("$TMPDIR/…");
const EXAMPLE = join(REPO, "examples", "hello", "typescript");
const OUT = "round-3/evidence/holmes/probes";
const TIMEOUT = 60_000;

type Run = {
  argv: string[];
  status: number | null;
  stdout: string;
  stderr: string;
  error?: string;
};

function runChecked(bin: string, args: string[], cwd: string, env: Record<string, string | undefined>, timeout = TIMEOUT) {
  const result = spawnSync(bin, args, { cwd, env, encoding: "utf8", timeout });
  if (result.status !== 0) {
    throw new Error(`${bin} ${args.join(" ")} exited ${String(result.status)}\nstdout:\n${result.stdout ?? ""}\nstderr:\n${result.stderr ?? ""}${result.error ? `\nerror: ${String(result.error)}` : ""}`);
  }
  return { stdout: result.stdout ?? "", stderr: result.stderr ?? "" };
}

function listReceipts(runDir: string, stateHome: string): string[] {
  const found: string[] = [];
  const walk = (dir: string) => {
    if (!existsSync(dir)) return;
    for (const name of readdirSync(dir, { withFileTypes: true })) {
      const p = join(dir, name.name);
      if (name.isDirectory()) walk(p);
      else if (name.name.endsWith(".jsonl")) found.push(p);
    }
  };
  walk(join(runDir, ".parley-vous"));
  walk(stateHome);
  return found.sort();
}

function parseLines(text: string): Record<string, unknown>[] {
  const trimmed = text.trimEnd();
  if (!trimmed) return [];
  return trimmed.split("\n").map((line) => JSON.parse(line) as Record<string, unknown>);
}

const scratch = realpathSync(mkdtempSync(join(tmpdir(), "holmes-hello-")));
const tarballs = join(scratch, "tarballs");
const consumer = join(scratch, "consumer");
const runDir = join(scratch, "run");
mkdirSync(tarballs, { recursive: true });
mkdirSync(runDir, { recursive: true });

const env: Record<string, string | undefined> = {
  ...process.env,
  HOME: scratch,
  XDG_STATE_HOME: join(scratch, "state"),
  PARLEY_VOUS_HISTORY: "off",
  npm_config_cache: join(scratch, "npm-cache"),
  npm_config_userconfig: join(scratch, "user.npmrc"),
  npm_config_globalconfig: join(scratch, "global.npmrc"),
};

const pack = (workspace: string) => {
  const { stdout } = runChecked("npm", ["pack", "--ignore-scripts", "--workspace", workspace, "--pack-destination", tarballs], REPO, env);
  const filename = stdout.trim().split("\n").pop()?.trim();
  if (!filename) throw new Error(`npm pack for ${workspace} returned no filename`);
  return join(tarballs, filename);
};

const parleyTarball = pack("parley-vous");
const secretTarball = pack("@flyingrobots/secret-shapes");
cpSync(EXAMPLE, consumer, { recursive: true });
runChecked(
  "npm",
  ["install", "--ignore-scripts", "--no-audit", "--no-fund", "--prefer-offline", parleyTarball, secretTarball],
  consumer,
  env,
  60_000,
);
runChecked("bun", ["run", "build"], consumer, env);
const built = join(consumer, "dist", "hello.js");
if (!existsSync(built)) throw new Error("built entry missing");

const invoke = (args: string[]): Run => {
  const result = spawnSync("bun", ["run", built, ...args], {
    cwd: runDir,
    env,
    encoding: "utf8",
    timeout: TIMEOUT,
  });
  return {
    argv: args,
    status: result.status,
    stdout: result.stdout ?? "",
    stderr: result.stderr ?? "",
    ...(result.error ? { error: String(result.error) } : {}),
  };
};

const cases: { id: string; args: string[] }[] = [
  { id: "success-name-world", args: ["greet", "--name", "world"] },
  { id: "success-default", args: ["greet"] },
  { id: "success-equals-world", args: ["greet", "--name=world"] },
  { id: "success-name-ada", args: ["greet", "--name", "Ada"] },
  { id: "success-omitted-command", args: ["--name", "world"] },
  { id: "success-no-args", args: [] },
  { id: "reject-unknown-flag", args: ["greet", "--nope"] },
  { id: "reject-name-missing", args: ["greet", "--name"] },
  { id: "reject-name-empty-equals", args: ["greet", "--name="] },
  { id: "reject-extra-arg", args: ["greet", "--name", "world", "extra"] },
  { id: "reject-name-takes-flag-value", args: ["greet", "--name", "--nope"] },
  { id: "reject-omitted-command-unknown", args: ["--nope"] },
  { id: "discovery-schema", args: ["--schema"] },
  { id: "discovery-help", args: ["--help"] },
  { id: "greet-with-schema-flag", args: ["greet", "--schema"] },
];

const beforeAll = listReceipts(runDir, String(env.XDG_STATE_HOME));
const results: Record<string, unknown>[] = [];

for (const c of cases) {
  const receiptsBefore = listReceipts(runDir, String(env.XDG_STATE_HOME));
  const run = invoke(c.args);
  const receiptsAfter = listReceipts(runDir, String(env.XDG_STATE_HOME));
  const newReceipts = receiptsAfter.filter((p) => !receiptsBefore.includes(p));
  const stdoutLines = (() => {
    try { return parseLines(run.stdout); } catch (e) { return [{ parse_error: String(e), raw: run.stdout }]; }
  })();
  const stderrLines = (() => {
    try { return parseLines(run.stderr); } catch (e) { return [{ parse_error: String(e), raw: run.stderr }]; }
  })();
  const receiptHeads = newReceipts.map((path) => {
    const text = readFileSync(path, "utf8");
    const first = text.split("\n")[0] ?? "";
    return { path, bytes: text.length, head: JSON.parse(first) as Record<string, unknown>, line_count: text.trimEnd().split("\n").length };
  });
  let doctorSummary: unknown = null;
  if (c.id === "success-name-world" || c.id.startsWith("reject-unknown-flag") || c.id.startsWith("discovery-schema")) {
    const receiptText = receiptHeads[0] ? readFileSync(String(receiptHeads[0].path), "utf8") : "";
    try {
      doctorSummary = doctor({ stdout: run.stdout, stderr: run.stderr, receipt: receiptText }, join(REPO, "schemas")).at(-1);
    } catch (e) {
      doctorSummary = { doctor_error: String(e) };
    }
  }
  results.push({
    id: c.id,
    args: c.args,
    status: run.status,
    error: run.error ?? null,
    stdout: run.stdout,
    stderr: run.stderr,
    stdout_events: stdoutLines.map((l) => l.event ?? l.parse_error ?? null),
    stderr_events: stderrLines.map((l) => l.event ?? l.parse_error ?? null),
    stdout_line_count: run.stdout.trimEnd() ? run.stdout.trimEnd().split("\n").length : 0,
    stderr_line_count: run.stderr.trimEnd() ? run.stderr.trimEnd().split("\n").length : 0,
    new_receipts: newReceipts,
    receipt_heads: receiptHeads,
    doctor_summary: doctorSummary,
    first_stdout: stdoutLines[0] ?? null,
    first_stderr: stderrLines[0] ?? null,
  });
}

const byId = Object.fromEntries(results.map((r) => [r.id, r]));
const world = byId["success-name-world"] as { receipt_heads: { head: Record<string, unknown> }[]; first_stdout: Record<string, unknown> };
const def = byId["success-default"] as { receipt_heads: { head: Record<string, unknown> }[] };
const eq = byId["success-equals-world"] as { receipt_heads: { head: Record<string, unknown> }[] };
const ada = byId["success-name-ada"] as { receipt_heads: { head: Record<string, unknown> }[] };
const rejected = byId["reject-unknown-flag"] as { first_stderr: Record<string, unknown> | null; new_receipts: string[] };

const summary = {
  scratch,
  built,
  parley_tarball: parleyTarball,
  parley_tarball_sha512: createHash("sha512").update(readFileSync(parleyTarball)).digest("base64"),
  receipts_before_any_run: beforeAll,
  inv_world: world.receipt_heads[0]?.head.inv ?? null,
  inv_default: def.receipt_heads[0]?.head.inv ?? null,
  inv_equals: eq.receipt_heads[0]?.head.inv ?? null,
  inv_ada: ada.receipt_heads[0]?.head.inv ?? null,
  resolved_world: world.receipt_heads[0]?.head.resolved ?? null,
  resolved_default: def.receipt_heads[0]?.head.resolved ?? null,
  resolved_equals: eq.receipt_heads[0]?.head.resolved ?? null,
  argv_world: world.receipt_heads[0]?.head.argv ?? null,
  argv_default: def.receipt_heads[0]?.head.argv ?? null,
  rejected_inv: rejected.first_stderr?.inv ?? null,
  rejected_code: rejected.first_stderr?.code ?? null,
  rejected_new_receipts: rejected.new_receipts,
  default_equals_world_inv: (def.receipt_heads[0]?.head.inv ?? null) === (world.receipt_heads[0]?.head.inv ?? "missing"),
  equals_equals_world_inv: (eq.receipt_heads[0]?.head.inv ?? null) === (world.receipt_heads[0]?.head.inv ?? "missing"),
  ada_differs_from_world_inv: (ada.receipt_heads[0]?.head.inv ?? null) !== (world.receipt_heads[0]?.head.inv ?? null),
};

writeFileSync(join(OUT, "cli-probe.results.json"), JSON.stringify({ summary, results }, null, 2) + "\n");
writeFileSync(join(OUT, "cli-probe.summary.json"), JSON.stringify(summary, null, 2) + "\n");
console.log(JSON.stringify(summary, null, 2));

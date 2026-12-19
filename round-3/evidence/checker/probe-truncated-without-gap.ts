// Independent checker probe for bs-2026-12-18-pr-658-r1.
// Reads sealed schemas; writes JSON to stdout only.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { checkRecord } from "$TMPDIR/…";

function isSha256(text: string): boolean {
  return text.length === 64 && /^[0-9a-f]+$/.test(text);
}
function isAbsolutePath(text: string): boolean {
  return text.startsWith("/");
}
function isRelativePath(text: string): boolean {
  if (text.length === 0 || text.startsWith("/")) return false;
  for (const ch of text) {
    const cp = ch.codePointAt(0);
    if (cp !== undefined && cp < 0x20) return false;
  }
  for (const seg of text.split("/")) {
    if (seg === "" || seg === "." || seg === "..") return false;
  }
  return true;
}

function compile(path: string) {
  const schema = JSON.parse(readFileSync(path, "utf8"));
  const ajv = new Ajv2020({ strict: true, allErrors: true });
  ajv.addFormat("parley-vous-sha256", isSha256);
  ajv.addFormat("parley-vous-absolute-path", isAbsolutePath);
  ajv.addFormat("parley-vous-relative-path", isRelativePath);
  return { schema, validate: ajv.compile(schema) };
}

const art = compile("$TMPDIR/…");
const done = compile("$TMPDIR/…");
const started = compile("$TMPDIR/…");

const truncatedControl = {
  event: "runner.artifact",
  t: 1766091601200,
  seq: 3,
  run: "01MA6E00000000000000000003",
  stream: "stdout",
  mode: "pipes",
  disposition: "retained",
  storage: "artifact_file",
  filter: { heuristics: "enabled", declared_secrets_applied: true, replacements: 0, complete: true },
  counts: {
    observed_bytes: 16777217,
    sanitized_bytes: 16777217,
    retained_bytes: 16777216,
    omitted_bytes: 1,
    complete: true,
  },
  retained_ranges: [
    { start: 0, end: 4194304 },
    { start: 4194305, end: 16777217 },
  ],
  gap: { start: 4194304, end: 4194305, omitted_bytes: 1 },
  loss_reasons: ["truncated_budget"],
  artifact: {
    path: "stdout.log",
    sha256: "3333333333333333333333333333333333333333333333333333333333333333",
    bytes: 16777216,
  },
  _schema: { id: "parley_runner.artifact", version: "1.0.0" },
};
const truncatedNoGap = { ...truncatedControl };
delete (truncatedNoGap as { gap?: unknown }).gap;

const exact16 = {
  ...truncatedControl,
  counts: {
    observed_bytes: 16777216,
    sanitized_bytes: 16777216,
    retained_bytes: 16777216,
    omitted_bytes: 0,
    complete: true,
  },
  retained_ranges: [{ start: 0, end: 16777216 }],
  artifact: { ...truncatedControl.artifact, bytes: 16777216 },
};
delete (exact16 as { gap?: unknown }).gap;
delete (exact16 as { loss_reasons?: unknown }).loss_reasons;
const exact16SpuriousGap = {
  ...exact16,
  retained_ranges: [
    { start: 0, end: 4194304 },
    { start: 4194304, end: 16777216 },
  ],
  gap: { start: 4194304, end: 4194305, omitted_bytes: 1 },
  loss_reasons: ["truncated_budget"],
};

const sanitizedMismatch = {
  ...truncatedControl,
  counts: {
    observed_bytes: 100,
    sanitized_bytes: 90,
    retained_bytes: 100,
    omitted_bytes: 0,
    complete: true,
  },
  retained_ranges: [{ start: 0, end: 100 }],
  artifact: { ...truncatedControl.artifact, bytes: 100 },
};
delete (sanitizedMismatch as { gap?: unknown }).gap;
delete (sanitizedMismatch as { loss_reasons?: unknown }).loss_reasons;

const handledOk = {
  event: "runner.completed",
  t: 1766091602200,
  seq: 5,
  run: "01MA6E00000000000000000004",
  duration_ms: 3012,
  termination: { kind: "exit_code", code: 0 },
  interruption: {
    observed: true,
    signals_received: ["SIGINT"],
    forwarded: true,
    escalated: false,
    grace_expired: false,
    drain_truncated: false,
    child_handled: true,
  },
  _schema: { id: "parley_runner.completed", version: "1.0.0" },
};
const handledAsSignal = {
  ...handledOk,
  termination: { kind: "signal", signal: "SIGINT", signal_number: 2, core_dumped: false },
};

const relativeCwd = {
  event: "runner.started",
  t: 1766091600000,
  seq: 2,
  run: "01MA6E00000000000000000012",
  request: { executable: { state: "literal", value: "cargo" }, args: [] },
  cwd: "relative/workdir",
  project: {
    key: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    scope: "cwd_fallback",
  },
  capture_policy: {
    mode: "pipes",
    stdout: "on_failure",
    stderr: "on_failure",
    max_bytes: 16777216,
    heuristics: "enabled",
  },
  _schema: { id: "parley_runner.started", version: "1.0.0" },
};

const nonhexOid = {
  event: "runner.started",
  t: 1766091600000,
  seq: 2,
  run: "01MA6E00000000000000000001",
  request: { executable: { state: "literal", value: "cargo" }, args: [] },
  cwd: "/workspace/demo",
  project: {
    key: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    scope: "git_common_dir",
  },
  git: { probe_method: "git_cli", head_oid: "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx" },
  capture_policy: {
    mode: "pipes",
    stdout: "on_failure",
    stderr: "on_failure",
    max_bytes: 16777216,
    heuristics: "enabled",
  },
  _schema: { id: "parley_runner.started", version: "1.0.0" },
};

type Pack = ReturnType<typeof compile>;
function run(id: string, pack: Pack, record: unknown) {
  const ajv_valid = pack.validate(record);
  const core = checkRecord(record as Record<string, unknown>, pack.schema);
  return {
    id,
    ajv_valid,
    ajv_errors: pack.validate.errors,
    checkRecord_ok: core.ok,
  };
}

const out = [
  run("ctrl-truncated-with-gap", art, truncatedControl),
  run("truncated-without-gap", art, truncatedNoGap),
  run("ctrl-exact-16mib-zero-gap", art, exact16),
  run("exact-16mib-with-spurious-gap", art, exact16SpuriousGap),
  run("complete-sanitized-mismatch", art, sanitizedMismatch),
  run("ctrl-handled-interrupt-exit-0", done, handledOk),
  run("handled-interrupt-as-signal-death", done, handledAsSignal),
  run("started-relative-cwd", started, relativeCwd),
  run("head_oid_40_nonhex", started, nonhexOid),
];
console.log(JSON.stringify(out, null, 2));

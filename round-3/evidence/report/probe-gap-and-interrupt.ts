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
  counts: { observed_bytes: 16777217, sanitized_bytes: 16777217, retained_bytes: 16777216, omitted_bytes: 1, complete: true },
  retained_ranges: [{ start: 0, end: 4194304 }, { start: 4194305, end: 16777217 }],
  gap: { start: 4194304, end: 4194305, omitted_bytes: 1 },
  loss_reasons: ["truncated_budget"],
  artifact: { path: "stdout.log", sha256: "3333333333333333333333333333333333333333333333333333333333333333", bytes: 16777216 },
  _schema: { id: "parley_runner.artifact", version: "1.0.0" },
};
const truncatedNoGap = { ...truncatedControl };
delete (truncatedNoGap as { gap?: unknown }).gap;

const handledOk = {
  event: "runner.completed",
  t: 1766091602200,
  seq: 5,
  run: "01MA6E00000000000000000004",
  duration_ms: 3012,
  termination: { kind: "exit_code", code: 0 },
  interruption: { observed: true, signals_received: ["SIGINT"], forwarded: true, escalated: false, grace_expired: false, drain_truncated: false, child_handled: true },
  _schema: { id: "parley_runner.completed", version: "1.0.0" },
};
const handledAsSignal = {
  ...handledOk,
  termination: { kind: "signal", signal: "SIGINT", signal_number: 2, core_dumped: false },
};

const cases = [
  { id: "ctrl-truncated-with-gap", kind: "artifact", record: truncatedControl },
  { id: "truncated-without-gap", kind: "artifact", record: truncatedNoGap },
  { id: "ctrl-handled-interrupt-exit-0", kind: "completed", record: handledOk },
  { id: "handled-interrupt-as-signal-death", kind: "completed", record: handledAsSignal },
];

const out = cases.map((c) => {
  const pack = c.kind === "artifact" ? art : done;
  const ajv_valid = pack.validate(c.record);
  const core = checkRecord(c.record as Record<string, unknown>, pack.schema);
  return { id: c.id, ajv_valid, ajv_errors: pack.validate.errors, checkRecord_ok: core.ok };
});
console.log(JSON.stringify(out, null, 2));

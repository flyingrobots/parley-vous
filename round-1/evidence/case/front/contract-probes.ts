// Front-office contract probes against the sealed runner schemas.
// Oracle: RFC 0002 sections 4, 5, 7 and issue #628. Ajv 2020-12 with spec 4.7 formats.

import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { checkRecord } from "$TMPDIR/…";

function isSha256(text: string): boolean {
  if (text.length !== 64) return false;
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    const digit = code >= 0x30 && code <= 0x39;
    const hexLower = code >= 0x61 && code <= 0x66;
    if (!digit && !hexLower) return false;
  }
  return true;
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

const ajv = new Ajv2020({ strict: true, allErrors: true });
ajv.addFormat("parley-vous-sha256", isSha256);
ajv.addFormat("parley-vous-absolute-path", isAbsolutePath);
ajv.addFormat("parley-vous-relative-path", isRelativePath);
ajv.addFormat("parley-vous-code", () => true);
ajv.addFormat("parley-vous-startup-code", () => true);
ajv.addFormat("parley-vous-semver", () => true);
ajv.addFormat("json-pointer", () => true);

function load(path: string) {
  return JSON.parse(readFileSync(path, "utf8"));
}

const started = load("$TMPDIR/…");
const artifact = load("$TMPDIR/…");
const completed = load("$TMPDIR/…");
const vs = ajv.compile(started);
const va = ajv.compile(artifact);
const vc = ajv.compile(completed);

function firstPositive(path: string) {
  const line = readFileSync(path, "utf8").split("\n").find((l) => l.trim())!;
  return JSON.parse(line).record;
}

const startedOk = firstPositive("$TMPDIR/…");
const artifactOk = firstPositive("$TMPDIR/…");
const completedOk = firstPositive("$TMPDIR/…");

type Probe = {
  id: string;
  schema: "started" | "artifact" | "completed";
  hypothesis: string;
  record: unknown;
  expectValid: boolean;
};

function clone<T>(v: T): T {
  return JSON.parse(JSON.stringify(v));
}

const probes: Probe[] = [];

{
  const r = clone(artifactOk) as any;
  r.counts.sanitized_bytes = 10;
  r.counts.retained_bytes = 520;
  r.counts.omitted_bytes = 0;
  r.artifact.bytes = 1;
  probes.push({
    id: "FO-P-1",
    schema: "artifact",
    hypothesis: "RFC 0002 s5: fully processed stream requires sanitized = retained + omitted, and artifact.bytes equals retained sanitized bytes. A mismatched retained record should fail if the schema encodes that contract.",
    record: r,
    expectValid: false,
  });
}

{
  const r = clone(artifactOk) as any;
  r.disposition = "retained";
  r.counts.omitted_bytes = 1;
  r.counts.retained_bytes = 519;
  r.loss_reasons = ["truncated_budget"];
  delete r.gap;
  probes.push({
    id: "FO-P-2",
    schema: "artifact",
    hypothesis: "RFC 0002 s5: even a one-byte excess over the 16 MiB retention budget creates a gap. A retained record with omitted_bytes=1 and no gap should fail if the schema encodes that.",
    record: r,
    expectValid: false,
  });
}

{
  const r = clone(artifactOk) as any;
  r.retained_ranges = [{ start: 5, end: 1 }];
  probes.push({
    id: "FO-P-3",
    schema: "artifact",
    hypothesis: "RFC 0002 s5: retained ranges are half-open intervals. A range with start > end should fail if encoded.",
    record: r,
    expectValid: false,
  });
}

{
  const r = clone(completedOk) as any;
  r.launch_failed = false;
  probes.push({
    id: "FO-P-4",
    schema: "completed",
    hypothesis: "Issue 628: launch failure must never claim a child exit. launch_failed:false on a completed record should fail if the field is forbidden whenever present.",
    record: r,
    expectValid: false,
  });
}

{
  const r = clone(startedOk) as any;
  r.git = { probe_method: "git_cli", head_oid: "not-a-hex-object-id-xxxxxxxxxxxxxxxxxxxx" };
  probes.push({
    id: "FO-P-5",
    schema: "started",
    hypothesis: "RFC 0002 s6: Git probes record observed revision. A 40-character non-hex head_oid should fail if the schema constrains object ids.",
    record: r,
    expectValid: false,
  });
}

{
  const r = clone(startedOk) as any;
  r.cwd = "/";
  probes.push({
    id: "FO-P-6",
    schema: "started",
    hypothesis: "Control: spec 4.7 absolute-path accepts '/'. This should remain valid.",
    record: r,
    expectValid: true,
  });
}

{
  const r = clone(completedOk) as any;
  r.interruption = { observed: false, drain_truncated: true };
  probes.push({
    id: "FO-P-7",
    schema: "completed",
    hypothesis: "RFC 0002 s4: drain truncation can occur without an interrupt. observed:false with drain_truncated:true may be valid.",
    record: r,
    expectValid: true,
  });
}

{
  const r = clone(startedOk) as any;
  r.capture_policy.mode = "inherit";
  r.capture_policy.stdout = "always";
  r.capture_policy.stderr = "always";
  probes.push({
    id: "FO-P-8",
    schema: "started",
    hypothesis: "RFC 0002 s3: inherit mode records capture as disabled. inherit with stdout/stderr always should fail if encoded.",
    record: r,
    expectValid: false,
  });
}

{
  const r = clone(artifactOk) as any;
  r.mode = "inherit";
  r.stream = "stdout";
  r.disposition = "retained";
  probes.push({
    id: "FO-P-9",
    schema: "artifact",
    hypothesis: "RFC 0002 s3: inherit observes no stream bytes. A retained stdout artifact under inherit should fail if encoded.",
    record: r,
    expectValid: false,
  });
}

{
  const r = clone(completedOk) as any;
  r.termination = { kind: "exit_code", code: 0, extra_open: true };
  probes.push({
    id: "FO-P-10",
    schema: "completed",
    hypothesis: "Control: spec 4.5 open schemas allow unknown nested fields.",
    record: r,
    expectValid: true,
  });
}

{
  const r = clone(artifactOk) as any;
  r.raw_bytes = "hello";
  probes.push({
    id: "FO-P-11",
    schema: "artifact",
    hypothesis: "RFC 0002 s7: raw bytes stay out of JSON records. raw_bytes must fail.",
    record: r,
    expectValid: false,
  });
}

{
  const r = clone(startedOk) as any;
  r.seq = 0;
  probes.push({
    id: "FO-P-12",
    schema: "started",
    hypothesis: "Spec 1.3: seq 0 is the bootstrap line. A started record with seq 0 should fail.",
    record: r,
    expectValid: false,
  });
}

const validators = { started: vs, artifact: va, completed: vc };
const schemas = { started, artifact, completed };
const results = [];
for (const p of probes) {
  const validate = validators[p.schema];
  const ajvOk = validate(p.record) === true;
  const core = checkRecord(p.record, schemas[p.schema]);
  const matchedExpectation = ajvOk === p.expectValid;
  results.push({
    id: p.id,
    schema: p.schema,
    hypothesis: p.hypothesis,
    expectValid: p.expectValid,
    ajvOk,
    ajvErrors: ajvOk ? null : validate.errors,
    checkRecordOk: core.ok,
    checkRecord: core,
    matchedExpectation,
  });
}

console.log(JSON.stringify({ head: "b241259a2dcdb696a19b5408030efa4694fc69d8", results }, null, 2));

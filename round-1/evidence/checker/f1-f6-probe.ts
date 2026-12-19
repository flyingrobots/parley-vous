// Checker independent Ajv + checkRecord probe at sealed head b241259a.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync, writeFileSync } from "node:fs";
import { checkRecord } from "$TMPDIR/…";

const ROOT = "$TMPDIR/…";
const OUT = "$TMPDIR/…";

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
function firstPositive(path: string) {
  const line = readFileSync(path, "utf8").split("\n").find((l) => l.trim())!;
  return JSON.parse(line).record;
}
function clone<T>(v: T): T {
  return JSON.parse(JSON.stringify(v));
}

const started = load(`${ROOT}/runner/schemas/parley_runner.started.schema.json`);
const artifact = load(`${ROOT}/runner/schemas/parley_runner.artifact.schema.json`);
const completed = load(`${ROOT}/runner/schemas/parley_runner.completed.schema.json`);
const vs = ajv.compile(started);
const va = ajv.compile(artifact);
const vc = ajv.compile(completed);

const startedOk = firstPositive(`${ROOT}/runner/fixtures/started.positive.jsonl`);
const artifactOk = firstPositive(`${ROOT}/runner/fixtures/artifact.positive.jsonl`);
const completedOk = firstPositive(`${ROOT}/runner/fixtures/completed.positive.jsonl`);

type Rec = Record<string, unknown>;
const probes: Array<{ id: string; schema: "started" | "artifact" | "completed"; record: Rec; note: string }> = [];

{
  const r = clone(artifactOk) as Rec;
  (r.artifact as Rec).bytes = 1;
  probes.push({
    id: "CK-F1-bytes",
    schema: "artifact",
    record: r,
    note: "artifact.bytes=1 while retained_bytes=520; otherwise the first positive retained fixture",
  });
}
{
  const r = clone(artifactOk) as Rec;
  const counts = r.counts as Rec;
  counts.sanitized_bytes = 10;
  counts.retained_bytes = 520;
  counts.omitted_bytes = 0;
  probes.push({
    id: "CK-F1-sum",
    schema: "artifact",
    record: r,
    note: "sanitized_bytes=10, retained_bytes=520, omitted_bytes=0, complete=true",
  });
}
{
  const r = clone(artifactOk) as Rec;
  r.retained_ranges = [{ start: 0, end: 10 }];
  probes.push({
    id: "CK-F1-ranges",
    schema: "artifact",
    record: r,
    note: "single retained range span 10 while retained_bytes remains 520",
  });
}
{
  const truncated = JSON.parse(
    readFileSync(`${ROOT}/runner/fixtures/artifact.positive.jsonl`, "utf8")
      .split("\n")
      .find((l) => l.includes("artifact-truncated-16mib-plus-1-byte-gap"))!,
  ).record as Rec;
  const r = clone(truncated);
  (r.gap as Rec).omitted_bytes = 99;
  probes.push({
    id: "CK-F1-gap",
    schema: "artifact",
    record: r,
    note: "gap.omitted_bytes=99 while counts.omitted_bytes=1 on the 16MiB+1 positive fixture",
  });
}
{
  const r = clone(artifactOk) as Rec;
  r.retained_ranges = [{ start: 5, end: 1 }];
  probes.push({
    id: "CK-F6-range-order",
    schema: "artifact",
    record: r,
    note: "retained range start 5 > end 1",
  });
}
{
  const r = clone(startedOk) as Rec;
  (r.capture_policy as Rec).mode = "inherit";
  (r.capture_policy as Rec).stdout = "always";
  (r.capture_policy as Rec).stderr = "always";
  probes.push({
    id: "CK-F6-inherit-always",
    schema: "started",
    record: r,
    note: "inherit mode with stdout/stderr always",
  });
}
{
  const r = clone(artifactOk) as Rec;
  r.mode = "inherit";
  probes.push({
    id: "CK-F6-inherit-retained",
    schema: "artifact",
    record: r,
    note: "retained stdout artifact with mode inherit",
  });
}
{
  const r = clone(startedOk) as Rec;
  (r.git as Rec).head_oid = "not-a-hex-object-id-xxxxxxxxxxxxxxxxxxxx";
  probes.push({
    id: "CK-F6-head-oid",
    schema: "started",
    record: r,
    note: "40-character non-hex head_oid",
  });
}
{
  const r = clone(completedOk) as Rec;
  r.interruption = { observed: false, drain_truncated: true };
  probes.push({
    id: "CK-F2-drain",
    schema: "completed",
    record: r,
    note: "observed:false with drain_truncated:true",
  });
}
{
  const r = clone(artifactOk) as Rec;
  (r.artifact as Rec).sha256 = "UPPERCASE_NOT_HEX";
  probes.push({
    id: "CK-F3-format",
    schema: "artifact",
    record: r,
    note: "format-only invalid sha256; Ajv should fail, checkRecord may pass",
  });
}
{
  const r = clone(artifactOk);
  probes.push({
    id: "CK-control-positive",
    schema: "artifact",
    record: r,
    note: "unmodified first positive retained fixture",
  });
}

const validators = { started: vs, artifact: va, completed: vc };
const schemas = { started, artifact, completed };
const results = probes.map((p) => {
  const validate = validators[p.schema];
  const ajvOk = validate(p.record) === true;
  const core = checkRecord(p.record, schemas[p.schema]);
  return {
    id: p.id,
    note: p.note,
    ajvOk,
    ajvErrors: ajvOk ? null : validate.errors,
    checkRecordOk: core.ok,
    checkRecord: core,
  };
});

const positives = readFileSync(`${ROOT}/runner/fixtures/artifact.positive.jsonl`, "utf8")
  .split("\n")
  .filter((l) => l.trim())
  .map((l) => JSON.parse(l));
const positiveAccounting = positives.map((row) => {
  const rec = row.record;
  const counts = rec.counts ?? {};
  const ranges = rec.retained_ranges ?? [];
  const span = ranges.reduce((n: number, rg: { start: number; end: number }) => n + (rg.end - rg.start), 0);
  return {
    name: row.name,
    sanitized_eq_retained_plus_omitted:
      counts.sanitized_bytes === undefined || counts.omitted_bytes === undefined
        ? "partial-counts"
        : counts.sanitized_bytes === counts.retained_bytes + counts.omitted_bytes,
    artifact_bytes_eq_retained:
      rec.artifact === undefined ? "no-artifact" : rec.artifact.bytes === counts.retained_bytes,
    range_span_eq_retained: rec.retained_ranges === undefined ? "no-ranges" : span === counts.retained_bytes,
    gap_eq_omitted: rec.gap === undefined ? "no-gap" : rec.gap.omitted_bytes === counts.omitted_bytes,
  };
});

const payload = {
  head: "b241259a2dcdb696a19b5408030efa4694fc69d8",
  results,
  positiveAccounting,
};
writeFileSync(OUT, `${JSON.stringify(payload, null, 2)}\n`);
console.log(JSON.stringify(payload, null, 2));

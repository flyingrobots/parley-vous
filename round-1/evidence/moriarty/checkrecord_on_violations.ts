import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { checkRecord } from "$TMPDIR/…";

const ROOT = "$TMPDIR/…";
const probes = JSON.parse(
  readFileSync(resolve(import.meta.dir, "adversarial_probe_results.json"), "utf8"),
) as Array<{ probe: string; schema: string; schemaValid: boolean; mismatch: string; record?: unknown }>;

// Re-load violation payloads from adversarial_probe source by re-running compile
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync as rfs } from "node:fs";

const violationIds = new Set(
  probes.filter((p) => p.mismatch === "SCHEMA_ACCEPTS_CONTRACT_VIOLATION").map((p) => p.probe),
);

// Import probe records by executing adversarial_probe logic inline
const { execSync } = await import("node:child_process");
const out: Array<{ probe: string; checkRecordOk: boolean; detail: unknown }> = [];

// Parse adversarial_probe.ts records - simpler: read saved violations file
const saved = JSON.parse(
  rfs(resolve(import.meta.dir, "violation_records.json"), "utf8"),
) as Array<{ probe: string; schema: string; record: Record<string, unknown> }>;

for (const { probe, schema, record } of saved) {
  if (!violationIds.has(probe)) continue;
  const doc = JSON.parse(
    rfs(resolve(ROOT, `runner/schemas/${schema}.schema.json`), "utf8"),
  ) as Record<string, unknown>;
  const detail = checkRecord(record, doc);
  out.push({ probe, checkRecordOk: detail.ok, detail });
}

writeFileSync(resolve(import.meta.dir, "checkrecord_violations.json"), `${JSON.stringify(out, null, 2)}\n`);
console.log(JSON.stringify(out, null, 2));
// Follow-up consistency probe. Reads clone schemas; stdout JSON Lines only.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const ROOT = resolve(import.meta.dir, "tree");
const schema = JSON.parse(
  readFileSync(resolve(ROOT, "runner/schemas/parley_runner.artifact.schema.json"), "utf8"),
);
const ajv = new Ajv2020({ strict: true, allErrors: true });
ajv.addFormat("parley-vous-sha256", (t: string) => t.length === 64 && /^[0-9a-f]+$/.test(t));
ajv.addFormat("parley-vous-relative-path", (t: string) => {
  if (!t || t.startsWith("/")) return false;
  return t.split("/").every((s) => s !== "" && s !== "." && s !== "..");
});
ajv.addFormat("parley-vous-absolute-path", (t: string) => t.startsWith("/"));
const validate = ajv.compile(schema);

function rec(over: Record<string, unknown>) {
  return {
    event: "runner.artifact",
    t: 1,
    seq: 3,
    run: "r",
    stream: "stdout",
    mode: "pipes",
    disposition: "retained",
    storage: "artifact_file",
    filter: { heuristics: "enabled", declared_secrets_applied: true, replacements: 0, complete: true },
    counts: {
      observed_bytes: 16777216,
      sanitized_bytes: 16777216,
      retained_bytes: 16777216,
      omitted_bytes: 0,
      complete: true,
    },
    retained_ranges: [{ start: 0, end: 16777216 }],
    artifact: {
      path: "stdout.log",
      sha256: "2222222222222222222222222222222222222222222222222222222222222222",
      bytes: 16777216,
    },
    _schema: { id: "parley_runner.artifact", version: "1.0.0" },
    ...over,
  };
}

const cases = [
  {
    id: "exact-16mib-with-spurious-gap",
    note: "exact 16 MiB should have zero gap; schema may still accept a gap object if omitted_bytes stays 0",
    record: rec({
      retained_ranges: [
        { start: 0, end: 4194304 },
        { start: 4194304, end: 16777216 },
      ],
      gap: { start: 4194304, end: 4194305, omitted_bytes: 1 },
      loss_reasons: ["truncated_budget"],
    }),
  },
  {
    id: "gap-omitted-bytes-disagrees-with-counts",
    note: "gap.omitted_bytes=1 while counts.omitted_bytes=4194304",
    record: rec({
      counts: {
        observed_bytes: 20971520,
        sanitized_bytes: 20971520,
        retained_bytes: 16777216,
        omitted_bytes: 4194304,
        complete: true,
      },
      retained_ranges: [
        { start: 0, end: 4194304 },
        { start: 8388608, end: 20971520 },
      ],
      gap: { start: 4194304, end: 8388608, omitted_bytes: 1 },
      loss_reasons: ["truncated_budget"],
      artifact: {
        path: "stdout.log",
        sha256: "4444444444444444444444444444444444444444444444444444444444444444",
        bytes: 16777216,
      },
    }),
  },
  {
    id: "retained-omitted-unknown-with-gap",
    note: "RFC unknown counts stay unknown: omitted_bytes absent, gap present",
    record: rec({
      counts: { retained_bytes: 16777216, complete: false },
      retained_ranges: [
        { start: 0, end: 4194304 },
        { start: 8388608, end: 20971520 },
      ],
      gap: { start: 4194304, end: 8388608, omitted_bytes: 4194304 },
      loss_reasons: ["truncated_budget"],
    }),
  },
  {
    id: "positive-fixture-16mib-plus-1",
    note: "control from fixture table shape",
    record: rec({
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
    }),
  },
];

for (const c of cases) {
  const ok = Boolean(validate(c.record));
  console.log(JSON.stringify({ id: c.id, ajvOk: ok, errors: ok ? [] : validate.errors, note: c.note }));
}

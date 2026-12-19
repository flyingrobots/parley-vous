// Front-office independent probe: RFC 0002 §5 relations vs artifact schema at sealed head.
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

const schema = JSON.parse(
  readFileSync("$TMPDIR/…", "utf8"),
);
const ajv = new Ajv2020({ strict: true, allErrors: true });
ajv.addFormat("parley-vous-sha256", isSha256);
ajv.addFormat("parley-vous-absolute-path", isAbsolutePath);
ajv.addFormat("parley-vous-relative-path", isRelativePath);
const validate = ajv.compile(schema);

const base = {
  event: "runner.artifact",
  t: 1766091601000,
  seq: 3,
  run: "01MA6E00000000000000000001",
  stream: "stdout",
  mode: "pipes",
  disposition: "retained",
  storage: "artifact_file",
  filter: {
    heuristics: "enabled",
    declared_secrets_applied: true,
    replacements: 0,
    complete: true,
  },
  counts: {
    observed_bytes: 100,
    sanitized_bytes: 100,
    retained_bytes: 100,
    omitted_bytes: 0,
    complete: true,
  },
  retained_ranges: [{ start: 0, end: 100 }],
  artifact: {
    path: "stdout.log",
    sha256: "1111111111111111111111111111111111111111111111111111111111111111",
    bytes: 100,
  },
  _schema: { id: "parley_runner.artifact", version: "1.0.0" },
};

const cases: { id: string; record: unknown }[] = [
  {
    id: "control-consistent",
    record: base,
  },
  {
    id: "complete-sanitized-mismatch",
    record: {
      ...base,
      counts: { ...base.counts, sanitized_bytes: 90, retained_bytes: 100, omitted_bytes: 0 },
    },
  },
  {
    id: "artifact-bytes-ne-retained",
    record: { ...base, artifact: { ...base.artifact, bytes: 99 } },
  },
  {
    id: "range-start-after-end",
    record: { ...base, retained_ranges: [{ start: 50, end: 10 }] },
  },
  {
    id: "overlapping-ranges-with-gap",
    record: {
      ...base,
      counts: {
        observed_bytes: 200,
        sanitized_bytes: 200,
        retained_bytes: 150,
        omitted_bytes: 50,
        complete: true,
      },
      retained_ranges: [
        { start: 0, end: 100 },
        { start: 50, end: 150 },
      ],
      gap: { start: 100, end: 150, omitted_bytes: 50 },
      loss_reasons: ["truncated_budget"],
      artifact: { ...base.artifact, bytes: 150 },
    },
  },
];

const out = cases.map((c) => {
  const ajv_valid = validate(c.record);
  const core = checkRecord(c.record as Record<string, unknown>, schema);
  return {
    id: c.id,
    ajv_valid,
    ajv_errors: validate.errors,
    checkRecord_ok: core.ok,
  };
});
console.log(JSON.stringify(out, null, 2));

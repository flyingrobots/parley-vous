// RFC arithmetic audit on positive artifact fixtures (SOURCE rules, no schema).
import { readFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../tree");
const MIB = 1048576;
const HEAD = 4 * MIB;
const TAIL = 12 * MIB;
const LIMIT = 16 * MIB;

function loadJsonl(path) {
  return readFileSync(resolve(ROOT, path), "utf8")
    .split("\n")
    .filter((l) => l.trim())
    .map((l) => JSON.parse(l));
}

function expectedRanges(sanitized) {
  if (sanitized <= LIMIT) return { ranges: [{ start: 0, end: sanitized }], gap: null };
  const tailStart = sanitized - TAIL;
  return {
    ranges: [
      { start: 0, end: HEAD },
      { start: tailStart, end: sanitized },
    ],
    gap: { start: HEAD, end: tailStart, omitted_bytes: tailStart - HEAD },
  };
}

function sameRange(a, b) {
  return a.start === b.start && a.end === b.end;
}

const issues = [];
for (const fx of loadJsonl("runner/fixtures/artifact.positive.jsonl")) {
  const r = fx.record;
  if (r.disposition !== "retained") continue;
  const c = r.counts ?? {};
  const sb = c.sanitized_bytes;
  const rb = c.retained_bytes;
  const ob = c.omitted_bytes ?? 0;
  if (typeof sb === "number" && typeof rb === "number" && typeof ob === "number") {
    if (sb !== rb + ob) {
      issues.push({
        name: fx.name,
        kind: "sanitized_sum",
        sanitized_bytes: sb,
        retained_bytes: rb,
        omitted_bytes: ob,
      });
    }
  }
  if (typeof sb === "number" && Array.isArray(r.retained_ranges)) {
    const exp = expectedRanges(sb);
    const got = r.retained_ranges.map((x) => ({ start: x.start, end: x.end }));
    const rangesOk =
      got.length === exp.ranges.length && got.every((g, i) => sameRange(g, exp.ranges[i]));
    if (!rangesOk) {
      issues.push({ name: fx.name, kind: "range_geometry", expected: exp.ranges, got });
    }
    if (exp.gap && !r.gap) {
      issues.push({ name: fx.name, kind: "missing_gap", expected_gap: exp.gap });
    }
    if (exp.gap && r.gap) {
      if (r.gap.start !== exp.gap.start || r.gap.end !== exp.gap.end) {
        issues.push({ name: fx.name, kind: "gap_bounds", expected: exp.gap, got: r.gap });
      }
      if (r.gap.omitted_bytes !== exp.gap.omitted_bytes) {
        issues.push({
          name: fx.name,
          kind: "gap_bytes",
          expected: exp.gap.omitted_bytes,
          got: r.gap.omitted_bytes,
        });
      }
    }
    if (!exp.gap && r.gap) {
      issues.push({ name: fx.name, kind: "unexpected_gap", got: r.gap });
    }
  }
}

console.log(JSON.stringify({ positive_rfc_audit: issues, count: issues.length }, null, 2));
process.exit(issues.length > 0 ? 1 : 0);
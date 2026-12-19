// Probe M-A inspect bound, depth boundary, duplicates, and base-vs-head retention.
import { MAX_DEPTH, inspect as inspectHead } from "../repo/packages/parley-vous/src/read/strict.ts";
import { inspect as inspectBase } from "../strict-base.ts";

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function nestedRepeats(levels: number): string {
  let text = "1";
  for (let n = 0; n < levels; n++) text = `{"a":1,"a":2,"k":${text}}`;
  return text;
}

function retained(ins: { loose: Array<{ path: ReadonlyArray<string | number> }> }): number {
  return ins.loose.reduce((sum, item) => sum + item.path.length, 0);
}

function summarize(label: string, inspect: typeof inspectHead, text: string) {
  const seen = inspect(text);
  const maxPath = seen.loose.reduce((m, item) => Math.max(m, item.path.length), 0);
  const longestDup = seen.duplicates.reduce((m, p) => Math.max(m, p.length), 0);
  const dupChars = seen.duplicates.reduce((m, p) => m + p.length, 0);
  return {
    label,
    depth: seen.depth,
    loose: seen.loose.length,
    retained: retained(seen),
    maxPath,
    duplicates: seen.duplicates.length,
    longestDup,
    dupChars,
    deepLoose: seen.loose.filter((item) => item.path.length > MAX_DEPTH).length,
    deepDup: seen.duplicates.filter((p) => p.length > 2 * MAX_DEPTH).length,
  };
}

const report: unknown[] = [];
report.push({ MAX_DEPTH });

for (const levels of [126, 127, 128, 135, 2000]) {
  const text = nestedFractions(levels);
  report.push(summarize(`head-frac-${levels}`, inspectHead, text));
  report.push(summarize(`base-frac-${levels}`, inspectBase, text));
}

for (const levels of [126, 127, 128, 2000]) {
  const text = nestedRepeats(levels);
  report.push(summarize(`head-rep-${levels}`, inspectHead, text));
  report.push(summarize(`base-rep-${levels}`, inspectBase, text));
}

// Limit fixtures from the candidate test.
{
  let looseText = "0.5";
  for (let n = 0; n < MAX_DEPTH; n++) looseText = `{"k":${looseText}}`;
  const loose = inspectHead(looseText);
  report.push({
    label: "head-at-limit-loose",
    depth: loose.depth,
    hasLimitLoose: loose.loose.some((item) => item.path.length === MAX_DEPTH && item.token === "0.5"),
    maxPath: loose.loose.reduce((m, item) => Math.max(m, item.path.length), 0),
  });
  let past = "0.5";
  for (let n = 0; n < MAX_DEPTH + 1; n++) past = `{"k":${past}}`;
  const pastSeen = inspectHead(past);
  report.push({
    label: "head-past-limit-loose",
    depth: pastSeen.depth,
    hasPastLoose: pastSeen.loose.some((item) => item.path.length === MAX_DEPTH + 1),
    maxPath: pastSeen.loose.reduce((m, item) => Math.max(m, item.path.length), 0),
  });
}

{
  let repeatText = `{"a":1,"a":2}`;
  for (let n = 1; n < MAX_DEPTH; n++) repeatText = `{"k":${repeatText}}`;
  const repeated = inspectHead(repeatText);
  report.push({
    label: "head-at-limit-repeat",
    depth: repeated.depth,
    duplicates: repeated.duplicates,
  });
  let pastRepeat = `{"a":1,"a":2}`;
  for (let n = 1; n < MAX_DEPTH + 1; n++) pastRepeat = `{"k":${pastRepeat}}`;
  const past = inspectHead(pastRepeat);
  const basePast = inspectBase(pastRepeat);
  report.push({
    label: "head-past-limit-repeat",
    depth: past.depth,
    duplicates: past.duplicates,
  });
  report.push({
    label: "base-past-limit-repeat",
    depth: basePast.depth,
    duplicates: basePast.duplicates,
  });
}

// Arrays: number nested in arrays.
{
  const arrays = (n: number) => "[".repeat(n) + "0.5" + "]".repeat(n);
  for (const n of [126, 127, 128]) {
    const text = `{"x":${arrays(n)}}`;
    const seen = inspectHead(text);
    report.push({
      label: `head-array-loose-${n}`,
      depth: seen.depth,
      paths: seen.loose.map((item) => item.path.length),
    });
  }
}

// Escaped duplicate at and past the limit.
{
  const inner = `{"a":1,"\\u0061":2}`;
  let at = inner;
  for (let n = 1; n < MAX_DEPTH; n++) at = `{"k":${at}}`;
  let past = inner;
  for (let n = 1; n < MAX_DEPTH + 1; n++) past = `{"k":${past}}`;
  report.push({ label: "head-escaped-at", ...((s) => ({ depth: s.depth, duplicates: s.duplicates }))(inspectHead(at)) });
  report.push({ label: "head-escaped-past", ...((s) => ({ depth: s.depth, duplicates: s.duplicates }))(inspectHead(past)) });
  report.push({ label: "base-escaped-past", ...((s) => ({ depth: s.depth, duplicates: s.duplicates }))(inspectBase(past)) });
}

console.log(JSON.stringify(report, null, 2));

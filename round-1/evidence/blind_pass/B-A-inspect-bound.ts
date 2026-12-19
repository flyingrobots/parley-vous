// Probe: TypeScript inspect allocation and boundary reporting at HEAD and at the base.
import { MAX_DEPTH, inspect } from "$TMPDIR/…";
import { MAX_DEPTH as BASE_MAX, inspect as inspectBase } from "$TMPDIR/…";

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

function objectNestLoose(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"k":${text}}`;
  return text;
}

function arrayNestLoose(levels: number): string {
  // line object is level 1; arrays add the rest
  return `{"x":${"[".repeat(levels - 1)}0.5${"]".repeat(levels - 1)}}`;
}

function objectNestRepeat(levels: number): string {
  let text = `{"a":1,"a":2}`;
  for (let n = 1; n < levels; n++) text = `{"k":${text}}`;
  return text;
}

function retained(seen: { loose: Array<{ path: ReadonlyArray<string | number> }> }): number {
  return seen.loose.reduce((sum, item) => sum + item.path.length, 0);
}

function pointerChars(seen: { duplicates: string[] }): number {
  return seen.duplicates.reduce((sum, pointer) => sum + pointer.length, 0);
}

function summarize(label: string, text: string, fn: typeof inspect) {
  const seen = fn(text);
  const maxPath = seen.loose.reduce((max, item) => Math.max(max, item.path.length), 0);
  const longest = seen.duplicates.reduce((max, pointer) => Math.max(max, pointer.length), 0);
  return {
    label,
    depth: seen.depth,
    loose: seen.loose.length,
    retained: retained(seen),
    maxPath,
    duplicates: seen.duplicates.length,
    pointerChars: pointerChars(seen),
    longest,
  };
}

const rows = [];
rows.push({ maxDepth: MAX_DEPTH, baseMax: BASE_MAX });

for (const levels of [127, 128, 200, 2000]) {
  const frac = nestedFractions(levels);
  const reps = nestedRepeats(levels);
  rows.push({ kind: "fractions", levels, head: summarize("head", frac, inspect), base: summarize("base", frac, inspectBase) });
  rows.push({ kind: "repeats", levels, head: summarize("head", reps, inspect), base: summarize("base", reps, inspectBase) });
}

for (const levels of [126, 127, 128]) {
  rows.push({
    kind: "object-loose-boundary",
    levels,
    head: summarize("head", objectNestLoose(levels), inspect),
    hasLimitLoose: inspect(objectNestLoose(levels)).loose.some((item) => item.path.length === levels && item.token === "0.5"),
  });
  rows.push({
    kind: "array-loose-boundary",
    levels,
    head: summarize("head", arrayNestLoose(levels), inspect),
    hasLimitLoose: inspect(arrayNestLoose(levels)).loose.some((item) => item.path.length === levels && item.token === "0.5"),
  });
  rows.push({
    kind: "object-repeat-boundary",
    levels,
    head: summarize("head", objectNestRepeat(levels), inspect),
    reported: inspect(objectNestRepeat(levels)).duplicates.length,
  });
}

const deepOnlyRepeat = objectNestRepeat(135);
rows.push({
  kind: "deep-only-repeat",
  head: summarize("head", deepOnlyRepeat, inspect),
  base: summarize("base", deepOnlyRepeat, inspectBase),
});

const escaped = `{"a":1,"\\u0061":2}`;
rows.push({
  kind: "escaped-duplicate",
  head: inspect(escaped),
  base: inspectBase(escaped),
});

const longKey = "k".repeat(40);
let longRepeat = `{"${longKey}":1,"${longKey}":2}`;
for (let n = 1; n < 127; n++) longRepeat = `{"k":${longRepeat}}`;
rows.push({
  kind: "long-key-repeat-at-limit",
  head: summarize("head", longRepeat, inspect),
});

console.log(JSON.stringify(rows, null, 2));

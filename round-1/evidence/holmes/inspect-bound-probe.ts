// Probe: TypeScript inspect retained allocation, head vs base, depth boundaries.
import { MAX_DEPTH as HEAD_MAX, inspect as inspectHead } from "$TMPDIR/…";
import { inspect as inspectBase } from "$TMPDIR/…";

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

function retained(inspect: typeof inspectHead, text: string) {
  const seen = inspect(text);
  const pathEntries = seen.loose.reduce((sum, item) => sum + item.path.length, 0);
  const longestDup = seen.duplicates.reduce((max, pointer) => Math.max(max, pointer.length), 0);
  const dupChars = seen.duplicates.reduce((sum, pointer) => sum + pointer.length, 0);
  return {
    depth: seen.depth,
    loose: seen.loose.length,
    pathEntries,
    duplicates: seen.duplicates.length,
    longestDup,
    dupChars,
  };
}

const rows: Record<string, unknown>[] = [];
for (const levels of [1, 126, 127, 128, 135, 2000]) {
  const frac = nestedFractions(levels);
  const reps = nestedRepeats(levels);
  rows.push({
    levels,
    headFrac: retained(inspectHead, frac),
    baseFrac: retained(inspectBase, frac),
    headRep: retained(inspectHead, reps),
    baseRep: retained(inspectBase, reps),
  });
}

// Loose number exactly at path length 127 and 128.
function objectNestLoose(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"k":${text}}`;
  return text;
}
const atLimit = inspectHead(objectNestLoose(HEAD_MAX));
const pastLimit = inspectHead(objectNestLoose(HEAD_MAX + 1));
const atLimitBase = inspectBase(objectNestLoose(HEAD_MAX));
const pastLimitBase = inspectBase(objectNestLoose(HEAD_MAX + 1));

// Repeat at container depth 127 vs 128.
function nestRepeat(depth: number): string {
  let text = `{"a":1,"a":2}`;
  for (let n = 1; n < depth; n++) text = `{"k":${text}}`;
  return text;
}
const repeatAt = inspectHead(nestRepeat(HEAD_MAX));
const repeatPast = inspectHead(nestRepeat(HEAD_MAX + 1));
const repeatAtBase = inspectBase(nestRepeat(HEAD_MAX));
const repeatPastBase = inspectBase(nestRepeat(HEAD_MAX + 1));

// Arrays: loose number at the limit.
const arrayAt = inspectHead("[".repeat(HEAD_MAX) + "0.5" + "]".repeat(HEAD_MAX));
const arrayPast = inspectHead("[".repeat(HEAD_MAX + 1) + "0.5" + "]".repeat(HEAD_MAX + 1));

const bound = HEAD_MAX * HEAD_MAX;
const deepHead = retained(inspectHead, nestedFractions(2000));
const deepBase = retained(inspectBase, nestedFractions(2000));

const report = {
  maxDepth: HEAD_MAX,
  bound,
  deepHeadMeetsLooseBound: deepHead.pathEntries <= bound && deepHead.loose > 0,
  deepBaseExceedsLooseBound: deepBase.pathEntries > bound,
  rows,
  atLimitLoose: {
    depth: atLimit.depth,
    keptAtPath127: atLimit.loose.some((item) => item.path.length === HEAD_MAX && item.token === "0.5"),
    baseKept: atLimitBase.loose.some((item) => item.path.length === HEAD_MAX && item.token === "0.5"),
  },
  pastLimitLoose: {
    depth: pastLimit.depth,
    keptAtPath128: pastLimit.loose.some((item) => item.path.length === HEAD_MAX + 1),
    baseKept: pastLimitBase.loose.some((item) => item.path.length === HEAD_MAX + 1),
    headLoose: pastLimit.loose.length,
  },
  repeatAt: { depth: repeatAt.depth, head: repeatAt.duplicates, base: repeatAtBase.duplicates },
  repeatPast: { depth: repeatPast.depth, head: repeatPast.duplicates, baseCount: repeatPastBase.duplicates.length },
  arrays: {
    atDepth: arrayAt.depth,
    atKept: arrayAt.loose.some((item) => item.path.length === HEAD_MAX && item.token === "0.5"),
    pastDepth: arrayPast.depth,
    pastKeptDeep: arrayPast.loose.some((item) => item.path.length === HEAD_MAX + 1),
  },
};

console.log(JSON.stringify(report, null, 2));

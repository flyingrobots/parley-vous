// Mutation calibration: unbounded retention should break the square-of-limit oracle.
import { MAX_DEPTH, inspect } from "$TMPDIR/…";

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

const levels = 2_000;
const text = nestedFractions(levels);
const seen = inspect(text);
const retained = seen.loose.reduce((sum, item) => sum + item.path.length, 0);
let repeats = "1";
for (let n = 0; n < levels; n++) repeats = `{"a":1,"a":2,"k":${repeats}}`;
const repeated = inspect(repeats);
const longest = repeated.duplicates.reduce((max, pointer) => Math.max(max, pointer.length), 0);
const result = {
  depth: seen.depth,
  retained,
  bound: MAX_DEPTH * MAX_DEPTH,
  retainedWithinBound: retained <= MAX_DEPTH * MAX_DEPTH,
  loose: seen.loose.length,
  duplicates: repeated.duplicates.length,
  longest,
  longestBound: 2 * MAX_DEPTH,
  longestWithinBound: longest <= 2 * MAX_DEPTH,
};
console.log(JSON.stringify(result, null, 2));
if (result.retainedWithinBound && result.longestWithinBound) {
  console.error("mutant was not detected by the bound oracle");
  process.exit(2);
}

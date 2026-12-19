// Front-office probe: measure inspect() retained path entries and duplicate pointer length.
// Inputs are generated here. Oracle is recorded, not assumed from author claims.

import { inspect as inspectCandidate, MAX_DEPTH } from "./strict-candidate.ts";
import { inspect as inspectBase } from "./strict-base.ts";

function nestedFractions(levels: number): string {
  let text = "0.5";
  for (let n = 0; n < levels; n++) text = `{"a":0.5,"k":${text}}`;
  return text;
}

function retained(inspect: typeof inspectCandidate, text: string): number {
  return inspect(text).loose.reduce((sum, item) => sum + item.path.length, 0);
}

function longestDup(inspect: typeof inspectCandidate, text: string): number {
  return inspect(text).duplicates.reduce((max, pointer) => Math.max(max, pointer.length), 0);
}

function repeatNest(levels: number): string {
  let text = "1";
  for (let n = 0; n < levels; n++) text = `{"a":1,"a":2,"k":${text}}`;
  return text;
}

const rows = [];
for (const levels of [127, 128, 200, 2000]) {
  const frac = nestedFractions(levels);
  const reps = repeatNest(levels);
  const candF = inspectCandidate(frac);
  const baseF = inspectBase(frac);
  const candR = inspectCandidate(reps);
  const baseR = inspectBase(reps);
  rows.push({
    levels,
    candidate_frac_depth: candF.depth,
    base_frac_depth: baseF.depth,
    candidate_frac_loose: candF.loose.length,
    base_frac_loose: baseF.loose.length,
    candidate_frac_retained: retained(inspectCandidate, frac),
    base_frac_retained: retained(inspectBase, frac),
    candidate_repeat_dups: candR.duplicates.length,
    base_repeat_dups: baseR.duplicates.length,
    candidate_repeat_longest: longestDup(inspectCandidate, reps),
    base_repeat_longest: longestDup(inspectBase, reps),
  });
}

// Boundary: loose number and repeat at MAX_DEPTH
let looseAt = "0.5";
for (let n = 0; n < MAX_DEPTH; n++) looseAt = `{"k":${looseAt}}`;
let repeatAt = `{"a":1,"a":2}`;
for (let n = 1; n < MAX_DEPTH; n++) repeatAt = `{"k":${repeatAt}}`;

const atLimit = {
  max_depth: MAX_DEPTH,
  candidate_loose_at_limit: inspectCandidate(looseAt),
  base_loose_at_limit_count: inspectBase(looseAt).loose.length,
  candidate_repeat_at_limit: inspectCandidate(repeatAt).duplicates,
  base_repeat_at_limit: inspectBase(repeatAt).duplicates,
};

// One past: loose number at depth MAX_DEPTH+1
let loosePast = "0.5";
for (let n = 0; n < MAX_DEPTH + 1; n++) loosePast = `{"k":${loosePast}}`;
const past = {
  candidate: inspectCandidate(loosePast),
  base_loose_count: inspectBase(loosePast).loose.length,
};

console.log(JSON.stringify({ rows, atLimit: {
  max_depth: atLimit.max_depth,
  candidate_loose_depth: atLimit.candidate_loose_at_limit.depth,
  candidate_loose_has_path_len_max: atLimit.candidate_loose_at_limit.loose.some((item) => item.path.length === MAX_DEPTH && item.token === "0.5"),
  base_loose_count: atLimit.base_loose_at_limit_count,
  candidate_repeat: atLimit.candidate_repeat_at_limit,
  base_repeat: atLimit.base_repeat_at_limit,
}, past: {
  candidate_depth: past.candidate.depth,
  candidate_loose: past.candidate.loose.map((item) => ({ path_len: item.path.length, token: item.token })),
  base_loose_count: past.base_loose_count,
} }, null, 2));

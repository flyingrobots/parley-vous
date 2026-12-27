// Runs of one invocation with one result are named once (flyingrobots/parley#79).
//
// A test suite runs its program many times in a burst with the same few argument vectors, and in
// the cold resume (`docs/topics/reader/cold-resume.md`) those bursts filled every digest of 20 with
// the same runs: the same three `git.diff_failed` errors, the same pair of warnings from each of
// fifteen runs. The distinct things that happened were few, and a digest could not reach past the
// first burst. A digest therefore **folds** runs that are the same invocation with the same
// result into one representative, and the representative's run section says how many runs it
// stands for and how many of their records the fold left out.
//
// **What "the same" is.** §2.2's `inv` is the run's identity: the same tool and version, the same
// normalised arguments, the same input content. It is not the run's result, and §2.3 is explicit
// that "same `inv`, different result" is a divergence, the thing a reader most needs to see. So
// two runs fold only when their `inv` is equal **and** all of the following are equal too:
//
// - what the run section states: the outcome, the `reason` an undetermined outcome carries, the
//   `end` statuses, the error, warning and startup-failure codes in the order the run emitted
//   them, and the head's `resolved` (flyingrobots/parley#90);
// - **every result record** (flyingrobots/parley#133): the tool's own records, each `page`,
//   each `sidecar`'s `bytes` and `sha256` and a read's own `lens`, in `seq` order, compared as canonical JSON without the
//   envelope's `t`, `seq` and `run` (and with `producer` normalized to `{tool, v}`), and a read's own `lens` also without its `session` and the
//   `query` it names. `session` is identity on the protocol lines whose schemas define it (§2.1),
//   and `parley-vous.lens` is the only one of those the fold compares. On a record of the tool's own,
//   a `page` or a decision record, no schema of the protocol defines a top-level `session`
//   (a `sidecar` is compared by `bytes` and `sha256` alone), so one found there is that record's own content, and two results that differ
//   only in it are two results (flyingrobots/parley#146). Until 0.2.0 no result entered the key, so two
//   successful runs of one invocation that answered 1 and 2 were stated as one run twice;
// - **the decision records, under a view that states them**: every `receipt.step` and
//   `cache.hit`, compared the same way, when the view's surface holds them, which is
//   `how-it-decided` and `everything`. Under the other three views two runs that reached one
//   result by different decisions still fold.
//
// A flaky run that failed once and passed once is two results and two sections, never one. The
// key does not hold an error's or a warning's text, only its code, and it does not hold the head's
// `argv`, which may differ between two runs of one `inv`.
//
// **What never folds.**
// - A run with no `inv`. §2.2 makes `inv` SHOULD in v0.2 and omits it when the program cannot
//   make it safe, and a discovery run (§4.1) has none: without it there is no claim of identity to
//   fold by, and argument vectors are not identity.
// - A redacted run: one whose head carries `redacted`, whose `end` says `redacted: true`, or that
//   emitted a `redaction`. §2.3 says a redacted receipt shares its `inv` with every run that
//   differed only in a secret, so equal `inv` does not make it the same invocation as anything.
//   Nor a run the window cannot show is unredacted, because it holds neither its head nor an `end`
//   saying `redacted: false`: a missing statement is not a negative one (§1.2a).
// - A run with a line the loader held back because it holds a number the reader cannot represent
//   (`line.number_unrepresentable`, flyingrobots/parley#159). The run has a record the fold
//   cannot compare, so it is not known to be the same as any other. The loader marks every
//   record of such a run (`runHeldBack`), so the fold knows it from the records it is given; a
//   caller may also name runs in `heldBack`, which covers a run none of whose records were
//   handed over.
// - Anything when the caller states no outcomes: "the same result" cannot be established.
// - Anything when the read states `fold: false` (`digestFor` then does not call this module).
//
// **The representative is the most recent run of its group**: the one whose latest dated record
// in the window is latest, ties broken by the greater run id. The most recent run is the one a
// resuming reader is likeliest to act on, and its head is the current statement of the invocation.
//
// **The fold is part of how the digest is built, not a view** and not a ranking. The ranking still
// orders every record of the window and drops none of them; the fold removes the records of
// folded-away runs from what the digest may name, keeping the ranking's order, and the digest's
// bound cuts the tail of what remains. Every record the fold removed is still counted in
// `loss.excluded`, and `loss.folded` says how many of those the fold, rather than the budget, left
// out, so the two kinds of loss are told apart structurally. The fold depends on the window, its
// outcomes and the view, never on the budget, so the same window folds the same way under any
// budget.
//
// **A fold names what it stands for** (flyingrobots/parley#133): `stands_for` lists the other
// runs' ids, most recent first, so a reader can open their records by `(run, seq)` instead of
// taking the count on trust.
import { readerRule } from "../core/reader-rank.ts";
import type { LoadedRecord } from "./load.ts";
import { VIEWS, type View } from "./query.ts";
import { OUTCOMES, type Outcome } from "./rank.ts";
import type { RunFolded } from "../messages.generated.ts";

const VALID_VIEWS = new Set<string>(VIEWS);
const VALID_OUTCOMES = new Set<string>(OUTCOMES);

/**
 * What a representative's run section says it stands for: `parley-vous.lens`'s `runs[].folded`, so
 * the fold is the wire shape. `others` is how many other runs the representative stands for,
 * itself excluded (flyingrobots/parley#100): the section reads as "this run, plus `others` like
 * it", always at least 1. `records` is how many records of those other runs, in the window, the
 * fold left out of the digest.
 */
export interface RunFold extends Readonly<Omit<RunFolded, "stands_for">> {
  /**
   * The ids of those other runs, most recent first by the rule that picks the representative:
   * the later latest dated record, ties to the greater run id. As long as `others`. Always present
   * here, where the message leaves it optional.
   */
  readonly stands_for: readonly string[];
}

export interface Folding {
  /** The ranked records with every folded-away run's records removed, in the ranking's order. */
  readonly records: readonly LoadedRecord[];
  /** Each representative's fold, by its run id. A run that stands only for itself has none. */
  readonly folds: ReadonlyMap<string, RunFold>;
  /** How many records of the window the fold left out: the sum of every fold's `records`. */
  readonly folded: number;
}

interface WireFolding {
  readonly indices: readonly number[];
  readonly folds: Readonly<Record<string, RunFold>>;
  readonly folded: number;
}

/**
 * Runs whose records carry a non-empty string `inv` in common with at least one other run.
 *
 * The core decides every folding rule (which events supply `inv`, protocol ownership, redaction,
 * results, decisions, held-back runs and representative order). Because `readerRule` serializes
 * records without consulting `toJSON` hooks or unboxing wrapper objects, only primitive non-empty
 * string `inv` values reach the core as strings. Omitting runs that share no `inv` with any other
 * run keeps standalone callers such as `digestFor` bounded on large unshareable windows without
 * re-implementing any folding rule in TypeScript.
 */
function sharedInvRuns(ranked: readonly LoadedRecord[]): Set<string> {
  const firstRunByInv = new Map<string, string>();
  const shared = new Set<string>();
  for (const record of ranked) {
    if (!Object.hasOwn(record.record, "inv")) continue;
    const inv = record.record["inv"];
    if (typeof inv !== "string" || inv.length === 0) continue;
    const first = firstRunByInv.get(inv);
    if (first === undefined) firstRunByInv.set(inv, record.run);
    else if (first !== record.run) {
      shared.add(first);
      shared.add(record.run);
    }
  }
  return shared;
}

function inputsValidForPrefilter(
  outcomes: Readonly<Record<string, Outcome>>,
  view: View | undefined,
): boolean {
  if (view !== undefined && (typeof view !== "string" || !VALID_VIEWS.has(view))) return false;
  if (outcomes === null || typeof outcomes !== "object" || Array.isArray(outcomes)) return false;
  for (const value of Object.values(outcomes)) {
    if (value !== undefined && (typeof value !== "string" || !VALID_OUTCOMES.has(value))) return false;
  }
  return true;
}

/** Fold proven equivalent runs in rank order while retaining the input records themselves. */
export function foldRuns(
  ranked: readonly LoadedRecord[],
  outcomes?: Readonly<Record<string, Outcome>>,
  view?: View,
  heldBack?: ReadonlySet<string>,
): Folding {
  if (outcomes === undefined) {
    return { records: ranked, folds: new Map(), folded: 0 };
  }
  const canPrefilter = inputsValidForPrefilter(outcomes, view);
  if (canPrefilter && ranked.length < 2) {
    return { records: ranked, folds: new Map(), folded: 0 };
  }
  const candidates = canPrefilter ? sharedInvRuns(ranked) : null;
  if (candidates !== null && candidates.size === 0) {
    return { records: ranked, folds: new Map(), folded: 0 };
  }
  const subset = candidates === null ? ranked : ranked.filter((record) => candidates.has(record.run));
  let subsetOutcomes: Record<string, Outcome>;
  if (candidates === null) {
    subsetOutcomes = outcomes as Record<string, Outcome>;
  } else {
    subsetOutcomes = Object.create(null);
    for (const run of candidates) {
      if (Object.hasOwn(outcomes, run) && outcomes[run] !== undefined) {
        subsetOutcomes[run] = outcomes[run];
      }
    }
  }
  const subsetHeldBack = heldBack === undefined ? undefined
    : candidates === null ? [...heldBack]
    : [...heldBack].filter((run) => candidates.has(run));
  const result = readerRule("fold", subset, {
    outcomes: subsetOutcomes,
    ...(view === undefined ? {} : { view }),
    ...(subsetHeldBack === undefined ? {} : { heldBack: subsetHeldBack }),
  }).folding;
  if (result === undefined) throw new TypeError("Core returned no fold");
  const wire = result as unknown as WireFolding;
  if (wire.folded === 0) {
    return { records: ranked, folds: new Map(), folded: 0 };
  }
  // A fold's public order is the first occurrence of any run in each group, not its representative's
  // position or the key order of the bridge map.
  const wireFolds = new Map(Object.entries(wire.folds));
  const representatives = new Map<string, string>();
  const away = new Set<string>();
  for (const [run, fold] of wireFolds) {
    representatives.set(run, run);
    for (const member of fold.stands_for) {
      representatives.set(member, run);
      away.add(member);
    }
  }
  const folds = new Map<string, RunFold>();
  for (const record of ranked) {
    const run = representatives.get(record.run);
    const fold = run === undefined ? undefined : wireFolds.get(run);
    if (run !== undefined && fold !== undefined) folds.set(run, fold);
  }
  const records = ranked.filter((record) => !away.has(record.run));
  return { records, folds, folded: wire.folded };
}

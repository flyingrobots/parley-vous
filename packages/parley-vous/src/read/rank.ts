// The purpose orders the answer (spec §9, informative; flyingrobots/parley#49).
//
// §9 says the purpose *shapes* the result: "I am about to change this program's audit path"
// should return records touching that surface, not the last fifty things in chronological order.
// It is the ranking function, not a filter applied afterwards, and this module is only the
// ranking function: it reorders the records it is given and returns every one of them. Over-
// filtering is the failure mode §9 names, so nothing here can drop a record even in principle.
// The budget, the truncation and the excluded count are the digest's (flyingrobots/parley#50,
// `digest.ts`), which cuts the tail of the order this module produced and says how long that tail
// was — a cut above a total order can state its loss, and a cut inside one cannot.
//
// What the purpose is as data was decided in flyingrobots/parley#46: a read states a `view`, one
// token from a closed set of five, and `docs/topics/reader/README.md` says what each one is an
// answer to. Those five definitions are the whole source of the rules below. Nothing here reads a
// field `parley-vous.query` does not have, and no schema moves.
//
// The order is one total order on a key per record, compared left to right:
//
//   1. **the failure surface of the runs that failed, when the view implies a change.** A read
//      made in order to change something is a read made in order not to repeat a failure, so what
//      failed goes first. A `warning` from a run the records do not establish as failed is not a
//      failure (§6.1): it is placed by the view's own surface rule like any other record, so a
//      history of runs that warned and went on cannot crowd the view's own surface out of a digest
//      (flyingrobots/parley#76).
//   2. **the view's own surface.** The records the view is an answer about, above the records it
//      is not. This is §9's sentence, and for the identity view every record is on the surface, so
//      the tier is empty of consequence.
//   3. **`(t, run, seq)` ascending.** The order a read already answers in, so a view whose surface
//      no record touches leaves the answer exactly as it was.
//
// A record's tier is a property of the record and, for the failure tier only, of its run's outcome.
// A record's outcome is a property of its run, and it is established from the records being ranked rather than from the whole history: a window that
// does not hold a run's `end` leaves that run `undetermined`, which §1.2a asks for — a reader must
// not take one kind of evidence for another, and "no `end` in this window" is not "it succeeded".
import type { LoadedRecord } from "./load.ts";
import type { AcceptedQuery, View } from "./query.ts";
import { readerRule } from "../core/reader-rank.ts";
import type { RunOutcome } from "../messages.generated.ts";

/**
 * The three tiers, best first. A tier is a property of the record, except that the `failure` tier
 * holds a failure-surface record only when its run failed: an `error`, a `startup.failed` and a
 * non-zero `end` make their run a failed one, so that condition binds only a `warning`.
 */
export const TIERS = ["failure", "surface", "other"] as const;
export type Tier = (typeof TIERS)[number];

/**
 * What the records being ranked establish about a run's outcome, best-known-worst first: a run
 * that failed is nearer what a change purpose needs than a run whose fate is unknown, which is
 * nearer than a run known to have succeeded.
 */
export const OUTCOMES = ["failed", "undetermined", "succeeded"] as const satisfies readonly Outcome[];
/** A run's outcome, as `parley-vous.lens` carries it in a run section. */
export type Outcome = RunOutcome;

/**
 * The views that imply a change, derived from the vocabulary rather than from a field.
 *
 * `parley-vous.query` 1.0.0 carries no field saying "this purpose implies a change", and inventing one
 * would be this library extending a decided message. It does not need one: of the five tokens,
 * exactly one is an answer about a change — `what-changed`, "subject-matter writes, and the inputs
 * they consumed" — and it is the view §9's own example asks for. `what-ran`, `how-it-decided` and
 * `everything` describe history without proposing to change it. `what-failed` is left out
 * deliberately: failure is already that view's whole surface, so promoting it would restate the
 * surface rather than order the answer.
 *
 * Adding a token to the vocabulary moves `parley-vous.query` and `parley-vous.lens` (flyingrobots/parley#46)
 * and must decide the new token's surface and whether it implies a change.
 */
export const CHANGE_VIEWS: ReadonlySet<View> = new Set<View>(["what-changed"]);

/** True when the view is an answer about a change, so the failed runs' failures rank above everything else. */
export function impliesChange(view: View): boolean {
  return readerRule("implies-change", [], { view }).matches === true;
}

/** The event tokens the protocol itself defines (§1.3 through §9). Anything else is a tool's own. */
export const PROTOCOL_EVENTS: ReadonlySet<string> = new Set([
  "run", "receipt.head", "command", "schema", "receipt.inputs", "receipt.step",
  "warning", "error", "cache.hit", "sidecar", "page", "redaction", "end",
  "startup.failed", "query", "lens",
]);

/** A record of the tool's own rather than of the protocol. */
export function toolOwned(record: LoadedRecord): boolean {
  return readerRule("tool-owned", [record]).matches === true;
}

/** Whether this record supplies evidence on the failure surface. */
export function onFailureSurface(record: LoadedRecord): boolean {
  return readerRule("failure-surface", [record]).matches === true;
}

/** Whether this record is on the view's surface. */
export function onViewSurface(view: View, record: LoadedRecord): boolean {
  return readerRule("view-surface", [record], { view }).matches === true;
}

/** The outcome established by the supplied records for each run. */
export function runOutcomes(records: readonly LoadedRecord[]): Readonly<Record<string, Outcome>> {
  const result = readerRule("outcomes", records).outcomes;
  if (result === undefined) throw new TypeError("Core returned no run outcomes");
  return orderedOutcomes(records, result as Readonly<Record<string, Outcome>>);
}

// The transport uses sorted maps. The public outcome object uses the caller's run order.
function orderedOutcomes(
  records: readonly LoadedRecord[],
  outcomes: Readonly<Record<string, Outcome>>,
): Readonly<Record<string, Outcome>> {
  const runs = new Set(records.map((record) => record.run));
  return Object.fromEntries([...runs].map((run) => {
    const outcome = outcomes[run];
    if (outcome === undefined) throw new TypeError("Core returned an incomplete set of run outcomes");
    return [run, outcome] as const;
  }));
}

/** One record, with the key it was placed by and the reasons for that key. */
export interface Ranked {
  readonly record: LoadedRecord;
  /** 1-based position in the order. */
  readonly rank: number;
  readonly tier: Tier;
  /** What the ranked records establish about this record's run. */
  readonly outcome: Outcome;
  /** Why the record is where it is, in the order the key was compared. Stated, not inferred by a caller. */
  readonly why: readonly string[];
}

export interface Ranking {
  readonly view: View;
  /** True when the view is an answer about a change, so the failed runs' failure surface ranks first and failed runs lead each tier. */
  readonly impliesChange: boolean;
  /**
   * Every record given, reordered. Never a subset as `rankRecords` returns it: ranking reorders
   * and never filters. A read's answer carries this ranking cut at the digest's bound, which is
   * stated on `QueryAnswer.ranking` — the cut happens above the full order, never inside it.
   */
  readonly records: readonly LoadedRecord[];
  /** The same records in the same order, each with its key and its reasons. */
  readonly ranked: readonly Ranked[];
  /** The outcome each run's records establish, by run id. */
  readonly outcomes: Readonly<Record<string, Outcome>>;
  readonly counts: {
    readonly failure: number;
    readonly surface: number;
    readonly other: number;
    readonly failedRuns: number;
    readonly undeterminedRuns: number;
    readonly succeededRuns: number;
  };
}

/**
 * The part of an accepted query the ranking reads. An `AcceptedQuery` is one; nothing else about
 * the query shapes the order, and in particular the budget does not — the budget is the digest's
 * bound (`digest.ts`), and a ranking that had already applied it could not say what it cut.
 */
export type RankQuery = Pick<AcceptedQuery, "view">;

type WireRanking = Omit<Ranking, "ranked" | "records"> & {
  readonly ranked: readonly (Omit<Ranked, "record"> & { readonly index: number })[];
};

/** Order every supplied record by the view and return the caller's original objects. */
export function rankRecords(query: RankQuery, records: readonly LoadedRecord[]): Ranking {
  const result = readerRule("rank", records, { view: query.view }).ranking;
  if (result === undefined) throw new TypeError("Core returned no ranking");
  const wire = result as unknown as WireRanking;
  const ranked = wire.ranked.map(({ index, ...entry }) => {
    const record = records[index];
    if (record === undefined) throw new TypeError("Core ranked a record outside the input");
    return { ...entry, record };
  });
  return { ...wire, records: ranked.map((entry) => entry.record), ranked, outcomes: orderedOutcomes(records, wire.outcomes) };
}

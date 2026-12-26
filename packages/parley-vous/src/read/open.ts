// The drill-down: full records by `(run, seq)` (spec §9, informative; flyingrobots/parley#51).
//
// A digest names records by identity and holds none of them, because §9 keeps a result small and
// "projecting down is cheap, expanding back up may be impossible within a budget". This is the way
// back up: a caller hands in the `(run, seq)` pairs a `parley-vous.lens` names and gets each record in
// full, with an outcome per id.
//
// Four rules, and the reasons for them:
//
//   1. **A drill-down is a recorded read.** It reads history, so by the reasoning of
//      flyingrobots/parley#48 it states an asker, a view and a window, is refused without them,
//      and is recorded through the writer as a `parley-vous.query` event — the same message, with
//      `records` naming the ids it opens. The store then learns which records were opened as well
//      as which questions were asked. The view and window are recorded and **select nothing**: the
//      ids are opened by identity whatever their `t`, in the order asked.
//   2. **One outcome per id asked, never a throw.** An id is `opened`, or `sidecar_unavailable`
//      when it is a sidecar or a record stored in one and the stored bytes could not be
//      established, or `run_not_found` / `seq_not_found` when half of it does not resolve. One
//      broken id does not lose the others.
//   3. **The loader's rulings travel with the record.** Every id whose run resolved carries its
//      bundle's reuse ruling, so a record whose bundle is unavailable for reuse still opens — the
//      failed run's `error` is usually the record a reader most needs — and says so (§2.3, §5.4).
//   4. **The deadline is a read's.** `budget.ms` is checked as `queryReceipts` checks it, from
//      the call, after the load and after the ids are opened (flyingrobots/parley#71). A drill-down
//      past it declines with the same `query.over_budget` error and returns no records: opening
//      some ids and not others by the clock would make an id's outcome depend on how busy the
//      machine was, which no caller can act on. `budget.bytes` never declines here, because the
//      answer is not a line: an id past it is that id's `over_budget` outcome instead (flyingrobots/parley#78).
//
// A sidecar's contents are checked by the loader, not here: the declared `bytes` and `sha256` are
// compared with the stored bytes before the record is restored (§5), and this module reports the
// loader's resolution rather than reading the file a second time.
import { resolve } from "node:path";
import { applyBudgetWithCore, openOneWithCore, openWithCore } from "../core/reader-open.ts";
import { planWithCore } from "../core/reader-plan.ts";
import { exactText } from "../write/index.ts";
import type { RecordRef } from "../core/contracts.ts";
import type { Bundle, Load, LoadedRecord, ReuseEligibility, SidecarResolution } from "./load.ts";
import {
  MONOTONIC,
  type AcceptedQuery, type Asker, type BudgetDecline, type QueryOptions, type QueryRefusal, type QueryRequest, type QueryWindow, type View,
} from "./query.ts";

export type OpenRefusalCode = QueryRefusal["code"] | "open.records_missing" | "open.records_invalid";

/** Why a drill-down was refused: §6's fields, as a query's refusal carries them. */
export interface OpenRefusal {
  readonly code: OpenRefusalCode;
  readonly field: QueryRefusal["field"] | "records";
  readonly problem: string;
  readonly remedy: string;
  readonly section: string;
}

export interface OpenRefused {
  readonly refused: true;
  readonly refusals: readonly OpenRefusal[];
}

/**
 * What a caller asks for. The record bound is the ids themselves (`records: n` for `n` ids asked);
 * a caller may state `bytes`, the most the opened records may occupy together
 * (flyingrobots/parley#78), and `ms`, the read's deadline (flyingrobots/parley#71).
 */
export interface OpenRequest {
  readonly asker?: QueryRequest["asker"];
  readonly view?: string;
  readonly window?: QueryRequest["window"];
  readonly note?: string;
  /** The records to open, by `(run, seq)`, as a `parley-vous.lens` names them. */
  readonly records?: readonly { readonly run?: unknown; readonly seq?: unknown }[];
  /** Optional bounds: `bytes` on the size of what opens (whole records up to it, `over_budget` past it), `ms` on the whole drill-down. */
  readonly budget?: { readonly bytes?: number; readonly ms?: number };
}

export type OpenOutcomeKind = "opened" | "over_budget" | "sidecar_unavailable" | "run_not_found" | "seq_not_found";

/** What the loader established about the bundle an id's run resolved to. */
export interface BundleRuling {
  readonly terminated: boolean;
  readonly status: number | null;
  readonly redacted: boolean;
  readonly reuse: ReuseEligibility;
}

/** One id's outcome. */
export interface Opened {
  readonly id: RecordRef;
  readonly outcome: OpenOutcomeKind;
  /**
   * The record at that `(run, seq)`, in full, when there is one. For `sidecar_unavailable` this is
   * the `sidecar` pointer and nothing more: the contents it stands for are not claimed.
   */
  readonly record?: LoadedRecord;
  /** When the id names a `sidecar` event whose stored bytes are intact: the record it holds, in full. */
  readonly held?: LoadedRecord;
  /** The sidecar involved, when the id is one or is stored in one. */
  readonly sidecar?: SidecarResolution;
  /**
   * For `over_budget`: the size the record would have occupied, in bytes, as `recordBytes` defines
   * it. No record, and no part of one, is returned beside it.
   */
  readonly bytes?: number;
  /** The bundle's rulings, whenever the id's run resolved. */
  readonly bundle?: BundleRuling;
  /** For any outcome but `opened`: what went wrong, and what a caller can do about it. */
  readonly problem?: string;
  readonly remedy?: string;
}

export interface OpenAnswer {
  readonly refused: false;
  readonly declined: false;
  /** The drill-down's own run, never a run being read. */
  readonly run: string;
  readonly receipt: string;
  /** The recorded `parley-vous.query`, by `(run, seq)`. */
  readonly query: RecordRef;
  readonly asker: Asker;
  readonly view: View;
  readonly window: QueryWindow;
  readonly note?: string;
  /** The budget applied and recorded: `{records: n}` for `n` ids asked, with `bytes` and `ms` when the caller stated them. */
  readonly budget: { readonly records: number; readonly bytes?: number; readonly ms?: number };
  /** The ids asked, in the order asked, exactly as recorded. */
  readonly records: readonly RecordRef[];
  /** One outcome per id asked, in the same order. */
  readonly opened: readonly Opened[];
  readonly counts: {
    readonly asked: number;
    readonly opened: number;
    readonly overBudget: number;
    readonly sidecarUnavailable: number;
    readonly runNotFound: number;
    readonly seqNotFound: number;
  };
  readonly load: Load;
  readonly lines: readonly Record<string, unknown>[];
  readonly status: number;
}

/** A drill-down that ran, was recorded, and passed its deadline. It opened nothing. */
export interface OpenDeclined {
  readonly refused: false;
  readonly declined: true;
  readonly run: string;
  readonly receipt: string;
  readonly query: RecordRef;
  readonly asker: Asker;
  readonly view: View;
  readonly window: QueryWindow;
  readonly note?: string;
  readonly budget: { readonly records: number; readonly bytes?: number; readonly ms?: number };
  readonly records: readonly RecordRef[];
  readonly decline: BudgetDecline;
  readonly load: Load;
  readonly lines: readonly Record<string, unknown>[];
  readonly status: number;
}

export type OpenOutcome = OpenAnswer | OpenDeclined | OpenRefused;

/** The same options a read takes: the loader's, plus the reading program's identity and its sinks. */
export type OpenOptions = QueryOptions;


export type OpenPlan = { readonly refused: false; readonly query: AcceptedQuery; readonly records: readonly RecordRef[] } | OpenRefused;

/**
 * The refusal rules for a drill-down, as a pure function: a query's rules for the asker, the view,
 * the window and the note, and two of its own for the ids.
 */
export function planOpen(request: OpenRequest): OpenPlan {
  return planWithCore(request);
}

/**
 * UTF-8 bytes of a record's JSON as the drill-down returns it, envelope fields and all. The JSON
 * is `exactText`'s, so an integer beyond the safe range counts by its digits (flyingrobots/parley#159).
 */
export function recordBytes(r: LoadedRecord | undefined): number {
  return r === undefined ? 0 : Buffer.byteLength(exactText(r), "utf8");
}

/**
 * What an outcome occupies against a byte bound: the `record` and the `held` record it carries,
 * each by `recordBytes`. A record stored in a sidecar is sized by its contents, which the loader
 * has already restored into it; the pointer opened by its own `seq` carries both. An outcome that
 * returns no contents (`sidecar_unavailable`, the not-found pair) costs nothing.
 */
export function openedBytes(o: Opened): number {
  return o.outcome === "opened" ? recordBytes(o.record) + recordBytes(o.held) : 0;
}

/**
 * Apply a byte bound to outcomes in the order asked. Each id is judged against what remains, so a
 * small record after an over-budget one may still fit and nothing is skipped silently; the bound is
 * inclusive. An over-budget id keeps its bundle's ruling, names its size and holds no contents.
 */
export function applyBudget(outcomes: readonly Opened[], bytes: number | undefined): Opened[] {
  return applyBudgetWithCore(outcomes, bytes);
}

/** Resolve one id against the load. Pure over the load: it reads nothing further. */
export function openOne(id: RecordRef, bundles: ReadonlyMap<string, Bundle>): Opened {
  return openOneWithCore(id, bundles);
}

/**
 * Open records by identity: refuse, or record the drill-down and answer it with one outcome per id.
 *
 * A refused drill-down writes nothing. An accepted one is a run of its own, like a query: its
 * `parley-vous.query` record names the ids, a `receipt.step` states what it found, and its own records
 * are never in its answer.
 */
export async function openRecords(request: OpenRequest, opts: OpenOptions = {}): Promise<OpenOutcome> {
  const clock = opts.clock ?? MONOTONIC;
  const started = clock();
  const cwd = resolve(opts.cwd ?? process.cwd());
  const plan = planOpen({ ...request, asker: { ...request.asker, cwd: request.asker?.cwd ?? cwd } });
  if (plan.refused) return plan;
  return openWithCore(plan, cwd, started, opts);
}

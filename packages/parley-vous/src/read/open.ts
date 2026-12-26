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
import { openWithCore } from "../core/reader-open.ts";
import { restoredBy, sidecarMatch } from "../core/reader-order.ts";
import { planWithCore } from "../core/reader-plan.ts";
import { exactText } from "../write/index.ts";
import type { RecordRef } from "../core/contracts.ts";
import { BEYOND_READER_LIMIT, NUMBER_UNREPRESENTABLE, type Bundle, type Load, type LoadedRecord, type ReuseEligibility, type SidecarResolution } from "./load.ts";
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
  if (bytes === undefined) return [...outcomes];
  let used = 0;
  return outcomes.map((o) => {
    const cost = openedBytes(o);
    if (cost === 0 || used + cost <= bytes) { used += cost; return o; }
    return {
      id: o.id, outcome: "over_budget" as const, bytes: cost,
      ...(o.bundle === undefined ? {} : { bundle: o.bundle }),
      problem: `the record occupies ${cost} bytes and ${bytes - used} of the ${bytes}-byte budget remain, so it is not returned: a record is whole or absent`,
      remedy: "ask for it again alone or under a larger budget.bytes; an id past the bound is not lost, and later ids that fit were still opened",
    };
  });
}

function ruling(bundle: Bundle): BundleRuling {
  return { terminated: bundle.terminated, status: bundle.status, redacted: bundle.redacted, reuse: bundle.reuse };
}

function sidecarProblem(s: SidecarResolution): string {
  if (s.state === "number_unrepresentable") {
    return `the sidecar at ${s.path} holding seq ${s.source} holds a number this reader cannot represent exactly, so the record it stands for is not opened with the number rounded`;
  }
  return s.state === "unchecked"
    ? `the sidecar at ${s.path} was not resolved, so its contents are not established either way`
    : `the sidecar at ${s.path} holding seq ${s.source} is ${s.state.replace("_", " ")}, so the record it stands for cannot be opened`;
}

function sidecarRemedy(state: SidecarResolution["state"]): string {
  return state === "unchecked"
    ? "open it again with sidecar resolution on"
    : state === "number_unrepresentable"
    ? "read the stored bytes at the sidecar's resolved path with a parser that keeps decimal numbers exactly; they are the bytes the receipt declares"
    : "the receipt and its sidecars are one bundle (§5): restore the bundle from wherever it was copied whole";
}

function unresolvedPointer(id: RecordRef, pointer: LoadedRecord, bundleRuling: BundleRuling): Opened {
  const rec = pointer.record;
  const source = typeof rec.source === "number" && Number.isSafeInteger(rec.source) && rec.source >= 0 ? rec.source : -1;
  const path = typeof rec.path === "string" ? rec.path : "";
  const bytes = typeof rec.bytes === "number" && Number.isSafeInteger(rec.bytes) && rec.bytes >= 0 ? rec.bytes : null;
  const sha256 = typeof rec.sha256 === "string" ? rec.sha256 : null;
  const sidecar: SidecarResolution = {
    source,
    seq: pointer.seq,
    path,
    resolved: null,
    state: "unchecked",
    declared: { bytes, sha256 },
  };
  return {
    id,
    outcome: "sidecar_unavailable",
    record: pointer,
    sidecar,
    bundle: bundleRuling,
    problem: sidecarProblem(sidecar),
    remedy: sidecarRemedy(sidecar.state),
  };
}

/** Whether a loaded record is a protocol `sidecar` event (matching Rust core's `is_protocol("sidecar")`). */
function isProtocolSidecar(record: LoadedRecord): boolean {
  if (record.event !== "sidecar") return false;
  const schema = record.record._schema;
  if (schema !== null && typeof schema === "object" && "id" in schema && typeof schema.id === "string") {
    return schema.id === "parley-vous.sidecar";
  }
  return true;
}

/** Resolve one id against the load. Pure over the load: it reads nothing further. */
export function openOne(id: RecordRef, bundles: ReadonlyMap<string, Bundle>): Opened {
  const bundle = bundles.get(id.run);
  if (!bundle) {
    return {
      id, outcome: "run_not_found",
      problem: `no receipt in either location holds run ${id.run}`,
      remedy: "check the working directory the read was made against: receipts are found under the initial working directory of the run that wrote them (§5)",
    };
  }
  const bundleRuling = ruling(bundle);
  const recordAt = (seq: number) => bundle.records.find((r) => r.seq === seq);

  // The id is a `sidecar` event: the pointer's own outcome, whatever other events name its source.
  const pointer = bundle.sidecars.find((s) => s.seq === id.seq);
  if (pointer) {
    const pointerRecord = recordAt(pointer.seq);
    if (pointer.state !== "intact") {
      return {
        id, outcome: "sidecar_unavailable",
        ...(pointerRecord === undefined ? {} : { record: pointerRecord }),
        sidecar: pointer, bundle: bundleRuling,
        problem: sidecarProblem(pointer),
        remedy: sidecarRemedy(pointer.state),
      };
    }
    if (!pointerRecord) {
      return {
        id, outcome: "seq_not_found",
        sidecar: pointer, bundle: bundleRuling,
        problem: `the sidecar event at seq ${pointer.seq} is not a record of its run`,
        remedy: "load the bundle again",
      };
    }
    const { matchesRecord, disagrees } = sidecarMatch(pointer);
    if (!matchesRecord) {
      const source = pointer.source;
      const file = pointer.resolved ?? pointer.path;
      const why = disagrees
        ? "another copy of that seq disagrees with it and stands"
        : "another copy of that seq carries members it does not store";
      const remedy = disagrees
        ? `open seq ${source} for the record the reader kept and see the bundle's copies.disagree defect for that seq; the sidecar's verified bytes are at ${file}`
        : `open seq ${source} for the record the reader kept; the sidecar's verified bytes are at ${file}`;
      return {
        id, outcome: "opened", record: pointerRecord, sidecar: pointer, bundle: bundleRuling,
        problem: `the sidecar at ${pointer.path} is intact, but the run's record at seq ${source} is not the record it stores: ${why}, so that record is not returned as this sidecar's contents`,
        remedy,
      };
    }
    const held = recordAt(pointer.source);
    return { id, outcome: "opened", record: pointerRecord, ...(held === undefined ? {} : { held }), sidecar: pointer, bundle: bundleRuling };
  }

  const resolvedSeqs = new Set(bundle.sidecars.map((s) => s.seq));
  const record = recordAt(id.seq);
  // A projected `sidecar` event the loader resolved no file for (§8) is unchecked.
  if (record?.projected && isProtocolSidecar(record) && !resolvedSeqs.has(record.seq)) {
    return unresolvedPointer(id, record, bundleRuling);
  }

  // The record a sidecar restored opens with the intact sidecar that restored it and whose payload
  // it is, even when another event naming the same source did not resolve.
  if (record?.fromSidecar) {
    const restorers = restoredBy(record);
    const restorer = bundle.sidecars.find((s) =>
      s.state === "intact"
      && sidecarMatch(s).matchesRecord
      && (restorers !== undefined ? restorers.includes(s.seq) : s.source === id.seq)
    );
    return { id, outcome: "opened", record, ...(restorer === undefined ? {} : { sidecar: restorer }), bundle: bundleRuling };
  }

  // No sidecar restored it: one that was to hold it and is not intact is the outcome, and the
  // pointer is its stand-in (§5), so it is what is returned; the contents are not claimed.
  const broken = bundle.sidecars.find((s) => s.source === id.seq && s.state !== "intact");
  if (broken) {
    const standIn = recordAt(broken.seq);
    return {
      id, outcome: "sidecar_unavailable",
      ...(standIn === undefined ? {} : { record: standIn }),
      sidecar: broken, bundle: bundleRuling,
      problem: sidecarProblem(broken),
      remedy: sidecarRemedy(broken.state),
    };
  }

  if (!record) {
    const projectedPointer = bundle.records.find((r) =>
      r.projected && isProtocolSidecar(r) && !resolvedSeqs.has(r.seq) && r.record.source === id.seq
    );
    if (projectedPointer) return unresolvedPointer(id, projectedPointer, bundleRuling);
    // A line at this seq that the loader held back is not a missing record, and the answer says which it is.
    const held = bundle.defects.find((d) => (d.code === NUMBER_UNREPRESENTABLE || d.code === BEYOND_READER_LIMIT) && d.seq === id.seq);
    if (held !== undefined) {
      if (held.code === NUMBER_UNREPRESENTABLE) {
        return {
          id, outcome: "seq_not_found", bundle: bundleRuling,
          problem: `run ${id.run} has a line at seq ${id.seq} that holds a number this reader cannot represent exactly, so it is not a record and is not opened with the number rounded`,
          remedy: `read the line verbatim: it is line ${held.line} of ${held.file}, and the load keeps its bytes in the bundle's defects under ${NUMBER_UNREPRESENTABLE}`,
        };
      }
      return {
        id, outcome: "seq_not_found", bundle: bundleRuling,
        problem: `run ${id.run} has a line at seq ${id.seq} that this reader cannot read (line ${held.line} of ${held.file}), so it is not a record and is not opened`,
        remedy: `read the line verbatim: the load keeps its bytes in the defect that holds it back, under ${BEYOND_READER_LIMIT}`,
      };
    }
    return {
      id, outcome: "seq_not_found", bundle: bundleRuling,
      problem: `run ${id.run} holds no record at seq ${id.seq}`,
      remedy: "name a seq the run's receipt holds; a quarantined line has no seq and cannot be opened (§1.4)",
    };
  }
  return { id, outcome: "opened", record, bundle: bundleRuling };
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

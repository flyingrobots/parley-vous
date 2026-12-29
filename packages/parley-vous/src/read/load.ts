// The loader: every run in a working directory's two receipt locations, as validated records.
//
// The rules it is held to are the ones the specification binds a *reader* to, and they exist
// because the cases §6 names as unconstrainable will happen:
//
//   §1.4  buffer to the newline; quarantine a complete line that is not a JSON object, keep it,
//         report it, and never treat it as evidence of anything but its own existence.
//   §5.4  ignore a final line that is not newline-terminated, including an otherwise parseable
//         `end`; a newline-terminated `end` establishes that the run reported termination.
//   §1.3  `(run, seq)` identifies an event. Copies are one event; a copy may carry a field another
//         omits; copies must agree on every field they share.
//   §4.5  full validation is against the schema for the exact advertised `(id, version)` pair.
//   §4.6  a line whose id this reader ships no schema for is passed through, not validated.
//   §5    a sidecar stands in a record's place; its path is relative to the receipt's directory and
//         must not leave it; `bytes` and `sha256` describe the stored bytes; a sidecar found missing
//         or mismatched makes the bundle unavailable for reuse.
//   §1.1  a line is JSON, and a JSON number is a decimal of any size. A number is loaded with the
//         value its text states (the writer's `parseExact`, flyingrobots/parley#159): a `bigint` where it is an
//         integer outside the safe-integer range, a number otherwise, and where the reader cannot
//         hold it at all the line is held back whole rather than returned rounded.
//   §8    a copy of a run on the shared history stream may be a projection of the receipt copy, and
//         a reader that finds the same record in more than one copy prefers the least-projected one,
//         because the receipt copy is the record and a projection is a view of it.
//
// What this module does not do: query, rank, or recompute `inv`. It hands back what the receipts
// say, with each claim labelled by how well it is established (§1.2a).
import { resolve } from "node:path";
import { standaloneLoad } from "../core/reader-standalone.ts";
import type { ReadAuthority } from "../bridge.generated.ts";
import type { LocateOptions, ReceiptLocation, Validation, Validator, Where } from "../core/contracts.ts";
export type { ReadAuthority };

// ---- what a load reports ------------------------------------------------------------------

export type DefectCode =
  | "line.quarantined" | "line.blank" | "line.no_envelope" | "line.unterminated"
  | "line.number_unrepresentable"
  | "line.beyond_reader_limit"
  | "record.invalid" | "record.unknown_pair" | "record.number_undecided"
  | "copies.disagree" | "copies.projected_disagree"
  | "sidecar.missing" | "sidecar.unreadable" | "sidecar.digest_mismatch"
  | "sidecar.bytes_mismatch" | "sidecar.escapes_bundle" | "sidecar.unparseable" | "sidecar.wrong_record"
  | "sidecar.number_unrepresentable"
  | "receipt.unreadable" | "history.unreadable";

/**
 * The line a JSON object was on, held back whole because it holds a number this reader cannot
 * represent exactly, or a `seq` beyond what it holds a `seq` in (flyingrobots/parley#159). It is
 * a quarantine in that the bytes are kept and the line is not a record. Unlike the others it is
 * evidence of one thing more: its run has a record the reader could not return, so a read never
 * folds that run into another or another into it (`heldBackRuns`).
 */
export const NUMBER_UNREPRESENTABLE = "line.number_unrepresentable" as const;

/**
 * The line a JSON object was on, held back whole because it is beyond a limit of this reader's own
 * (how deeply it nests: `MAX_DEPTH`, documented in docs/topics/parley-read). It is not invalid,
 * only unreadable by this reader, and it is held back as `NUMBER_UNREPRESENTABLE` is: kept
 * verbatim, never a record, and its run is never folded into another (spec 1.5).
 */
export const BEYOND_READER_LIMIT = "line.beyond_reader_limit" as const;

/** The codes of a line held back: the run it names has a record this reader could not return. */
export const isHeldBack = (code: DefectCode): boolean => code === NUMBER_UNREPRESENTABLE || code === BEYOND_READER_LIMIT;

/** The quarantine codes: a kept line that is not a record (§1.4, §5.4). */
export const QUARANTINE_CODES: ReadonlySet<DefectCode> = new Set<DefectCode>([
  "line.quarantined", "line.blank", "line.no_envelope", "line.unterminated", NUMBER_UNREPRESENTABLE, BEYOND_READER_LIMIT,
]);

export interface Defect {
  readonly code: DefectCode;
  /** The section of the specification the defect is measured against. */
  readonly section: string;
  readonly file: string;
  /** 1-based line in that file; `0` when the defect is the bundle's rather than a line's. */
  readonly line: number;
  readonly problem: string;
  /** The run the defect is attributed to, when it can be (§1.4), else null. */
  readonly run: string | null;
  /** The quarantined bytes, kept verbatim, for a quarantine code. */
  readonly raw?: string;
  /** The `seq` of the record a sidecar holds, for a sidecar code. */
  readonly source?: number;
  /** The `seq` a held-back line carries, for `line.number_unrepresentable`, when the line states a usable one. */
  readonly seq?: number;
}

export type SidecarState =
  | "intact" | "missing" | "unreadable" | "digest_mismatch" | "bytes_mismatch"
  | "escapes_bundle" | "unparseable"
  /** The stored record is not the one the event expects: another run, another `seq`, or a sidecar event. */
  | "wrong_record"
  /** The stored bytes are the declared ones and hold a number this reader cannot represent exactly, so no record is restored. */
  | "number_unrepresentable"
  /** Resolution was switched off, so nothing about the stored bytes was established either way. */
  | "unchecked";

export interface SidecarResolution {
  /** The `seq` of the record the sidecar holds. */
  readonly source: number;
  /** The `seq` of the `sidecar` event itself, which is a record in its own right (§5). */
  readonly seq: number;
  /** The path as declared: relative to the receipt's directory. */
  readonly path: string;
  /** The absolute path it resolved to, or null when it would leave the bundle and was never read. */
  readonly resolved: string | null;
  readonly state: SidecarState;
  readonly declared: { readonly bytes: number | null; readonly sha256: string | null };
  /** What the stored bytes actually are, when they could be read. */
  readonly actual?: { readonly bytes: number; readonly sha256: string };
}

/**
 * A copy of this run that says it is a **projection** of the receipt copy (§8): the source it came
 * from opened that run with a `parley-vous.history.transform` line naming the transform that wrote it.
 * One note per source, whether or not any body differed — that a copy you read is a view of the
 * record is worth knowing either way.
 */
export interface Projection {
  /** The file whose copy of this run is a projection. */
  readonly file: string;
  readonly where: Where;
  /** What the transform is called, as its `parley-vous.history.transform` line states it. */
  readonly name: string;
  /** SHA-256 of the transform's source text, as that line states it. */
  readonly sha256: string;
  /** The `seq` the transform line itself took; it reaches no other sink, so no other copy has it (§8). */
  readonly seq: number;
  /** The `seq` values where this copy's body differed from the record and the record was returned instead. */
  readonly superseded: readonly number[];
  /**
   * The `seq` values a copy of this run read elsewhere carries and this copy does not: lines this
   * transform withheld, rather than a gap of unknown cause. A `seq` the copy accounted for with a
   * `sidecar` event is carried, not withheld (§5).
   */
  readonly withheld: readonly number[];
  /** True when no unprojected copy of this run was read, so the records returned are this projection's. */
  readonly sole: boolean;
}

export interface LoadedRecord {
  readonly run: string;
  readonly seq: number;
  readonly event: string | null;
  /** The record's `t` when it is a non-negative integer in the safe range; a `t` beyond it stays exact in `record` and is null here. */
  readonly t: number | null;
  /** The file the first copy of this event was read from. */
  readonly file: string;
  /** 1-based line of that copy; for a record restored from a sidecar, the line of its `sidecar` event. */
  readonly line: number;
  /** How many lines carried this `(run, seq)`. More than one is a copy, not a second event (§1.3). */
  readonly copies: number;
  /** True when the record was stored beside the receipt and restored from there (§5). */
  readonly fromSidecar: boolean;
  /**
   * True when every copy of this event came from a source carrying a `parley-vous.history.transform`
   * line for this run, so the body is a projection's and no whole copy was read (§8).
   */
  readonly projected: boolean;
  /** The transforms whose copies this body came from, named; empty when the body is an unprojected copy's. */
  readonly projectedBy: readonly string[];
  /**
   * The record, with each number as its text states it: a `bigint` for an integer-valued number
   * outside -9007199254740991..9007199254740991, a JavaScript number otherwise (`ExactValue`,
   * flyingrobots/parley#159). `JSON.stringify` throws on a `bigint`;
   * `exactText` serialises the record with the integer's digits.
   */
  readonly record: Record<string, unknown>;
  readonly validation: Validation;
  /**
   * Present, and true, on every record of a run the loader held a line back from
   * (`line.number_unrepresentable`): the run has a record this reader could not return, so
   * nothing establishes that it is the same as another run. The fold reads this and folds no
   * such run, whatever arguments it is called with. It is the loader's mark: it is on no line a
   * read writes, and a `LoadedRecord` built by hand has none.
   */
  readonly runHeldBack?: true;
}

export interface BundleSource {
  readonly where: Where;
  readonly receipt: string;
}

export interface ReuseEligibility {
  /**
   * True when something about this bundle rules reuse out. False means only that nothing in the
   * bundle rules it out: eligibility under §2.3 and §5.3 for the invocation at hand is the
   * caller's to decide, and this reader does not know it.
   */
  readonly unavailable: boolean;
  readonly reasons: readonly string[];
}

export interface Bundle {
  readonly run: string;
  /** Every receipt file this run's records were read from, in the order the locations were read. */
  readonly sources: readonly BundleSource[];
  /** One record per `(run, seq)`, ascending by `seq`. */
  readonly records: readonly LoadedRecord[];
  readonly sidecars: readonly SidecarResolution[];
  /** The copies of this run that said they were projections, one note per source (§8). */
  readonly projections: readonly Projection[];
  /** The kept lines that are not records, attributed to this run (§1.4). */
  readonly quarantined: readonly Defect[];
  /** Everything wrong that was found, quarantines included. */
  readonly defects: readonly Defect[];
  /** How many extra copies of an event were seen and folded into one record. */
  readonly duplicates: number;
  /** A newline-terminated `end` was read: the run reported termination (§5.4). */
  readonly terminated: boolean;
  /** `end.status`, when there is one in the safe range. A status beyond it is null here, exact in the `end` record, and counts as non-zero. */
  readonly status: number | null;
  /** The receipt is partial: the head carries `redacted`, a `redaction` event was emitted, or `end.redacted` is true (§3.3, §5.3). */
  readonly redacted: boolean;
  readonly reuse: ReuseEligibility;
}

export interface FileSummary {
  readonly file: string;
  readonly where: Where;
  /** The run the file name names, which is how a quarantined line is attributed (§5: `<run>.jsonl`). */
  readonly run: string | null;
  /** Complete lines; the unterminated tail is not one (§5.4). */
  readonly lines: number;
  readonly runs: readonly string[];
  readonly quarantined: readonly Defect[];
}

export interface FileRead extends FileSummary {
  readonly bundles: readonly Bundle[];
}

export interface Load {
  readonly locations: readonly ReceiptLocation[];
  readonly files: readonly FileSummary[];
  /** Every run found, ascending by run id. */
  readonly bundles: readonly Bundle[];
  /** Every kept line that is not a record, across every file. */
  readonly quarantined: readonly Defect[];
  /** Defects that belong to no bundle, such as a receipt file that could not be read at all. */
  readonly defects: readonly Defect[];
  readonly counts: {
    readonly bundles: number;
    readonly records: number;
    readonly validated: number;
    readonly invalid: number;
    readonly partial: number;
    readonly unvalidated: number;
    readonly quarantined: number;
    readonly duplicates: number;
  };
}

export interface ReadOptions {
  readonly where?: Where;
  /** Resolve and check sidecars; on by default. Off reports the `sidecar` events and restores no record. */
  readonly sidecars?: boolean;
  readonly validate?: Validator;
  /**
   * Explicit authority selection, host context, and source selection for this read
   * (RFC 0001 C4, U2, V1, W1). When omitted, no authority is claimed and the core refuses
   * with `authority.policy_required` before touching the filesystem: `queryReceipts` and
   * `openRecords` return `{ refused: true, refusals }`, while standalone loaders
   * (`loadReceipts`, `readReceiptFile`, `readHistorySegment`) throw an `Error` carrying
   * `outcome` and structured `refusals` (with `problem` and `remedy` in the message).
   */
  readonly authority?: ReadAuthority;
}

export interface LoadOptions extends LocateOptions, ReadOptions {
  /**
   * Segments of the shared history stream to read beside the receipts (§8). The stream is opt-in
   * and this reader never goes looking for it: a caller that has one names it, and a segment it
   * names but cannot open is a `history.unreadable` defect rather than a throw.
   */
  readonly history?: readonly string[];
}

/** Read a receipt file and merge all runs it contains without recording a reader run. */
export function readReceiptFile(file: string, opts: ReadOptions = {}): FileRead {
  const load = standaloneLoad(opts, resolve(file), opts.where ?? "other");
  return { ...load.files[0]!, bundles: load.bundles };
}

/** Read a shared history segment under the history source label. */
export function readHistorySegment(file: string, opts: ReadOptions = {}): FileRead {
  return readReceiptFile(file, { ...opts, where: "history" });
}

/** Discover receipt files and merge their records with any explicitly supplied history. */
export function loadReceipts(opts: LoadOptions = {}): Load {
  return standaloneLoad(opts);
}

/**
 * The runs with a line held back as `line.number_unrepresentable`: runs a record of which the
 * reader could not return, so nothing establishes that one of them is the same as another. A read
 * hands these to the fold (`digestFor`, `foldRuns`), which then folds none of them.
 */
export function heldBackRuns(load: Pick<Load, "quarantined">): ReadonlySet<string> {
  const runs = new Set<string>();
  for (const q of load.quarantined) if (isHeldBack(q.code) && q.run !== null) runs.add(q.run);
  return runs;
}

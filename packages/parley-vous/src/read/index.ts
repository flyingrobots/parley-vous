/** The protocol's message types, generated from the SDL (`spec/parley-vous.graphql`); never written by hand. */
export type * as Messages from "../messages.generated.ts";
export { MAX_EXACT_DIGITS, exactJson, exactText, type ExactValue } from "../write/index.ts";
export { BEYOND_READER_LIMIT, NUMBER_UNREPRESENTABLE, QUARANTINE_CODES, heldBackRuns, loadReceipts, readHistorySegment, readReceiptFile, type Bundle, type BundleSource, type Defect, type DefectCode, type FileRead, type FileSummary, type Load, type LoadOptions, type LoadedRecord, type Projection, type ReadOptions, type ReuseEligibility, type SidecarResolution, type SidecarState } from "./load.ts";
export { DEFAULT_BUDGET, Deadline, MONOTONIC, NO_RETENTION, OVER_BUDGET, QUERY_SCHEMA, UNREPRESENTABLE_WARNING, VIEWS, declineOnRun, planQuery, queryReceipts, queryRecord, type AcceptedQuery, type Asker, type Budget, type BudgetDecline, type BudgetPhase, type QueryAnswer, type QueryDeclined, type QueryOptions, type QueryOutcome, type QueryPlan, type QueryRefusal, type QueryRefusalCode, type QueryRefused, type QueryRequest, type QueryWindow, type View } from "./query.ts";
export { CHANGE_VIEWS, OUTCOMES, TIERS, impliesChange, onFailureSurface, onViewSurface, rankRecords, runOutcomes, type Outcome, type RankQuery, type Ranked, type Ranking, type Tier } from "./rank.ts";
export { foldRuns, type Folding, type RunFold } from "./fold.ts";
export { SCHEMAS, SCHEMA_SOURCE } from "../schemas.ts";
export type { Digest, LocateOptions, OpenAnswer, OpenDeclined, OpenOptions, OpenPlan, OpenRequest, Opened, ReceiptLocation, RecordRef, SchemaRef, Validation, Validator, Where } from "../core/contracts.ts";

/** Build a `{ id, version }` schema reference pair. */
export function schemaRef(id: string, version: string): { id: string; version: string } {
  return { id, version };
}

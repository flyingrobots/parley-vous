// Pure TypeScript type contracts shared between the core bridge wrappers and public entry points.
// No runtime protocol logic lives here.
import type {
  DroppedField,
  InputDescriptor,
  Lens,
  LensLoss,
  RecordId,
  RecordRef as LensRecordRef,
  RunSection as GeneratedRunSection,
  SchemaRef,
} from "../messages.generated.ts";
import type { RunFold } from "../read/fold.ts";
import type { Asker, Budget, QueryWindow } from "../read/query.ts";
import type { LoadedRecord, Load, Defect } from "../read/load.ts";
import type { Outcome } from "../read/rank.ts";
import type { Validation, Validator } from "../read/validate.ts";
import type { OpenAnswer, OpenDeclined, Opened, OpenOptions, OpenOutcome, OpenPlan, OpenRefusal, OpenRefused, OpenRequest } from "../read/open.ts";

export type { InputDescriptor, SchemaRef };

export interface InputDecl {
  path: string;
  role?: string;
  digestAtEnd?: boolean;
  exclude?: readonly string[];
}

export interface Bookkeeping {
  readonly op: "create" | "append" | "delete";
  readonly scope: string;
}

import type { HistoryRefusal } from "../write/refusal.ts";

export type HistoryTransform = (
  record: Record<string, unknown>,
) => Record<string, unknown> | HistoryRefusal | undefined | null | void;

export interface HistoryProjection {
  readonly name: string;
  readonly sha256: string;
  readonly fn: HistoryTransform;
  readonly schemas: ReadonlyMap<string, Record<string, unknown>>;
}

export interface HistorySink {
  readonly dir: string;
  readonly path: string;
  append(line: string): void;
  close(): void;
}

export interface HistoryConfig {
  readonly sink?: HistorySink | null;
  readonly transform?: HistoryTransform;
  readonly name?: string;
}

export type Where = "repo" | "state" | "history" | "other";

export interface ReceiptLocation {
  readonly where: "repo" | "state";
  readonly dir: string;
  readonly present: boolean;
}

export interface LocateOptions {
  readonly cwd?: string;
  readonly env?: Record<string, string | undefined>;
  readonly home?: string;
}

export type { Validation, Validator, OpenAnswer, OpenDeclined, Opened, OpenOptions, OpenOutcome, OpenPlan, OpenRefusal, OpenRefused, OpenRequest };

export type LossBound = LensLoss["bound"];

export type RecordRef = Readonly<RecordId>;

export type LensEntry = Readonly<LensRecordRef>;

export const UNDETERMINED_REASONS = ["no_end_in_window", "end_status_unusable"] as const;
export type UndeterminedReason = (typeof UNDETERMINED_REASONS)[number];

export const DROPPABLE = ["resolved", "argv", "inv", "v", "tool"] as const satisfies readonly Droppable[];
export type Droppable = DroppedField;

export interface RunSection extends Readonly<Omit<GeneratedRunSection, "argv" | "resolved" | "folded" | "dropped">> {
  readonly argv?: readonly string[];
  readonly resolved?: Readonly<Record<string, unknown>>;
  readonly folded?: RunFold;
  readonly dropped?: readonly Droppable[];
}

export interface Loss extends Readonly<LensLoss> {
  readonly folded: number;
}

export interface Digest extends Readonly<Omit<Lens, "t" | "seq" | "run" | "producer" | "_schema" | "session" | "query" | "asker" | "budget" | "window" | "loss" | "runs" | "records">> {
  readonly query: RecordRef;
  readonly asker: Asker;
  readonly budget: Budget;
  readonly window: QueryWindow;
  readonly fold?: boolean;
  readonly loss: Loss;
  readonly runs: readonly RunSection[];
  readonly records: readonly LensEntry[];
}



export type { LoadedRecord, Load, Defect, Outcome };

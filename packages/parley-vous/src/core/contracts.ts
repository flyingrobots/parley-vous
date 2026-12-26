// Pure TypeScript type contracts shared between the core bridge wrappers and public entry points.
// No runtime protocol logic lives here.
import type { InputDescriptor, SchemaRef } from "../messages.generated.ts";
import type { LoadedRecord, Load, Defect } from "../read/load.ts";
import type { Outcome } from "../read/rank.ts";
import type { Validation, Validator } from "../read/validate.ts";
import type { OpenAnswer, OpenDeclined, Opened, OpenOptions, OpenPlan, OpenRequest } from "../read/open.ts";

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

export type { Validation, Validator, OpenAnswer, OpenDeclined, Opened, OpenOptions, OpenPlan, OpenRequest };

export interface RecordRef {
  readonly run: string;
  readonly seq: number;
  readonly path?: string;
  readonly line?: number;
}

export interface Digest {
  readonly records: readonly unknown[];
  readonly count: number;
  readonly loss?: unknown;
  readonly [key: string]: unknown;
}



export type { LoadedRecord, Load, Defect, Outcome };

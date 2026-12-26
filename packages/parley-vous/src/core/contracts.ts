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

export interface HistoryTransform {
  readonly name: string;
  readonly digest?: string;
  transform(record: Record<string, unknown>, context: { readonly run: string; readonly seq: number }): Record<string, unknown> | null;
}

export interface HistoryProjection {
  readonly name: string;
  readonly digest: string;
  readonly apply: (line: string) => string | null;
}

export interface HistorySink {
  readonly path: string;
  readonly dir?: string;
  readonly segment?: string;
  write(line: string): void;
  close?(): void;
}

export interface HistoryConfig {
  readonly dir?: string;
  readonly sink?: HistorySink | null;
  readonly days?: number;
  readonly transform?: HistoryTransform;
}

export type Where = "repo" | "state";

export interface ReceiptLocation {
  readonly where: Where;
  readonly dir: string;
}

export interface LocateOptions {
  readonly cwd?: string;
  readonly env?: Record<string, string | undefined>;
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

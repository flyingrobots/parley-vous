// Pure TypeScript type contracts shared between the core bridge wrappers and public entry points.
// No runtime protocol logic lives here.
import type { InputDescriptor, SchemaRef } from "../messages.generated.ts";
import type { LoadedRecord, Load, Defect } from "../read/load.ts";
import type { Outcome } from "../read/rank.ts";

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

export interface Validation {
  readonly ok: boolean;
  readonly violations: readonly { readonly path: string; readonly message: string }[];
  readonly unchecked?: boolean;
  readonly reason?: string;
}

export interface Validator {
  check(record: Record<string, unknown>): Validation;
  has?(id: string, version: string): boolean;
}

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

export interface OpenRequest {
  readonly run?: string;
  readonly seq?: number;
  readonly refs?: readonly RecordRef[];
  readonly bytes?: number;
  readonly budget?: number;
  readonly [key: string]: unknown;
}

export interface OpenOptions extends LocateOptions {
  readonly history?: readonly string[];
  readonly validator?: Validator;
  readonly deadlineMs?: number;
  readonly [key: string]: unknown;
}

export interface OpenPlan {
  readonly [key: string]: unknown;
}

export interface Opened {
  readonly record: LoadedRecord;
  readonly bytes: number;
  readonly [key: string]: unknown;
}

export interface OpenAnswer {
  readonly kind: "opened";
  readonly records: readonly Opened[];
  readonly [key: string]: unknown;
}

export interface OpenDeclined {
  readonly kind: "declined";
  readonly code: string;
  readonly message: string;
  readonly [key: string]: unknown;
}

export type { LoadedRecord, Load, Defect, Outcome };

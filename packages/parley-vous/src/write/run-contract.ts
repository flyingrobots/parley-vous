import { plain } from "./exact.ts";
import type { SchemaRef as GeneratedSchemaRef } from "../messages.generated.ts";

export const SCHEMA_IDS = {
  bootstrap: { id: "parley-vous.run.bootstrap", version: "1.0.0" },
  head: { id: "parley-vous.receipt.head", version: "1.0.0" },
  step: { id: "parley-vous.receipt.step", version: "1.0.0" },
  inputs: { id: "parley-vous.receipt.inputs", version: "1.0.0" },
  error: { id: "parley-vous.error", version: "1.0.0" },
  warning: { id: "parley-vous.warning", version: "1.0.0" },
  end: { id: "parley-vous.end", version: "1.0.0" },
  startupFailed: { id: "parley-vous.startup.failed", version: "1.0.0" },
  sidecar: { id: "parley-vous.sidecar", version: "1.0.0" },
  redaction: { id: "parley-vous.redaction", version: "1.0.0" },
  command: { id: "parley-vous.command", version: "1.0.0" },
  schema: { id: "parley-vous.schema", version: "1.0.0" },
  page: { id: "parley-vous.page", version: "1.0.0" },
  historyTransform: { id: "parley-vous.history.transform", version: "1.0.0" },
} as const;

/** A message type's `(id, version)` pair, as `_schema` carries it (spec §4.5). */
export type SchemaRef = Readonly<GeneratedSchemaRef>;
export type Record_ = Record<string, unknown>;

export interface Diagnostic {
  code: string; problem: string; remedy?: string; remedy_target?: string;
  /** A `bigint` is written as exact digits, for a measurement or a limit beyond the safe-integer range. */
  measured?: number | bigint; limit?: number | bigint; retryable?: boolean; detail?: unknown;
}

export const CODE = /^[a-z0-9_]+(\.[a-z0-9_]+)+$/;

export function checkPageCursor(cursor: string | null, hasMore: boolean): void {
  if (hasMore && !cursor) throw new TypeError("a page with has_more needs a cursor (spec §7.2)");
}

export function checkRequestedStatus(status?: number): void {
  // The envelope's own numbers are numbers. A status is at most 255, so a `bigint` here is a
  // mistake to refuse, not a value to convert.
  if (typeof status === "bigint") throw new TypeError("end status is an integer 0-255 other than 3 (spec §3.4), given as a number, not a bigint");
  if (status !== undefined && (!Number.isInteger(status) || status < 0 || status > 255 || status === 3)) throw new TypeError("end status is an integer 0-255 other than 3 (spec §3.4)");
}

export function diagnosticMembers(given: Diagnostic): Record_ {
  // Read once, here: the code that is checked is the code that is written.
  const d = plain(given) as Diagnostic;
  if (d === null || typeof d !== "object" || Array.isArray(d)) throw new TypeError("a diagnostic must be an object once written as JSON");
  if (typeof d.code !== "string" || !CODE.test(d.code)) throw new TypeError(`code ${JSON.stringify(d.code)} is not two or more dot-separated lowercase segments (spec §6)`);
  if (!d.problem) throw new TypeError("problem is never empty (spec §6)");
  const out: Record_ = { code: d.code, problem: d.problem };
  for (const k of ["remedy", "remedy_target", "measured", "limit", "retryable", "detail"] as const) if (d[k] !== undefined) out[k] = d[k];
  return out;
}

export class ParleyClosed extends Error {
  constructor() { super("the run has ended; nothing may follow end (spec §3.3)"); this.name = "ParleyClosed"; }
}

/** The code of the error a writer reports in place of a record redaction made invalid (spec §5.3, flyingrobots/parley#131). */
export const REDACTION_CONFLICT_CODE = "redaction.schema_conflict";

/**
 * Thrown by an emission whose record redaction made invalid under its declared schema (spec
 * §5.3, flyingrobots/parley#131). By the time it is thrown the writer has already reported the
 * structured error, written nothing of the record and taken no `seq` for it, and the run will
 * end with status 4. It is thrown, like every other refusal to emit, because the call has no
 * record to return a `seq` for and the handler should not carry on as though its answer had been
 * delivered; `main` does not report it a second time. A handler may catch it and continue: the
 * status stays 4.
 *
 * The message names the fields by JSON Pointer and the schema pair. It never carries a value, a
 * validator's message or any part of the schema, and its message and `pointers` are scrubbed
 * exactly as the published error line's `problem` and `detail.at` are, so it is safe to log: a
 * pointer can name a property the scrub renamed, and that name can be the secret.
 */
export class ParleyRedactionConflict extends Error {
  /** The schema the record was declared under. */
  readonly schema: SchemaRef;
  /** The JSON Pointer of each field that no longer validates, as scrubbed. */
  readonly pointers: readonly string[];
  constructor(schema: SchemaRef, pointers: readonly string[], message: string) {
    super(message);
    this.name = "ParleyRedactionConflict";
    this.schema = { id: schema.id, version: schema.version };
    this.pointers = [...pointers];
  }
}

/** The code of the error a writer reports in place of a record redaction changed whose schema document it holds and cannot evaluate (spec §5.3, flyingrobots/parley#144). */
export const REDACTION_UNCHECKED_CODE = "redaction.schema_unchecked";

/**
 * Thrown by an emission whose record redaction changed, under a schema document the writer holds
 * and cannot evaluate: one that uses a construct outside the bounded checker (check.ts). The
 * writer cannot show the redacted record is valid under its declared schema, so it withholds it
 * exactly as it withholds a conflict (spec §5.3, flyingrobots/parley#144): the structured error
 * `redaction.schema_unchecked` is already reported, nothing of the record was written, no `seq`
 * was taken and the run will end with status 4.
 *
 * It is a `ParleyRedactionConflict`, so a handler or a `main` that already treats the conflict
 * needs no second branch; `pointers` is empty, because no field was shown to be invalid.
 * `redacted` is the JSON Pointer of each value the scrub replaced. `construct` names the first
 * thing in the schema the checker does not implement, as `schemaSubsetGap` reports it; it is in
 * this exception and its message only, never on the error line, which carries no part of the
 * schema. It is left out (`null`, and absent from the message) if it would carry a declared
 * secret value. The message never carries a value.
 */
export class ParleyRedactionUnchecked extends ParleyRedactionConflict {
  /** The JSON Pointer of each value the scrub replaced. */
  readonly redacted: readonly string[];
  /** The first construct in the schema the writer's checker does not implement, or `null` when naming it would disclose a declared secret. */
  readonly construct: string | null;
  constructor(schema: SchemaRef, redacted: readonly string[], construct: string | null, message: string) {
    super(schema, [], message);
    this.name = "ParleyRedactionUnchecked";
    this.redacted = [...redacted];
    this.construct = construct;
  }
}

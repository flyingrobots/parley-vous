// JavaScript tool calls on a handle issued by the core's start operation.
import type { AbortOutcome, CloseOutcome, EmitOutcome, EmitRequest, EndOutcome, Outcome, Route } from "../bridge.generated.ts";
import { exactText, parseExact, plain, unwritableClause, unwritablePlain } from "../write/exact.ts";
import {
  ParleyClosed, ParleyRedactionConflict, ParleyRedactionUnchecked,
  REDACTION_CONFLICT_CODE, REDACTION_UNCHECKED_CODE, SCHEMA_IDS,
  type Diagnostic, type Record_, type SchemaRef,
} from "../write/run-contract.ts";
import type { Bridge } from "./bridge.ts";

const utf8 = new TextEncoder();
const reader = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

function response<T extends { outcome: Outcome }>(bytes: Uint8Array): T {
  const parsed = parseExact(reader.decode(bytes));
  if (!parsed.ok) throw new TypeError("unrepresentable number in the core response");
  // The generated payload type belongs to this operation of the identity-checked core.
  return parsed.value as T;
}

function refusal(outcome: Outcome): TypeError {
  return Object.assign(new TypeError([outcome.code, ...(outcome.pointers ?? [])].join(" ")), { outcome });
}

function requireObject(value: unknown): Record_ {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new TypeError("expected a record");
  return value as Record_;
}

export class OpenedRun {
  private readonly bridge: Bridge;
  private readonly handle: number;
  private released = false;
  private finalStatus: number | null = null;

  constructor(bridge: Bridge, handle: number) {
    this.bridge = bridge;
    this.handle = handle;
  }

  get ended(): boolean { return this.finalStatus !== null; }
  get status(): number | null { return this.finalStatus; }

  private requireOpen(): void {
    if (this.ended || this.released) throw new ParleyClosed();
  }

  private emit(route: Route, schema: SchemaRef, record: Record_, receiptExtra?: Record_): number {
    if (Object.hasOwn(record, "_schema")) throw new TypeError("a record must not supply its own _schema");
    const extra = receiptExtra === undefined ? undefined : requireObject(plain(receiptExtra));
    const invalid = unwritablePlain(record, false) ?? unwritablePlain(extra, false);
    if (invalid) throw new TypeError(unwritableClause(invalid));
    const pair = { id: schema.id, version: schema.version };
    const request: EmitRequest = {
      route,
      record: { ...record, _schema: pair },
      ...(extra === undefined ? {} : { receiptExtra: extra }),
    };
    const { outcome, line } = response<EmitOutcome>(this.bridge.emit(this.handle, utf8.encode(exactText(request))));
    if (outcome.code === REDACTION_CONFLICT_CODE) {
      const pointers = (outcome.pointers ?? []).map((p) => p.replace(/^\/(?:record|receiptExtra)(?=\/|$)/, ""));
      throw new ParleyRedactionConflict(pair, pointers, [outcome.code, ...pointers].join(" "));
    }
    if (outcome.code === REDACTION_UNCHECKED_CODE) {
      throw new ParleyRedactionUnchecked(pair, [], null, outcome.code);
    }
    if (outcome.code !== "write.written" && outcome.code !== "write.unconfirmed") throw refusal(outcome);
    if (typeof line?.seq !== "number" || !Number.isSafeInteger(line.seq)) throw new TypeError("core emit returned no sequence");
    return line.seq;
  }

  result(record: Record_, schema: SchemaRef, receiptExtra?: Record_): number {
    this.requireOpen();
    return this.emit("stdout", schema, requireObject(plain(record)), receiptExtra);
  }

  page(cursor: string | null, hasMore: boolean, record: Record_ = {}, receiptExtra?: Record_): number {
    this.requireOpen();
    const body = requireObject(plain({ event: "page", ...record, ...(cursor ? { cursor } : {}), has_more: hasMore }));
    if (body.event !== "page") throw new TypeError("a page must carry event page");
    return this.emit("stdout", SCHEMA_IDS.page, body, receiptExtra);
  }

  step(decision: string, because: string, detail?: unknown): number {
    this.requireOpen();
    return this.emit("receipt", SCHEMA_IDS.step, requireObject(plain({ event: "receipt.step", decision, because, detail })));
  }

  private diagnostic(event: "warning" | "error", diagnostic: Diagnostic, receiptExtra?: Record_): number {
    const given = requireObject(plain(diagnostic));
    const record: Record_ = { event };
    for (const key of ["code", "problem", "remedy", "remedy_target", "measured", "limit", "retryable", "detail"]) {
      if (Object.hasOwn(given, key)) record[key] = given[key];
    }
    return this.emit("stderr", SCHEMA_IDS[event], record, receiptExtra);
  }

  warning(diagnostic: Diagnostic): number {
    this.requireOpen();
    return this.diagnostic("warning", diagnostic);
  }

  error(diagnostic: Diagnostic, receiptExtra?: Record_): number {
    this.requireOpen();
    return this.diagnostic("error", diagnostic, receiptExtra);
  }

  end(status?: number): number {
    if (this.finalStatus !== null) return this.finalStatus;
    this.requireOpen();
    let result = response<EndOutcome>(this.bridge.end(this.handle, status === undefined ? 0 : status));
    if (status === undefined && result.outcome.code === "write.status_contradicts_error") {
      result = response<EndOutcome>(this.bridge.end(this.handle, 2));
    }
    if (result.outcome.code !== "run.ended") throw refusal(result.outcome);
    if (typeof result.status !== "number") throw new TypeError("core end returned no status");
    this.finalStatus = result.status;
    return result.status;
  }

  close(): void {
    if (this.released) return;
    const { outcome } = response<CloseOutcome>(this.bridge.close(this.handle));
    if (outcome.code !== "run.closed" && outcome.code !== "bridge.unknown_handle") throw refusal(outcome);
    this.released = true;
  }

  abort(): string[] {
    if (this.released) return [];
    const { outcome, left } = response<AbortOutcome>(this.bridge.abort(this.handle));
    if (outcome.code !== "run.aborted" && outcome.code !== "bridge.unknown_handle") throw refusal(outcome);
    this.released = true;
    return left;
  }
}

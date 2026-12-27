import { dirname } from "node:path";
import type { InputDescriptor } from "../messages.generated.ts";
// JavaScript tool calls on a handle issued by the core's start operation.
import type { AbortOutcome, CaptureRequest, CloseOutcome, EmitOutcome, EmitRequest, EndOutcome, InputOutcome, InputRequest, Outcome, Route, WriterOperationRequest, RunState, StartOutcome, UncaughtRequest } from "../bridge.generated.ts";
import { exactText, parseExact, plain, unwritableClause, unwritablePlain } from "../write/exact.ts";
import {
  checkPageCursor, checkRequestedStatus, diagnosticMembers, ParleyClosed, ParleyRedactionConflict, ParleyRedactionUnchecked,
  REDACTION_CONFLICT_CODE, REDACTION_UNCHECKED_CODE, SCHEMA_IDS,
  type Diagnostic, type Record_, type SchemaRef,
} from "../write/run-contract.ts";
import type { Bridge } from "./bridge.ts";

const utf8 = new TextEncoder();
const reader = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

// Package-internal lifecycle hooks shared with writer-session.ts and direct-run.ts.
export const CAPTURE = Symbol("parley-vous.capture");
export const REPORT = Symbol("parley-vous.report");
export const CLOSE = Symbol("parley-vous.close");
export const ABORT = Symbol("parley-vous.abort");

export function response<T extends { outcome: Outcome }>(bytes: Uint8Array): T {
  const parsed = parseExact(reader.decode(bytes));
  if (!parsed.ok) throw new TypeError("unrepresentable number in the core response");
  // The generated payload type belongs to this operation of the identity-checked core.
  return parsed.value as T;
}

function refusal(outcome: Outcome): TypeError {
  const reason = outcome.code === "write.copies_disagree"
    ? "write.copies_disagree: a field in receiptExtra differs from the record's value"
    : outcome.code;
  return Object.assign(new TypeError([reason, ...(outcome.pointers ?? [])].join(" ")), { outcome });
}

function requireObject(value: unknown): Record_ {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new TypeError("expected a record");
  return value as Record_;
}

interface DeliveryState {
  sinkFailed: boolean;
  redactionRefused: boolean;
  withheldFromHistory: number;
}

export class OpenedRun {
  private readonly bridge: Bridge;
  private readonly handle: number;
  private released = false;
  private delivery: DeliveryState;
  private finalStatus: number | null = null;
  private inFlight = 0;

  readonly id: string;
  readonly receiptPath: string;
  readonly receiptDir: string;

  constructor(bridge: Bridge, start: StartOutcome, private readonly flushCapture?: () => void) {
    if (typeof start.run !== "number" || typeof start.runId !== "string" || typeof start.receiptPath !== "string") {
      throw new TypeError("Core returned an incomplete open run");
    }
    this.id = start.runId;
    this.receiptPath = start.receiptPath;
    this.receiptDir = dirname(start.receiptPath);
    this.bridge = bridge;
    this.handle = start.run;
    this.delivery = this.observeDelivery();
  }

  private observeDelivery(): DeliveryState {
    const state = response<RunState>(this.bridge.runState(this.handle));
    if (state.outcome.code !== "run.state" || typeof state.sinkFailed !== "boolean" ||
        typeof state.redactionRefused !== "boolean" || typeof state.withheldFromHistory !== "number") {
      throw refusal(state.outcome);
    }
    return { sinkFailed: state.sinkFailed, redactionRefused: state.redactionRefused, withheldFromHistory: state.withheldFromHistory };
  }

  get sinkFailed(): boolean { return this.delivery.sinkFailed; }
  get redactionRefused(): boolean { return this.delivery.redactionRefused; }
  get withheldFromHistory(): number { return this.delivery.withheldFromHistory; }

  get ended(): boolean { return this.finalStatus !== null; }
  get status(): number | null { return this.finalStatus; }

  private requireOpen(): void {
    if (this.ended || this.released) throw new ParleyClosed();
  }

  private withBridgeCall<T>(call: () => T): T {
    this.inFlight += 1;
    try {
      return call();
    } finally {
      this.inFlight -= 1;
    }
  }

  private observe(request: InputRequest, success: string): InputOutcome {
    this.requireOpen();
    const result = this.withBridgeCall(() =>
      response<InputOutcome>(this.bridge.input(this.handle, utf8.encode(exactText(request)))),
    );
    this.delivery = this.observeDelivery();
    this.flushCapture?.();
    if (result.outcome.code === "input.read_failed") {
      const codes: Record<string, string> = { "not-found": "ENOENT", "invalid-path": "EINVAL", "already-exists": "EEXIST" };
      throw Object.assign(new Error(`Cannot read declared input ${JSON.stringify(request.path)}: ${result.readError}`), {
        code: codes[result.readError ?? ""] ?? "EIO", path: request.path, outcome: result.outcome, readError: result.readError,
      });
    }
    if (result.outcome.code !== success) throw refusal(result.outcome);
    return result;
  }

  input(path: string, bytes: Uint8Array | string): void {
    const content = typeof bytes === "string" ? Buffer.from(bytes, "utf8") : Buffer.from(bytes);
    this.observe({ action: "supply", path, hex: content.toString("hex") }, "input.supplied");
  }

  readInput(path: string): Buffer {
    const { hex } = this.observe({ action: "read", path }, "input.read");
    if (typeof hex !== "string" || !/^(?:[0-9a-f]{2})*$/.test(hex)) throw new TypeError("invalid input bytes from core");
    return Buffer.from(hex, "hex");
  }

  inputUnreadable(path: string, code = "input.unreadable"): void {
    this.observe({ action: "unreadable", path, code }, "input.marked_unreadable");
  }

  digestAtEnd(path: string): void {
    this.observe({ action: "digest_at_end", path }, "input.marked_at_end");
  }

  finaliseInputs(): InputDescriptor[] {
    if (this.ended) return [];
    const { inputs } = this.observe({ action: "finalise" }, "input.finalised");
    if (!Array.isArray(inputs)) throw new TypeError("missing settled inputs from core");
    return inputs.map(input => {
      if (typeof input["path"] !== "string") throw new TypeError("missing settled input path from core");
      return { ...input, path: input["path"] };
    });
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
    const { outcome, line, withheld } = this.withBridgeCall(() =>
      response<EmitOutcome>(this.bridge.emit(this.handle, utf8.encode(exactText(request)))),
    );
    this.delivery = this.observeDelivery();
    this.flushCapture?.();
    if (outcome.code === REDACTION_CONFLICT_CODE || outcome.code === REDACTION_UNCHECKED_CODE) {
      if (!withheld) throw new TypeError("the core omitted the withheld record diagnostic");
      if (outcome.code === REDACTION_CONFLICT_CODE) {
        throw new ParleyRedactionConflict(withheld.schema, withheld.at, `${withheld.problem}; reported as ${outcome.code}`);
      }
      const construct = withheld.construct ?? null;
      const reason = construct === null ? withheld.problem : `${withheld.problem}: the schema uses ${construct}`;
      throw new ParleyRedactionUnchecked(withheld.schema, withheld.redacted, construct, `${reason}; reported as ${outcome.code}`);
    }
    if (outcome.code !== "write.written" && outcome.code !== "write.unconfirmed") throw refusal(outcome);
    if (typeof line?.["seq"] !== "number" || !Number.isSafeInteger(line["seq"])) throw new TypeError("core emit returned no sequence");
    return line["seq"];
  }

  private writerOperation(request: WriterOperationRequest): EmitOutcome {
    this.requireOpen();
    const invalid = unwritablePlain(request.record, false) ?? unwritablePlain(request.receiptExtra, false);
    if (invalid) throw new TypeError(unwritableClause(invalid));
    const answer = this.withBridgeCall(() =>
      response<EmitOutcome>(this.bridge.writerOperation(this.handle, utf8.encode(exactText(request)))),
    );
    this.delivery = this.observeDelivery();
    this.flushCapture?.();
    if (answer.outcome.code !== "write.written" && answer.outcome.code !== "write.unconfirmed") {
      throw refusal(answer.outcome);
    }
    return answer;
  }

  private writerLine(request: WriterOperationRequest): number {
    const seq = this.writerOperation(request).line?.["seq"];
    if (typeof seq !== "number" || !Number.isSafeInteger(seq)) throw new TypeError("core writer returned no sequence");
    return seq;
  }

  bootstrap(inv: string | undefined): void {
    this.writerOperation({ operation: "bootstrap", ...(inv === undefined ? {} : { inv }) });
  }

  head(fields: Record_): void {
    this.writerOperation({ operation: "head", record: requireObject(plain({
      ...fields, event: "receipt.head", _schema: SCHEMA_IDS.head,
    })) });
  }

  declareProjection(): void { this.writerOperation({ operation: "declare_projection" }); }
  noteProjection(): void { this.writerOperation({ operation: "note_projection" }); }
  flushDeferredFailures(): void { this.writerOperation({ operation: "flush_deferred_failures" }); }

  describe(record: Record_, schema: SchemaRef, verbatim?: string): number {
    const body = requireObject(plain(record));
    if (Object.hasOwn(body, "_schema")) throw new TypeError("a record must not supply its own _schema");
    return this.writerLine({ operation: "describe", record: { ...body, _schema: schema }, ...(verbatim === undefined ? {} : { verbatim }) });
  }

  writerStep(decision: string, because: string, detail?: unknown): number {
    return this.writerLine({ operation: "writer_step", record: requireObject(plain({
      event: "receipt.step", decision, because, detail, _schema: SCHEMA_IDS.step,
    })) });
  }

  writerWarning(diagnostic: Diagnostic): number {
    return this.writerLine({ operation: "writer_warning", record: {
      event: "warning", ...diagnosticMembers(diagnostic), _schema: SCHEMA_IDS.warning,
    } });
  }

  writerError(diagnostic: Diagnostic, receiptExtra?: Record_): number {
    const extra = receiptExtra === undefined ? undefined : requireObject(plain(receiptExtra));
    return this.writerLine({
      operation: "writer_error",
      record: { event: "error", ...diagnosticMembers(diagnostic), _schema: SCHEMA_IDS.error },
      ...(extra === undefined ? {} : { receiptExtra: extra }),
    });
  }

  result(record: Record_, schema: SchemaRef, receiptExtra?: Record_): number {
    this.requireOpen();
    return this.emit("stdout", schema, requireObject(plain(record)), receiptExtra);
  }

  page(cursor: string | null, hasMore: boolean, record: Record_ = {}, receiptExtra?: Record_): number {
    this.requireOpen();
    checkPageCursor(cursor, hasMore);
    const body = requireObject(plain({ event: "page", ...record, ...(cursor ? { cursor } : {}), has_more: hasMore }));
    if (body["event"] !== "page") throw new TypeError("a page must carry event page");
    return this.emit("stdout", SCHEMA_IDS.page, body, receiptExtra);
  }

  step(decision: string, because: string, detail?: unknown): number {
    this.requireOpen();
    return this.emit("receipt", SCHEMA_IDS.step, requireObject(plain({ event: "receipt.step", decision, because, detail })));
  }

  private diagnostic(event: "warning" | "error", diagnostic: Diagnostic, receiptExtra?: Record_): number {
    return this.emit("stderr", SCHEMA_IDS[event], { event, ...diagnosticMembers(diagnostic) }, receiptExtra);
  }

  warning(diagnostic: Diagnostic): number {
    this.requireOpen();
    return this.diagnostic("warning", diagnostic);
  }

  error(diagnostic: Diagnostic, receiptExtra?: Record_): number {
    this.requireOpen();
    return this.diagnostic("error", diagnostic, receiptExtra);
  }

  [CAPTURE](request: CaptureRequest): void {
    this.requireOpen();
    const { outcome } = this.withBridgeCall(() =>
      response<EmitOutcome>(this.bridge.capture(this.handle, utf8.encode(exactText(request)))),
    );
    this.delivery = this.observeDelivery();
    if (outcome.code !== "write.written" && outcome.code !== "write.unconfirmed") throw refusal(outcome);
  }

  [REPORT](request: UncaughtRequest): void {
    this.requireOpen();
    const { outcome } = this.withBridgeCall(() =>
      response<EmitOutcome>(this.bridge.uncaught(this.handle, utf8.encode(exactText(request)))),
    );
    this.delivery = this.observeDelivery();
    this.flushCapture?.();
    if (!["write.written", "write.unconfirmed", "write.failure_recorded"].includes(outcome.code)) throw refusal(outcome);
  }

  end(status?: number): number {
    if (this.inFlight > 0) {
      throw new TypeError("cannot end a run while another operation is in progress");
    }
    if (this.finalStatus !== null) return this.finalStatus;
    this.requireOpen();
    checkRequestedStatus(status);
    const result = this.withBridgeCall(() => {
      let answer = response<EndOutcome>(this.bridge.end(this.handle, status === undefined ? 0 : status));
      if (status === undefined && answer.outcome.code === "write.status_contradicts_error") {
        answer = response<EndOutcome>(this.bridge.end(this.handle, 2));
      }
      return answer;
    });
    if (result.outcome.code !== "run.ended") throw refusal(result.outcome);
    if (typeof result.status !== "number") throw new TypeError("core end returned no status");
    this.delivery = this.observeDelivery();
    this.finalStatus = result.status;
    return result.status;
  }

  [CLOSE](): void {
    if (this.released) return;
    const { outcome } = response<CloseOutcome>(this.bridge.close(this.handle));
    if (outcome.code !== "run.closed" && outcome.code !== "bridge.unknown_handle") throw refusal(outcome);
    this.released = true;
  }

  [ABORT](): string[] {
    if (this.released) return [];
    const { outcome, left } = response<AbortOutcome>(this.bridge.abort(this.handle));
    if (outcome.code !== "run.aborted" && outcome.code !== "bridge.unknown_handle") throw refusal(outcome);
    this.released = true;
    return left;
  }
}


/** The public handler's run. The caller provides its invocation metadata at startup. */
export class Run extends OpenedRun {
  readonly tool: string;
  readonly v: string;
  readonly session?: string;
  readonly cwd: string;
  readonly dryRun: boolean;

  constructor(bridge: Bridge, start: StartOutcome, metadata: {
    tool: string; version: string; session?: string; cwd: string; dryRun: boolean;
  }, flushCapture?: () => void) {
    super(bridge, start, flushCapture);
    this.tool = metadata.tool;
    this.v = metadata.version;
    if (metadata.session !== undefined) this.session = metadata.session;
    this.cwd = metadata.cwd;
    this.dryRun = metadata.dryRun;
  }
}

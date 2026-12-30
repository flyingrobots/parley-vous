// The generated message types are the package's (flyingrobots/parley-vous#120). This file has two
// runners. `bun run typecheck` is the one for the type tests: each `@ts-expect-error` line must be a
// compile error, or the unused directive is one, so a type that stopped refusing the value fails
// the typecheck. `bun test` runs the one runtime test: the values the types accept are lines the
// shipped schemas accept, so the types and the schemas do not drift into two specifications.
import { describe, expect, test } from "bun:test";
import type { Messages } from "../src/index.ts";
import type { InputDescriptor, Messages as WriteMessages } from "../src/write/index.ts";
import type { Bookkeeping } from "../src/core/contracts.ts";
import { DROPPABLE, VIEWS, validator, type Asker, type Budget, type Digest, type LensEntry, type Loss, type LossBound, type RunFold, type Messages as ReadMessages, type QueryWindow, type RecordRef, type RunSection } from "../src/read/index.ts";

// Oracle: the line shapes are spec §1.3 and each message's schema under `schemas/`; the run id and
// receipt path follow the `parley-vous-run-id` and `parley-vous-absolute-path` formats.
const RUN = "01J9Z8Q4M6V3K2T1R0P9N8M7K6";
const SCHEMA = <Id extends string>(id: Id) => ({ id, version: "1.0.0" }) as const;

const PRODUCER: Messages.Producer = { tool: "demo", v: "1.0.0", hostname: "localhost" };

const bootstrap: Messages.RunBootstrap = {
  event: "run", t: 1, seq: 0, tool: "demo", v: "1.0.0", run: RUN, producer: PRODUCER,
  paths: { receipt: "/tmp/receipts/demo.jsonl" },
  _schema: SCHEMA("parley-vous.run.bootstrap"),
};
const end: Messages.End = {
  event: "end", t: 2, seq: 3, run: RUN, producer: PRODUCER, status: 0, receipt: "/tmp/receipts/demo.jsonl", redacted: false,
  _schema: { id: "parley-vous.end", version: "2.0.0" },
};
const error: Messages.Error = {
  event: "error", t: 2, seq: 2, run: RUN, producer: PRODUCER, code: "demo.failed", problem: "it failed", remedy: "run it again",
  _schema: SCHEMA("parley-vous.error"),
};
const head: Messages.ReceiptHead = {
  event: "receipt.head", t: 1, seq: 1, run: RUN, producer: PRODUCER, tool: "demo", v: "1.0.0", argv: ["demo"], resolved: {},
  inputs: [{ path: "/tmp/in.txt", role: "source" }],
  _schema: SCHEMA("parley-vous.receipt.head"),
};

describe("the generated message types", () => {
  test("a value each type accepts is a line its shipped schema validates", () => {
    const v = validator();
    for (const line of [bootstrap, end, error, head]) expect(v.validate({ ...line })).toEqual({ state: "validated", schema: line._schema });
  });
});

// --- An absent required field is a compile error. ---

// @ts-expect-error `paths` is required on the bootstrap line.
export const noPaths: Messages.RunBootstrap = { event: "run", t: 1, seq: 0, tool: "demo", v: "1.0.0", run: RUN, _schema: SCHEMA("parley-vous.run.bootstrap") };
// @ts-expect-error `status` is required on `end`.
export const noStatus: Messages.End = { event: "end", t: 2, seq: 3, run: RUN, receipt: "/r.jsonl", redacted: false, _schema: SCHEMA("parley-vous.end") };
// @ts-expect-error `_schema` is required on every line (spec §1.3).
export const noSchema: Messages.Error = { event: "error", t: 2, seq: 2, run: RUN, code: "demo.failed", problem: "it failed" };
// @ts-expect-error `seq` is required on every line (spec §1.3).
export const noSeq: Messages.Line = { event: "page", t: 2, run: RUN, has_more: false, _schema: SCHEMA("parley-vous.page") };

// --- A wrong `event` is a compile error. ---

// @ts-expect-error the bootstrap line's event is `run`.
export const wrongEvent: Messages.RunBootstrap = { ...bootstrap, event: "end" };
// @ts-expect-error `error`'s fields under `warning`'s schema pair are no line.
export const crossedSchema: Messages.Error = { ...error, _schema: SCHEMA("parley-vous.warning") };
// @ts-expect-error no message has the event `nope`.
export const unknownEvent: Messages.Line = { ...end, event: "nope" };
// @ts-expect-error the bootstrap line is always seq 0 (spec §3.1).
export const bootstrapSeq: Messages.RunBootstrap = { ...bootstrap, seq: 1 };

// --- A `null` where the schema forbids it is a compile error: an optional field is absent, never null. ---

// @ts-expect-error `inv` is optional and not nullable.
export const nullInv: Messages.RunBootstrap = { ...bootstrap, inv: null };
// @ts-expect-error `remedy` is optional and not nullable.
export const nullRemedy: Messages.Error = { ...error, remedy: null };
// @ts-expect-error `role` is optional and not nullable.
export const nullRole: Messages.InputDescriptor = { path: "/tmp/in.txt", role: null };
// @ts-expect-error a required field is not nullable either.
export const nullStatus: Messages.End = { ...end, status: null };

// --- The package's own names for message parts are the generated types, on both subpaths. ---

export const sameOnWrite: WriteMessages.End = end;
export const sameOnRead: ReadMessages.End = end;
export const descriptor: InputDescriptor = { path: "/tmp/in.txt", sha256: "0".repeat(64) };
// @ts-expect-error the writer's input descriptor is the generated one: `role` is never null.
export const descriptorNullRole: InputDescriptor = { path: "/tmp/in.txt", role: null };
// @ts-expect-error the writer's bookkeeping op is the generated vocabulary.
export const bookkeepingOp: Bookkeeping = { op: "rename", scope: "receipts" };
export const asker: Asker = { tool: "demo" };
// @ts-expect-error a read's budget states `records`.
export const budgetNoRecords: Budget = { bytes: 1024 };
// @ts-expect-error a window's `to` is a number, never null.
export const windowNullTo: QueryWindow = { from: 0, to: null };
export const ref: RecordRef = { run: RUN, seq: 1 };
// @ts-expect-error a lens entry's `code` is absent when unknown, never null.
export const entryNullCode: LensEntry = { run: RUN, seq: 1, code: null };
const validReported: Messages.ReportedOutcome = { terminal: "end", code: 0 };
const validAssessment: Messages.OutcomeAssessment = { status: "succeeded" };
// @ts-expect-error a run section's `assessment.status` is one of the lens 2.0.0 closed statuses.
export const sectionAssessmentStatus: RunSection = { run: RUN, reported: validReported, assessment: { status: "undetermined" } };
// @ts-expect-error a run section's `reported.terminal` is one of the lens 2.0.0 closed terminal kinds.
export const sectionReportedTerminal: RunSection = { run: RUN, reported: { terminal: "unknown" }, assessment: validAssessment };
// @ts-expect-error a run section's `tool` is absent when unknown, never null.
export const sectionNullTool: RunSection = { run: RUN, reported: validReported, assessment: validAssessment, tool: null };

// --- The reader's runtime vocabularies and contract unions match the generated message unions. ---
// Each pair checks coverage without self-tautologies so a generated union cannot drift silently.
type Covers<Union, Listed> = [Exclude<Union, Listed>] extends [never] ? true : false;
export const viewsCovered: Covers<Messages.ReadQuery["view"], (typeof VIEWS)[number]> = true;
export const lensViewsCovered: Covers<Messages.Lens["view"], (typeof VIEWS)[number]> = true;
export const droppableCovered: Covers<Messages.DroppedField, (typeof DROPPABLE)[number]> = true;
export const bookkeepingOpsCovered: Covers<Messages.BookkeepingOp, Bookkeeping["op"]> = true;
export const bookkeepingOpsExact: Covers<Bookkeeping["op"], Messages.BookkeepingOp> = true;
export const lossBoundsCovered: Covers<Messages.LensLoss["bound"], LossBound> = true;
export const lossBoundsExact: Covers<LossBound, Messages.LensLoss["bound"]> = true;
export const assessmentStatusesCovered: Covers<
  Messages.OutcomeAssessment["status"],
  "succeeded" | "failed" | "not_established" | "not_assessed"
> = true;
export const assessmentStatusesExact: Covers<
  "succeeded" | "failed" | "not_established" | "not_assessed",
  Messages.OutcomeAssessment["status"]
> = true;
export const reportedTerminalsCovered: Covers<
  Messages.ReportedOutcome["terminal"],
  "conflicting" | "end_unusable" | "end" | "startup_failed" | "not_interpreted" | "none_in_window"
> = true;
export const reportedTerminalsExact: Covers<
  "conflicting" | "end_unusable" | "end" | "startup_failed" | "not_interpreted" | "none_in_window",
  Messages.ReportedOutcome["terminal"]
> = true;

// --- The reader's types stay readonly where they were before they were generated: every named
// field, nested object and array below. Values inside `resolved` are unknown JSON and are not. ---
// A digest shares its query, asker, budget and window with the query it answers, so a write
// through the digest would change the caller's query.
export function digestIsReadonly(digest: Digest, section: RunSection, fold: RunFold, loss: Loss, entry: LensEntry): void {
  // @ts-expect-error a digest's query reference is readonly.
  digest.query.seq = 2;
  // @ts-expect-error a digest's asker is readonly.
  digest.asker.tool = "x";
  // @ts-expect-error a digest's window is readonly.
  digest.window.to = 0;
  // @ts-expect-error a digest's budget is readonly.
  digest.budget.records = 1;
  // @ts-expect-error a digest's loss is readonly.
  digest.loss.excluded = 0;
  // @ts-expect-error a digest's runs are a readonly array.
  digest.runs.push(section);
  // @ts-expect-error a digest's records are a readonly array.
  digest.records.push(entry);
  // @ts-expect-error a run section's argv is a readonly array.
  section.argv?.push("x");
  // @ts-expect-error a run section's resolved is readonly.
  if (section.resolved) section.resolved.key = 1;
  // @ts-expect-error a run section's fold is readonly.
  if (section.folded) section.folded.others = 0;
  // @ts-expect-error a run section's dropped list is a readonly array.
  section.dropped?.push("tool");
  // @ts-expect-error a fold's stands_for is a readonly array.
  fold.stands_for.push("x");
  // @ts-expect-error a loss is readonly.
  loss.folded = 0;
  // @ts-expect-error a lens entry is readonly.
  entry.seq = 0;
}

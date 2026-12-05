// Handler operations shared by a run opened from main and an explicitly constructed writer.
import { Run as CoreRun } from "../core/opened-run.ts";
import { Run as ConstructedRun } from "./run.ts";

export type Run = Pick<ConstructedRun,
  "id" | "tool" | "v" | "session" | "dryRun" | "receiptPath" | "receiptDir" | "cwd"
  | "ended" | "status" | "sinkFailed" | "redactionRefused" | "withheldFromHistory"
  | "result" | "page" | "step" | "warning" | "error"
  | "input" | "readInput" | "inputUnreadable" | "finaliseInputs" | "end"
>;

/** Retain the published constructor and recognise the handles delivered by either runtime. */
export const Run = class Run extends ConstructedRun {
  static [Symbol.hasInstance](value: unknown): boolean {
    if (this === Run) return value instanceof CoreRun || value instanceof ConstructedRun;
    return super[Symbol.hasInstance](value);
  }
};

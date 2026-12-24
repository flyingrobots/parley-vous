// The explicit writer constructor attaches to the shared core.
import type { HistoryProjection, HistorySink } from "./history.ts";
import type { InputDecl } from "./inv.ts";
import type { Record_ } from "./run-contract.ts";

export { Run } from "../core/direct-run.ts";
export * from "./run-contract.ts";

export interface Sink { write(line: string): void }
export const SIDECAR_THRESHOLD = 65_536;
export const DIGEST_KEYS = new Set(["sha256", "inv", "tool", "v", "name", "id", "version", "code", "op", "error"]);

export interface RunInit {
  tool: string; v: string; id: string; hostname?: string; pid?: number; instance?: string; session?: string; dryRun: boolean;
  stdout: Sink; stderr: Sink; receiptFd: number; receiptPath: string; receiptDir: string;
  secretValues: Set<string>; now: () => number; cwd: string;
  command: string; resolved: unknown; inputs: InputDecl[];
  headRedacted: boolean; human?: (line: Record_) => string | null;
  /** Write a string `human` returns exactly as it is: no newline added, and `""` writes nothing. */
  humanVerbatim?: boolean;
  /** The shared history stream of §8, when one is configured: it receives the receipt's bytes. */
  history?: HistorySink;
  /** The projection applied to the stream copy, when a transform is configured (§8, informative). */
  projection?: HistoryProjection;
  /**
   * Every schema document the writer holds, by `id@version`: the ones the package ships and the
   * ones the tool declared (§4.2). A record redaction changed is validated against its own pair's
   * document before it is written (§5.3, flyingrobots/parley#131); a pair outside this map
   * cannot be checked and is written as before. A pair inside it whose document the checker
   * cannot evaluate is withheld (flyingrobots/parley#144).
   */
  schemas?: ReadonlyMap<string, Record<string, unknown>>;
}

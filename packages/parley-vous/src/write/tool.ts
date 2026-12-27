// A tool: its commands, their declarations, and the entry point that turns argv and a handler
// into a conforming run (spec §3, §4, §6).
import { closeSync, lstatSync, openSync, readFileSync, readSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { CommandEffects, EmittedType as Emitted } from "../messages.generated.ts";
import { mainWithCoreRouting } from "./core-main.ts";
import type { Bookkeeping, HistoryConfig, HistorySink, InputDecl } from "../core/contracts.ts";
import type { Run as HandlerRun } from "./public-run.ts";
import type { Run, Record_, Sink } from "./run.ts";
export { fdSink } from "../core/fd-sink.ts";

/** A command's declared effects (spec §4.3): `parley-vous.command`'s `effects` without the bookkeeping the writer adds. */
export type Effects = Omit<CommandEffects, "bookkeeping">;
/** A type the command emits, as `parley-vous.command` names it, with the schema a tool-owned type carries for `--schema`. */
export interface EmittedType extends Readonly<Emitted> { readonly schema?: Record<string, unknown> }
export interface CommandSpec {
  readonly intent: string;
  readonly effects: Effects;
  /** Flags (`--token`), environment variables (`APP_TOKEN`) and logical credential sources (`netrc`). */
  readonly secrets?: readonly string[];
  /** The result types the command can emit; a tool-owned type carries its JSON Schema for discovery. */
  readonly emits: readonly EmittedType[];
  /**
   * The error types the command can produce. Defaults to `parley-vous.error` and
   * `parley-vous.startup.failed`, since every command can produce a startup failure (§3.2, §4.2,
   * flyingrobots/parley#92); a list given here replaces the default, so name both in it.
   */
  readonly errors?: readonly EmittedType[];
}
export interface ToolSpec {
  readonly name: string;
  readonly version: string;
  readonly commands: Readonly<Record<string, CommandSpec>>;
  /** §5.1: a stated policy. Completed receipts beyond `count` in a location are deleted, oldest first. */
  readonly retention: { readonly count: number };
  /** Resolvers for declared credential sources, called before the head is written (§5.3). */
  readonly sources?: Readonly<Record<string, () => boolean | Promise<boolean>>>;
  /** Prose for `--human`: return a string for a line, or null for the default rendering. */
  readonly human?: (line: Record_) => string | null;
  /**
   * Write what `human` returns exactly as it is: no newline is added, and `""` writes nothing.
   * `null` still means the default rendering. Defaults to `false`, where a returned string
   * without a final newline gains one.
   * With it on, the tool owns every line break on stdout and stderr, and a tool that returns
   * `""` for a failed `end` owns telling the human where the receipt is: that line carries
   * `status`, `receipt` and `redacted`.
   */
  readonly humanVerbatim?: boolean;
}

export function defineTool(spec: ToolSpec): ToolSpec {
  if (!spec.name) throw new TypeError("tool name is never empty");
  if (!spec.version) throw new TypeError("tool version is never empty");
  if (!Object.keys(spec.commands).length) throw new TypeError("a tool has at least one command");
  if (!Number.isInteger(spec.retention?.count) || spec.retention.count < 1) throw new TypeError("retention.count must be a positive integer (spec §5.1)");
  for (const [name, c] of Object.entries(spec.commands)) {
    if (!c.intent) throw new TypeError(`command ${name} needs an intent`);
    for (const e of c.emits) if (!e.id || !/^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$/.test(e.version)) throw new TypeError(`command ${name} emits an invalid type ${e.id}@${e.version}`);
  }
  return spec;
}

export type { InputDecl };
export interface MainOptions {
  cwd?: string;
  env?: Record<string, string | undefined>;
  home?: string;
  stdout?: Sink;
  stderr?: Sink;
  session?: string;
  /**
   * The clock, in milliseconds since the epoch; the default is `Date.now`. A reading is believed
   * only when it is an integer from 0 to 2^48-1, the times a run id can hold. Any other reading,
   * or a throw, is replaced by `Date.now()` for that reading alone, without notice. The readings
   * decide the run id, every `t`, the history stream's day file and both retentions. The clock
   * is called unbound, so a method that reads `this` throws and is replaced: bind it
   * (`now: () => harness.now()`).
   */
  now?: () => number;
  /** The declared inputs of this invocation, from the command's arguments. */
  inputs?: (args: string[], command: string) => InputDecl[] | Promise<InputDecl[]>;
  /** The resolved interpretation after defaults (§5): order-normalised and free of volatile values, since it enters inv. The default records the command and its arguments. */
  resolved?: (args: string[], command: string) => Record<string, unknown> | Promise<Record<string, unknown>>;
  /**
   * The shared history stream (§8). The default resolves it from the environment; `null` is no
   * stream. The long form, `{ sink?, transform?, name? }`, also configures the projection applied
   * to the stream copy: `{ history: { transform } }` keeps the sink the environment chose and
   * narrows what reaches it. A transform is configured in code and never by an environment
   * variable naming a module to execute.
   */
  history?: HistorySink | null | HistoryConfig;
}

/** Incomplete receipts (no end line) older than this are deletable by retention; younger ones may still be in flight. */
const INCOMPLETE_GRACE_MS = 24 * 60 * 60 * 1000;

export type Handler = (run: HandlerRun, args: string[]) => void | Promise<void>;

/**
 * Run a tool: parse the writer-owned flags, bootstrap, write the receipt, run the handler under
 * the top-level handler of §6, and close with `end`. Returns the exit status (§3.4).
 */
export function main(spec: ToolSpec, argv: readonly string[], handler: Handler, opts: MainOptions = {}): Promise<number> {
  return mainWithCoreRouting(spec, argv, handler, opts);
}

export interface OutputRouting {
  bookkeeping?: Bookkeeping[];
  stdout?: Sink;
  stderr?: Sink;
  failure?: { code: string; problem: string; remedy: string };
}

/** A receipt's size and mtime, as a comparable key and the mtime in milliseconds, or null when it is gone. */
function observe(path: string): { key: string; mtime: number } | null {
  try { const st = statSync(path, { bigint: true }); return { key: `${st.size}:${st.mtimeNs}`, mtime: Number(st.mtimeNs / 1_000_000n) }; } catch { return null; }
}

/** True when the receipt's final line is a newline-terminated `end` (§5.4), read from its tail. */
function hasEnded(path: string): boolean {
  let fd: number | null = null;
  try {
    const size = statSync(path).size;
    if (size === 0) return false;
    fd = openSync(path, "r");
    const len = Math.min(size, 8192);
    const buf = Buffer.alloc(len);
    readSync(fd, buf, 0, len, size - len);
    const text = buf.toString("utf8");
    if (!text.endsWith("\n")) return false;
    const last = text.slice(0, -1).split("\n").pop() ?? "";
    const obj = JSON.parse(last) as { event?: string };
    return obj.event === "end";
  } catch { return false; } finally { if (fd !== null) closeSync(fd); }
}

/** The head's size past which a receipt's owner is not looked for: a head that large is read as "not readable", and the file is left alone. */
const HEAD_READ_LIMIT = 1024 * 1024;

/**
 * The `tool` a receipt's head names, from the first line alone, or null when there is no such
 * line: an empty file, a first line that is not JSON or not a `receipt.head`, a head with no
 * string `tool`, or a first line longer than the limit. Null means "not ours" to a caller that
 * deletes, so an unreadable file is never expired.
 */
function headTool(path: string): string | null {
  let fd: number | null = null;
  try {
    fd = openSync(path, "r");
    const chunk = Buffer.alloc(8192);
    const parts: Buffer[] = [];
    let total = 0;
    for (;;) {
      const n = readSync(fd, chunk, 0, chunk.length, total);
      if (n <= 0) return null;
      const nl = chunk.subarray(0, n).indexOf(10);
      const take = nl === -1 ? n : nl;
      parts.push(Buffer.from(chunk.subarray(0, take)));
      total += take;
      if (total > HEAD_READ_LIMIT) return null;
      if (nl !== -1) break;
    }
    const obj = JSON.parse(Buffer.concat(parts).toString("utf8")) as { event?: unknown; tool?: unknown };
    return obj.event === "receipt.head" && typeof obj.tool === "string" ? obj.tool : null;
  } catch { return null; } finally { if (fd !== null) closeSync(fd); }
}

const PENDING_PREFIX = ".parley-retention-pending-";
const PENDING_SUFFIX = ".json";

type RemoveFn = (path: string, opts?: { recursive?: boolean; force?: boolean }) => void;

interface PendingCleanup {
  readonly markerPath: string;
  readonly receipt: string;
  readonly sidecar: string;
}

function isSafeBaseName(base: string): boolean {
  return base.length > 0 && base !== "." && base !== ".." && !base.includes("/") && !base.includes("\\") && !base.includes("\0");
}

function pendingMarkerName(base: string): string {
  return `${PENDING_PREFIX}${base}${PENDING_SUFFIX}`;
}

function pathExists(path: string): boolean {
  try { lstatSync(path); return true; } catch (e) { return (e as NodeJS.ErrnoException).code !== "ENOENT"; }
}

function sidecarState(path: string): "absent" | "dir" | "other" {
  try { return lstatSync(path).isDirectory() ? "dir" : "other"; } catch (e) { return (e as NodeJS.ErrnoException).code === "ENOENT" ? "absent" : "other"; }
}

function readPendingCleanups(receiptDir: string, tool: string, runId: string, dryRun: boolean, remove: RemoveFn): PendingCleanup[] {
  const pending: PendingCleanup[] = [];
  let entries: string[];
  try { entries = readdirSync(receiptDir); } catch { return pending; }
  for (const entry of entries) {
    if (!entry.startsWith(PENDING_PREFIX) || !entry.endsWith(PENDING_SUFFIX)) continue;
    const markerPath = join(receiptDir, entry);
    try {
      if (!lstatSync(markerPath).isFile()) continue;
      const parsed = JSON.parse(readFileSync(markerPath, "utf8")) as { tool?: unknown; receipt?: unknown; sidecar?: unknown };
      if (parsed.tool !== tool || typeof parsed.receipt !== "string" || typeof parsed.sidecar !== "string") continue;
      if (!isSafeBaseName(parsed.sidecar) || parsed.sidecar === runId) continue;
      if (parsed.receipt !== `${parsed.sidecar}.jsonl` || entry !== pendingMarkerName(parsed.sidecar)) continue;
      if (pathExists(join(receiptDir, parsed.receipt))) {
        if (!dryRun) try { remove(markerPath, { force: true }); } catch { /* leave stale marker if unremovable */ }
        continue;
      }
      pending.push({ markerPath, receipt: parsed.receipt, sidecar: parsed.sidecar });
    } catch { /* unreadable or malformed marker: leave untouched */ }
  }
  return pending.sort((a, b) => a.receipt.localeCompare(b.receipt));
}

/**
 * §5.1: delete the oldest completed bundles of this tool beyond `count` in this location (another
 * tool's receipts are never counted or deleted); never a receipt still in flight; never on a dry
 * run; recorded as a decision. Exported for the package's own tests, not from the index:
 * `afterScan` runs between the listing and the decisions, where another run can append.
 * `remove` defaults to `rmSync` and is injectable for tests simulating partial bundle deletion.
 */
export function retain(
  run: Pick<Run, "id" | "tool" | "step">,
  receiptDir: string,
  count: number,
  dryRun: boolean,
  at: number,
  afterScan?: () => void,
  step = run.step.bind(run),
  remove: RemoveFn = rmSync,
): void {
  const pending = readPendingCleanups(receiptDir, run.tool, run.id, dryRun, remove);
  let files: { name: string; mtime: number }[];
  try {
    files = readdirSync(receiptDir).filter((f) => f.endsWith(".jsonl") && headTool(join(receiptDir, f)) === run.tool).map((name) => ({ name, mtime: statSync(join(receiptDir, name)).mtimeMs }));
  } catch { return; }
  afterScan?.();
  const excess = files.length - count;
  const chosen: { name: string; seen: string }[] = [];
  if (excess > 0) {
    const candidates = files.filter((f) => f.name !== `${run.id}.jsonl`).sort((a, b) => a.mtime - b.mtime || a.name.localeCompare(b.name));
    // The scan orders the candidates; each decision re-observes its receipt, because another run can
    // append between the scan and here (flyingrobots/parley#112). The observation is compared again
    // just before the unlink.
    for (const f of candidates) {
      if (chosen.length >= excess) break;
      const p = join(receiptDir, f.name);
      const seen = observe(p);
      if (seen === null) continue;
      if (hasEnded(p) || at - seen.mtime > INCOMPLETE_GRACE_MS) chosen.push({ name: f.name, seen: seen.key });
    }
  }
  const victims = chosen.map((c) => c.name);
  if (!pending.length && !victims.length) {
    if (excess > 0) step("retention: nothing to delete", `${files.length} of this tool's receipts exceed the retention count of ${count}, but every excess receipt is still in flight (no end line yet); only completed bundles, or incomplete ones older than a day, are deleted (§5.1)`);
    return;
  }
  if (dryRun) {
    if (!pending.length) {
      step(`retention: would delete ${victims.length} receipt bundle(s)`, `${files.length} of this tool's receipts exceed the retention count of ${count}; a dry run performs no retention deletion (§4.3)`, { receipts: victims });
      return;
    }
    const planned = [...pending.map((p) => p.receipt), ...victims];
    step(`retention: would delete ${planned.length} receipt bundle(s)`, `dry run performs no retention deletion or pending sidecar cleanup (§4.3, §5.1)`, { receipts: planned });
    return;
  }
  const deleted: string[] = [];
  const partial: string[] = [];
  for (const { markerPath, receipt, sidecar } of pending) {
    const sidecarPath = join(receiptDir, sidecar);
    const state = sidecarState(sidecarPath);
    if (state === "other") { partial.push(receipt); continue; }
    try {
      if (state === "dir") remove(sidecarPath, { recursive: true, force: true });
      remove(markerPath, { force: true });
      deleted.push(receipt);
    } catch { partial.push(receipt); }
  }
  for (const { name, seen } of chosen) {
    const p = join(receiptDir, name);
    if (observe(p)?.key !== seen) continue; // it moved since the decision: its run may be alive (flyingrobots/parley#112)
    const base = name.slice(0, -".jsonl".length);
    if (!isSafeBaseName(base)) continue;
    const markerPath = join(receiptDir, pendingMarkerName(base));
    const sidecarPath = join(receiptDir, base);
    try {
      writeFileSync(markerPath, JSON.stringify({ tool: run.tool, receipt: name, sidecar: base }) + "\n");
    } catch { continue; }
    // One bundle (§5): rmSync with force ignores only an absent receipt, so a receipt that cannot be
    // unlinked throws here and keeps its sidecars.
    try { remove(p, { force: true }); } catch {
      try { remove(markerPath, { force: true }); } catch { /* leave marker; receipt presence guards retry */ }
      continue;
    }
    const state = sidecarState(sidecarPath);
    if (state === "other") { partial.push(name); continue; }
    try {
      if (state === "dir") remove(sidecarPath, { recursive: true, force: true });
      remove(markerPath, { force: true });
      deleted.push(name);
    } catch { partial.push(name); }
  }
  if (partial.length > 0) {
    step(`retention: deleted ${deleted.length} receipt bundle(s); ${partial.length} partial cleanup(s) pending`, `${partial.length} receipt bundle(s) had their receipt removed but sidecar cleanup could not finish; pending cleanup markers remain for retry on a later run (§5.1)`, { receipts: deleted, partial });
    return;
  }
  const because = excess > 0
    ? `${files.length} of this tool's receipts exceeded the retention count of ${count}; the oldest completed bundles are deleted with their sidecars (§5.1)`
    : `completed pending sidecar cleanup from a prior partial retention deletion (§5.1)`;
  step(`retention: deleted ${deleted.length} receipt bundle(s)`, because, { receipts: deleted });
}

export type { Bookkeeping };

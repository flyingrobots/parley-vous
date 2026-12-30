// Where the receipt goes (spec §5, §5.2). The default is `.parley-vous/receipts/<run>.jsonl` under the
// initial working directory, once hygiene is established; otherwise the XDG state directory keyed
// by a digest of the repository root; otherwise nothing, which is a startup failure. A location
// whose path carries a declared secret value is never chosen (§5.3: the path would print it).
import { closeSync, existsSync, linkSync, lstatSync, mkdirSync, openSync, readFileSync, realpathSync, statSync, unlinkSync, writeSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { sha256 } from "./inv.ts";
import { carriesSecret } from "./redact.ts";
import type { Bookkeeping } from "../../packages/parley-vous/src/messages.generated.ts";

/** One evidence write a command declares (spec §4.3): the generated `parley-vous.command` part. */
export type { Bookkeeping };
export interface Location {
  readonly where: "repo" | "state";
  readonly receiptDir: string;
  readonly receiptPath: string;
  readonly fd: number;
  readonly warning?: { code: string; problem: string; remedy: string; remedy_target?: string };
}
export interface LocationFailure { readonly code: "startup.receipt_unwritable" | "startup.secret_in_path"; readonly problem: string; readonly remedy: string }

export function repoRoot(cwd: string): string {
  let dir = resolve(cwd);
  for (;;) {
    if (existsSync(join(dir, ".git"))) return dir;
    const parent = dirname(dir);
    if (parent === dir) return resolve(cwd);
    dir = parent;
  }
}

export function stateBase(env: Record<string, string | undefined>, home = homedir()): string {
  const x = env.XDG_STATE_HOME;
  return x && isAbsolute(x) ? x : join(home, ".local", "state");
}

function stateReceiptDir(cwd: string, env: Record<string, string | undefined>, home?: string): string {
  const key = sha256(realpathSafe(repoRoot(cwd))).slice(0, 16);
  return join(stateBase(env, home), "parley-vous", key, "receipts");
}

/** The bookkeeping a run may perform, declared ahead of time in the command line (§4.3). */
export function bookkeepingFor(cwd: string, env: Record<string, string | undefined>, home?: string): Bookkeeping[] {
  const repo = join(resolve(cwd), ".parley-vous");
  const repoReceipts = `${join(repo, "receipts")}/`;
  const state = stateReceiptDir(cwd, env, home);
  return [
    { op: "create", scope: repoReceipts },
    { op: "create", scope: join(repo, ".gitignore") },
    { op: "delete", scope: repoReceipts },
    { op: "create", scope: `${state}/` },
    { op: "delete", scope: `${state}/` },
    { op: "append", scope: repoReceipts },
  ];
}

/**
 * Whether a `.gitignore` line is a negation that can match the directory `receipts` beside it, or
 * a line this writer cannot evaluate exactly, which §5.2 says counts as one that does. With `*`
 * in force nothing under `receipts/` can be staged unless the directory itself is re-included,
 * because git cannot re-include a file whose parent directory is excluded (gitignore(5)).
 *
 * The rule, the same in the Python writer:
 *
 *   - A line holding a NUL byte is not evaluated. git reads a pattern as a C string, so the
 *     pattern it sees ends at the NUL; this writer does not guess at the rest.
 *   - Otherwise only a line that starts with `!` is a negation. Trailing spaces, one trailing
 *     `/`, one leading `/` and any leading double star with its slash are taken off.
 *   - What is left is not evaluated when it holds a `/`, a backslash, or any character outside
 *     printable ASCII (a tab, a control character, any non-ASCII letter: how git folds the case
 *     of those is its own question), or a bracket expression that is unterminated or holds
 *     `[:`, `[=` or `[.`.
 *   - Anything else is matched against `receipts` as git's wildmatch reads one path component:
 *     `*` any run, `?` one character, a bracket expression a set (`!` or `^` first negates it,
 *     the first member is literal even when it is `]`, `a-z` is a range, and a `-` after a range
 *     or beside either bracket is literal), everything else itself. The match ignores case, as
 *     git does where `core.ignorecase` is set, which only ever adds matches.
 *
 * Exported for the package's own tests, not from the index.
 */
export function negationReachesReceipts(line: string): boolean {
  if (line.includes("\u0000")) return true;
  if (!line.startsWith("!")) return false;
  let pat = line.slice(1).replace(/ +$/, "");
  if (pat.endsWith("/")) pat = pat.slice(0, -1);
  if (pat.startsWith("/")) pat = pat.slice(1);
  while (pat.startsWith("**/")) pat = pat.slice(3);
  if (pat.includes("/") || pat.includes("\\")) return true;
  if (!/^[\x20-\x7e]*$/.test(pat)) return true;
  const glob = parseGlob(pat);
  return glob === null ? true : globMatches(glob, 0, "receipts", 0);
}

/** One element of a path component's glob: any run, any one character, or a set of characters given as inclusive ranges. */
type GlobToken = { readonly kind: "star" } | { readonly kind: "any" } | { readonly kind: "set"; readonly negated: boolean; readonly ranges: readonly (readonly [string, string])[] };

/** A glob of printable ASCII with no `/` and no backslash, as tokens; `null` when it holds a bracket expression this writer does not evaluate. */
function parseGlob(pat: string): GlobToken[] | null {
  const out: GlobToken[] = [];
  const special = (j: number): boolean => pat[j] === "[" && (pat[j + 1] === ":" || pat[j + 1] === "=" || pat[j + 1] === ".");
  for (let i = 0; i < pat.length; i++) {
    const c = pat[i]!;
    if (c === "*") { if (out.at(-1)?.kind !== "star") out.push({ kind: "star" }); continue; }
    if (c === "?") { out.push({ kind: "any" }); continue; }
    if (c !== "[") { out.push({ kind: "set", negated: false, ranges: [[c, c]] }); continue; }
    let j = i + 1;
    const negated = pat[j] === "!" || pat[j] === "^";
    if (negated) j += 1;
    const ranges: [string, string][] = [];
    let prev: string | null = null;
    for (let first = true; ; first = false) {
      if (j >= pat.length) return null; // unterminated
      const m = pat[j]!;
      if (m === "]" && !first) break;
      if (special(j)) return null;
      if (m === "-" && prev !== null && j + 1 < pat.length && pat[j + 1] !== "]") {
        if (special(j + 1)) return null;
        ranges.push([prev, pat[j + 1]!]);
        prev = null;
        j += 2;
      } else { ranges.push([m, m]); prev = m; j += 1; }
    }
    out.push({ kind: "set", negated, ranges });
    i = j;
  }
  return out;
}

/** Whether the tokens from `ti` match `text` from `si` to its end, ignoring case. `text` is lower case. */
function globMatches(glob: readonly GlobToken[], ti: number, text: string, si: number): boolean {
  if (ti === glob.length) return si === text.length;
  const tok = glob[ti]!;
  if (tok.kind === "star") {
    for (let k = si; k <= text.length; k++) if (globMatches(glob, ti + 1, text, k)) return true;
    return false;
  }
  if (si >= text.length) return false;
  if (tok.kind === "set") {
    const c = text[si]!, up = c.toUpperCase();
    const inside = tok.ranges.some(([lo, hi]) => (lo <= c && c <= hi) || (lo <= up && up <= hi));
    if (inside === tok.negated) return false;
  }
  return globMatches(glob, ti + 1, text, si + 1);
}

/** A `receipt.relocated` warning (spec §5 "Say why"): the cause, what to do, and what it applies to. */
type Relocated = NonNullable<Location["warning"]>;

/**
 * A fallback's explanation. The causes and their words are the core's (place.rs), so the three
 * writers say the same thing: `problem` is the cause and its consequence, `remedy` the lever and the
 * alternative of leaving the receipt where it went, `remedy_target` the path the lever applies to.
 */
function relocated(why: string, fix: string, target?: string): Relocated {
  return { code: "receipt.relocated", problem: `${why}, so the receipt went to the state directory`, remedy: `${fix}, or leave the receipt where it went`, ...(target === undefined ? {} : { remedy_target: target }) };
}

/** A cause thrown out of the repository location's steps, to be reported and not to stop the run. */
class Relocation extends Error { constructor(readonly warning: Relocated) { super(warning.problem); } }

const FIX_IGNORE = "make .parley-vous/.gitignore a line consisting of * with no negation that can match receipts";

/**
 * §5.2: `.parley-vous/.gitignore` containing `*`, create-if-absent and never overwrite. The file is
 * written whole to a temporary name and linked into place, so no process can read it empty. The
 * temporary file is created exclusively and removed only when this call made it. Throws a
 * `Relocation` saying why when the file is not ours to rely on: a user's file (no line `*`, or a
 * negation that can re-include `receipts/`, flyingrobots/parley#109), a symbolic link (git does not
 * read one), or one that cannot be read or made.
 */
function hygiene(parleyDir: string, nonce: string): void {
  try { mkdirSync(parleyDir, { recursive: true }); } catch {
    let isFile = false;
    try { isFile = !statSync(parleyDir).isDirectory(); } catch { /* a link that does not resolve, or absent */ }
    throw new Relocation(isFile
      ? relocated(`${parleyDir} is not a directory`, "remove or rename it so .parley-vous can be a directory", parleyDir)
      : relocated(`${parleyDir} could not be used as a directory (a link that does not resolve, a read-only directory or no permission)`, "make .parley-vous a writable directory", parleyDir));
  }
  const file = join(parleyDir, ".gitignore");
  const notCreated = (what: string) => new Relocation(relocated(`${file} could not be created (${what})`, "make .parley-vous writable on a filesystem that has hard links", file));
  const unreadable = () => new Relocation(relocated(`${file} could not be read (a directory, a link that does not resolve, or no permission)`, "make .parley-vous/.gitignore a readable file consisting of *", file));
  if (!existsSync(file)) {
    const tmp = join(parleyDir, `.gitignore.${nonce}.tmp`);
    let fd: number;
    try { fd = openSync(tmp, "wx"); } catch (e) {
      throw notCreated((e as NodeJS.ErrnoException).code === "EEXIST" ? `the temporary file ${tmp} it is made from is already there and is not this run's` : "the temporary file or its hard link could not be made: no permission, or a filesystem without hard links");
    }
    // From here the temporary file is this call's, and only this call's is removed.
    try {
      try { writeSync(fd, "*\n"); } finally { closeSync(fd); }
      try { linkSync(tmp, file); } catch (e) { if ((e as NodeJS.ErrnoException).code !== "EEXIST") throw e; /* taken: the read below decides */ }
    } catch {
      throw notCreated("the temporary file or its hard link could not be made: no permission, or a filesystem without hard links");
    } finally { unlinkSafe(tmp); }
  }
  let text: string;
  try { text = readFileSync(file, "utf8"); } catch { throw unreadable(); }
  // Git does not read a `.gitignore` that is a symbolic link (it reports "Too many levels of symbolic
  // links" and ignores the file), so a link is never the writer's own, whatever it points to.
  if (lstatSync(file).isSymbolicLink()) throw new Relocation(relocated(`${file} is a symbolic link, which git does not read as a .gitignore, so it cannot be relied on to keep receipts out of git add`, "replace .parley-vous/.gitignore with a regular file consisting of *", file));
  // A line ends at a newline, and git strips a CR before it, and at the end of the file where no
  // newline follows: `*\r` is the line `*`.
  const lines = text.split("\n").map((l) => (l.endsWith("\r") ? l.slice(0, -1) : l));
  const user = (why: string) => new Relocation(relocated(`${why}, so it is a user's file and was left alone`, FIX_IGNORE, file));
  if (!lines.includes("*")) throw user(`${file} exists without a line consisting of *`);
  const negation = lines.find(negationReachesReceipts);
  if (negation === undefined) return;
  if (!negation.startsWith("!")) throw user(`${file} has a line consisting of *, but also a line holding a NUL byte, which this writer cannot rule out as a negation that re-includes receipts/, where git add would stage a receipt`);
  throw user(`${file} has a line consisting of *, but its negation ${negation} can re-include receipts/, or cannot be evaluated by this writer and so counts as one that can; git add would then stage a receipt`);
}

function reserve(receiptDir: string, run: string): { receiptPath: string; fd: number } {
  mkdirSync(receiptDir, { recursive: true });
  const receiptPath = join(receiptDir, `${run}.jsonl`);
  return { receiptPath, fd: openSync(receiptPath, "wx") };
}

export function chooseLocation(opts: { cwd: string; run: string; env: Record<string, string | undefined>; home?: string; secrets?: ReadonlySet<string> }): Location | LocationFailure {
  const cwd = resolve(opts.cwd);
  const secrets = opts.secrets ?? new Set<string>();
  let warning: Location["warning"];
  const parley = join(cwd, ".parley-vous");
  const repoDir = join(parley, "receipts");
  // Every name this run puts on disk there, not only the receipt's.
  if ([join(repoDir, `${opts.run}.jsonl`), join(parley, ".gitignore"), join(parley, `.gitignore.${opts.run}.tmp`)].some((p) => carriesSecret(p, secrets))) {
    warning = relocated("a file the writer would create under the working directory would have a name carrying a declared secret value", "run from a directory whose path does not contain the secret");
  } else {
    try {
      hygiene(parley, opts.run);
      try { mkdirSync(repoDir, { recursive: true }); } catch { throw new Relocation(relocated(`${repoDir} could not be used as a directory (a link that does not resolve, or no permission)`, "make .parley-vous/receipts a writable directory", repoDir)); }
      const receiptPath = join(repoDir, `${opts.run}.jsonl`);
      let fd: number;
      try { fd = openSync(receiptPath, "wx"); } catch { throw new Relocation(relocated(`${receiptPath} could not be created (the name is taken, a link that does not resolve, or no permission)`, "make .parley-vous/receipts writable", receiptPath)); }
      return { where: "repo", receiptDir: repoDir, receiptPath, fd };
    } catch (e) {
      warning = e instanceof Relocation ? e.warning : relocated(`${parley} could not be used`, "make .parley-vous a writable directory", parley);
    }
  }
  let stateDir: string;
  try { stateDir = stateReceiptDir(cwd, opts.env, opts.home); } catch { return unwritable(cwd); }
  if (carriesSecret(join(stateDir, `${opts.run}.jsonl`), secrets)) {
    return { code: "startup.secret_in_path", problem: "every receipt location this writer can choose has a path carrying a declared secret value; no receipt path can be printed without disclosing it", remedy: "set XDG_STATE_HOME to an absolute path that does not contain the secret, or do not pass that value as a declared secret" };
  }
  try {
    return { where: "state", receiptDir: stateDir, ...reserve(stateDir, opts.run), ...(warning ? { warning } : {}) };
  } catch {
    return unwritable(cwd);
  }
}

function unwritable(cwd: string): LocationFailure {
  return { code: "startup.receipt_unwritable", problem: `No writable receipt location: ${join(cwd, ".parley-vous")} is not usable and the state directory is not writable`, remedy: "make .parley-vous writable or set XDG_STATE_HOME to a writable absolute path" };
}

export function isLocationFailure(l: Location | LocationFailure): l is LocationFailure { return "code" in l; }

const strictUtf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

function realpathSafe(p: string): string {
  try {
    return strictUtf8.decode(realpathSync.native(p, { encoding: "buffer" }));
  } catch {
    return p;
  }
}
function unlinkSafe(p: string): void { try { unlinkSync(p); } catch { /* already gone */ } }

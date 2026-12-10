// The runner of the conformance corpus of RFC 0001's section 8 (flyingrobots/parley-vous#558,
// task T2). See conformance/og/README.md for the layout, the index and the rule every owning task
// follows.
//
// The index (`conformance/og/index.jsonl`) is data: one row for each case from OG-01 to OG-64, with
// its set, its one owner and the named portions other tasks own. It holds no state. The runner
// finds every `fixture.json` under the corpus, gives each to every artifact the fixture names, and
// computes from what it observed one result for each case (and each portion) and artifact, and
// each one's state: absent, failing or passing.
//
// Usage: bun run conformance [--phase development|integration] [--human]
//
// Output is JSON Lines on stdout, one line per event, each stamped with `_schema` (tooling output,
// not a protocol message; `scripts/conformance.schema.json`). In the `development` phase, the only
// phase before T17, the run fails only on a problem with the index or a fixture: an absent or a
// failing fixture does not fail it. In the `integration` phase, which T17 turns on, an absent or
// failing fixture of a gate case or a gate portion fails it too; a deferred capability case or half
// never does. Exit 0 when the run passed, 1 when it did not, 2 on a usage error.
//
// The Rust reader is run through the built `parley-vous` command named by `PARLEY_VOUS_CLI`
// (`cargo build -p parley-vous --bin parley-vous`); without it the Rust results are `unavailable`.
// A reader that cannot be started is `unavailable`; one that starts and does not answer cleanly
// (a nonzero status, a signal, a refusal or a decline) makes the fixture `failing`, and nothing it
// printed is scored. Each read's temporary store and state directories are removed after it.
import { spawnSync } from "node:child_process";
import { chmodSync, closeSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";
import { queryReceipts } from "../packages/parley-vous/src/read/index.ts";

export const OUTPUT_SCHEMA = { id: "parley-vous.tooling.conformance", version: "1.0.0" } as const;

/** The owner of a capability-only case or half, and of OG-54 (ruled 2026-12-09). */
export const DEFERRED = "unassigned (deferred)";

/** The artifacts the runner gives fixtures to. T17's applicability matrix adds the others. */
export const ARTIFACTS = ["ts-reader", "rust-reader"] as const;
export type Artifact = (typeof ARTIFACTS)[number];

export type Phase = "development" | "integration";
export type CaseSet = "gate" | "capability";
export type State = "absent" | "failing" | "passing";
export type Result = "absent" | "passing" | "failing" | "unavailable" | "not_applicable";

export interface Deferral { readonly reason: string; readonly activation: string }
export interface Observer { readonly task: string; readonly issue: string; readonly observes: string }
export interface Portion {
  readonly name: string;
  readonly owner: string;
  readonly issue?: string;
  readonly set: CaseSet;
  readonly path: string;
  readonly deferral?: Deferral;
  readonly note?: string;
}
export interface IndexRow {
  readonly case: string;
  readonly set: CaseSet;
  readonly rows: readonly string[];
  readonly owner: string;
  readonly issue?: string;
  readonly deferral?: Deferral;
  readonly path: string;
  readonly observers?: readonly Observer[];
  readonly portions?: readonly Portion[];
  readonly note?: string;
}

export interface Expectation { readonly member: string; readonly equals: unknown; readonly order?: "any"; readonly because: string }
export interface Fixture {
  readonly case: string;
  readonly portion?: string;
  readonly name: string;
  readonly kind: string;
  readonly artifacts: readonly Artifact[];
  readonly store?: { readonly receipts: readonly { readonly file: string; readonly access: "readable" | "refuses_open" }[] };
  readonly read?: { readonly view: string; readonly window: { readonly axis: string; readonly from: number; readonly to: number }; readonly budget: { readonly records: number } };
  readonly expected: { readonly lens: readonly Expectation[] };
}

export type Observation =
  | { readonly status: "observed"; readonly lens: Record<string, unknown>; readonly warnings: readonly string[] }
  | { readonly status: "unavailable"; readonly detail: string }
  /** The artifact ran and did not answer cleanly; nothing it printed is scored. */
  | { readonly status: "failed"; readonly detail: string };
/** Gives one fixture, held in `dir`, to one artifact. */
export type Adapter = (fixture: Fixture, dir: string, env: Record<string, string | undefined>) => Promise<Observation>;
/** The adapters by fixture kind, then by artifact. */
export type Adapters = Record<string, Partial<Record<Artifact, Adapter>>>;

type Unit = { readonly case: string; readonly portion?: string };
export type Line =
  | { event: "index.problem"; problem: string }
  | (Unit & { event: "observed"; fixture: string; artifact: Artifact; lens: Record<string, unknown>; warnings: string[] })
  | (Unit & { event: "member"; fixture: string; artifact: Artifact; member: string; verdict: "match" | "differ" | "absent"; expected: unknown; observed?: unknown })
  | (Unit & { event: "fixture"; fixture: string; artifact: Artifact; verdict: "passing" | "failing" | "unavailable"; detail?: string })
  | (Unit & { event: "result"; artifact: Artifact; result: Result })
  | (Unit & { event: "case"; set: CaseSet; owner: string; issue?: string; path: string; state: State })
  | { event: "summary"; phase: Phase; cases: number; units: number; absent: number; failing: number; passing: number; problems: number; passed: boolean };
type Stamped = Line & { _schema: typeof OUTPUT_SCHEMA };

const CASE_ID = /^OG-(\d{2})$/;
const TASK = /^T\d+[a-z]?\d*$/;
const ISSUE = /^flyingrobots\/parley-vous#\d+$/;
const ROW_KEYS = new Set(["case", "set", "rows", "owner", "issue", "deferral", "path", "observers", "portions", "note"]);
const PORTION_KEYS = new Set(["name", "owner", "issue", "set", "path", "deferral", "note"]);
export const CORPUS = "conformance/og";

/** Reads the index, one JSON object per line, with a problem for each line that is not one. */
export function readIndex(path: string, label = path): { rows: IndexRow[]; problems: string[] } {
  const rows: IndexRow[] = [];
  const problems: string[] = [];
  let text: string;
  try { text = readFileSync(path, "utf8"); } catch (e) { return { rows, problems: [`${label}: cannot be read: ${(e as Error).message}`] }; }
  text.split("\n").forEach((l, i) => {
    if (l.trim() === "") return;
    let v: unknown;
    try { v = JSON.parse(l); } catch (e) { problems.push(`${label}, line ${i + 1}: not JSON: ${(e as Error).message}`); return; }
    if (v === null || typeof v !== "object" || Array.isArray(v)) { problems.push(`${label}, line ${i + 1}: not a JSON object`); return; }
    rows.push(v as IndexRow);
  });
  return { rows, problems };
}

/** Reads the index, and throws on the first line that is not a JSON object. */
export function loadIndex(path: string): IndexRow[] {
  const { rows, problems } = readIndex(path);
  if (problems.length > 0) throw new Error(problems.join("\n"));
  return rows;
}

/** The owner rules every case and portion keeps; one problem per broken rule. */
function ownerProblems(where: string, unit: { set: unknown; owner: unknown; issue?: unknown; deferral?: Deferral | undefined }): string[] {
  const out: string[] = [];
  if (unit.set !== "gate" && unit.set !== "capability") out.push(`${where}: set must be gate or capability`);
  if (unit.owner === DEFERRED) {
    if (unit.set === "gate") out.push(`${where}: a gate case or gate portion requires an owning task`);
    if (unit.issue !== undefined) out.push(`${where}: a deferred owner names no issue`);
    if (typeof unit.deferral?.reason !== "string" || unit.deferral.reason.trim() === "") out.push(`${where}: a deferred owner needs its deferral reason`);
    if (typeof unit.deferral?.activation !== "string" || unit.deferral.activation.trim() === "") out.push(`${where}: a deferred owner needs its activation condition`);
  } else {
    if (typeof unit.owner !== "string" || !TASK.test(unit.owner)) out.push(`${where}: owner must be a task id or "${DEFERRED}"`);
    if (unit.set === "capability") out.push(`${where}: a capability case has no task: its owner is "${DEFERRED}"`);
    if (typeof unit.issue !== "string" || !ISSUE.test(unit.issue)) out.push(`${where}: an owning task is named by its issue`);
    if (unit.deferral !== undefined) out.push(`${where}: only a deferred owner carries a deferral`);
  }
  return out;
}

/** Checks the index's form. With `complete`, also that it holds OG-01 to OG-64 exactly, in order. */
export function validateIndex(rows: readonly IndexRow[], opts: { complete?: boolean } = {}): string[] {
  const out: string[] = [];
  const seen = new Set<string>();
  rows.forEach((r, i) => {
    const where = typeof r.case === "string" ? r.case : `row ${i + 1}`;
    for (const key of Object.keys(r)) {
      if (key === "state") out.push(`${where}: a state is computed by the runner and is never written in the index`);
      else if (!ROW_KEYS.has(key)) out.push(`${where}: unknown member ${key}`);
    }
    if (typeof r.case !== "string" || !CASE_ID.test(r.case)) out.push(`${where}: case must be OG-NN`);
    if (seen.has(r.case)) out.push(`${where}: listed twice`);
    seen.add(r.case);
    if (r.path !== `${CORPUS}/${r.case}`) out.push(`${where}: path must be ${CORPUS}/${r.case}`);
    if (!Array.isArray(r.rows) || r.rows.some((x) => !/^F\d+$/.test(x))) out.push(`${where}: rows must list rows of the traceability matrix`);
    out.push(...ownerProblems(where, r));
    for (const o of r.observers ?? []) {
      if (!TASK.test(o.task) || !ISSUE.test(o.issue) || typeof o.observes !== "string" || o.observes === "") out.push(`${where}: an observer names its task, its issue and what it observes`);
      if (o.task === r.owner) out.push(`${where}: the owner is not also an observer`);
    }
    const names = new Set<string>();
    for (const p of r.portions ?? []) {
      const at = `${where}, portion ${p.name}`;
      for (const key of Object.keys(p)) {
        if (key === "state") out.push(`${at}: a state is computed by the runner and is never written in the index`);
        else if (!PORTION_KEYS.has(key)) out.push(`${at}: unknown member ${key}`);
      }
      if (typeof p.name !== "string" || p.name === "") out.push(`${where}: a portion has a name`);
      if (names.has(p.name)) out.push(`${at}: named twice`);
      names.add(p.name);
      const caseDir = typeof p.path === "string" && p.path.startsWith(`${CORPUS}/`) ? p.path.slice(CORPUS.length + 1).split("/")[0] ?? "" : "";
      if (!CASE_ID.test(caseDir)) out.push(`${at}: path must be under a case directory`);
      out.push(...ownerProblems(at, p));
    }
  });
  if (opts.complete) {
    const want = Array.from({ length: 64 }, (_, i) => `OG-${String(i + 1).padStart(2, "0")}`);
    const got = rows.map((r) => r.case);
    if (got.join(",") !== want.join(",")) out.push("the index must list every case from OG-01 to OG-64 exactly once, in order");
  }
  return out;
}

const within = (path: string, dir: string) => path === dir || path.startsWith(dir + "/");

/** Every `fixture.json` under `dir`, as paths relative to `root`, in sorted order. */
function fixtureFiles(root: string, dir: string): string[] {
  const abs = join(root, dir);
  if (!existsSync(abs)) return [];
  const out: string[] = [];
  const walk = (d: string) => {
    for (const name of readdirSync(d).sort()) {
      const p = join(d, name);
      if (statSync(p).isDirectory()) walk(p);
      else if (name === "fixture.json") out.push(relative(root, p).split(sep).join("/"));
    }
  };
  walk(abs);
  return out;
}

/** The value at a dotted member path, or `undefined` when a step is missing. */
function memberAt(obj: unknown, path: string): unknown {
  let cur: unknown = obj;
  for (const step of path.split(".")) {
    if (cur === null || typeof cur !== "object" || !(step in (cur as object))) return undefined;
    cur = (cur as Record<string, unknown>)[step];
  }
  return cur;
}

/** JSON text with every object's members sorted, so equal values compare equal. */
function canonical(v: unknown): string {
  if (Array.isArray(v)) return `[${v.map(canonical).join(",")}]`;
  if (v !== null && typeof v === "object") {
    return `{${Object.keys(v).sort().map((k) => `${JSON.stringify(k)}:${canonical((v as Record<string, unknown>)[k])}`).join(",")}}`;
  }
  return JSON.stringify(v);
}

function matches(e: Expectation, observed: unknown): boolean {
  if (e.order === "any" && Array.isArray(e.equals) && Array.isArray(observed)) {
    const a = e.equals.map(canonical).sort();
    const b = observed.map(canonical).sort();
    return a.length === b.length && a.every((x, i) => x === b[i]);
  }
  return canonical(e.equals) === canonical(observed);
}

// ---- the adapters for `read.lens` ------------------------------------------------------------

const ASKER = "parley-conformance";

/** A fixture's store on disk; `dispose` restores the file modes and removes both directories. */
interface Store { readonly cwd: string; readonly state: string; dispose(): void }

/**
 * Builds the fixture's store in fresh directories: its receipts under `.parley-vous/receipts`,
 * each one the fixture says refuses to open made unreadable, and a state directory. Returns the
 * store, or why it cannot be built here. Nothing it made is left behind once the store is
 * disposed, and nothing at all when it cannot be built.
 */
function materialize(fixture: Fixture, dir: string): Store | { unavailable: string } {
  const made: string[] = [];
  const locked: string[] = [];
  const dispose = () => {
    for (const p of locked) { try { chmodSync(p, 0o644); } catch { /* already gone */ } }
    for (const d of made) rmSync(d, { recursive: true, force: true });
  };
  try {
    const cwd = mkdtempSync(join(tmpdir(), "og-store-"));
    made.push(cwd);
    const state = mkdtempSync(join(tmpdir(), "og-state-"));
    made.push(state);
    const receipts = join(cwd, ".parley-vous", "receipts");
    mkdirSync(receipts, { recursive: true });
    for (const r of fixture.store?.receipts ?? []) {
      const to = join(receipts, r.file.split("/").pop()!);
      writeFileSync(to, readFileSync(join(dir, r.file)));
      if (r.access === "refuses_open") {
        chmodSync(to, 0o000);
        locked.push(to);
        let opened = false;
        try { closeSync(openSync(to, "r")); opened = true; } catch { /* refused, as the fixture needs */ }
        if (opened) {
          dispose();
          return { unavailable: "the operating system opened a file made unreadable (the run has privileges that ignore file modes), so the fault the fixture needs cannot be made here" };
        }
      }
    }
    return { cwd, state, dispose };
  } catch (e) {
    dispose();
    throw e;
  }
}

const parseLines = (text: string) => text.split("\n").filter((l) => l.trim() !== "").map((l) => JSON.parse(l) as Record<string, unknown>);

/**
 * The lens line a read printed and the codes of the warnings on its own run. The store's temporary
 * path is replaced by `<store>`, so an observation names no machine-local path and two runs compare.
 */
function observe(stdout: readonly Record<string, unknown>[], stderr: readonly Record<string, unknown>[], cwd: string, missing: string): Observation {
  const lens = stdout.find((l) => l.event === "lens");
  if (!lens) return { status: "unavailable", detail: missing };
  const paths = [realpathSync(cwd), cwd].sort((a, b) => b.length - a.length);
  let text = JSON.stringify(lens);
  for (const p of paths) text = text.split(JSON.stringify(p).slice(1, -1)).join("<store>");
  const warnings = [...stdout, ...stderr].filter((l) => l.event === "warning").map((l) => String(l.code));
  return { status: "observed", lens: JSON.parse(text) as Record<string, unknown>, warnings };
}

const tsReader: Adapter = async (fixture, dir) => {
  const store = materialize(fixture, dir);
  if ("unavailable" in store) return { status: "unavailable", detail: store.unavailable };
  try {
    const read = fixture.read!;
    const stdout: string[] = [];
    const stderr: string[] = [];
    const outcome = await queryReceipts(
      { asker: { tool: ASKER }, view: read.view, window: { from: read.window.from, to: read.window.to }, budget: { records: read.budget.records } },
      { cwd: store.cwd, env: { XDG_STATE_HOME: store.state }, stdout: { write: (l) => { stdout.push(l); } }, stderr: { write: (l) => { stderr.push(l); } } },
    );
    if (outcome.refused) return { status: "failed", detail: `the reader refused the read: ${outcome.refusals.map((r) => r.code).join(", ")}` };
    if (outcome.declined) return { status: "failed", detail: `the reader declined the read: ${outcome.decline.problem}` };
    return observe(parseLines(stdout.join("\n")), parseLines(stderr.join("\n")), store.cwd, "the read wrote no lens line");
  } finally {
    store.dispose();
  }
};

const rustReader: Adapter = async (fixture, dir, env) => {
  const cli = env.PARLEY_VOUS_CLI;
  if (!cli) return { status: "unavailable", detail: "PARLEY_VOUS_CLI names no built parley-vous command" };
  if (!existsSync(cli)) return { status: "unavailable", detail: "PARLEY_VOUS_CLI names a file that does not exist" };
  const store = materialize(fixture, dir);
  if ("unavailable" in store) return { status: "unavailable", detail: store.unavailable };
  try {
    const read = fixture.read!;
    const args = ["query", "--asker", ASKER, "--view", read.view, "--from", String(read.window.from), "--to", String(read.window.to), "--records", String(read.budget.records)];
    const child = spawnSync(resolve(cli), args, { cwd: store.cwd, env: { PATH: process.env.PATH ?? "", HOME: store.state, XDG_STATE_HOME: store.state }, encoding: "utf8" });
    // A command that could not be started was not run: the artifact is unavailable here. One that
    // started and did not finish cleanly (killed by a signal, or any status but 0) failed the read,
    // so whatever lens it printed first is not scored: the fixture fails. A read the fixture expects
    // to answer exits 0 (docs/topics/parley-read/core-cli.md, Table 3).
    if (child.error) return { status: "unavailable", detail: `the command could not be run: ${child.error.message}` };
    if (child.signal) return { status: "failed", detail: `the command was killed by ${child.signal}` };
    if (child.status !== 0) return { status: "failed", detail: `the command exited with status ${String(child.status)}` };
    return observe(parseLines(child.stdout ?? ""), parseLines(child.stderr ?? ""), store.cwd, "the command wrote no lens line (status 0)");
  } finally {
    store.dispose();
  }
};

export const ADAPTERS: Adapters = { "read.lens": { "ts-reader": tsReader, "rust-reader": rustReader } };

// ---- the run ---------------------------------------------------------------------------------

export interface RunOptions {
  /** The repository root the index's paths are relative to. */
  readonly root?: string;
  /** The index's rows; read from `<root>/conformance/og/index.jsonl` when not given. */
  readonly rows?: readonly IndexRow[];
  readonly phase?: Phase;
  readonly adapters?: Adapters;
  /** The environment the adapters read (`PARLEY_VOUS_CLI`). */
  readonly env?: Record<string, string | undefined>;
}

export async function run(opts: RunOptions = {}): Promise<Line[]> {
  const root = opts.root ?? ".";
  const phase = opts.phase ?? "development";
  const adapters = opts.adapters ?? ADAPTERS;
  const env = opts.env ?? process.env;
  const out: Line[] = [];
  let problems = 0;
  const problem = (p: string) => { problems++; out.push({ event: "index.problem", problem: p }); };

  let rows: readonly IndexRow[];
  if (opts.rows) rows = opts.rows;
  else {
    const read = readIndex(join(root, CORPUS, "index.jsonl"), `${CORPUS}/index.jsonl`);
    for (const p of read.problems) problem(p);
    rows = read.rows;
  }
  for (const p of validateIndex(rows, { complete: opts.rows === undefined })) problem(p);
  for (const r of rows) if (!existsSync(join(root, r.path))) problem(`${r.case}: its directory ${r.path} does not exist`);

  // Every fixture, attributed to its case and portion by what it declares, and checked to lie there.
  type Held = { file: string; fixture: Fixture; unit: Unit };
  const byUnit = new Map<string, Held[]>();
  const key = (u: Unit) => `${u.case}\u0000${u.portion ?? ""}`;
  const invalid = new Set<string>();
  for (const file of fixtureFiles(root, CORPUS)) {
    let fixture: Fixture;
    try { fixture = JSON.parse(readFileSync(join(root, file), "utf8")) as Fixture; } catch (e) { problem(`${file}: not JSON: ${(e as Error).message}`); continue; }
    const r = rows.find((x) => x.case === fixture.case);
    if (!r) { problem(`${file}: names case ${String(fixture.case)}, which the index does not list`); continue; }
    if (fixture.portion !== undefined) {
      const p = r.portions?.find((x) => x.name === fixture.portion);
      if (!p) { problem(`${file}: names portion ${fixture.portion}, which ${r.case} does not have`); continue; }
      if (!within(file, p.path)) { problem(`${file}: is not under ${p.path}, the path of ${r.case}'s portion ${p.name}`); continue; }
    } else {
      if (!within(file, r.path)) { problem(`${file}: names case ${r.case} but is not under ${r.path}`); continue; }
      const under = (r.portions ?? []).find((p) => within(file, p.path));
      if (under) { problem(`${file}: is under ${under.path}, the path of ${r.case}'s portion ${under.name}, and names no portion`); continue; }
    }
    const unit: Unit = fixture.portion === undefined ? { case: r.case } : { case: r.case, portion: fixture.portion };
    // A fixture placed in a case that cannot be run is a problem, and it keeps its case or portion
    // from passing: a fixture that gives no verdict must not leave another one's verdict to speak alone.
    const refuse = (why: string) => { problem(`${file}: ${why}`); invalid.add(key(unit)); };
    if (!Array.isArray(fixture.artifacts) || fixture.artifacts.length === 0) { refuse(`names no artifact; it must name at least one of ${ARTIFACTS.join(", ")}`); continue; }
    if (fixture.artifacts.some((a) => !(ARTIFACTS as readonly string[]).includes(a))) { refuse(`artifacts must be among ${ARTIFACTS.join(", ")}`); continue; }
    if (!adapters[fixture.kind]) { refuse(`no adapter runs fixtures of kind ${String(fixture.kind)}`); continue; }
    if (!Array.isArray(fixture.expected?.lens) || fixture.expected.lens.length === 0) { refuse("states no expected result"); continue; }
    const list = byUnit.get(key(unit)) ?? [];
    list.push({ file, fixture, unit });
    byUnit.set(key(unit), list);
  }

  let units = 0, absent = 0, failing = 0, passing = 0, gateShort = 0;
  for (const r of rows) {
    const all: { unit: Unit; set: CaseSet; owner: string; issue?: string; path: string }[] = [
      { unit: { case: r.case }, set: r.set, owner: r.owner, ...(r.issue ? { issue: r.issue } : {}), path: r.path },
      ...(r.portions ?? []).map((p) => ({ unit: { case: r.case, portion: p.name }, set: p.set, owner: p.owner, ...(p.issue ? { issue: p.issue } : {}), path: p.path })),
    ];
    for (const u of all) {
      units++;
      const held = byUnit.get(key(u.unit)) ?? [];
      const verdicts = new Map<Artifact, ("passing" | "failing" | "unavailable")[]>();
      for (const h of held) {
        const dir = join(root, dirname(h.file));
        for (const artifact of h.fixture.artifacts) {
          const adapter = adapters[h.fixture.kind]?.[artifact];
          const observation: Observation = adapter
            ? await adapter(h.fixture, dir, env).catch((e: unknown) => ({ status: "unavailable" as const, detail: `the adapter failed: ${(e as Error).message}` }))
            : { status: "unavailable", detail: `no adapter runs ${h.fixture.kind} in ${artifact}` };
          let verdict: "passing" | "failing" | "unavailable";
          if (observation.status === "unavailable") {
            verdict = "unavailable";
            out.push({ ...h.unit, event: "fixture", fixture: h.file, artifact, verdict, detail: observation.detail });
          } else if (observation.status === "failed") {
            verdict = "failing";
            out.push({ ...h.unit, event: "fixture", fixture: h.file, artifact, verdict, detail: observation.detail });
          } else {
            out.push({ ...h.unit, event: "observed", fixture: h.file, artifact, lens: observation.lens, warnings: [...observation.warnings] });
            let all = true;
            for (const e of h.fixture.expected.lens) {
              const observed = memberAt(observation.lens, e.member);
              const v = observed === undefined ? "absent" : matches(e, observed) ? "match" : "differ";
              if (v !== "match") all = false;
              out.push({ ...h.unit, event: "member", fixture: h.file, artifact, member: e.member, verdict: v, expected: e.equals, ...(observed === undefined ? {} : { observed }) });
            }
            verdict = all ? "passing" : "failing";
            out.push({ ...h.unit, event: "fixture", fixture: h.file, artifact, verdict });
          }
          verdicts.set(artifact, [...(verdicts.get(artifact) ?? []), verdict]);
        }
      }
      for (const artifact of ARTIFACTS) {
        const vs = verdicts.get(artifact);
        const result: Result = held.length === 0 ? (invalid.has(key(u.unit)) ? "failing" : "absent")
          : !vs ? "not_applicable"
          : vs.includes("failing") ? "failing"
          : vs.includes("unavailable") ? "unavailable"
          : "passing";
        out.push({ ...u.unit, event: "result", artifact, result });
      }
      const flat = [...verdicts.values()].flat();
      const state: State = invalid.has(key(u.unit)) ? "failing"
        : held.length === 0 ? "absent"
        : flat.length > 0 && flat.every((v) => v === "passing") ? "passing"
        : "failing";
      if (state === "absent") absent++; else if (state === "failing") failing++; else passing++;
      if (u.set === "gate" && state !== "passing") gateShort++;
      out.push({ ...u.unit, event: "case", set: u.set, owner: u.owner, ...(u.issue ? { issue: u.issue } : {}), path: u.path, state });
    }
  }
  const passed = problems === 0 && (phase === "development" || gateShort === 0);
  out.push({ event: "summary", phase, cases: rows.length, units, absent, failing, passing, problems, passed });
  return out;
}

export function stamp(l: Line): Stamped { return { ...l, _schema: OUTPUT_SCHEMA }; }

function human(lines: readonly Line[]): string {
  const out: string[] = [];
  for (const l of lines) {
    if (l.event === "index.problem") out.push(`problem: ${l.problem}`);
    else if (l.event === "case") out.push(`${l.case}${l.portion ? ` (${l.portion})` : ""}\t${l.set}\t${l.owner}${l.issue ? ` ${l.issue}` : ""}\t${l.state}`);
    else if (l.event === "member" && l.verdict !== "match") out.push(`  ${l.artifact} ${l.fixture} ${l.member}: ${l.verdict}, expected ${JSON.stringify(l.expected)}${l.observed === undefined ? "" : `, observed ${JSON.stringify(l.observed)}`}`);
    else if (l.event === "fixture" && l.detail !== undefined) out.push(`  ${l.artifact} ${l.fixture}: ${l.verdict}: ${l.detail}`);
    else if (l.event === "summary") out.push(`${l.phase}: ${l.cases} cases, ${l.units} units: ${l.passing} passing, ${l.failing} failing, ${l.absent} absent; ${l.problems} problems; ${l.passed ? "passed" : "FAILED"}`);
  }
  return out.join("\n") + "\n";
}

if (import.meta.main) {
  const args = process.argv.slice(2);
  let phase: Phase = "development";
  let asHuman = false;
  for (let i = 0; i < args.length; i++) {
    const a = args[i];
    if (a === "--human") asHuman = true;
    else if (a === "--phase" && (args[i + 1] === "development" || args[i + 1] === "integration")) phase = args[++i] as Phase;
    else { process.stderr.write(`usage: bun run conformance [--phase development|integration] [--human]\n`); process.exit(2); }
  }
  const lines = await run({ phase });
  process.stdout.write(asHuman ? human(lines) : lines.map((l) => JSON.stringify(stamp(l))).join("\n") + "\n");
  const summary = lines[lines.length - 1];
  process.exit(summary?.event === "summary" && summary.passed ? 0 : 1);
}

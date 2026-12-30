#!/usr/bin/env bun
// Release eligibility (flyingrobots/parley#145). The rule this enforces, stated in
// docs/workflows/release-spec/README.md:
//
//   A stable Parley distribution MUST NOT embed, advertise, or emit a repository-owned protocol
//   schema identity unless that exact (id, version) has been released and resolves to its frozen
//   definition. Release checks MUST inspect the distributable artifact, and publication MUST be
//   bound to the checked candidate.
//
// Three phases. `development` reports each package's eligibility and refuses only an inconsistent
// source; `candidate` judges a release pull request, admitting the snapshots and the dated heading
// it adds; `publication` requires them at the baseline. The baseline is a git ref the candidate did
// not choose (`--base`, default the merge base with origin/main): released snapshots are compared
// with it, never only with the tree under test. On the default branch that merge base is HEAD, so
// `--frozen-since` names a second, earlier ref for the same comparison (flyingrobots/parley#153).
//
// This is repository tooling (see AGENTS.md): JSON Lines stamped `parley-vous.tooling.release_check`,
// schema beside the script, no run identity and no claim to the protocol. `--human` prints prose.
// Exit: 0 passed, 1 refused, 2 the check could not run.

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, relative, resolve } from "node:path";
import { exactJson } from "../packages/parley-vous/src/write/exact.ts";
import { readSchemaText, sameJsonValue } from "./json-value.ts";

export const OUTPUT_SCHEMA = { id: "parley-vous.tooling.release_check", version: "1.3.0" } as const;

export type Phase = "development" | "candidate" | "publication";
export const PHASES: readonly Phase[] = ["development", "candidate", "publication"];

export type Code =
  | "artifact.unreadable" | "inventory.unreadable" | "inventory.empty" | "inventory.declared_not_bundled"
  | "inventory.set_differs" | "inventory.types_differ"
  | "copy.stale" | "copy.inexact" | "toplevel.differs"
  | "schema.unreleased" | "release.heading_missing" | "release.heading_backdated" | "release.not_accepted" | "definition.differs" | "definition.unreadable"
  | "snapshot.modified" | "snapshot.deleted" | "snapshot.mismatched" | "baseline.unresolved"
  | "frozen_since.unresolved" | "frozen_since.not_ancestor"
  | "pin.malformed" | "pin.commit_missing" | "pin.unreachable" | "pin.content_differs" | "pin.bundle_differs";

/** What `development` refuses: an inconsistent source. Everything else it reports as a blocker. */
const INCONSISTENT: ReadonlySet<Code> = new Set<Code>([
  "artifact.unreadable", "inventory.unreadable", "inventory.empty", "inventory.declared_not_bundled",
  // One coherent set (flyingrobots/parley-vous#149, ADR 0001): a wrapper that is not the set its
  // core embeds, or that generation made, is inconsistent whatever its drafts.
  "inventory.set_differs", "inventory.types_differ",
  "copy.stale", "copy.inexact", "toplevel.differs", "snapshot.modified", "snapshot.deleted", "snapshot.mismatched", "pin.malformed",
  // A schema text that states no single exact value cannot be compared with anything (spec §4.5).
  "definition.unreadable",
  // A reference the caller named and the check cannot use is never passed over, whatever the phase.
  "frozen_since.unresolved", "frozen_since.not_ancestor",
]);

export interface Baseline {
  event: "release.baseline"; phase: Phase; base: string; commit: string | null; resolved: boolean; snapshots: number;
  /** The frozen-since reference as it was asked for, the commit it names and the snapshots there; null when none was given, or when it names no commit. */
  frozen_since: string | null; frozen_since_commit: string | null; frozen_since_snapshots: number | null;
}
export interface Refusal { event: "release.refusal"; phase: Phase; package: string | null; code: Code; problem: string; id?: string; version?: string; path?: string }
export interface PackageLine {
  event: "release.package"; phase: Phase; package: string; version: string | null; source: "tree" | "artifact"; path: string;
  /** The SHA-256 of the artifact's bytes; null for a source tree, which is not one file. */
  sha256: string | null;
  /** The commit the bundled schemas are pinned to. */
  pin: string | null;
  bundled: number; declared: number;
  /** No refusal names this package in this phase. */
  passed: boolean;
  /** `publication` would pass for it against this baseline. */
  eligible: boolean;
  /** The schema identities that stand between this package and a stable release, and why. */
  blocking: { id: string; version: string; code: Code }[];
  /** Whatever else does, by code. */
  blockers: Code[];
}
export interface Summary { event: "release.summary"; phase: Phase; passed: boolean; packages: number; eligible: string[]; not_eligible: string[]; refusals: number }
export interface Help { event: "release.help"; usage: string; intent: string; phases: Record<Phase, string>; exit: Record<"0" | "1" | "2", string> }
export interface Failure { event: "error"; code: string; problem: string }
export type Line = Baseline | Refusal | PackageLine | Summary | Help | Failure;

export interface Options {
  phase: Phase;
  /** The repository: where the snapshots, the changelog and the git history are. Default: the working directory. */
  repo?: string;
  /** The trusted baseline, a git ref. Default: the merge base of HEAD and origin/main. */
  base?: string;
  /**
   * A second reference, independent of `base`: every snapshot at it must be byte-identical here.
   * On the default branch the baseline is HEAD, so this is what compares a release with an earlier
   * commit (flyingrobots/parley#153). It must name an ancestor of HEAD.
   */
  frozenSince?: string;
  /** Packed artifacts to inspect in place of the source tree: npm tarballs, Rust `.crate` files, Python wheels and vendorable `.py` files. */
  artifacts?: string[];
}

/** The check could not run at all: a usage error, or a repository that is not one. */
export class CheckError extends Error {
  constructor(readonly code: string, problem: string) { super(problem); }
}

// ---- shared with scripts/schemas.test.ts: what the changelog and the snapshot tree say ----------

export interface Entries {
  unreleased: string;
  /** Every dated release entry, joined. */
  dated: string;
  /** The dated release entries one by one. `version` is what identifies a heading: its date and its text can be edited. */
  releases: { version: string; date: string; entry: string }[];
}
/** The `## [Unreleased]` entry and the dated release entries of a root `CHANGELOG.md`. */
export function changelogEntries(changelog: string): Entries {
  const unreleased = /^## \[Unreleased\]\n([\s\S]*?)(?=^## \[|(?![\s\S]))/m.exec(changelog)?.[1] ?? "";
  const releases = changelog.split(/^(?=## \[)/m).flatMap((entry) => {
    const m = /^## \[(\d+\.\d+\.\d+)\] — (\d{4}-\d{2}-\d{2})/.exec(entry);
    return m ? [{ version: m[1] ?? "", date: m[2] ?? "", entry }] : [];
  });
  return { unreleased, dated: releases.map((r) => r.entry).join("\n"), releases };
}
/** Whether a changelog entry names a schema version, in the form every entry uses: `` `id` version ``. */
export function names(entry: string, id: string, version: string): boolean {
  return new RegExp("`" + id.replace(/\./g, "\\.") + "` " + version.replace(/\./g, "\\.") + "\\b").test(entry);
}
/** Where a released version's snapshot lives (spec §4.6), relative to the repository root. */
export const snapshotPath = (id: string, version: string) => `schemas/released/${id}/${version}.schema.json`;
const SNAPSHOT = /^schemas\/released\/([^/]+)\/(\d+\.\d+\.\d+)\.schema\.json$/;

/**
 * The 19 snapshots released under the old `parley.*` ids, deleted by the owner's one-time exception
 * to the immutability of a released snapshot (docs/workflows/release-review, "The one-time
 * reinvention as Parley-vous"; flyingrobots/parley-vous#213). Their deletion is not refused, against
 * the baseline or the frozen-since reference. Only these exact paths, and only their deletion: an
 * edit to one is still `snapshot.modified`, and every other released path stays frozen.
 */
export const RETIRED_SNAPSHOTS: ReadonlySet<string> = new Set([
  "schemas/released/parley.cache.hit/1.0.0.schema.json",
  "schemas/released/parley.command/1.0.0.schema.json",
  "schemas/released/parley.end/1.0.0.schema.json",
  "schemas/released/parley.error/2.0.0.schema.json",
  "schemas/released/parley.history.transform/1.0.0.schema.json",
  "schemas/released/parley.lens/1.0.0.schema.json",
  "schemas/released/parley.lens/1.1.0.schema.json",
  "schemas/released/parley.page/1.0.0.schema.json",
  "schemas/released/parley.query/1.0.0.schema.json",
  "schemas/released/parley.query/1.1.0.schema.json",
  "schemas/released/parley.receipt.head/2.0.0.schema.json",
  "schemas/released/parley.receipt.inputs/1.0.0.schema.json",
  "schemas/released/parley.receipt.step/1.0.0.schema.json",
  "schemas/released/parley.redaction/1.0.0.schema.json",
  "schemas/released/parley.run.bootstrap/1.1.1.schema.json",
  "schemas/released/parley.schema/1.0.0.schema.json",
  "schemas/released/parley.sidecar/1.0.0.schema.json",
  "schemas/released/parley.startup.failed/1.0.0.schema.json",
  "schemas/released/parley.warning/1.0.0.schema.json",
]);

// ---- small tools ----------------------------------------------------------------------------

const sha256 = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
/**
 * A schema text read exactly (scripts/json-value.ts), for comparing definitions by rule (A) of
 * spec §4.5: numbers by the value their text states, a repeated member name refused. `problem` says
 * why a text states no single value, and `value` is then only good for finding its pair. Text that
 * is not JSON at all has value `undefined`, as `parseJson` gives it.
 */
function readDef(text: string | Uint8Array): { value: unknown; problem: string | null } {
  const s = typeof text === "string" ? text : Buffer.from(text).toString("utf8");
  try {
    const r = readSchemaText(s);
    return r.ok ? { value: r.value, problem: null } : { value: r.partial, problem: r.problem };
  } catch { return { value: undefined, problem: null }; }
}
/**
 * Where a definition, read exactly, holds a number that a bundle written through `JSON.parse` (the
 * TypeScript sync, packages/parley-vous/scripts/sync-schemas.ts) cannot carry: an integer past
 * 2^53 that is not a double's, or one past a double's range, which `JSON.stringify` writes as
 * `null`. Null when the bundle can carry the whole definition.
 */
function inexactInBundle(value: unknown): { at: string; states: string; holds: string } | null {
  const asDouble = (v: unknown): unknown =>
    typeof v === "bigint" ? Number(v) : Array.isArray(v) ? v.map(asDouble) : v !== null && typeof v === "object" ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, asDouble(x)])) : v;
  const held = readSchemaText(JSON.stringify(asDouble(value)));
  if (!held.ok) return null;
  const find = (a: unknown, b: unknown, at: string): { at: string; states: string; holds: string } | null => {
    if (Array.isArray(a) && Array.isArray(b)) { for (const [i, x] of a.entries()) { const d = find(x, b[i], `${at}/${i}`); if (d) return d; } return null; }
    if (a !== null && b !== null && typeof a === "object" && typeof b === "object") {
      for (const [k, x] of Object.entries(a)) { const d = find(x, (b as Record<string, unknown>)[k], `${at}/${k.replace(/~/g, "~0").replace(/\//g, "~1")}`); if (d) return d; }
      return null;
    }
    return sameJsonValue(a, b) ? null : { at: at || "/", states: exactJson(a), holds: b === undefined ? "nothing" : exactJson(b) };
  };
  return find(value, held.value, "");
}
const inexactClause = (where: string, k: string, why: { at: string; states: string; holds: string }) =>
  `${where} states ${why.states} at ${why.at} in ${k}, which the package's bundle, written through JSON.parse by scripts/sync-schemas.ts, can only hold as ${why.holds}; syncing again cannot change that: the TypeScript package cannot carry this number exactly (schemas/README.md)`;

function parseJson(text: string | Uint8Array): unknown {
  try { return JSON.parse(typeof text === "string" ? text : Buffer.from(text).toString("utf8")); } catch { return undefined; }
}
interface Pair { id: string; version: string }
const key = (p: Pair) => `${p.id}@${p.version}`;
/** The pair a schema document pins by `const` (spec §4.5), or null when it pins none. */
function pairOf(doc: unknown): Pair | null {
  const pin = (doc as { properties?: { _schema?: { properties?: { id?: { const?: unknown }; version?: { const?: unknown } } } } } | undefined)?.properties?._schema?.properties;
  return typeof pin?.id?.const === "string" && typeof pin.version?.const === "string" ? { id: pin.id.const, version: pin.version.const } : null;
}
/**
 * Whether a top-level schema document is a non-message payload schema (`@parley_vous_payload`,
 * e.g. `EvidenceManifest.schema.json`): a valid exact JSON object schema carrying no `$id` and no
 * `_schema` envelope. Payload schemas stay inside the core's schema set digest (so any change
 * moves the set identity), while only `(id, version)` message schemas enter the release bundle.
 */
function isPayloadDoc(doc: unknown, problem: string | null): boolean {
  if (problem || !doc || typeof doc !== "object" || Array.isArray(doc)) return false;
  const o = doc as { $id?: unknown; type?: unknown; properties?: { _schema?: unknown } };
  return o.$id === undefined && o.properties?._schema === undefined && o.type === "object";
}

class Git {
  private shown = new Map<string, Buffer | null>();
  constructor(readonly repo: string) {}
  run(...args: string[]): { ok: boolean; out: Buffer } {
    const r = spawnSync("git", ["-C", this.repo, ...args], { maxBuffer: 256 * 1024 * 1024 });
    return { ok: r.status === 0, out: r.stdout ?? Buffer.alloc(0) };
  }
  /** The commit a ref names, or null. A ref is data here, so one that looks like an option names nothing. */
  commit(ref: string): string | null {
    if (ref === "" || ref.startsWith("-")) return null;
    const r = this.run("rev-parse", "--quiet", "--verify", `${ref}^{commit}`);
    return r.ok ? r.out.toString("utf8").trim() : null;
  }
  isAncestor(commit: string, of: string): boolean { return this.run("merge-base", "--is-ancestor", commit, of).ok; }
  /** A file's bytes at a commit, or null when the commit holds no such file. */
  show(commit: string, path: string): Buffer | null {
    const k = `${commit}:${path}`;
    if (!this.shown.has(k)) { const r = this.run("show", k); this.shown.set(k, r.ok ? r.out : null); }
    return this.shown.get(k) ?? null;
  }
  list(commit: string, dir: string): string[] {
    const r = this.run("ls-tree", "-r", "--name-only", "-z", commit, "--", dir);
    return r.ok ? r.out.toString("utf8").split("\0").filter(Boolean) : [];
  }
}

/** One state of the repository: the working tree, or a commit. */
interface State { changelog(): Entries; snapshot(id: string, version: string): Buffer | null; snapshots(): string[]; read(path: string): Buffer | null }

function workingTree(repo: string): State {
  const read = (path: string) => { try { return readFileSync(join(repo, path)); } catch { return null; } };
  let entries: Entries | undefined;
  return {
    read,
    changelog: () => (entries ??= changelogEntries(read("CHANGELOG.md")?.toString("utf8") ?? "")),
    snapshot: (id, version) => read(snapshotPath(id, version)),
    snapshots: () => {
      const dir = join(repo, "schemas/released");
      if (!existsSync(dir)) return [];
      return readdirSync(dir).filter((id) => statSync(join(dir, id)).isDirectory())
        .flatMap((id) => readdirSync(join(dir, id)).map((f) => `schemas/released/${id}/${f}`)).filter((p) => SNAPSHOT.test(p)).sort();
    },
  };
}
function atCommit(git: Git, commit: string): State {
  let entries: Entries | undefined;
  let paths: string[] | undefined;
  return {
    read: (path) => git.show(commit, path),
    changelog: () => (entries ??= changelogEntries(git.show(commit, "CHANGELOG.md")?.toString("utf8") ?? "")),
    snapshot: (id, version) => ((paths ??= git.list(commit, "schemas/released")).includes(snapshotPath(id, version)) ? git.show(commit, snapshotPath(id, version)) : null),
    snapshots: () => (paths ??= git.list(commit, "schemas/released")).filter((p) => SNAPSHOT.test(p)).sort(),
  };
}

// ---- the inventory: what a package bundles and what it declares -------------------------------

interface Bundled extends Pair {
  schema: unknown; /** The pinned file it was copied from, when the bundle says. */ file: string | null; /** Its exact text, when the bundle keeps it. */ text: string | null;
  /** Why the bundled definition states no single exact value, or null when it does. */ problem: string | null;
}
interface Inventory {
  name: string; version: string | null; source: "tree" | "artifact"; path: string; sha256: string | null;
  pin: { commit: string; files: Record<string, string> } | null;
  bundled: Bundled[]; declared: Pair[];
  /** The digest of the top-level schema set the pin records, computed as `schemaSetDigest` is; null when there is no pin. */
  setDigest?: string | null;
  /** The `schemaSetDigest` the package's bundled core states (`core/identity.json`); absent when it ships no core. */
  core?: string;
  /** The SHA-256 of each file in the package, by path relative to it, that generation wrote into a package (the manifest's modules). */
  modules?: Record<string, string>;
  /** The repository directory the package is built from, when the reader knows it: a crate's under `crates/`, a wheel's under `packages/`. */
  home?: string;
  /** Set when there is no inventory to judge. */
  unreadable?: { code: "artifact.unreadable" | "inventory.unreadable"; problem: string };
}

/**
 * The identities a source file stamps or advertises: every literal `{ id: "parley-vous.…", version:
 * "X.Y.Z" }`, in TypeScript or Python spelling: the protocol's reserved prefix (spec §4.6). That
 * includes the generated public types, which spell a message's pair as a type, `{ id: "…"; /** … *\/
 * version: "…"; }` in TypeScript and `{'id': Literal['…'], 'version': Literal['…']}` in Python: what
 * a package's types advertise it declares (flyingrobots/parley-vous#149). A `parley-vous.tooling.*`
 * id is a tool-owned schema, which the rule does not govern: the repository's own tooling stamps
 * those ids (flyingrobots/parley-vous#214).
 */
const DECLARED = /\{\s*["']?id["']?\s*:\s*(?:Literal\[)?["'](parley-vous\.[a-z0-9_.]+)["']\]?\s*[,;]\s*(?:\/\*[\s\S]*?\*\/\s*)?["']?version["']?\s*:\s*(?:Literal\[)?["'](\d+\.\d+\.\d+)["']\]?\s*[,;]?\s*\}/g;
/**
 * The same in the generated Rust types (crates/parley-vous-core/src/messages/generated.rs), which
 * spell a message's pair as two associated constants, the id and then the version, with only doc
 * comments between them.
 */
const DECLARED_RS = /pub const SCHEMA_ID: &(?:'static )?str = "(parley-vous\.[a-z0-9_.]+)";\s*(?:\/\/[^\n]*\n\s*)*pub const SCHEMA_VERSION: &(?:'static )?str = "(\d+\.\d+\.\d+)";/g;
function declaredIn(source: string): Pair[] {
  const out = new Map<string, Pair>();
  for (const m of [...source.matchAll(DECLARED), ...source.matchAll(DECLARED_RS)]) {
    const p = { id: m[1] ?? "", version: m[2] ?? "" };
    if (!p.id.startsWith("parley-vous.tooling.")) out.set(key(p), p);
  }
  return [...out.values()];
}
const CODE = /\.(ts|tsx|mts|cts|js|mjs|cjs)$/;
function codeFiles(root: string, code: RegExp = CODE): string[] {
  if (!existsSync(root)) return [];
  if (statSync(root).isFile()) return code.test(root) ? [root] : [];
  return readdirSync(root).filter((n) => n !== "node_modules").flatMap((n) => codeFiles(join(root, n), code)).sort();
}

/**
 * The digest of the schema set a pin records, computed as generation computes `schemaSetDigest`
 * (scripts/generate.ts): each top-level `schemas/<file>` with its SHA-256, sorted, one per line.
 * A released snapshot of another version (`released/…`) is outside the generated set. Defined here,
 * not imported, since generate.ts imports this module; RLC-18 holds the two to one digest on this
 * repository. The pin's digests are what pinFindings verifies against the pinned commit.
 */
function pinnedSetDigest(files: Record<string, string>): string {
  return sha256(Object.keys(files).filter((f) => !f.includes("/")).sort().map((f) => `schemas/${f} ${files[f]}\n`).join(""));
}

/** `src/schemas.ts` as `scripts/sync-schemas.ts` writes it. Read as text: nothing from a candidate is executed. */
function parseTsBundle(source: string): Pick<Inventory, "pin" | "bundled"> | null {
  const pin = /^export const SCHEMA_SOURCE = \{ commit: ("(?:[^"\\]|\\.)*"), files: (\{[\s\S]*?\}) \} as const;$/m.exec(source);
  const all = /^export const SCHEMAS: ReadonlyArray<[^\n]*> = (\[[\s\S]*\]);$/m.exec(source);
  if (!pin || !all) return null;
  const commit = parseJson(pin[1] ?? ""), files = parseJson(pin[2] ?? "");
  // The definitions are read exactly, all at once; a place that states no single value is charged
  // to the entry it lies in, by the index that begins its JSON Pointer.
  let read: ReturnType<typeof readSchemaText> | undefined;
  try { read = readSchemaText(all[1] ?? ""); } catch { read = undefined; }
  const schemas = read === undefined ? undefined : read.ok ? read.value : read.partial;
  if (typeof commit !== "string" || !files || typeof files !== "object" || Array.isArray(files) || !Array.isArray(schemas)) return null;
  if (Object.values(files).some((d) => typeof d !== "string")) return null;
  const bundled: Bundled[] = [];
  for (const [i, s] of (schemas as { id?: unknown; version?: unknown; schema?: unknown }[]).entries()) {
    if (typeof s?.id !== "string" || typeof s.version !== "string" || !s.schema || typeof s.schema !== "object") return null;
    // A place outside every entry (the pointer "" when the text as a whole could not be checked) is
    // charged to every entry, so no refusal falls between them.
    const whole = read && !read.ok ? read.at.filter((p) => !/^\/\d+(?:\/|$)/.test(p)) : [];
    const at = read && !read.ok ? read.at.filter((p) => p === `/${i}` || p.startsWith(`/${i}/`)) : [];
    const problem = read && !read.ok && whole.length > 0 ? `src/schemas.ts as a whole states no single value: ${read.problem}`
      : read && !read.ok && at.length > 0 ? `src/schemas.ts states no single value for it at ${at.join(", ")}: ${read.problem}` : null;
    bundled.push({ id: s.id, version: s.version, schema: s.schema, file: null, text: null, problem });
  }
  return { pin: { commit, files: files as Record<string, string> }, bundled };
}

const PY_BEGIN = "# BEGIN SCHEMAS\n", PY_END = "# END SCHEMAS\n";
/** The block `scripts/sync_schemas.py` embeds in `parley_emit.py`, and the file without it. Read as text. */
function parsePyBundle(source: string): (Pick<Inventory, "pin" | "bundled"> & { rest: string }) | null {
  const start = source.indexOf(PY_BEGIN), stop = source.indexOf(PY_END);
  if (start < 0 || stop < start) return null;
  const block = source.slice(start + PY_BEGIN.length, stop).split("\n");
  const head = /^SCHEMA_SOURCE: Dict\[str, Any\] = \{"commit": ("(?:[^"\\]|\\.)*"), "files": \{$/.exec(block[0] ?? "");
  const commit = head ? parseJson(head[1] ?? "") : undefined;
  if (typeof commit !== "string") return null;
  const files: Record<string, string> = {}, texts: Record<string, string> = {};
  let into: Record<string, string> | null = files;
  for (const line of block.slice(1)) {
    if (line === "}}") { into = null; continue; }
    if (line === "_SCHEMA_TEXT: Dict[str, str] = {") { into = texts; continue; }
    if (line === "}" || line === "") { if (line === "}") into = null; continue; }
    const entry = parseJson(`{${line.trim().replace(/,$/, "")}}`);
    if (into === null || !entry || typeof entry !== "object") return null;
    for (const [k, v] of Object.entries(entry)) { if (typeof v !== "string") return null; into[k] = v; }
  }
  const bundled: Bundled[] = [];
  for (const [file, text] of Object.entries(texts)) {
    const doc = readDef(text), pair = pairOf(doc.value);
    if (!pair) return null;
    bundled.push({ ...pair, schema: doc.value, file, text, problem: doc.problem });
  }
  return { pin: { commit, files }, bundled, rest: source.slice(0, start) + source.slice(stop + PY_END.length) };
}

function readPyFile(file: string, as: Pick<Inventory, "name" | "source" | "path" | "sha256">): Inventory {
  const source = readFileSync(file, "utf8");
  const version = /^__version__\s*=\s*"([^"]+)"/m.exec(source)?.[1] ?? null;
  const parsed = parsePyBundle(source);
  if (!parsed) return { ...as, version, pin: null, bundled: [], declared: [], unreadable: { code: "inventory.unreadable", problem: `${basename(file)} holds no schema block in the form scripts/sync_schemas.py writes, between "# BEGIN SCHEMAS" and "# END SCHEMAS"` } };
  return { ...as, version, pin: parsed.pin, bundled: parsed.bundled, declared: declaredIn(parsed.rest), setDigest: parsed.pin ? pinnedSetDigest(parsed.pin.files) : null };
}

/**
 * A package directory: a source package, or the `package/` directory of an unpacked npm tarball.
 * `shipped` names what a consumer receives. In a tarball that is everything; in a source package
 * it is the manifest's `files`, so a test that stamps a wrong pair on purpose is not a declaration.
 */
function readPackageDir(dir: string, as: Pick<Inventory, "source" | "path" | "sha256">, everything: boolean, wanted: readonly string[] = [], treeSet: Context["treeSet"] = null): Inventory {
  const manifest = parseJson(readFileSync(join(dir, "package.json"), "utf8")) as { name?: unknown; version?: unknown; files?: unknown; parleyVousCore?: unknown } | undefined;
  const name = typeof manifest?.name === "string" ? manifest.name : basename(as.path);
  const version = typeof manifest?.version === "string" ? manifest.version : null;
  const bundle = join(dir, "src/schemas.ts");
  if (existsSync(bundle)) {
    const parsed = parseTsBundle(readFileSync(bundle, "utf8"));
    if (!parsed) return { ...as, name, version, pin: null, bundled: [], declared: [], unreadable: { code: "inventory.unreadable", problem: "src/schemas.ts is not in the form scripts/sync-schemas.ts writes: no SCHEMA_SOURCE pin and SCHEMAS list could be read from it" } };
    const roots = everything || !Array.isArray(manifest?.files) ? [dir] : manifest.files.filter((f): f is string => typeof f === "string").map((f) => join(dir, f));
    const declared = new Map<string, Pair>();
    for (const f of roots.flatMap((r) => codeFiles(r))) if (resolve(f) !== resolve(bundle)) for (const p of declaredIn(readFileSync(f, "utf8"))) declared.set(key(p), p);
    const modules: Record<string, string> = {};
    for (const rel of wanted) { const f = join(dir, rel); if (existsSync(f) && statSync(f).isFile()) modules[rel] = sha256(readFileSync(f)); }
    // The core a package ships (ADR 0001) is `core/`, as scripts/release-gate.ts requires it. In a
    // source tree it is staged only when packing, so there only a staged one is read; an artifact
    // that declares one must carry its identity.
    const identity = join(dir, "core/identity.json");
    const shipsCore = existsSync(identity) || existsSync(join(dir, "core/parley-vous.wasm")) || (everything && manifest?.parleyVousCore !== undefined);
    let core: string | undefined;
    if (shipsCore) {
      const stated = (parseJson(existsSync(identity) ? readFileSync(identity) : "") as { schemaSetDigest?: unknown } | undefined)?.schemaSetDigest;
      if (typeof stated !== "string" || !/^[0-9a-f]{64}$/.test(stated)) return { ...as, name, version, ...parsed, declared: [...declared.values()], unreadable: { code: "inventory.unreadable", problem: "the package ships a core, and core/identity.json states no schemaSetDigest, so the schema set the core embeds cannot be compared with the package's inventory" } };
      core = stated;
    }
    return { ...as, name, version, ...parsed, declared: [...declared.values()], setDigest: parsed.pin ? pinnedSetDigest(parsed.pin.files) : null, modules, ...(core === undefined ? {} : { core }) };
  }
  const py = readdirSync(dir).filter((f) => f.endsWith(".py")).sort();
  for (const f of py) {
    const inv = readPyFile(join(dir, f), { ...as, name });
    if (!inv.unreadable) return inv;
  }
  // Thin Python adapter (parley_vous/) backed by the Rust/Wasm core rather than an embedded
  // schema block in a single-file writer. Its schema set is the repository's top-level `schemas/`
  // (matching what the core embeds and what `generated/manifest.json` records).
  const adapterDir = join(dir, "parley_vous");
  if (!everything && existsSync(adapterDir) && statSync(adapterDir).isDirectory()) {
    const modules = modulesIn(dir, wanted);
    const declared = new Map<string, Pair>();
    for (const f of [...py.map((n) => join(dir, n)), ...codeFiles(adapterDir, /\.py$/)]) {
      for (const p of declaredIn(readFileSync(f, "utf8"))) declared.set(key(p), p);
    }
    const identity = join(dir, WHEEL_CORE, "identity.json");
    let core: string | undefined;
    if (existsSync(identity) || existsSync(join(dir, WHEEL_CORE, "parley-vous.wasm"))) {
      const stated = (parseJson(readRegular(identity) ?? "") as { schemaSetDigest?: unknown } | undefined)?.schemaSetDigest;
      if (!hex64(stated)) return { ...as, name, version, pin: null, bundled: [], declared: [...declared.values()], modules, unreadable: { code: "inventory.unreadable", problem: `the package ships a core, and ${WHEEL_CORE}/identity.json states no schemaSetDigest, so the schema set the core embeds cannot be compared with the package's inventory` } };
      core = stated;
    }
    if (!treeSet) return { ...as, name, version, pin: null, bundled: [], declared: [...declared.values()], modules, unreadable: { code: "inventory.unreadable", problem: "the thin Python adapter's set is the one its core embeds, and there is no repository schema set to read it from" } };
    const problem = treeSetProblem(treeSet);
    if (problem) return { ...as, name, version, pin: null, bundled: [], declared: [...declared.values()], modules, unreadable: { code: "inventory.unreadable", problem } };
    return { ...as, name, version, pin: null, bundled: treeSet.bundled, declared: [...declared.values()], setDigest: treeSet.digest, modules, ...(core === undefined ? {} : { core }) };
  }
  return { ...as, name, version, pin: null, bundled: [], declared: [], unreadable: { code: "inventory.unreadable", problem: "the package holds neither src/schemas.ts nor a .py file with an embedded schema block, so it has no schema inventory to read" } };
}

/**
 * What the repository says about an artifact that carries no bundle of its own: the schema set the
 * working tree's `schemas/` holds, the core version the tree builds, and where each crate lives.
 */
export interface Context {
  /** Each generated module's path relative to its package or crate directory. */
  wanted: readonly string[];
  /** Every top-level schema under `schemas/` in the working tree, and the digest of that set as generation computes `schemaSetDigest`; null with no repository. */
  treeSet: { digest: string; bundled: Bundled[]; /** Files in the set that pin no identity: the set cannot be judged while one does. */ unpinned: string[] } | null;
  /** The version of the `parley-vous-core` crate the working tree builds; null when it names none. */
  coreVersion: string | null;
  /** Each crate's directory under `crates/`, by its name. */
  crates: ReadonlyMap<string, string>;
}
const NO_CONTEXT: Context = { wanted: [], treeSet: null, coreVersion: null, crates: new Map() };
/** The crate that embeds the schema set, and that every other distribution links or bundles (ADR 0001). */
export const CORE_CRATE = "parley-vous-core";
/** Where a wheel carries the core module and its identity, as scripts/core-artifact.ts reads them. */
export const WHEEL_CORE = "parley_vous/core";
/** The package directory a wheel is built from: its root is that directory, so a module there has the same relative path in the wheel. */
export const WHEEL_HOME = "packages/parley-vous-py";

/** The working tree's top-level schema set: what a core embeds when its identity names that set's digest. */
function treeSetOf(repo: string): Context["treeSet"] {
  const dir = join(repo, "schemas");
  if (!existsSync(dir)) return null;
  const files: Record<string, string> = {}, bundled: Bundled[] = [], unpinned: string[] = [];
  for (const f of readdirSync(dir).filter((x) => x.endsWith(".schema.json")).sort()) {
    const bytes = readFileSync(join(dir, f)), text = bytes.toString("utf8"), doc = readDef(text), pair = pairOf(doc.value);
    files[f] = sha256(bytes);
    if (pair) bundled.push({ ...pair, schema: doc.value, file: f, text, problem: doc.problem });
    else if (!isPayloadDoc(doc.value, doc.problem)) unpinned.push(`schemas/${f}`);
  }
  return { digest: pinnedSetDigest(files), bundled, unpinned };
}

const hex64 = (v: unknown): v is string => typeof v === "string" && /^[0-9a-f]{64}$/.test(v);
/** A regular file's bytes, or null for anything else: absent, a directory, unreadable. An archive is data, so its shape is never trusted. */
function readRegular(path: string): Buffer | null {
  try { return statSync(path).isFile() ? readFileSync(path) : null; } catch { return null; }
}
/** Why the working tree's set cannot stand for the set a core embeds, or null when it can. */
function treeSetProblem(set: NonNullable<Context["treeSet"]>): string | null {
  return set.unpinned.length === 0 ? null
    : `the set is read from the working tree, and ${set.unpinned.join(", ")} pins no (id, version) by const: it is inside the set the digest names, so its identity cannot be judged`;
}
/** The SHA-256 of each wanted generated module the directory holds, by its relative path. */
function modulesIn(dir: string, wanted: readonly string[]): Record<string, string> {
  const out: Record<string, string> = {};
  for (const rel of wanted) { const f = join(dir, rel); if (existsSync(f) && statSync(f).isFile()) out[rel] = sha256(readFileSync(f)); }
  return out;
}
function declaredUnder(dir: string, code: RegExp, skip: (file: string) => string | null = () => null): Pair[] {
  const out = new Map<string, Pair>();
  for (const f of codeFiles(dir, code)) for (const p of declaredIn(skip(f) ?? readFileSync(f, "utf8"))) out.set(key(p), p);
  return [...out.values()];
}

/**
 * Strip `#[cfg(test)]`-gated Rust items (inline `mod tests { ... }`, `fn ... { ... }`,
 * external `mod foo;`) while respecting Rust strings, raw strings, comments, and nested block
 * comments. Returns the non-test source plus any external test module names (`mod foo;`).
 */
export function stripRustCfgTest(source: string): { code: string; externalMods: string[] } {
  const n = source.length;
  const externalMods: string[] = [];
  let out = "";
  let i = 0;

  const skipCommentOrLiteral = (pos: number): number => {
    const ch = source[pos];
    const next = source[pos + 1];
    if (ch === "/" && next === "/") {
      let p = pos + 2;
      while (p < n && source[p] !== "\n") p++;
      return p;
    }
    if (ch === "/" && next === "*") {
      let p = pos + 2;
      let depth = 1;
      while (p < n && depth > 0) {
        if (source[p] === "/" && source[p + 1] === "*") { depth++; p += 2; }
        else if (source[p] === "*" && source[p + 1] === "/") { depth--; p += 2; }
        else p++;
      }
      return p;
    }
    // Raw string literals: r"...", r#"..."#, br#"..."#
    if ((ch === "r" || (ch === "b" && next === "r")) && (pos === 0 || !/[A-Za-z0-9_]/.test(source[pos - 1]!))) {
      let p = ch === "b" ? pos + 2 : pos + 1;
      let hashes = 0;
      while (p < n && source[p] === "#") { hashes++; p++; }
      if (source[p] === '"') {
        p++;
        const close = '"' + "#".repeat(hashes);
        const end = source.indexOf(close, p);
        return end === -1 ? n : end + close.length;
      }
    }
    if (ch === '"' || (ch === "b" && next === '"')) {
      let p = ch === "b" ? pos + 2 : pos + 1;
      while (p < n) {
        if (source[p] === "\\") { p += 2; continue; }
        if (source[p] === '"') return p + 1;
        p++;
      }
      return n;
    }
    if (ch === "'" || (ch === "b" && next === "'")) {
      // Distinguish char literal ('a', '\n', '\x7f', '\u{...}') from lifetime ('static, 'a).
      const q = ch === "b" ? pos + 1 : pos;
      if (source[q + 1] === "\\") {
        let p = q + 2;
        if (p < n) p++;
        while (p < n && source[p] !== "'" && source[p] !== "\n") p++;
        return source[p] === "'" ? p + 1 : pos + 1;
      }
      if (q + 2 < n && source[q + 2] === "'") return q + 3;
    }
    return pos;
  };

  const skipWsAndAttrs = (pos: number): number => {
    let p = pos;
    while (p < n) {
      while (p < n && /\s/.test(source[p]!)) p++;
      const after = skipCommentOrLiteral(p);
      if (after > p) { p = after; continue; }
      if (source[p] === "#" && source[p + 1] === "[") {
        let depth = 0;
        while (p < n) {
          const lit = skipCommentOrLiteral(p);
          if (lit > p) { p = lit; continue; }
          if (source[p] === "[") depth++;
          else if (source[p] === "]") { depth--; p++; if (depth === 0) break; continue; }
          p++;
        }
        continue;
      }
      break;
    }
    return p;
  };

  while (i < n) {
    const lit = skipCommentOrLiteral(i);
    if (lit > i) {
      out += source.slice(i, lit);
      i = lit;
      continue;
    }
    if (source[i] === "#" && source.slice(i).match(/^#\[\s*cfg\s*\(\s*test\s*\)\s*\]/)) {
      const m = source.slice(i).match(/^#\[\s*cfg\s*\(\s*test\s*\)\s*\]/)!;
      let p = skipWsAndAttrs(i + m[0].length);
      // External test module declaration: `[pub(...)] mod <ident>;`
      const extMod = source.slice(p).match(/^(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;/);
      if (extMod) {
        externalMods.push(extMod[1]!);
        i = p + extMod[0].length;
        continue;
      }
      // Distinguish module/block-level Rust items (mod, fn, struct, enum, impl, const, etc.) from
      // comma-delimited struct fields, enum variants, or arguments after optional visibility.
      const afterVis = source.slice(p).replace(/^pub(?:\s*\([^)]*\))?\s+/, "");
      const isItem = /^(?:(?:default\s+)?(?:unsafe\s+)?(?:async\s+)?(?:const\s+)?(?:extern(?:\s+"[^"]*")?\s+)?(?:fn|mod|struct|enum|union|trait|impl|type|const|static|use|macro_rules\s*!))\b/.test(afterVis);

      let braceDepth = 0;
      let parenDepth = 0;
      let bracketDepth = 0;
      let sawBrace = false;
      while (p < n) {
        const inner = skipCommentOrLiteral(p);
        if (inner > p) { p = inner; continue; }
        const c = source[p];
        if (c === "{") { braceDepth++; sawBrace = true; p++; }
        else if (c === "}") {
          if (braceDepth === 0) break; // Enclosing block/struct/enum end: do not consume.
          braceDepth--;
          p++;
          if (sawBrace && braceDepth === 0 && parenDepth === 0 && bracketDepth === 0) {
            if (!isItem) {
              // Consume optional trailing comma on a struct-style enum variant (`#[cfg(test)] V { ... },`).
              const nextNonWs = skipWsAndAttrs(p);
              if (source[nextNonWs] === ",") p = nextNonWs + 1;
            }
            break;
          }
        } else if (c === "(") { parenDepth++; p++; }
        else if (c === ")") {
          if (parenDepth === 0) break; // Enclosing call/tuple end: do not consume.
          parenDepth--;
          p++;
        } else if (c === "[") { bracketDepth++; p++; }
        else if (c === "]") {
          if (bracketDepth === 0) break;
          bracketDepth--;
          p++;
        } else if (c === ";" && braceDepth === 0 && parenDepth === 0 && bracketDepth === 0) {
          p++;
          break;
        } else if (!isItem && c === "," && braceDepth === 0 && parenDepth === 0 && bracketDepth === 0) {
          p++;
          break;
        } else {
          p++;
        }
      }
      i = p;
      continue;
    }
    out += source[i];
    i++;
  }
  return { code: out, externalMods };
}

/**
 * Scan production Rust source under `<crate>/src/` for declared protocol schema pairs, excluding
 * `#[cfg(test)]` items and `#[cfg(test)] mod <name>;` files.
 */
function declaredUnderRustCrate(root: string): Pair[] {
  const testsPrefix = join(root, "tests") + "/";
  const files = codeFiles(root, /\.rs$/).filter((f) => !f.startsWith(testsPrefix));
  const parsed = new Map<string, { code: string; externalMods: string[] }>();
  const excludedFiles = new Set<string>();
  const excludedDirs = new Set<string>();

  for (const f of files) {
    const result = stripRustCfgTest(readFileSync(f, "utf8"));
    parsed.set(f, result);
    const parent = join(f, "..");
    for (const modName of result.externalMods) {
      excludedFiles.add(join(parent, `${modName}.rs`));
      excludedDirs.add(join(parent, modName) + "/");
      // Handle `mod foo;` inside a non-mod.rs file (e.g., `src/read.rs` -> `src/read/foo.rs`).
      const stem = basename(f, ".rs");
      if (stem !== "mod" && stem !== "lib" && stem !== "main") {
        excludedFiles.add(join(parent, stem, `${modName}.rs`));
        excludedDirs.add(join(parent, stem, modName) + "/");
      }
    }
  }

  const out = new Map<string, Pair>();
  for (const f of files) {
    if (excludedFiles.has(f)) continue;
    if ([...excludedDirs].some((d) => f.startsWith(d))) continue;
    for (const p of declaredIn(parsed.get(f)!.code)) out.set(key(p), p);
  }
  return [...out.values()];
}

/**
 * An unpacked `.crate`: the directory `cargo package` lays out. The core crate embeds the set as
 * files, `schema-data/schemas/`, beside the generation manifest whose `schemaSetDigest` is the
 * identity the core reports (crates/parley-vous-core/src/bridge/identity.rs). Another crate links
 * the core by exact version and states the set that core embeds in `core-identity.json`; that set
 * is read from this repository, so the version must be the one the working tree builds and the
 * digest names exactly the files of its `schemas/` (else `inventory.set_differs`).
 */
function readCrateDir(root: string, as: Pick<Inventory, "source" | "path" | "sha256">, ctx: Context): Inventory {
  const base = { ...as, name: basename(as.path), version: null, pin: null, bundled: [], declared: [] };
  let manifest: { package?: { name?: unknown; version?: unknown }; dependencies?: Record<string, unknown> };
  try { manifest = Bun.TOML.parse(readFileSync(join(root, "Cargo.toml"), "utf8")) as typeof manifest; }
  catch (e) { return { ...base, unreadable: { code: "artifact.unreadable", problem: `the crate's Cargo.toml could not be read: ${(e as Error).message}` } }; }
  const name = typeof manifest.package?.name === "string" ? manifest.package.name : base.name;
  const version = typeof manifest.package?.version === "string" ? manifest.package.version : null;
  const home = ctx.crates.get(name);
  const found = { ...base, name, version, declared: declaredUnderRustCrate(root), modules: modulesIn(root, ctx.wanted), ...(home ? { home } : {}) };
  const unreadable = (problem: string): Inventory => ({ ...found, unreadable: { code: "inventory.unreadable", problem } });
  // Only the core crate embeds the set; any other crate is judged by the core it links, whatever copies it carries.
  if (name === CORE_CRATE) {
    const data = join(root, "schema-data/schemas");
    if (!existsSync(data) || !statSync(data).isDirectory()) return unreadable(`${CORE_CRATE} carries no schema-data/schemas/, so the set it embeds cannot be read from it`);
    const files: Record<string, string> = {}, bundled: Bundled[] = [];
    for (const f of readdirSync(data).filter((x) => x.endsWith(".schema.json")).sort()) {
      const bytes = readRegular(join(data, f));
      if (!bytes) return unreadable(`schema-data/schemas/${f} is not a regular file`);
      const text = bytes.toString("utf8"), doc = readDef(text), pair = pairOf(doc.value);
      files[f] = sha256(bytes);
      if (pair) bundled.push({ ...pair, schema: doc.value, file: f, text, problem: doc.problem });
      else if (!isPayloadDoc(doc.value, doc.problem)) return unreadable(`schema-data/schemas/${f} pins no (id, version) by const, so the identity the crate embeds cannot be read from it`);
    }
    const stated = (parseJson(readRegular(join(root, "schema-data/generated/manifest.json")) ?? "") as { bundle?: { schemaSetDigest?: unknown } } | undefined)?.bundle?.schemaSetDigest;
    if (!hex64(stated)) return unreadable("the crate embeds schema-data/schemas/, and schema-data/generated/manifest.json states no schemaSetDigest, so the set the core reports as its identity cannot be compared with the files it embeds");
    return { ...found, bundled, setDigest: pinnedSetDigest(files), core: stated };
  }
  if (existsSync(join(root, "core-identity.json"))) {
    const identity = parseJson(readRegular(join(root, "core-identity.json")) ?? "") as { core?: unknown; schemaSetDigest?: unknown } | undefined;
    if (!hex64(identity?.schemaSetDigest) || typeof identity?.core !== "string") return unreadable("core-identity.json states no core version and schemaSetDigest, so the schema set the linked core embeds cannot be identified");
    const dep = manifest.dependencies?.[CORE_CRATE];
    const req = typeof dep === "string" ? dep : (dep as { version?: unknown } | undefined)?.version;
    if (req !== `=${identity.core}`) return unreadable(`the crate's dependency on ${CORE_CRATE} is ${req === undefined ? "absent" : JSON.stringify(req)}, and its core-identity.json names core ${identity.core}: only an exact requirement, =${identity.core}, links the core whose set the identity names`);
    if (ctx.coreVersion === null || identity.core !== ctx.coreVersion || !ctx.treeSet) return unreadable(`the crate links ${CORE_CRATE} ${identity.core}, and this repository builds ${ctx.coreVersion === null ? "no core version" : `core ${ctx.coreVersion}`}: the set that core embeds cannot be read from this repository`);
    const problem = treeSetProblem(ctx.treeSet);
    if (problem) return unreadable(problem);
    return { ...found, bundled: ctx.treeSet.bundled, setDigest: ctx.treeSet.digest, core: identity.schemaSetDigest };
  }
  return unreadable(`the crate carries neither the schema set (schema-data/schemas/, as ${CORE_CRATE} does) nor the identity of the core it links (core-identity.json), so it has no schema inventory to read`);
}

/**
 * An unpacked wheel. Its root is the package directory it was built from (`WHEEL_HOME`), so the
 * generated modules have the paths the manifest records there. Its set is the one a vendorable
 * file's schema block pins, when it carries one, and otherwise the one its bundled core embeds,
 * named by `parley_vous/core/identity.json`; with both, they must agree.
 */
function readWheelDir(root: string, as: Pick<Inventory, "source" | "path" | "sha256">, ctx: Context): Inventory {
  const base = { ...as, name: basename(as.path), version: null, pin: null, bundled: [], declared: [] };
  const infos = readdirSync(root).filter((d) => d.endsWith(".dist-info")).flatMap((d) => { const b = readRegular(join(root, d, "METADATA")); return b ? [b] : []; });
  if (infos.length !== 1) return { ...base, unreadable: { code: "artifact.unreadable", problem: `the wheel holds ${infos.length} .dist-info/METADATA files, and a wheel holds one: it is not a wheel` } };
  const headers = infos[0]!.toString("utf8").split(/\r?\n\r?\n/)[0] ?? "";
  const field = (n: string) => new RegExp(`^${n}:[ \\t]*(.+?)[ \\t]*$`, "mi").exec(headers)?.[1] ?? null;
  const name = field("Name") ?? base.name, version = field("Version");
  const blocks: { file: string; parsed: ReturnType<typeof parsePyBundle> }[] = [];
  for (const f of codeFiles(root, /\.py$/)) { const source = readFileSync(f, "utf8"); if (source.includes(PY_BEGIN)) blocks.push({ file: f, parsed: parsePyBundle(source) }); }
  const block = blocks.length === 1 ? blocks[0]!.parsed : null;
  const found = {
    ...base, name, version, home: WHEEL_HOME, modules: modulesIn(root, ctx.wanted),
    declared: declaredUnder(root, /\.py$/, (f) => (block && f === blocks[0]!.file ? block.rest : null)),
  };
  const unreadable = (problem: string): Inventory => ({ ...found, unreadable: { code: "inventory.unreadable", problem } });
  if (blocks.length > 1) return unreadable(`the wheel holds ${blocks.length} files with a schema block, so it has no one inventory to read`);
  if (blocks.length === 1 && !block) return unreadable(`${relative(root, blocks[0]!.file)} holds a schema block not in the form scripts/sync_schemas.py writes`);
  const identity = join(root, WHEEL_CORE, "identity.json");
  let core: string | undefined;
  if (existsSync(identity) || existsSync(join(root, WHEEL_CORE, "parley-vous.wasm"))) {
    const stated = (parseJson(readRegular(identity) ?? "") as { schemaSetDigest?: unknown } | undefined)?.schemaSetDigest;
    if (!hex64(stated)) return unreadable(`the wheel ships a core, and ${WHEEL_CORE}/identity.json states no schemaSetDigest, so the schema set the core embeds cannot be identified`);
    core = stated;
  }
  if (block) return { ...found, pin: block.pin, bundled: block.bundled, setDigest: block.pin ? pinnedSetDigest(block.pin.files) : null, ...(core === undefined ? {} : { core }) };
  if (core === undefined) return unreadable(`the wheel carries neither a core (${WHEEL_CORE}/identity.json) nor a schema block, so it has no schema inventory to read`);
  if (!ctx.treeSet) return unreadable("the wheel's set is the one its core embeds, and there is no repository to read that set from");
  const problem = treeSetProblem(ctx.treeSet);
  if (problem) return unreadable(problem);
  return { ...found, bundled: ctx.treeSet.bundled, setDigest: ctx.treeSet.digest, core };
}

function readArtifact(path: string, ctx: Context = NO_CONTEXT): Inventory {
  const as = { name: basename(path), version: null, source: "artifact" as const, path, sha256: null, pin: null, bundled: [], declared: [] };
  const unreadable = (problem: string): Inventory => ({ ...as, unreadable: { code: "artifact.unreadable", problem } });
  let bytes: Buffer;
  try { bytes = readFileSync(path); } catch (e) { return unreadable(`the artifact could not be read: ${(e as Error).message}`); }
  const digest = sha256(bytes);
  if (path.endsWith(".py")) return readPyFile(path, { name: basename(path), source: "artifact", path, sha256: digest });
  const kind = /\.(tgz|tar\.gz)$/.test(path) ? "npm" : path.endsWith(".crate") ? "crate" : path.endsWith(".whl") ? "wheel" : null;
  if (!kind) return { ...unreadable("the artifact is neither an npm tarball (.tgz), a Rust crate (.crate), a Python wheel (.whl) nor a vendorable .py file"), sha256: digest };
  const dir = mkdtempSync(join(tmpdir(), "parley-release-check-"));
  const at = { source: "artifact" as const, path, sha256: digest };
  try {
    // Unpacked, never executed: a wheel by Python's own zipfile, which keeps every member inside the directory.
    const r = kind === "wheel"
      ? spawnSync("python3", ["-I", "-m", "zipfile", "-e", path, dir], { encoding: "utf8" })
      : spawnSync("tar", ["-xzf", path, "-C", dir], { encoding: "utf8" });
    if (r.status !== 0) return { ...unreadable(`the ${kind === "npm" ? "tarball" : kind} could not be unpacked: ${(r.stderr || r.error?.message || "the unpacker failed").trim().split("\n").pop()}`), sha256: digest };
    if (kind === "wheel") return readWheelDir(dir, at, ctx);
    if (kind === "crate") {
      const tops = readdirSync(dir);
      if (tops.length !== 1 || !existsSync(join(dir, tops[0]!, "Cargo.toml"))) return { ...unreadable("the crate does not unpack to one <name>-<version>/ directory holding a Cargo.toml, so it is not a Rust crate"), sha256: digest };
      return readCrateDir(join(dir, tops[0]!), at, ctx);
    }
    if (!existsSync(join(dir, "package/package.json"))) return { ...unreadable("the tarball holds no package/package.json, so it is not an npm package"), sha256: digest };
    return readPackageDir(join(dir, "package"), at, true, ctx.wanted);
  } finally { rmSync(dir, { recursive: true, force: true }); }
}

/** What an artifact carries, for a caller that reports it (scripts/release-gate.ts): the same reading the check judges. */
export interface ArtifactInventory {
  name: string; version: string | null; sha256: string | null; pin: string | null;
  bundled: { id: string; version: string }[]; declared: { id: string; version: string }[];
  /** Why there is no inventory, when there is none. */
  unreadable: string | null;
}
export function artifactInventory(path: string): ArtifactInventory {
  const inv = readArtifact(resolve(path));
  const pairs = (ps: Pair[]) => ps.map((p) => ({ id: p.id, version: p.version })).sort((a, b) => (key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0));
  return { name: inv.name, version: inv.version, sha256: inv.sha256, pin: inv.pin?.commit ?? null, bundled: pairs(inv.bundled), declared: pairs(inv.declared), unreadable: inv.unreadable?.problem ?? null };
}

// ---- the rules --------------------------------------------------------------------------------

interface Finding { code: Code; problem: string; id?: string; version?: string; path?: string }
/** The frozen-since reference: as asked for, the commit it names, and the repository there when it is usable. */
interface Frozen { label: string; commit: string | null; state: State | null }
interface World {
  git: Git; head: string | null; tree: State; base: State | null; baseCommit: string | null; frozen: Frozen | null; treeIndex: Map<string, { path: string; value: unknown; problem: string | null }>;
  /** What generated/manifest.json in the working tree says generation made; null when there is none. */
  generated: Generated | null;
  /** Each package's directory under packages/, by its published name. */
  homes: Map<string, string>;
}

const MANIFEST = "generated/manifest.json";
/** The schema set generation made, and the modules it wrote into packages, by path and SHA-256. */
interface Generated { setDigest: string | null; modules: { path: string; sha256: string }[] }
function readGenerated(tree: State): Generated | null {
  const bytes = tree.read(MANIFEST);
  if (!bytes) return null;
  const m = parseJson(bytes) as { bundle?: { schemaSetDigest?: unknown } } | undefined;
  const stated = m?.bundle?.schemaSetDigest;
  const modules: Generated["modules"] = [];
  const walk = (v: unknown): void => {
    if (Array.isArray(v)) { v.forEach(walk); return; }
    if (v === null || typeof v !== "object") return;
    const o = v as { path?: unknown; sha256?: unknown };
    if (typeof o.path === "string" && /^(packages|crates)\//.test(o.path) && typeof o.sha256 === "string") modules.push({ path: o.path, sha256: o.sha256 });
    Object.values(v).forEach(walk);
  };
  walk(m);
  return { setDigest: typeof stated === "string" && /^[0-9a-f]{64}$/.test(stated) ? stated : null, modules };
}
/** A generated module's path relative to its package or crate directory: `packages/<dir>/<rel>` or `crates/<dir>/<rel>` gives `<rel>`. */
const inPackage = (path: string) => path.split("/").slice(2).join("/");

/** Every schema the working tree holds, by pair: the top-level file where there is one, else the snapshot. */
function indexTree(repo: string, tree: State): World["treeIndex"] {
  const out = new Map<string, { path: string; value: unknown; problem: string | null }>();
  const dir = join(repo, "schemas");
  const top = existsSync(dir) ? readdirSync(dir).filter((f) => f.endsWith(".schema.json")).sort().map((f) => `schemas/${f}`) : [];
  for (const path of [...top, ...tree.snapshots()]) {
    const { value, problem } = readDef(tree.read(path) ?? ""), pair = pairOf(value);
    if (pair && !out.has(key(pair))) out.set(key(pair), { path, value, problem });
  }
  return out;
}

/** What is wrong with the repository itself, whichever package is asked about. */
function repositoryFindings(w: World, repo: string, baseLabel: string): Finding[] {
  const out: Finding[] = [];
  if (w.generated && !w.generated.setDigest) out.push({ code: "inventory.unreadable", path: MANIFEST, problem: `${MANIFEST} states no schemaSetDigest, so no package's inventory can be compared with the schema set generation made` });
  if (!w.base) out.push({ code: "baseline.unresolved", problem: `the baseline ${baseLabel} names no commit in this repository, so released snapshots cannot be compared with anything the candidate did not choose` });
  // Two references the candidate did not choose, compared the same way and reported once per path.
  const told = new Set<string>();
  const compare = (then: State | null, at: string, whose: string) => {
    for (const path of then?.snapshots() ?? []) {
      const was = then?.read(path), now = w.tree.read(path);
      if (!was) continue;
      const code: Code | null = !now ? "snapshot.deleted" : !was.equals(now) ? "snapshot.modified" : null;
      if (!code || told.has(`${code} ${path}`) || (code === "snapshot.deleted" && RETIRED_SNAPSHOTS.has(path))) continue;
      told.add(`${code} ${path}`);
      if (code === "snapshot.deleted") out.push({ code, path, problem: `${path} is a released snapshot at ${at} and is gone; a released version is immutable (spec §4.5)` });
      else out.push({ code, path, problem: `${path} is a released snapshot whose bytes differ from ${whose}; a released version is immutable, so a change needs a new version (spec §4.5)` });
    }
  };
  compare(w.base, "the baseline", "the baseline's");
  if (w.frozen) {
    const f = w.frozen, name = `the frozen-since reference ${f.label}`;
    if (!f.commit) out.push({ code: "frozen_since.unresolved", problem: `${name} names no commit in this repository, so the snapshots cannot be compared with it` });
    else if (!f.state) out.push({ code: "frozen_since.not_ancestor", problem: `${name} (${f.commit}) is not an ancestor of HEAD${w.head ? ` (${w.head})` : ""}: it is not an earlier state of the history being released, so agreeing with it would establish nothing` });
    else compare(f.state, `${name} (${f.commit})`, `those at ${name} (${f.commit})`);
  }
  for (const path of w.tree.snapshots()) {
    const m = SNAPSHOT.exec(path), doc = parseJson(w.tree.read(path) ?? "") as { $id?: unknown } | undefined, pair = pairOf(doc);
    const want = `${m?.[1]}@${m?.[2]}`;
    if (!pair || key(pair) !== want || !String(doc?.$id ?? "").endsWith(`/schemas/${m?.[1]}/${m?.[2]}`))
      out.push({ code: "snapshot.mismatched", path, problem: `${path} does not hold the definition of ${want}: its $id and _schema name ${pair ? key(pair) : "no pair"}` });
    const unreadable = readDef(w.tree.read(path) ?? "").problem;
    if (unreadable) out.push({ code: "definition.unreadable", path, problem: `${path} states no single exact value, so it cannot be compared with anything: ${unreadable} (spec §4.5)` });
  }
  const dir = join(repo, "schemas");
  for (const f of existsSync(dir) ? readdirSync(dir).filter((x) => x.endsWith(".schema.json")).sort() : []) {
    const path = `schemas/${f}`, { value, problem } = readDef(w.tree.read(path) ?? ""), pair = pairOf(value);
    if (problem) { out.push({ code: "definition.unreadable", ...(pair ?? {}), path, problem: `${path} states no single exact value, so it cannot be compared with anything: ${problem} (spec §4.5)` }); continue; }
    const snap = pair ? readDef(w.tree.snapshot(pair.id, pair.version) ?? "") : null;
    // Rule (A): the top-level file holds the released version when it states the snapshot's value.
    if (pair && snap?.value !== undefined && !snap.problem && !sameJsonValue(snap.value, value))
      out.push({ code: "toplevel.differs", ...pair, path, problem: `${path} claims ${key(pair)}, which is released, and is not its snapshot's definition as a JSON value; the first change after a release moves to a new version (spec §4.5)` });
  }
  return out;
}

/** Whether one identity is released, by the working tree's own account (`tree`) or the baseline's (`base`). */
function releaseStatus(w: World, rules: "tree" | "base", pair: Pair, bundled: Bundled | undefined): Finding[] {
  const authority = rules === "base" && w.base ? w.base : w.tree;
  const proposed = authority !== w.tree;
  const k = key(pair);
  const bytes = authority.snapshot(pair.id, pair.version);
  if (!bytes) {
    if (proposed && w.tree.snapshot(pair.id, pair.version)) return [{ code: "release.not_accepted", ...pair, problem: `${k} has a snapshot in this tree and none at the baseline: its release is proposed, not accepted on the default branch` }];
    return [{ code: "schema.unreleased", ...pair, problem: `${k} has no snapshot at ${snapshotPath(pair.id, pair.version)}: it is a draft, and a stable release may not carry it` }];
  }
  const out: Finding[] = [];
  if (!names(authority.changelog().dated, pair.id, pair.version)) {
    if (proposed && names(w.tree.changelog().dated, pair.id, pair.version)) out.push({ code: "release.not_accepted", ...pair, problem: `${k} is named by a dated release heading in this tree and by none at the baseline: its release is proposed, not accepted on the default branch` });
    else out.push({ code: "release.heading_missing", ...pair, problem: `${k} has a snapshot, and no dated release heading in CHANGELOG.md names it; a release is a version heading that names the schema versions it publishes (spec §4.5)` });
  }
  // A release pull request releases a version by adding a heading. Naming a new snapshot under a
  // heading the baseline already has puts it in a release that was cut before it existed
  // (flyingrobots/parley#152). Headings are compared by version, never by date or text.
  if (!proposed && rules === "tree" && w.base && !w.base.snapshot(pair.id, pair.version)) {
    const naming = w.tree.changelog().releases.filter((r) => names(r.entry, pair.id, pair.version));
    const had = new Set(w.base.changelog().releases.map((r) => r.version));
    if (naming.length > 0 && naming.every((r) => had.has(r.version)))
      out.push({ code: "release.heading_backdated", ...pair, problem: `${k} has a snapshot the baseline does not, and the only dated heading naming it is ${naming.map((r) => `[${r.version}]`).join(", ")}, which the baseline already has; a new version is released by a new heading, not by adding it to a release that was already cut` });
  }
  const released = readDef(bytes);
  // An unreadable side is refused where it is read, as definition.unreadable, not compared here.
  if (bundled && !bundled.problem && !released.problem && !sameJsonValue(released.value, bundled.schema)) {
    const why = bundled.text === null ? inexactInBundle(released.value) : null;
    out.push({ code: "definition.differs", ...pair, problem: `the definition bundled for ${k} is not its released snapshot's, as a JSON value${why ? `: ${inexactClause("the snapshot", k, why)}` : ""}` });
  }
  return out;
}

/** A pin verified by content: a commit-shaped string is not enough. */
function pinFindings(w: World, rules: "tree" | "base", inv: Inventory, reportedInexact: ReadonlySet<string> = new Set()): Finding[] {
  const pin = inv.pin;
  if (!pin) return [];
  if (!/^[0-9a-f]{40}$/.test(pin.commit)) return [{ code: "pin.malformed", problem: `the source pin's commit is ${JSON.stringify(pin.commit)}, which is not a full commit id` }];
  const out: Finding[] = [];
  const byFile = inv.bundled.every((b) => b.file !== null);
  if (byFile) {
    for (const b of inv.bundled) if (!(b.file! in pin.files)) out.push({ code: "pin.malformed", id: b.id, version: b.version, problem: `the source pin records no digest for ${b.file}, which the package bundles as ${key(b)}` });
    for (const f of Object.keys(pin.files)) if (!inv.bundled.some((b) => b.file === f)) out.push({ code: "pin.malformed", path: `schemas/${f}`, problem: `the source pin records a digest for ${f}, which the package does not bundle` });
    for (const b of inv.bundled) if (b.file! in pin.files && sha256(b.text ?? "") !== pin.files[b.file!]) out.push({ code: "pin.bundle_differs", id: b.id, version: b.version, path: `schemas/${b.file}`, problem: `the text bundled for ${key(b)} does not have the digest the source pin records for ${b.file}` });
  }
  if (!w.git.commit(pin.commit)) return [...out, { code: "pin.commit_missing", problem: `the source pin names commit ${pin.commit}, which does not exist in this repository` }];
  const target = rules === "base" && w.baseCommit ? w.baseCommit : w.head;
  if (target && !w.git.isAncestor(pin.commit, target))
    out.push({ code: "pin.unreachable", problem: `the source pin's commit ${pin.commit} is not an ancestor of ${rules === "base" && w.baseCommit ? "the baseline" : "HEAD"} (${target}): the history being released does not contain the commit the schemas were copied from` });
  const covered = new Set<Bundled>();
  let resolvedAll = true;
  for (const [file, digest] of Object.entries(pin.files)) {
    const path = `schemas/${file}`, bytes = w.git.show(pin.commit, path);
    if (!bytes) { resolvedAll = false; out.push({ code: "pin.content_differs", path, problem: `${path} does not exist at the pinned commit ${pin.commit}` }); continue; }
    if (sha256(bytes) !== digest) out.push({ code: "pin.content_differs", path, problem: `${path} at the pinned commit ${pin.commit} has digest ${sha256(bytes)}, and the pin records ${digest}` });
    if (byFile) continue;
    const { value, problem } = readDef(bytes), pair = pairOf(value);
    if (!pair && !file.includes("/") && isPayloadDoc(value, problem)) continue;
    const b = pair ? inv.bundled.find((x) => key(x) === key(pair)) : undefined;
    if (!b) { out.push({ code: "pin.malformed", path, problem: `the source pin records ${file}, which at the pinned commit defines ${pair ? key(pair) : "no pair"}; the package bundles no such schema` }); continue; }
    covered.add(b);
    if (problem) out.push({ code: "definition.unreadable", id: b.id, version: b.version, path, problem: `${path} at the pinned commit ${pin.commit}, which the package's definition of ${key(b)} was copied from, states no single exact value: ${problem} (spec §4.5)` });
    else if (!b.problem && !sameJsonValue(value, b.schema)) {
      const why = inexactInBundle(value);
      // An artifact has no tree copy to compare, so report an unrepresentable TS pin number here.
      // On a source tree, suppress the duplicate only when the tree copy check actually reported it.
      if (why && b.text === null && inv.source !== "tree")
        out.push({ code: "copy.inexact", id: b.id, version: b.version, path, problem: inexactClause(`${path} at the pinned commit ${pin.commit}`, key(b), why) });
      else if (!(why && reportedInexact.has(key(b))))
        out.push({ code: "pin.bundle_differs", id: b.id, version: b.version, path, problem: `the definition bundled for ${key(b)} is not ${path} at the pinned commit ${pin.commit}, as a JSON value` });
    }
  }
  if (!byFile && resolvedAll) for (const b of inv.bundled) if (!covered.has(b)) out.push({ code: "pin.malformed", id: b.id, version: b.version, problem: `the source pin records no file that defines ${key(b)}, which the package bundles` });
  return out;
}

function packageFindings(w: World, rules: "tree" | "base", inv: Inventory): Finding[] {
  if (inv.unreadable) return [inv.unreadable];
  // Never a pass over nothing: a package with no bundled schema has no inventory to be eligible by.
  if (inv.bundled.length === 0) return [{ code: "inventory.empty", problem: "the package bundles no schema, so there is no inventory to judge; an empty inventory is a failure, never a pass" }];
  const out: Finding[] = [];
  // One coherent set (flyingrobots/parley-vous#149, ADR 0001). A wrapper selects no subset: its
  // inventory is the set its core embeds and the set generation made, so an identity it omits is
  // not thereby outside the distribution, and is judged below like every other.
  if (inv.core !== undefined && inv.setDigest !== inv.core)
    out.push({ code: "inventory.set_differs", problem: `the package's inventory is the schema set with digest ${inv.setDigest ?? "none"}, and the core it ships embeds the set ${inv.core} (core/identity.json): a wrapper carries exactly its core's set (ADR 0001), so an identity it omits would still be embedded and emitted, unjudged` });
  if (w.generated?.setDigest && inv.setDigest !== w.generated.setDigest)
    out.push({ code: "inventory.set_differs", path: MANIFEST, problem: `the package's inventory is the schema set with digest ${inv.setDigest ?? "none"}, and generation made the set ${w.generated.setDigest} (${MANIFEST}): a wrapper selects no subset of it (ADR 0001); re-sync the package` });
  const home = inv.home ?? (inv.source === "tree" ? inv.path : w.homes.get(inv.name));
  for (const m of w.generated?.modules ?? []) {
    const ours = Boolean(home && m.path.startsWith(`${home}/`));
    const held = ours ? inv.modules?.[inPackage(m.path)] : undefined;
    // An inventory that reads module digests (inv.modules) and holds none for a module the manifest
    // records under its home has left it out: refused, never a skipped comparison. A vendorable
    // Python file records no modules and stays exempt; a wheel and a crate record them.
    if (ours && inv.modules !== undefined && held === undefined)
      out.push({ code: "inventory.types_differ", path: m.path, problem: `the package carries no ${inPackage(m.path)}, which generation wrote (${MANIFEST}) with the schema set it pins: the package's generated types are missing` });
    else if (held !== undefined && held !== m.sha256)
      out.push({ code: "inventory.types_differ", path: m.path, problem: `the package's ${inPackage(m.path)} has digest ${held}, and generation wrote ${m.sha256} (${MANIFEST}) with the schema set it pins: the package's generated types are not those of the set it carries` });
  }
  const bundled = new Map(inv.bundled.map((b) => [key(b), b]));
  for (const d of inv.declared) if (!bundled.has(key(d))) out.push({ code: "inventory.declared_not_bundled", ...d, problem: `the package's source stamps ${key(d)} and its bundle holds no schema for that pair` });
  for (const b of inv.bundled) {
    if (b.problem) out.push({ code: "definition.unreadable", id: b.id, version: b.version, problem: `the definition bundled for ${key(b)} states no single exact value: ${b.problem} (spec §4.5)` });
    else if (b.text === null) {
      const why = inexactInBundle(b.schema);
      if (why) out.push({ code: "copy.inexact", id: b.id, version: b.version, problem: inexactClause("src/schemas.ts", key(b), why) });
    }
  }
  const reportedInexact = new Set<string>();
  if (inv.source === "tree") for (const b of inv.bundled) {
    const held = w.treeIndex.get(key(b));
    if (!held) out.push({ code: "copy.stale", id: b.id, version: b.version, problem: `the package bundles ${key(b)}, which no schema file in this tree defines; re-sync the package` });
    else if (!held.problem && !b.problem && !sameJsonValue(held.value, b.schema) && b.text === null && inexactInBundle(held.value)) {
      reportedInexact.add(key(b));
      out.push({ code: "copy.inexact", id: b.id, version: b.version, path: held.path, problem: inexactClause(held.path, key(b), inexactInBundle(held.value)!) });
    }
    else if (!held.problem && !b.problem && !sameJsonValue(held.value, b.schema)) out.push({ code: "copy.stale", id: b.id, version: b.version, path: held.path, problem: `the definition bundled for ${key(b)} is not ${held.path}'s, as a JSON value; re-sync the package` });
  }
  const identities = new Map<string, Pair>([...inv.bundled, ...inv.declared].map((p) => [key(p), { id: p.id, version: p.version }]));
  for (const [k, pair] of identities) out.push(...releaseStatus(w, rules, pair, bundled.get(k)));
  out.push(...pinFindings(w, rules, inv, reportedInexact));
  return out;
}

// ---- the check --------------------------------------------------------------------------------

/** Each crate under `crates/` by its name, and the version of the core crate, read from their Cargo.toml files as text. */
function cratesOf(repo: string): Pick<Context, "crates" | "coreVersion"> {
  const crates = new Map<string, string>();
  let coreVersion: string | null = null;
  const root = join(repo, "crates");
  for (const d of existsSync(root) ? readdirSync(root).sort() : []) {
    let m: { package?: { name?: unknown; version?: unknown } };
    try { m = Bun.TOML.parse(readFileSync(join(root, d, "Cargo.toml"), "utf8")) as typeof m; } catch { continue; }
    if (typeof m.package?.name !== "string") continue;
    crates.set(m.package.name, `crates/${d}`);
    if (m.package.name === CORE_CRATE && typeof m.package.version === "string") coreVersion = m.package.version;
  }
  return { crates, coreVersion };
}

export function checkRelease(o: Options): Line[] {
  if (o.frozenSince === "") throw new CheckError("release_check.usage", `--frozen-since needs a non-empty value; usage: ${USAGE}`);
  const repo = resolve(o.repo ?? ".");
  const git = new Git(repo);
  if (!existsSync(repo) || !git.run("rev-parse", "--git-dir").ok) throw new CheckError("release_check.not_a_repository", `${repo} is not a git repository; the snapshots, the changelog and the baseline are read from one`);
  const head = git.commit("HEAD");
  const baseLabel = o.base ?? "merge-base(HEAD, origin/main)";
  let baseCommit: string | null;
  if (o.base !== undefined) baseCommit = git.commit(o.base);
  else {
    const r = head && git.commit("origin/main") ? git.run("merge-base", "HEAD", "origin/main") : null;
    baseCommit = r?.ok ? r.out.toString("utf8").trim() : null;
  }
  const tree = workingTree(repo);
  const base = baseCommit ? atCommit(git, baseCommit) : null;
  let frozen: Frozen | null = null;
  if (o.frozenSince !== undefined) {
    const commit = git.commit(o.frozenSince);
    frozen = { label: o.frozenSince, commit, state: commit && head && git.isAncestor(commit, head) ? atCommit(git, commit) : null };
  }
  const dirs = existsSync(join(repo, "packages")) ? readdirSync(join(repo, "packages")).sort().filter((d) => existsSync(join(repo, "packages", d, "package.json"))) : [];
  const homes = new Map<string, string>();
  for (const d of dirs) { const n = (parseJson(readFileSync(join(repo, "packages", d, "package.json"))) as { name?: unknown } | undefined)?.name; if (typeof n === "string") homes.set(n, `packages/${d}`); }
  const generated = readGenerated(tree);
  const w: World = { git, head, tree, base, baseCommit, frozen, treeIndex: indexTree(repo, tree), generated, homes };
  const wanted = [...new Set((generated?.modules ?? []).map((m) => inPackage(m.path)))];
  const { phase } = o;

  const treeSet = treeSetOf(repo);
  const ctx: Context | null = o.artifacts?.length ? { wanted, treeSet, ...cratesOf(repo) } : null;
  const inventories: Inventory[] = o.artifacts?.length && ctx
    ? o.artifacts.map((a) => readArtifact(resolve(a), ctx))
    : dirs.map((d) => readPackageDir(join(repo, "packages", d), { source: "tree", path: relative(repo, join(repo, "packages", d)), sha256: null }, false, wanted, treeSet));

  const refuses = (f: Finding) => phase !== "development" || INCONSISTENT.has(f.code);
  const lines: Line[] = [{ event: "release.baseline", phase, base: baseLabel, commit: baseCommit, resolved: baseCommit !== null, snapshots: base?.snapshots().length ?? 0,
    frozen_since: frozen?.label ?? null, frozen_since_commit: frozen?.commit ?? null, frozen_since_snapshots: frozen?.commit ? atCommit(git, frozen.commit).snapshots().length : null,
  }];
  const refusal = (pkg: string | null, f: Finding): Refusal => ({ event: "release.refusal", phase, package: pkg, code: f.code, problem: f.problem, ...(f.id ? { id: f.id } : {}), ...(f.version ? { version: f.version } : {}), ...(f.path ? { path: f.path } : {}) });

  const shared = repositoryFindings(w, repo, baseLabel);
  for (const f of shared.filter(refuses)) lines.push(refusal(null, f));
  const eligible: string[] = [], notEligible: string[] = [];
  for (const inv of inventories) {
    // Eligibility is always the publication question; what this phase refuses may be less.
    const strict = packageFindings(w, "base", inv);
    const judged = phase === "candidate" ? packageFindings(w, "tree", inv) : strict;
    const mine = judged.filter(refuses);
    for (const f of mine) lines.push(refusal(inv.name, f));
    const blocking = new Map<string, { id: string; version: string; code: Code }>();
    const blockers = new Set<Code>(shared.map((f) => f.code));
    for (const f of strict) {
      if (f.id && f.version) blocking.set(`${f.id}@${f.version} ${f.code}`, { id: f.id, version: f.version, code: f.code });
      else blockers.add(f.code);
    }
    const ok = blocking.size === 0 && blockers.size === 0;
    (ok ? eligible : notEligible).push(inv.name);
    lines.push({
      event: "release.package", phase, package: inv.name, version: inv.version, source: inv.source, path: inv.path, sha256: inv.sha256,
      pin: inv.pin?.commit ?? null, bundled: inv.bundled.length, declared: inv.declared.length,
      passed: mine.length === 0, eligible: ok, blocking: [...blocking.values()], blockers: [...blockers].sort(),
    });
  }
  const refusals = lines.filter((l) => l.event === "release.refusal").length;
  // A check that looked at no package established nothing, so it is not a pass.
  lines.push({ event: "release.summary", phase, passed: refusals === 0 && inventories.length > 0, packages: inventories.length, eligible, not_eligible: notEligible, refusals });
  return lines;
}

export function stamp(l: Line) { return { ...l, _schema: OUTPUT_SCHEMA }; }

export function human(l: Line): string {
  switch (l.event) {
    case "release.baseline": return `BASELINE  ${l.base} ${l.resolved ? `= ${l.commit}, ${l.snapshots} released snapshot(s)` : "names no commit"}`
      + (l.frozen_since === null ? "" : `; frozen since ${l.frozen_since} ${l.frozen_since_commit ? `= ${l.frozen_since_commit}, ${l.frozen_since_snapshots} released snapshot(s)` : "names no commit"}`);
    case "release.refusal": return `REFUSED   ${l.package ?? "(repository)"}  ${l.code}${l.id ? `  ${l.id}@${l.version}` : ""}${l.path ? `  ${l.path}` : ""}  ${l.problem}`;
    case "release.package": {
      const why = [...l.blocking.map((b) => `${b.id}@${b.version} (${b.code})`), ...l.blockers];
      return `${l.passed ? "ok     " : "REFUSED"}   ${l.package} ${l.version ?? "-"}  ${l.source} ${l.path}  ${l.bundled} bundled, ${l.declared} declared; ${l.eligible ? "eligible for a stable release" : `not eligible: ${why.join(", ")}`}`;
    }
    case "release.summary": return `${l.passed ? "PASS" : "FAIL"}  ${l.phase}: ${l.packages} package(s), ${l.refusals} refusal(s); eligible: ${l.eligible.join(", ") || "none"}; not eligible: ${l.not_eligible.join(", ") || "none"}`;
    case "release.help": return `${l.usage}\n  ${l.intent}\n${PHASES.map((p) => `  ${p.padEnd(12)} ${l.phases[p]}`).join("\n")}`;
    case "error": return `ERROR  ${l.code}: ${l.problem}`;
  }
}

const USAGE = "release-check --phase development|candidate|publication [--base REF] [--frozen-since REF] [--repo DIR] [--artifact FILE]... [--human]";
export const HELP: Help = {
  event: "release.help",
  usage: USAGE,
  intent: "Say whether each package may be released as stable: every protocol schema it bundles or declares is released and frozen",
  phases: {
    development: "refuses an inconsistent source only; reports each package's eligibility and the schema identities that block it",
    candidate: "judges a release pull request: admits the snapshots it adds relative to the baseline, each named by a dated heading that is new too",
    publication: "requires every schema release at the baseline already; nothing proposed counts",
  },
  exit: { "0": "passed", "1": "refused", "2": "the check could not run" },
};

function parseArgs(argv: string[]): { help: boolean; prose: boolean; options: Options } {
  let phase: string | undefined, base: string | undefined, frozenSince: string | undefined, repo: string | undefined, help = false, prose = false;
  const artifacts: string[] = [];
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i] ?? "";
    const value = () => { const v = argv[++i]; if (v === undefined) throw new CheckError("release_check.usage", `${a} needs a value; usage: ${USAGE}`); return v; };
    if (a === "--human" || a === "--humanize") prose = true;
    else if (a === "--help" || a === "-h") help = true;
    else if (a === "--phase") phase = value();
    else if (a === "--base") base = value();
    else if (a === "--frozen-since") frozenSince = value();
    else if (a === "--repo") repo = value();
    else if (a === "--artifact") artifacts.push(value());
    else throw new CheckError("release_check.usage", `unrecognised argument ${JSON.stringify(a)}; usage: ${USAGE}`);
  }
  if (help) return { help, prose, options: { phase: "development" } };
  if (!PHASES.includes(phase as Phase)) throw new CheckError("release_check.usage", `--phase must be one of ${PHASES.join(", ")}${phase === undefined ? "" : `, not ${JSON.stringify(phase)}`}; usage: ${USAGE}`);
  return { help, prose, options: { phase: phase as Phase, ...(base === undefined ? {} : { base }), ...(frozenSince === undefined ? {} : { frozenSince }), ...(repo === undefined ? {} : { repo }), ...(artifacts.length ? { artifacts } : {}) } };
}

if (import.meta.main) {
  const argv = process.argv.slice(2);
  let prose = argv.includes("--human") || argv.includes("--humanize");
  const write = (l: Line, s: NodeJS.WriteStream) => s.write((prose ? human(l) : JSON.stringify(stamp(l))) + "\n");
  try {
    const parsed = parseArgs(argv);
    prose = parsed.prose;
    if (parsed.help) { write(HELP, process.stdout); process.exit(0); }
    const lines = checkRelease(parsed.options);
    for (const l of lines) write(l, process.stdout);
    const last = lines[lines.length - 1];
    process.exit(last?.event === "release.summary" && last.passed ? 0 : 1);
  } catch (e) {
    write({ event: "error", code: e instanceof CheckError ? e.code : "release_check.crashed", problem: (e as Error).message }, process.stderr);
    process.exit(2);
  }
}

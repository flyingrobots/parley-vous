#!/usr/bin/env bun
// The version gate's cases (flyingrobots/parley-vous#122), run through the real pipeline.
//
// The hermetic image (spec/generate/Dockerfile) runs `wesley-parley-vous versions --released released`
// in the same step that renders the schemas, so its success is a dependency of every output: a
// failure fails the build, so `bun run generate` and `bun run generate:check` write and pass
// nothing. The version rules are the generator's and are not written a second time here. This
// script plants each case in a temporary git repository holding a copy of the pipeline's inputs and
// runs the real `scripts/generate.ts` on it, in both modes, so every rejection is the real
// command's. It needs Docker: it is not a `bun test` (which has none), and it is no substitute for
// `bun test`'s digest check, which does not certify the version policy.
//
// A negative case is judged by the rule it must trip, not by a bad exit status alone: a version
// policy case must show the exact line `versions` prints for that rule and message, and a history
// case the named error code. Each has a control that differs only in what triggers the rule and
// must pass, so a stale output, a Docker failure or malformed input cannot pass as a rejection.
//
//   bun run generate:versions-cases           every case
//   bun run generate:versions-cases -- NAME   one case
//
// Exit: 0 every case behaved, 1 a case did not, 2 could not run.

import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { BRIDGE_SDL, DOCKERFILE, MANIFEST, MESSAGES, SCHEMAS, SDL } from "./generate.ts";

/** The message every case plants. */
export const ID = "parley-vous.warning";
const REPO = resolve(import.meta.dir, "..");

const schemaFile = (root: string) => join(root, SCHEMAS, `${ID}.schema.json`);
const snapshotPath = (root: string, version: string) => join(root, SCHEMAS, "released", ID, `${version}.schema.json`);

function snapshot(root: string, version: string, change: (doc: Record<string, any>) => void = () => {}): void {
  const doc = JSON.parse(readFileSync(schemaFile(root), "utf8"));
  doc.$id = String(doc.$id).split("/").slice(0, -1).concat(version).join("/");
  doc.properties._schema.properties.version.const = version;
  change(doc);
  mkdirSync(join(root, SCHEMAS, "released", ID), { recursive: true });
  writeFileSync(snapshotPath(root, version), JSON.stringify(doc, null, 2) + "\n");
}

/** The SDL with the planted message's version moved. */
function setVersion(root: string, version: string): void {
  const sdl = readFileSync(join(root, SDL), "utf8");
  const from = `@parley_vous_message(id: "${ID}", version: "1.0.0"`;
  if (!sdl.includes(from)) throw new Error(`${SDL}: no ${ID} at 1.0.0 to move`);
  writeFileSync(join(root, SDL), sdl.replace(from, `@parley_vous_message(id: "${ID}", version: "${version}"`));
}

/** A snapshot of the message at 1.0.0 that lacks a required field of its own: the draft then needs a major bump. */
function olderWithoutAField(root: string): void {
  snapshot(root, "1.0.0", (d) => {
    const gone = (d.required as string[]).find((k) => !["event", "t", "seq", "run", "_schema"].includes(k));
    if (!gone) throw new Error(`${ID} has no required field of its own to plant a major change with`);
    d.required = (d.required as string[]).filter((k) => k !== gone);
    delete d.properties[gone];
  });
}

const git = (root: string, ...args: string[]) => {
  const r = spawnSync("git", ["-C", root, "-c", "user.name=cases", "-c", "user.email=cases@example.invalid", "-c", "commit.gpgsign=false", ...args], { encoding: "utf8" });
  if (r.status !== 0) throw new Error(`git ${args.join(" ")}: ${r.stderr}`);
};

export interface Case {
  name: string;
  /** What the case is a control for, or null for a case that must be refused. */
  controlFor: string | null;
  /**
   * Plants the tree. The clean copy is committed as origin/main before it runs, unless `ownBaseline`:
   * then `plant` calls `commit()` itself, when the tree holds what the baseline should. `omit` names
   * paths the final tree leaves out, which is how history goes missing without deleting anything.
   */
  plant: (root: string, commit: () => void) => { omit?: string[] } | void;
  ownBaseline?: boolean;
  /** No origin/main at all. */
  noBaseline?: boolean;
  /** The line the image must print (versions rules), or the error code `generate.ts` must report (history rules). */
  expect: { versions: string } | { code: string };
}

export const CASES: Case[] = [
  // Rule: a released version never changes. The released history is the BASELINE's: each case
  // commits its snapshots as origin/main first, and what the candidate does comes after.
  { name: "changed-released-version", controlFor: null, ownBaseline: true, expect: { versions: `${ID} 1.0.0: ChangedAfterRelease` }, plant: (r, commit) => { snapshot(r, "1.0.0", (d) => { d.title = "a released title that was edited"; }); commit(); } },
  { name: "released-version-unchanged", controlFor: "changed-released-version", ownBaseline: true, expect: { versions: `${ID} 1.0.0: Released` }, plant: (r, commit) => { snapshot(r, "1.0.0"); commit(); } },
  // Rule: an unreleased version is bumped as far as its change needs.
  { name: "too-small-bump", controlFor: null, ownBaseline: true, expect: { versions: `${ID} 1.0.1: BumpTooSmall { from: "1.0.0", needed: Major, given: Patch }` }, plant: (r, commit) => { olderWithoutAField(r); commit(); setVersion(r, "1.0.1"); } },
  { name: "adequate-bump", controlFor: "too-small-bump", ownBaseline: true, expect: { versions: `${ID} 2.0.0: Draft { from: "1.0.0", needed: Major }` }, plant: (r, commit) => { olderWithoutAField(r); commit(); setVersion(r, "2.0.0"); } },
  // A candidate cannot release itself: its own matching 1.0.1 snapshot is not baseline history, so the bump is still too small.
  { name: "candidate-adds-its-own-snapshot", controlFor: null, ownBaseline: true, expect: { versions: `${ID} 1.0.1: BumpTooSmall { from: "1.0.0", needed: Major, given: Patch }` }, plant: (r, commit) => { olderWithoutAField(r); commit(); setVersion(r, "1.0.1"); snapshot(r, "1.0.1"); } },
  // Rule: an unreleased version is not below the latest release.
  { name: "below-the-latest", controlFor: null, ownBaseline: true, expect: { versions: `${ID} 1.0.0: BelowLatestRelease { latest: "2.0.0" }` }, plant: (r, commit) => { snapshot(r, "2.0.0"); commit(); } },
  { name: "above-the-latest", controlFor: "below-the-latest", ownBaseline: true, expect: { versions: `${ID} 3.0.0: Draft { from: "2.0.0", needed: None }` }, plant: (r, commit) => { snapshot(r, "2.0.0"); commit(); setVersion(r, "3.0.0"); } },
  // History the baseline holds is never an empty baseline: the folder gone, or one file gone, or one edited.
  { name: "history-folder-missing", controlFor: null, ownBaseline: true, expect: { code: "generate.released_missing" }, plant: (r, commit) => { snapshot(r, "1.0.0"); commit(); return { omit: [join(SCHEMAS, "released")] }; } },
  { name: "history-file-deleted", controlFor: null, ownBaseline: true, expect: { code: "generate.released_missing" }, plant: (r, commit) => { snapshot(r, "1.0.0"); snapshot(r, "1.1.0"); commit(); return { omit: [join(SCHEMAS, "released", ID, "1.1.0.schema.json")] }; } },
  { name: "history-file-edited", controlFor: null, ownBaseline: true, expect: { code: "generate.released_modified" }, plant: (r, commit) => { snapshot(r, "1.0.0"); commit(); snapshot(r, "1.0.0", (d) => { d.title = "edited after release"; }); } },
  { name: "history-present", controlFor: "history-file-deleted", ownBaseline: true, expect: { versions: `${ID} 1.0.0: Released` }, plant: (r, commit) => { snapshot(r, "1.0.0"); snapshot(r, "1.1.0"); commit(); } },
  // No baseline to show that no release exists: not an empty baseline.
  { name: "baseline-unresolved", controlFor: null, noBaseline: true, expect: { code: "generate.released_baseline_unresolved" }, plant: () => {} },
  { name: "no-release-history", controlFor: "baseline-unresolved", expect: { versions: `${ID} 1.0.0: New` }, plant: () => {} },
];

/** A copy of the pipeline's inputs as a git repository whose origin/main is the baseline, with the case planted. */
function tree(c: Case): string {
  const root = mkdtempSync(join(tmpdir(), `parley-versions-${c.name}-`));
  for (const p of ["package.json", "Cargo.toml", "Cargo.lock", "crates", "examples/hello/rust", SDL, BRIDGE_SDL, DOCKERFILE, SCHEMAS, "generated", MESSAGES]) {
    mkdirSync(join(root, p, ".."), { recursive: true });
    // The real schemas/released/, if there is one, is not copied: each fixture builds its own released set.
    // Skip Rust build output directories (`target/`) if present so the build context stays small.
    cpSync(join(REPO, p), join(root, p), { recursive: true, filter: (src) => src !== join(REPO, SCHEMAS, "released") && basename(src) !== "target" });
  }
  git(root, "init", "-q", "-b", "work");
  const commit = () => {
    git(root, "add", "-A");
    git(root, "commit", "-q", "-m", "baseline", "--allow-empty");
    if (!c.noBaseline) git(root, "update-ref", "refs/remotes/origin/main", "HEAD");
  };
  if (!c.ownBaseline) commit();
  const planted = c.plant(root, commit);
  if (!planted?.omit?.length) return root;
  // The final tree is the planted one without what went missing: a copy that skips it, with the history alongside.
  const left = new Set(planted.omit.map((p) => join(root, p)));
  const final = mkdtempSync(join(tmpdir(), `parley-versions-${c.name}-missing-`));
  cpSync(root, final, { recursive: true, filter: (src) => ![...left].some((l) => src === l || src.startsWith(`${l}/`)) });
  return final;
}

interface Run { status: number; out: string; log: string }
function generate(root: string, mode: "generate" | "check"): Run {
  const r = spawnSync("bun", [join(REPO, "scripts/generate.ts"), ...(mode === "check" ? ["--check"] : [])], { cwd: root, encoding: "utf8", maxBuffer: 1 << 27 });
  return { status: r.status ?? 1, out: r.stdout ?? "", log: r.stderr ?? "" };
}
/** Every committed output of the pipeline, as one string: what a refused `generate` must leave alone. */
const digest = (root: string) => [
  ...readdirSync(join(root, SCHEMAS)).filter((f) => f.endsWith(".schema.json")).sort().map((f) => join(SCHEMAS, f)),
  "generated/parley-vous.schema.json", MANIFEST, MESSAGES,
].map((p) => readFileSync(join(root, p), "utf8")).join("\0");

/** What `versions` printed, by message: `<id> <version>: <verdict>` lines, whatever the log's own prefix on each. */
export function verdicts(log: string): Map<string, string> {
  const out = new Map<string, string>();
  for (const line of log.split("\n")) {
    const at = line.indexOf("parley-vous.");
    if (at < 0 || (at > 0 && line[at - 1] !== " ")) continue;
    const [id, version, ...verdict] = line.slice(at).trimEnd().split(" ");
    if (id && version?.endsWith(":") && /^\d/.test(version) && verdict.length > 0) out.set(id, `${version.slice(0, -1)}: ${verdict.join(" ")}`);
  }
  return out;
}

/** Judges one case in one mode; returns what is wrong, or null. */
function judge(c: Case, mode: "generate" | "check", before: string, root: string, run: Run): string | null {
  const refused = c.controlFor === null;
  if ("versions" in c.expect) {
    // The exact verdict of the planted message, and `New` (no history) for every other protocol message.
    const got = verdicts(run.log);
    const expected = c.expect.versions.slice(ID.length + 1);
    const messages = readdirSync(join(root, SCHEMAS))
      .filter((f) => f.endsWith(".schema.json") && /\/schemas\/([^/]+)\/([^/]+)$/.test(String(JSON.parse(readFileSync(join(root, SCHEMAS, f), "utf8")).$id ?? "")))
      .length;
    if (got.size !== messages) return `expected a verdict for each of the ${messages} messages, got ${got.size}`;
    if (got.get(ID) !== expected) return `the verdict for ${ID} is ${JSON.stringify(got.get(ID))}, expected ${JSON.stringify(expected)}`;
    for (const [id, v] of got) if (id !== ID && !v.endsWith(": New")) return `another message changed verdict: ${id} is ${v}`;
  }
  if (!refused) return run.status === 0 ? null : `a control must pass: exit ${run.status}`;
  if (run.status !== 2) return `expected exit 2 (could not run), got ${run.status}`;
  // Every rejected invocation, in either mode, leaves the committed outputs as they were.
  if (digest(root) !== before) return `a refused ${mode} changed the committed outputs`;
  if ("code" in c.expect) {
    return run.out.includes(`"code":"${c.expect.code}"`) ? null : `expected the error code ${c.expect.code}, stdout: ${run.out.trim().slice(0, 300)}`;
  }
  if (!run.out.includes('"code":"generate.docker_failed"')) return `expected generate.docker_failed from the image, stdout: ${run.out.trim().slice(0, 300)}`;
  return null;
}

export function main(argv: string[]): number {
  const want = argv.filter((a) => !a.startsWith("--"));
  const cases = CASES.filter((c) => want.length === 0 || want.includes(c.name));
  if (cases.length === 0) { console.error(`no such case: ${want.join(", ")}`); return 2; }
  let bad = 0;
  for (const c of cases) {
    // A control that changes the SDL is run in generate mode only: its outputs are not the committed ones.
    for (const mode of c.controlFor === null ? (["check", "generate"] as const) : (["generate"] as const)) {
      const root = tree(c);
      const before = digest(root);
      const run = generate(root, mode);
      const why = judge(c, mode, before, root, run);
      console.log(JSON.stringify({ case: c.name, mode, role: c.controlFor === null ? "must be refused" : `control for ${c.controlFor}`, expect: c.expect, status: run.status, ok: why === null, ...(why ? { why } : {}) }));
      if (why) { bad++; console.error(run.log.split("\n").slice(-12).join("\n")); }
    }
  }
  return bad === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(main(process.argv.slice(2)));

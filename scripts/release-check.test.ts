// Release eligibility (flyingrobots/parley#145). Every row of the issue's acceptance table and every
// positive control is a named case here, run on a throwaway repository with real git history: the
// checker's subject is what a commit, a baseline and an artifact say about each other, so a fixture
// without history would test nothing. The package copies in each fixture are written by the
// repository's real sync scripts, so the bundle format under test is the one the packages ship.
// The ledger is docs/workflows/release-spec/test-plan.md.
import { liftDefaultTimeout } from "./test-timeout";
import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { RETIRED_SNAPSHOTS, checkRelease, human, stamp, type Code, type Line, type PackageLine, type Phase, type Refusal } from "./release-check.ts";
import { VOUS, PY, READ, REPO, SLOW, FOLD, acceptOnMain, addDrafts, buildReleased, commit, edit, get, git, put, releaseDrafts, run, schemaDoc, snap, sync, text, top } from "./release-fixtures.ts";

liftDefaultTimeout();

const PHASES: Phase[] = ["development", "candidate", "publication"];
const scratch = mkdtempSync(join(tmpdir(), "parley-release-check-"));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));
let made = 0;

const templates = { released: join(scratch, "template-released"), drafts: join(scratch, "template-drafts") };
beforeAll(() => {
  buildReleased(templates.released);
  cpSync(templates.released, templates.drafts, { recursive: true });
  addDrafts(templates.drafts);
}, SLOW);

/** A private copy of a template, history included. */
function fixture(of: keyof typeof templates): string {
  const dir = join(scratch, `repo-${++made}`);
  cpSync(templates[of], dir, { recursive: true });
  return dir;
}

/** Pack a package directory the way npm lays a tarball out: every file under `package/`. */
function pack(dir: string, pkg: string, mutate?: (staged: string) => void): string {
  const stage = join(scratch, `stage-${++made}`);
  cpSync(join(dir, "packages", pkg), join(stage, "package"), { recursive: true });
  mutate?.(join(stage, "package"));
  const out = join(scratch, `${pkg}-${made}.tgz`);
  run("tar", ["-czf", out, "-C", stage, "package"], scratch);
  return out;
}

const refusals = (lines: Line[]) => lines.filter((l): l is Refusal => l.event === "release.refusal");
const codes = (lines: Line[]) => [...new Set(refusals(lines).map((r) => r.code))].sort();
const packages = (lines: Line[]) => lines.filter((l): l is PackageLine => l.event === "release.package");
const pkg = (lines: Line[], name: string) => { const p = packages(lines).find((x) => x.package === name); if (!p) throw new Error(`no release.package line for ${name}`); return p; };
const summary = (lines: Line[]) => { const s = lines[lines.length - 1]; if (s?.event !== "release.summary") throw new Error("the last line is not release.summary"); return s; };
const pairs = (p: PackageLine) => p.blocking.map((b) => `${b.id}@${b.version}`).sort();

const everyLine: Line[] = [];
/** Run the checker in-process and keep its lines for the schema case at the end. */
function check(o: Parameters<typeof checkRelease>[0]): Line[] {
  const lines = checkRelease(o);
  everyLine.push(...lines);
  return lines;
}

describe("release eligibility: refusals (flyingrobots/parley#145)", () => {
  test("RLC-1: all copies agree on a draft schema: candidate and publication reject, naming the identity", () => {
    const dir = fixture("drafts");
    for (const phase of ["candidate", "publication"] as const) {
      const lines = check({ phase, repo: dir });
      expect(summary(lines).passed).toBe(false);
      const named = refusals(lines).filter((r) => r.code === "schema.unreleased");
      for (const name of [VOUS, READ, PY]) {
        expect(named.filter((r) => r.package === name).map((r) => `${r.id}@${r.version}`).sort(), `${phase} ${name}`).toEqual(["parley-vous.lens@1.1.0", "parley-vous.query@1.1.0"]);
        expect(pkg(lines, name).passed).toBe(false);
      }
    }
  }, SLOW);

  test("RLC-2: a snapshot exists but no release heading names it: rejected", () => {
    const dir = fixture("drafts");
    for (const id of ["parley-vous.query", "parley-vous.lens"]) put(dir, snap(id, "1.1.0"), get(dir, top(id)));
    commit(dir, "snapshots with no dated heading");
    const candidate = check({ phase: "candidate", repo: dir });
    expect(codes(candidate)).toEqual(["release.heading_missing"]);
    expect(refusals(candidate).filter((r) => r.package === READ).map((r) => `${r.id}@${r.version}`).sort()).toEqual(["parley-vous.lens@1.1.0", "parley-vous.query@1.1.0"]);
    // Accepted on the default branch in that state, it is still not a release.
    acceptOnMain(dir);
    expect(codes(check({ phase: "publication", repo: dir }))).toEqual(["release.heading_missing"]);
  }, SLOW);

  test("RLC-3: a released snapshot, its top-level file and every bundled copy changed together: rejected against the baseline", () => {
    const dir = fixture("released");
    git(dir, "checkout", "-q", "-b", "coordinated");
    const changed = text({ ...schemaDoc("parley-vous.error", "2.0.0"), description: "a released version, edited in place" });
    put(dir, top("parley-vous.error"), changed);
    put(dir, snap("parley-vous.error", "2.0.0"), changed);
    commit(dir, "S': edit a released schema and its snapshot together");
    sync(dir);
    commit(dir, "P': every package copy re-synced from the edit");
    // The known failure mode: compared with itself, the candidate is flawless.
    for (const phase of PHASES) expect(refusals(check({ phase, repo: dir, base: "HEAD" })), `${phase} against itself`).toEqual([]);
    // Against a baseline it did not choose, every phase refuses it.
    for (const phase of PHASES) {
      const lines = check({ phase, repo: dir });
      expect(summary(lines).passed, phase).toBe(false);
      const r = refusals(lines).find((x) => x.code === "snapshot.modified");
      expect(r?.path, phase).toBe(snap("parley-vous.error", "2.0.0"));
      for (const p of packages(lines)) expect(p.eligible, `${phase} ${p.package}`).toBe(false);
    }
  }, SLOW);

  test("RLC-4: a previously released snapshot is deleted: rejected", () => {
    const dir = fixture("released");
    rmSync(join(dir, snap("parley-vous.lens", "1.0.0")));
    commit(dir, "delete a released snapshot");
    for (const phase of PHASES) {
      const lines = check({ phase, repo: dir, base: "origin/main" });
      expect(summary(lines).passed, phase).toBe(false);
      expect(refusals(lines).find((x) => x.code === "snapshot.deleted")?.path, phase).toBe(snap("parley-vous.lens", "1.0.0"));
    }
  }, SLOW);

  test("RLC-5a: a source pin with valid syntax whose commit holds different content: rejected", () => {
    const dir = fixture("released");
    // A well-formed digest that is not the digest of that file at the pinned commit.
    edit(dir, "packages/parley-vous/src/schemas.ts", /("parley-vous\.error\.schema\.json": ")[0-9a-f]{64}/, `$1${"ab".repeat(32)}`);
    edit(dir, "packages/parley-vous-py/parley_emit.py", /("parley-vous\.error\.schema\.json": ")[0-9a-f]{64}/, `$1${"ab".repeat(32)}`);
    for (const phase of ["candidate", "publication"] as const) {
      const lines = check({ phase, repo: dir });
      for (const name of [VOUS, PY]) {
        const r = refusals(lines).filter((x) => x.package === name);
        expect(r.map((x) => x.code), `${phase} ${name}`).toContain("pin.content_differs");
        expect(r.find((x) => x.code === "pin.content_differs")?.path).toBe("schemas/parley-vous.error.schema.json");
      }
      expect(pkg(lines, READ).passed).toBe(true);
    }
  }, SLOW);

  test("RLC-5b: a source pin that is a commit-shaped string naming no commit: rejected", () => {
    const dir = fixture("released");
    edit(dir, "packages/parley-read/src/schemas.ts", /commit: "[0-9a-f]{40}"/, `commit: "${"0123456789".repeat(4)}"`);
    for (const phase of ["candidate", "publication"] as const) {
      const lines = check({ phase, repo: dir });
      expect(refusals(lines).filter((x) => x.package === READ).map((x) => x.code), phase).toEqual(["pin.commit_missing"]);
      expect(pkg(lines, VOUS).passed).toBe(true);
    }
  }, SLOW);

  test("RLC-5c: a source pin naming a real commit whose schema is not the bundled one: rejected", () => {
    const dir = fixture("drafts");
    const { p } = releaseDrafts(dir);
    acceptOnMain(dir, p);
    // The pin still names S, and S's digests are still recorded, but the bundled definition is another.
    edit(dir, "packages/parley-vous/src/schemas.ts", '"title": "parley-vous.error"', '"title": "parley-vous.error, as nobody released it"');
    const lines = check({ phase: "publication", repo: dir });
    expect(refusals(lines).filter((x) => x.package === VOUS).map((x) => x.code).sort()).toEqual(["copy.stale", "definition.differs", "pin.bundle_differs"]);
  }, SLOW);

  test("RLC-5d: a source pin that is not a commit id, or that covers other files than the bundle holds: rejected", () => {
    const dir = fixture("released");
    edit(dir, "packages/parley-read/src/schemas.ts", /commit: "[0-9a-f]{40}"/, 'commit: "main"');
    // A pin that vouches for two of the three schemas the package bundles.
    edit(dir, "packages/parley-vous/src/schemas.ts", /\n  "parley-vous\.error\.schema\.json": "[0-9a-f]{64}",/, "");
    for (const phase of ["candidate", "publication"] as const) {
      const lines = check({ phase, repo: dir });
      expect(refusals(lines).filter((x) => x.package === READ).map((x) => x.code), phase).toEqual(["pin.malformed"]);
      expect(refusals(lines).filter((x) => x.package === VOUS).map((x) => `${x.code} ${x.id}@${x.version}`), phase).toEqual(["pin.malformed parley-vous.error@2.0.0"]);
    }
    // A malformed pin is an inconsistency of the source, so development refuses it too.
    expect(codes(check({ phase: "development", repo: dir }))).toEqual(["pin.malformed"]);
  }, SLOW);

  test("RLC-6: the checkout is correct but the packed artifact is stale: rejected when given the artifact", () => {
    const dir = fixture("released");
    expect(summary(check({ phase: "publication", repo: dir })).passed).toBe(true);
    const tarball = pack(dir, "parley-read", (staged) => {
      const p = join(staged, "src/schemas.ts");
      writeFileSync(p, readFileSync(p, "utf8").replace('"title": "parley-vous.query"', '"title": "parley-vous.query, packed before the release"'));
    });
    const lines = check({ phase: "publication", repo: dir, artifacts: [tarball] });
    expect(summary(lines).passed).toBe(false);
    const r = refusals(lines).filter((x) => x.code === "definition.differs");
    expect(r.map((x) => `${x.package} ${x.id}@${x.version}`)).toEqual([`${READ} parley-vous.query@1.0.0`]);
    expect(pkg(lines, READ).source).toBe("artifact");
    // The same for the vendorable file: a stale copy beside a correct checkout.
    const stale = join(scratch, "stale_parley_emit.py");
    writeFileSync(stale, get(dir, "packages/parley-vous-py/parley_emit.py").replace('\\"title\\": \\"parley-vous.error\\"', '\\"title\\": \\"parley-vous.error, vendored long ago\\"'));
    const py = check({ phase: "publication", repo: dir, artifacts: [stale] });
    expect(codes(py)).toContain("definition.differs");
    expect(summary(py).passed).toBe(false);
  }, SLOW);

  test("RLC-7: a built-in identity a package advertises is absent from its bundled inventory: rejected", () => {
    const dir = fixture("released");
    edit(dir, "packages/parley-read/src/query.ts", '"1.0.0"', '"1.4.0"');
    for (const phase of PHASES) {
      const lines = check({ phase, repo: dir });
      const r = refusals(lines).filter((x) => x.code === "inventory.declared_not_bundled");
      expect(r.map((x) => `${x.package} ${x.id}@${x.version}`), phase).toEqual([`${READ} parley-vous.query@1.4.0`]);
      expect(pkg(lines, READ).passed).toBe(false);
      expect(pkg(lines, READ).eligible).toBe(false);
    }
  }, SLOW);

  test("RLC-8a: an empty inventory is a failure with a code that says so, never a pass", () => {
    const dir = fixture("released");
    put(dir, "packages/parley-vous/src/schemas.ts", [
      "// Generated by scripts/sync-schemas.ts. Do not edit; edit schemas/ at the repository root.",
      `export const SCHEMA_SOURCE = { commit: "${git(dir, "rev-parse", "HEAD")}", files: {} } as const;`,
      "export const SCHEMAS: ReadonlyArray<{ id: string; version: string; schema: Record<string, unknown> }> = [];",
      "",
    ].join("\n"));
    put(dir, "packages/parley-vous/src/run.ts", "export const SCHEMA_IDS = {} as const;\n");
    for (const phase of PHASES) {
      const lines = check({ phase, repo: dir });
      expect(refusals(lines).filter((x) => x.package === VOUS).map((x) => x.code), phase).toEqual(["inventory.empty"]);
      expect(pkg(lines, VOUS).passed).toBe(false);
      expect(pkg(lines, VOUS).eligible).toBe(false);
      expect(summary(lines).passed).toBe(false);
    }
  }, SLOW);

  test("RLC-8b: an inventory that cannot be read is a failure with a code that says so", () => {
    const dir = fixture("released");
    rmSync(join(dir, "packages/parley-read/src/schemas.ts"));
    edit(dir, "packages/parley-vous-py/parley_emit.py", "# BEGIN SCHEMAS", "# START SCHEMAS");
    edit(dir, "packages/parley-vous/src/schemas.ts", "export const SCHEMAS:", "export const SCHEMATA:");
    for (const phase of PHASES) {
      const lines = check({ phase, repo: dir });
      for (const name of [VOUS, READ, PY]) expect(refusals(lines).filter((x) => x.package === name).map((x) => x.code), `${phase} ${name}`).toEqual(["inventory.unreadable"]);
      expect(summary(lines).passed).toBe(false);
    }
  }, SLOW);

  test("RLC-8c: an artifact that cannot be read is a failure with a code that says so", () => {
    const dir = fixture("released");
    const garbage = join(scratch, "garbage.tgz");
    writeFileSync(garbage, "this is not a gzip stream\n");
    const empty = join(scratch, "no-package-inside.tgz");
    mkdirSync(join(scratch, "elsewhere/other"), { recursive: true });
    writeFileSync(join(scratch, "elsewhere/other/readme.txt"), "no package directory\n");
    run("tar", ["-czf", empty, "-C", join(scratch, "elsewhere"), "other"], scratch);
    const unknown = join(scratch, "artifact.zip");
    writeFileSync(unknown, "PK");
    for (const artifact of [join(scratch, "absent.tgz"), garbage, empty, unknown, join(scratch, "absent.py")]) {
      for (const phase of PHASES) {
        const lines = check({ phase, repo: dir, artifacts: [artifact] });
        expect(codes(lines), `${phase} ${artifact}`).toEqual(["artifact.unreadable"]);
        expect(summary(lines).passed).toBe(false);
        expect(summary(lines).eligible).toEqual([]);
      }
    }
  }, SLOW);

  test("RLC-9: with no baseline to compare with, candidate and publication refuse and development says so", () => {
    const dir = fixture("released");
    git(dir, "update-ref", "-d", "refs/remotes/origin/main");
    for (const phase of ["candidate", "publication"] as const) {
      const lines = check({ phase, repo: dir });
      expect(codes(lines), phase).toEqual(["baseline.unresolved"]);
      expect(summary(lines).passed).toBe(false);
    }
    const unknown = check({ phase: "publication", repo: dir, base: "no-such-ref" });
    expect(codes(unknown)).toEqual(["baseline.unresolved"]);
    const dev = check({ phase: "development", repo: dir });
    expect(summary(dev).passed).toBe(true);
    expect(dev[0]).toMatchObject({ event: "release.baseline", resolved: false, commit: null });
    // Nothing was compared with a baseline, so nothing is reported as eligible.
    for (const p of packages(dev)) { expect(p.eligible).toBe(false); expect(p.blockers).toContain("baseline.unresolved"); }
  }, SLOW);

  test("RLC-10: a release whose schema commit was squashed away is rejected: the pin's commit is not on the default branch", () => {
    const dir = fixture("drafts");
    releaseDrafts(dir);
    git(dir, "checkout", "-q", "main");
    git(dir, "merge", "-q", "--squash", "release");
    commit(dir, "the release, squash-merged");
    acceptOnMain(dir);
    const lines = check({ phase: "publication", repo: dir });
    expect(codes(lines)).toEqual(["pin.unreachable"]);
    expect(summary(lines).not_eligible.sort()).toEqual([VOUS, PY, READ].sort());
  }, SLOW);
});

describe("release eligibility: positive controls and edges (flyingrobots/parley#145)", () => {
  test("RLC-11: a tree with honestly declared drafts passes development and reports which packages are not eligible and why", () => {
    const dir = fixture("drafts");
    const lines = check({ phase: "development", repo: dir });
    expect(refusals(lines)).toEqual([]);
    expect(summary(lines)).toMatchObject({ phase: "development", passed: true, packages: 3, eligible: [], refusals: 0 });
    expect(summary(lines).not_eligible.sort()).toEqual([VOUS, PY, READ].sort());
    for (const name of [VOUS, READ, PY]) {
      const p = pkg(lines, name);
      expect(p.passed).toBe(true);
      expect(p.eligible).toBe(false);
      expect(pairs(p)).toEqual(["parley-vous.lens@1.1.0", "parley-vous.query@1.1.0"]);
      expect(p.blocking.every((b) => b.code === "schema.unreleased")).toBe(true);
      expect(p.blockers).toEqual([]);
    }
    expect(pkg(lines, READ)).toMatchObject({ source: "tree", version: "0.2.0", bundled: 5, declared: 2 });
    // Both npm packages are synced by the one script, the reader's rule: the released 1.0.0 of each
    // draft is bundled beside it (flyingrobots/parley-vous#216).
    expect(pkg(lines, VOUS)).toMatchObject({ bundled: 5, declared: 1 });
    expect(pkg(lines, PY)).toMatchObject({ bundled: 3, declared: 1 });
  }, SLOW);

  test("RLC-12: a tree and an artifact bundling only released schemas pass publication", () => {
    const dir = fixture("released");
    const tree = check({ phase: "publication", repo: dir });
    expect(refusals(tree)).toEqual([]);
    expect(summary(tree)).toMatchObject({ passed: true, refusals: 0, not_eligible: [] });
    expect(summary(tree).eligible.sort()).toEqual([VOUS, PY, READ].sort());
    const tarballs = [pack(dir, "parley-vous"), pack(dir, "parley-read")];
    const file = join(dir, "packages/parley-vous-py/parley_emit.py");
    const lines = check({ phase: "publication", repo: dir, artifacts: [...tarballs, file] });
    expect(refusals(lines)).toEqual([]);
    expect(summary(lines)).toMatchObject({ passed: true, packages: 3, not_eligible: [] });
    for (const p of packages(lines)) {
      expect(p).toMatchObject({ source: "artifact", passed: true, eligible: true, blocking: [], blockers: [] });
      expect(p.sha256).toMatch(/^[0-9a-f]{64}$/);
      expect(p.pin).toBe(git(dir, "rev-parse", "HEAD~1"));
    }
    expect(packages(lines).map((p) => p.package)).toEqual([VOUS, READ, "parley_emit.py"]);
    expect(pkg(lines, "parley_emit.py").version).toBe("0.3.0");
  }, SLOW);

  test("RLC-13: a release PR that adds snapshots and their heading passes candidate and fails publication until merged", () => {
    const dir = fixture("drafts");
    const { s } = releaseDrafts(dir);
    const candidate = check({ phase: "candidate", repo: dir });
    expect(refusals(candidate)).toEqual([]);
    expect(summary(candidate).passed).toBe(true);
    for (const p of packages(candidate)) {
      expect(p.pin).toBe(s);
      // Reviewable, and still not a release: the default branch has not accepted it.
      expect(p.eligible).toBe(false);
      expect(p.blocking.map((b) => b.code)).toEqual(["release.not_accepted", "release.not_accepted"]);
    }
    const before = check({ phase: "publication", repo: dir });
    expect(summary(before).passed).toBe(false);
    expect(codes(before)).toEqual(["pin.unreachable", "release.not_accepted"]);
    expect(refusals(before).filter((r) => r.package === READ && r.code === "release.not_accepted").map((r) => `${r.id}@${r.version}`).sort()).toEqual(["parley-vous.lens@1.1.0", "parley-vous.query@1.1.0"]);
    // Merged with a merge commit, S stays reachable and the same tree is a release.
    git(dir, "checkout", "-q", "main");
    git(dir, "merge", "-q", "--no-ff", "-m", "Merge the 0.2.1 release", "release");
    acceptOnMain(dir);
    const after = check({ phase: "publication", repo: dir });
    expect(refusals(after)).toEqual([]);
    expect(summary(after).eligible.sort()).toEqual([VOUS, PY, READ].sort());
    // Development on the merged tree now reports every package eligible.
    expect(summary(check({ phase: "development", repo: dir })).not_eligible).toEqual([]);
  }, SLOW);

  test("RLC-14: a package that declares no built-in identity is judged by what it bundles", () => {
    const dir = fixture("released");
    put(dir, "packages/parley-read/src/query.ts", "export const VIEWS = [] as const;\n");
    put(dir, "packages/parley-read/src/digest.ts", "export const NOTHING = 0;\n");
    const lines = check({ phase: "publication", repo: dir });
    expect(refusals(lines)).toEqual([]);
    expect(pkg(lines, READ)).toMatchObject({ declared: 0, bundled: 3, passed: true, eligible: true });
  }, SLOW);

  test("RLC-15: a top-level file that differs from its snapshot only in key order passes; the snapshot is byte-frozen", () => {
    const dir = fixture("released");
    git(dir, "checkout", "-q", "-b", "reorder");
    const doc = schemaDoc("parley-vous.error", "2.0.0");
    const reordered = text(Object.fromEntries(Object.entries(doc).reverse()));
    expect(reordered).not.toBe(get(dir, top("parley-vous.error")));
    expect(JSON.parse(reordered)).toEqual(JSON.parse(get(dir, top("parley-vous.error"))));
    put(dir, top("parley-vous.error"), reordered);
    commit(dir, "the top-level file re-serialised, the value unchanged");
    sync(dir);
    commit(dir, "package copies synced from it");
    const lines = check({ phase: "candidate", repo: dir });
    expect(refusals(lines)).toEqual([]);
    expect(summary(lines).passed).toBe(true);
    // The same re-serialisation of the snapshot is a change to a released version.
    put(dir, snap("parley-vous.error", "2.0.0"), reordered);
    commit(dir, "the snapshot re-serialised");
    expect(codes(check({ phase: "candidate", repo: dir }))).toEqual(["snapshot.modified"]);
    // And a top-level file that differs in value is refused whatever its bytes.
    git(dir, "checkout", "-q", "HEAD~1", "--", snap("parley-vous.error", "2.0.0"));
    put(dir, top("parley-vous.error"), text({ ...doc, description: "changed" }));
    const differs = check({ phase: "development", repo: dir });
    expect(refusals(differs).find((r) => r.code === "toplevel.differs")).toMatchObject({ id: "parley-vous.error", version: "2.0.0", path: top("parley-vous.error") });
  }, SLOW);

  test("RLC-16: a snapshot whose content names another identity than its path is rejected", () => {
    const dir = fixture("drafts");
    releaseDrafts(dir);
    // The 1.1.0 path re-pointed at the 1.0.0 definition.
    put(dir, snap("parley-vous.query", "1.1.0"), get(dir, snap("parley-vous.query", "1.0.0")));
    const lines = check({ phase: "candidate", repo: dir });
    expect(refusals(lines).find((r) => r.code === "snapshot.mismatched")?.path).toBe(snap("parley-vous.query", "1.1.0"));
    expect(summary(lines).passed).toBe(false);
  }, SLOW);

  test("RLC-17: the default baseline is the merge base with origin/main, and --base names another", () => {
    const dir = fixture("drafts");
    const main = git(dir, "rev-parse", "origin/main");
    releaseDrafts(dir);
    const lines = check({ phase: "candidate", repo: dir });
    expect(lines[0]).toMatchObject({ event: "release.baseline", phase: "candidate", base: "merge-base(HEAD, origin/main)", commit: main, resolved: true, snapshots: 3 });
    const first = git(dir, "rev-list", "--max-parents=0", "HEAD");
    expect(check({ phase: "candidate", repo: dir, base: first })[0]).toMatchObject({ base: first, commit: first, resolved: true });
  }, SLOW);
});

describe("release eligibility: a backdated heading and the frozen-since reference (flyingrobots/parley#152, flyingrobots/parley#153)", () => {
  /** A release branch that snapshots the two drafts and names them under the 0.2.0 heading, which the baseline already has. */
  function backdate(dir: string, heading = "## [0.2.0] — 2026-01-01"): void {
    git(dir, "checkout", "-q", "-b", "backdated");
    for (const id of ["parley-vous.query", "parley-vous.lens"]) put(dir, snap(id, "1.1.0"), get(dir, top(id)));
    put(dir, "CHANGELOG.md", [
      "# Changelog", "", "## [Unreleased]", "", heading, "", "### Added", "",
      "- `parley-vous.error` 2.0.0, `parley-vous.query` 1.0.0 and `parley-vous.lens` 1.0.0.",
      "- `parley-vous.query` 1.1.0 and `parley-vous.lens` 1.1.0.", "",
    ].join("\n"));
    commit(dir, "S: snapshots named under a release that was already cut");
    sync(dir);
    commit(dir, "P: package copies synced from S");
  }

  test("RLC-23: a new snapshot named only under a release heading the baseline already has: candidate rejects, naming the pair", () => {
    const dir = fixture("drafts");
    backdate(dir);
    const lines = check({ phase: "candidate", repo: dir });
    expect(summary(lines).passed).toBe(false);
    expect(codes(lines)).toEqual(["release.heading_backdated"]);
    for (const name of [VOUS, READ, PY]) {
      expect(refusals(lines).filter((r) => r.package === name).map((r) => `${r.id}@${r.version}`).sort(), name).toEqual(["parley-vous.lens@1.1.0", "parley-vous.query@1.1.0"]);
      expect(pkg(lines, name).passed).toBe(false);
    }
    expect(refusals(lines)[0]?.problem).toContain("[0.2.0]");
  }, SLOW);

  test("RLC-24: a heading is the same heading when its date is edited: naming a new snapshot under it is still rejected", () => {
    const dir = fixture("drafts");
    backdate(dir, "## [0.2.0] — 2026-11-24");
    const lines = check({ phase: "candidate", repo: dir });
    expect(codes(lines)).toEqual(["release.heading_backdated"]);
    expect(refusals(lines).filter((r) => r.package === READ).map((r) => `${r.id}@${r.version}`).sort()).toEqual(["parley-vous.lens@1.1.0", "parley-vous.query@1.1.0"]);
  }, SLOW);

  test("RLC-25: a new heading releases a new snapshot whatever a pull request does to an old entry's text or date", () => {
    const dir = fixture("drafts");
    releaseDrafts(dir);
    // The positive control of RLC-13, with the old entry reworded and re-dated in the same branch:
    // entries are not compared by text, so a typo fix in a released entry is not a refusal.
    edit(dir, "CHANGELOG.md", "## [0.2.0] — 2026-01-01", "## [0.2.0] — 2026-01-02");
    edit(dir, "CHANGELOG.md", "- `parley-vous.error` 2.0.0, `parley-vous.query` 1.0.0 and `parley-vous.lens` 1.0.0.", "- The first release: `parley-vous.error` 2.0.0, `parley-vous.query` 1.0.0, `parley-vous.lens` 1.0.0.");
    commit(dir, "reword and re-date a released entry");
    const reworded = check({ phase: "candidate", repo: dir });
    expect(refusals(reworded)).toEqual([]);
    expect(summary(reworded).passed).toBe(true);
    // Named under the new heading and repeated under the old one, the pair is released by the new one.
    edit(dir, "CHANGELOG.md", "- The first release:", "- (`parley-vous.query` 1.1.0 came later.) The first release:");
    const both = check({ phase: "candidate", repo: dir });
    expect(refusals(both)).toEqual([]);
    // With no new snapshot, an edited old entry is nothing the rule speaks to.
    const quiet = fixture("released");
    edit(quiet, "CHANGELOG.md", "## [0.2.0] — 2026-01-01", "## [0.2.0] — 2026-01-02");
    commit(quiet, "re-date a released entry");
    expect(refusals(check({ phase: "candidate", repo: quiet }))).toEqual([]);
  }, SLOW);

  /** The default branch after a coordinated edit of a released schema merged: `before` is the commit a release tag would name. */
  function mergedEdit(dir: string): string {
    const before = git(dir, "rev-parse", "HEAD");
    git(dir, "tag", "spec-v0.2.0", before);
    const changed = text({ ...schemaDoc("parley-vous.error", "2.0.0"), description: "a released version, edited in place" });
    put(dir, top("parley-vous.error"), changed);
    put(dir, snap("parley-vous.error", "2.0.0"), changed);
    commit(dir, "S': edit a released schema and its snapshot together");
    sync(dir);
    commit(dir, "P': every package copy re-synced from the edit");
    acceptOnMain(dir);
    return before;
  }

  test("RLC-26: a coordinated edit that has merged passes publication on the default branch, and is rejected against a frozen-since reference", () => {
    const dir = fixture("released");
    const before = mergedEdit(dir);
    // The gap: on the default branch the baseline is HEAD, so the tree is compared with itself.
    const gap = check({ phase: "publication", repo: dir });
    expect(refusals(gap)).toEqual([]);
    expect(summary(gap).passed).toBe(true);
    expect(gap[0]).toMatchObject({ event: "release.baseline", commit: git(dir, "rev-parse", "HEAD"), frozen_since: null, frozen_since_commit: null, frozen_since_snapshots: null });
    // An earlier `--base` does not close it: the pins now name a commit made since that ref.
    expect(codes(check({ phase: "publication", repo: dir, base: "spec-v0.2.0" }))).toContain("pin.unreachable");
    for (const phase of PHASES) {
      const lines = check({ phase, repo: dir, frozenSince: "spec-v0.2.0" });
      expect(summary(lines).passed, phase).toBe(false);
      expect(refusals(lines).map((r) => ({ package: r.package, code: r.code, path: r.path })), phase).toEqual([{ package: null, code: "snapshot.modified", path: snap("parley-vous.error", "2.0.0") }]);
      expect(refusals(lines)[0]?.problem).toContain("spec-v0.2.0");
      for (const p of packages(lines)) expect(p, `${phase} ${p.package}`).toMatchObject({ eligible: false, blockers: ["snapshot.modified"] });
      // Both references are reported, each with the commit it names.
      expect(lines[0]).toMatchObject({ event: "release.baseline", base: "merge-base(HEAD, origin/main)", commit: git(dir, "rev-parse", "HEAD"), snapshots: 3, frozen_since: "spec-v0.2.0", frozen_since_commit: before, frozen_since_snapshots: 3 });
    }
    // A snapshot deleted and merged is seen the same way.
    rmSync(join(dir, snap("parley-vous.lens", "1.0.0")));
    commit(dir, "delete a released snapshot");
    acceptOnMain(dir);
    expect(refusals(check({ phase: "publication", repo: dir, frozenSince: "spec-v0.2.0" })).filter((r) => r.package === null).map((r) => `${r.code} ${r.path}`).sort())
      .toEqual([`snapshot.deleted ${snap("parley-vous.lens", "1.0.0")}`, `snapshot.modified ${snap("parley-vous.error", "2.0.0")}`]);
  }, SLOW);

  test("RLC-27: a frozen-since reference at which every snapshot is unchanged changes nothing, and releases made since it still pass", () => {
    const dir = fixture("drafts");
    const before = git(dir, "rev-parse", "HEAD");
    releaseDrafts(dir);
    git(dir, "checkout", "-q", "main");
    git(dir, "merge", "-q", "--no-ff", "-m", "Merge the 0.2.1 release", "release");
    acceptOnMain(dir);
    const strip = (lines: Line[]) => lines.slice(1);
    for (const phase of PHASES) {
      const without = check({ phase, repo: dir }), withRef = check({ phase, repo: dir, frozenSince: before });
      expect(strip(withRef), phase).toEqual(strip(without));
      expect(summary(withRef).passed, phase).toBe(true);
      // Five snapshots now, three at the reference: the two released since it are not its business.
      expect(withRef[0]).toMatchObject({ snapshots: 5, frozen_since: before, frozen_since_commit: before, frozen_since_snapshots: 3 });
    }
    // Naming the baseline's own commit is allowed and says so.
    expect(refusals(check({ phase: "publication", repo: dir, frozenSince: "HEAD" }))).toEqual([]);
  }, SLOW);

  test("RLC-28: a frozen-since reference that names no commit, or one that is not an ancestor of HEAD, is a refusal in every phase", () => {
    const dir = fixture("released");
    git(dir, "checkout", "-q", "-b", "elsewhere");
    commit(dir, "a commit main never had");
    git(dir, "checkout", "-q", "main");
    for (const phase of PHASES) {
      const none = check({ phase, repo: dir, frozenSince: "no-such-tag" });
      expect(refusals(none).map((r) => ({ package: r.package, code: r.code })), phase).toEqual([{ package: null, code: "frozen_since.unresolved" }]);
      expect(none[0]).toMatchObject({ frozen_since: "no-such-tag", frozen_since_commit: null, frozen_since_snapshots: null });
      expect(summary(none)).toMatchObject({ passed: false, eligible: [] });
      const aside = check({ phase, repo: dir, frozenSince: "elsewhere" });
      expect(refusals(aside).map((r) => ({ package: r.package, code: r.code })), phase).toEqual([{ package: null, code: "frozen_since.not_ancestor" }]);
      expect(aside[0]).toMatchObject({ frozen_since: "elsewhere", frozen_since_commit: git(dir, "rev-parse", "elsewhere") });
      expect(summary(aside)).toMatchObject({ passed: false, eligible: [] });
    }
    // A reference that looks like an option names nothing.
    expect(codes(check({ phase: "publication", repo: dir, frozenSince: "--all" }))).toEqual(["frozen_since.unresolved"]);
  }, SLOW);

  test("RLC-29: --frozen-since on the command line: exit 1 for the merged edit, both references in the first line and in prose", () => {
    const cli = (args: string[]) => spawnSync("bun", ["run", join(REPO, "scripts/release-check.ts"), ...args], { encoding: "utf8" });
    const dir = fixture("released");
    const before = mergedEdit(dir);
    expect(cli(["--phase", "publication", "--repo", dir]).status).toBe(0);
    const refused = cli(["--phase", "publication", "--repo", dir, "--frozen-since", "spec-v0.2.0"]);
    expect(refused.status).toBe(1);
    const lines = refused.stdout.split("\n").filter(Boolean).map((l) => JSON.parse(l) as Record<string, unknown>);
    expect(lines[0]).toMatchObject({ event: "release.baseline", frozen_since: "spec-v0.2.0", frozen_since_commit: before, _schema: { id: "parley-vous.tooling.release_check", version: "1.3.0" } });
    expect(lines.filter((l) => l.event === "release.refusal").map((l) => l.code)).toEqual(["snapshot.modified"]);
    const prose = cli(["--phase", "publication", "--repo", dir, "--frozen-since", "spec-v0.2.0", "--human"]);
    expect(prose.stdout.split("\n")[0]).toContain(`frozen since spec-v0.2.0 = ${before}`);
    const usage = cli(["--phase", "publication", "--frozen-since"]);
    expect(usage.status).toBe(2);
    expect(JSON.parse(usage.stderr)).toMatchObject({ event: "error", code: "release_check.usage" });
  }, SLOW);

  test("RLC-56: --frozen-since \"\" fails with schema-valid output and differs from omitting --frozen-since (flyingrobots/parley-vous#516)", () => {
    const cli = (args: string[]) => spawnSync("bun", ["run", join(REPO, "scripts/release-check.ts"), ...args], { encoding: "utf8" });
    const parse = (s: string) => s.split("\n").filter(Boolean).map((l) => JSON.parse(l) as Record<string, unknown>);
    const validate = new Ajv2020({ strict: false, allErrors: true }).compile(JSON.parse(readFileSync(join(REPO, "scripts/release-check.schema.json"), "utf8")));
    const dir = fixture("released");

    const omitted = cli(["--phase", "publication", "--repo", dir]);
    expect(omitted.status).toBe(0);
    expect(omitted.stderr).toBe("");
    const omittedLines = parse(omitted.stdout);
    expect(omittedLines.length).toBeGreaterThan(0);
    for (const line of omittedLines) expect(validate(line), JSON.stringify(validate.errors) + " for " + JSON.stringify(line)).toBe(true);
    expect(omittedLines[0]).toMatchObject({ event: "release.baseline", frozen_since: null, frozen_since_commit: null, frozen_since_snapshots: null });

    const empty = cli(["--phase", "publication", "--repo", dir, "--frozen-since", ""]);
    expect(empty.status).toBe(2);
    const emptyStdout = parse(empty.stdout);
    const emptyStderr = parse(empty.stderr);
    for (const line of [...emptyStdout, ...emptyStderr]) expect(validate(line), JSON.stringify(validate.errors) + " for " + JSON.stringify(line)).toBe(true);
    expect(emptyStdout).toEqual([]);
    expect(emptyStderr).toHaveLength(1);
    expect(emptyStderr[0]).toMatchObject({ event: "error", code: "release_check.usage" });
  }, SLOW);
});

describe("release eligibility: the one-time reinvention as Parley-vous (flyingrobots/parley-vous#213)", () => {
  // The owner's one exception to the immutability of a released snapshot
  // (docs/workflows/release-review, "The one-time reinvention as Parley-vous"): the 19 snapshots
  // released under the old `parley.*` ids are deleted. Two of those exact paths stand in for the
  // 19 here, beside `parley.error` 1.0.0, which is a `parley.*` path that was never one of them.
  const retired = [snap("parley.error", "2.0.0"), snap("parley.lens", "1.1.0")];
  const unlisted = snap("parley.error", "1.0.0");
  /** The released tree with the old snapshots beside the new ones, merged and tagged: the baseline and the frozen-since reference. */
  function beforeReinvention(): string {
    const dir = fixture("released");
    put(dir, retired[0]!, text(schemaDoc("parley.error", "2.0.0")));
    put(dir, retired[1]!, text(schemaDoc("parley.lens", "1.1.0")));
    put(dir, unlisted, text(schemaDoc("parley.error", "1.0.0")));
    commit(dir, "the snapshots released under the old ids");
    acceptOnMain(dir);
    git(dir, "tag", "before-reinvention");
    return dir;
  }
  const judged = (dir: string, phase: Phase) => check({ phase, repo: dir, base: "origin/main", frozenSince: "before-reinvention" });
  const repository = (lines: Line[]) => refusals(lines).filter((r) => r.package === null).map((r) => `${r.code} ${r.path}`).sort();

  test("RLC-30: deleting the retired parley.* snapshots is not refused, against the baseline or the frozen-since reference", () => {
    // The exception names the 19 deleted paths one by one, every one under the old prefix, and no other.
    expect(RETIRED_SNAPSHOTS.size).toBe(19);
    for (const path of RETIRED_SNAPSHOTS) expect(path).toMatch(/^schemas\/released\/parley\.[a-z.]+\/\d+\.\d+\.\d+\.schema\.json$/);
    for (const path of retired) expect(RETIRED_SNAPSHOTS.has(path)).toBe(true);
    expect(RETIRED_SNAPSHOTS.has(unlisted)).toBe(false);
    const dir = beforeReinvention();
    for (const path of retired) rmSync(join(dir, path));
    commit(dir, "delete the retired snapshots");
    for (const phase of PHASES) {
      const lines = judged(dir, phase);
      expect(refusals(lines), phase).toEqual([]);
      expect(summary(lines).passed, phase).toBe(true);
    }
    // Merged, the deletion is the default branch's own history, and a tag from before it still agrees.
    acceptOnMain(dir);
    expect(refusals(check({ phase: "publication", repo: dir, frozenSince: "before-reinvention" }))).toEqual([]);
  }, SLOW);

  test("RLC-31: every other released path stays frozen beside the deletion: a deleted or edited snapshot is refused, and so is an edited retired one", () => {
    const dir = beforeReinvention();
    for (const path of retired) rmSync(join(dir, path));
    rmSync(join(dir, unlisted));
    rmSync(join(dir, snap("parley-vous.lens", "1.0.0")));
    edit(dir, snap("parley-vous.query", "1.0.0"), '"title": "parley-vous.query"', '"title": "parley-vous.query, edited in place"');
    commit(dir, "delete the retired snapshots, and three others with them");
    for (const phase of PHASES) {
      const lines = judged(dir, phase);
      expect(repository(lines), phase).toEqual([
        `snapshot.deleted ${unlisted}`, `snapshot.deleted ${snap("parley-vous.lens", "1.0.0")}`, `snapshot.modified ${snap("parley-vous.query", "1.0.0")}`,
        // The top-level file still holds the definition the snapshot was released with.
        `toplevel.differs ${top("parley-vous.query")}`,
      ].sort());
      expect(summary(lines).passed, phase).toBe(false);
    }
    // The exception is to delete them, not to change them: a retired snapshot that is edited is refused.
    const edited = beforeReinvention();
    edit(edited, retired[0]!, '"title": "parley.error"', '"title": "parley.error, edited in place"');
    commit(edited, "edit a retired snapshot");
    for (const phase of PHASES) expect(repository(judged(edited, phase)), phase).toEqual([`snapshot.modified ${retired[0]}`]);
  }, SLOW);
});

describe("release eligibility: rule (A) reads numbers exactly (flyingrobots/parley-vous#117)", () => {
  // A released `parley-vous.error` 2.0.0 whose top-level file and snapshot hold a top-level
  // `maximum`, written as text so the number is exactly the token given; then the packages synced
  // from it and the whole accepted on main. Oracle: each token's decimal value, decided by hand.
  function releasedWithBound(n: string): string {
    const dir = fixture("released");
    const doc = text(schemaDoc("parley-vous.error", "2.0.0")).replace(/^\{/, `{\n  "maximum": ${n},`);
    put(dir, top("parley-vous.error"), doc);
    put(dir, snap("parley-vous.error", "2.0.0"), doc);
    commit(dir, `the released error schema holds the bound ${n}`);
    sync(dir);
    commit(dir, "package copies synced from it");
    acceptOnMain(dir);
    return dir;
  }

  test("RLC-32: a top-level file whose number shares a double with its snapshot's is not that version: toplevel.differs", () => {
    const dir = releasedWithBound("9007199254740992");
    edit(dir, top("parley-vous.error"), "9007199254740992", "9007199254740993");
    const lines = check({ phase: "development", repo: dir });
    expect(refusals(lines).filter((r) => r.code === "toplevel.differs").map((r) => [r.package, r.id, r.version, r.path])).toEqual([[null, "parley-vous.error", "2.0.0", top("parley-vous.error")]]);
  }, SLOW);

  test("RLC-33: a bundle that holds null where the snapshot holds 1e400 is not its definition: definition.differs", () => {
    // The TypeScript sync writes the bundle through JSON.parse, so 1e400 reaches it as null; the
    // Python sync embeds the text, so the Python bundle holds 1e400 as written.
    const dir = releasedWithBound("1e400");
    expect(get(dir, "packages/parley-vous/src/schemas.ts")).toContain('"maximum": null');
    const lines = check({ phase: "publication", repo: dir });
    const differs = refusals(lines).filter((r) => r.code === "definition.differs").map((r) => `${r.package} ${r.id}@${r.version}`).sort();
    expect(differs).toEqual([`${READ} parley-vous.error@2.0.0`, `${VOUS} parley-vous.error@2.0.0`].sort());
  }, SLOW);

  test("RLC-34: a schema text holding a number the repository cannot hold is refused wherever it is read: definition.unreadable", () => {
    const dir = releasedWithBound("0.10000000000000001");
    const lines = check({ phase: "development", repo: dir });
    const unreadable = refusals(lines).filter((r) => r.code === "definition.unreadable");
    // The top-level file and the snapshot, by path; the Python bundle, which embeds the text.
    expect(unreadable.filter((r) => r.package === null).map((r) => r.path).sort()).toEqual([snap("parley-vous.error", "2.0.0"), top("parley-vous.error")].sort());
    // Each package once: the Python bundle embeds the text; the TypeScript bundles hold a double,
    // and the file at their source pin is refused instead.
    for (const name of [PY, VOUS, READ]) expect([...new Set(unreadable.filter((r) => r.package === name).map((r) => `${r.id}@${r.version}`))], name).toEqual(["parley-vous.error@2.0.0"]);
    for (const r of unreadable) expect(r.problem).toContain("0.10000000000000001");
    expect(summary(lines).passed).toBe(false);
  }, SLOW);
});

describe("release eligibility: what a TypeScript bundle can carry (flyingrobots/parley-vous#117, round 2)", () => {
  test("RLC-35: a draft holding an integer a double cannot hold is copy.inexact for the TypeScript packages, naming the number, never 're-sync'", () => {
    // The blind pass's reproduction: a holdable integer past 2^53 in a draft. The TypeScript sync
    // writes it through JSON.parse as 9007199254740992; re-syncing writes the same again.
    const dir = fixture("drafts");
    edit(dir, top("parley-vous.query"), /^\{/, '{\n  "maximum": 9007199254740993,');
    commit(dir, "a draft bound past 2^53");
    sync(dir);
    commit(dir, "package copies synced from it");
    const lines = check({ phase: "development", repo: dir });
    const mine = refusals(lines).filter((r) => r.id === "parley-vous.query" && r.version === "1.1.0");
    expect(mine.filter((r) => ["copy.stale", "pin.bundle_differs"].includes(r.code))).toEqual([]);
    const inexact = mine.filter((r) => r.code === "copy.inexact");
    expect(inexact.map((r) => r.package).sort()).toEqual([READ, VOUS].sort());
    for (const r of inexact) {
      expect(r.problem).toContain("9007199254740993");
      expect(r.problem).toContain("9007199254740992");
      expect(r.problem).not.toContain("re-sync the package");
    }
  }, SLOW);

  test("RLC-36: a bundle that nests too deeply to be checked for repeated names is charged to its entries", () => {
    // The scan's refusal has the JSON Pointer "" (the whole text): it must reach every entry of
    // the bundle, not fall between them.
    const dir = fixture("released");
    const depth = 80_000;
    const tarball = pack(dir, "parley-vous", (staged) => {
      const file = join(staged, "src/schemas.ts");
      const before = readFileSync(file, "utf8");
      const after = before.replace('"title": "parley-vous.error",', `"title": "parley-vous.error", "x": ${"[".repeat(depth)}1${"]".repeat(depth)},`);
      if (after === before) throw new Error("setup: no error schema title in the bundle");
      writeFileSync(file, after);
    });
    const lines = check({ phase: "development", repo: dir, artifacts: [tarball] });
    const unreadable = refusals(lines).filter((r) => r.package === VOUS && r.code === "definition.unreadable");
    expect(unreadable.map((r) => `${r.id}@${r.version}`).sort()).toEqual(["parley-vous.error@2.0.0", "parley-vous.lens@1.0.0", "parley-vous.query@1.0.0"]);
    for (const r of unreadable) expect(r.problem).toContain("nests too deeply");
  }, SLOW);

  test("RLC-57: a released TypeScript bundle stating an unrepresentable integer matching its snapshot, tree, and pin is copy.inexact in tree and artifact modes", () => {
    const dir = fixture("released");
    const doc = text(schemaDoc("parley-vous.error", "2.0.0")).replace(/^\{/, '{\n  "maximum": 9007199254740993,');
    put(dir, top("parley-vous.error"), doc);
    put(dir, snap("parley-vous.error", "2.0.0"), doc);
    commit(dir, "released error schema states an integer past 2^53");
    sync(dir);
    for (const bundle of ["packages/parley-vous/src/schemas.ts", "packages/parley-read/src/schemas.ts"]) {
      edit(dir, bundle, '"maximum": 9007199254740992', '"maximum": 9007199254740993');
    }
    commit(dir, "TypeScript bundles state the same unrepresentable token");
    acceptOnMain(dir);

    const treeLines = check({ phase: "publication", repo: dir });
    expect(summary(treeLines).passed).toBe(false);
    const treeInexact = refusals(treeLines).filter((r) => r.code === "copy.inexact" && r.id === "parley-vous.error" && r.version === "2.0.0");
    expect(treeInexact.map((r) => r.package).sort()).toEqual([READ, VOUS].sort());
    for (const r of treeInexact) {
      expect(r.problem).toContain("9007199254740993");
      expect(r.problem).toContain("9007199254740992");
      expect(r.problem).not.toContain("re-sync the package");
    }

    const tarball = pack(dir, "parley-vous");
    const artLines = check({ phase: "publication", repo: dir, artifacts: [tarball] });
    expect(summary(artLines).passed).toBe(false);
    const artInexact = refusals(artLines).filter((r) => r.package === VOUS && r.code === "copy.inexact" && r.id === "parley-vous.error" && r.version === "2.0.0");
    expect(artInexact.length).toBeGreaterThanOrEqual(1);
    for (const r of artInexact) {
      expect(r.problem).toContain("9007199254740993");
      expect(r.problem).toContain("9007199254740992");
      expect(r.problem).not.toContain("re-sync the package");
    }
  }, SLOW);

  test("RLC-58: a differing pin with an inexact integer is not suppressed when the tree copy check reports no copy.inexact", () => {
    const dir = fixture("released");
    const oldDoc = text({ ...schemaDoc("parley-vous.error", "2.0.0"), title: "old" }).replace(/^\{/, '{\n  "maximum": 9007199254740993,');
    put(dir, top("parley-vous.error"), oldDoc);
    commit(dir, "pin commit holds old title and inexact integer");
    sync(dir);
    const pinMatch = /^export const SCHEMA_SOURCE = \{ commit: "[0-9a-f]{40}", files: \{[\s\S]*?\} \} as const;$/m.exec(get(dir, "packages/parley-vous/src/schemas.ts"));
    if (!pinMatch) throw new Error("setup: could not extract SCHEMA_SOURCE pin");
    const oldPin = pinMatch[0];

    const newDoc = text({ ...schemaDoc("parley-vous.error", "2.0.0"), title: "new" }).replace(/^\{/, '{\n  "maximum": 9007199254740992,');
    put(dir, top("parley-vous.error"), newDoc);
    put(dir, snap("parley-vous.error", "2.0.0"), newDoc);
    commit(dir, "released schema holds new title and exact double");
    sync(dir);
    edit(dir, "packages/parley-vous/src/schemas.ts", /^export const SCHEMA_SOURCE = \{ commit: "[0-9a-f]{40}", files: \{[\s\S]*?\} \} as const;$/m, oldPin);
    commit(dir, "point parley-vous source pin at the older inexact commit");
    acceptOnMain(dir);

    const treeLines = check({ phase: "publication", repo: dir });
    expect(summary(treeLines).passed).toBe(false);
    const treeVous = refusals(treeLines).filter((r) => r.package === VOUS && r.id === "parley-vous.error" && r.version === "2.0.0");
    expect(treeVous.map((r) => r.code)).toEqual(["pin.bundle_differs"]);

    const tarball = pack(dir, "parley-vous");
    const artLines = check({ phase: "publication", repo: dir, artifacts: [tarball] });
    expect(summary(artLines).passed).toBe(false);
    const artVous = refusals(artLines).filter((r) => r.package === VOUS && r.id === "parley-vous.error" && r.version === "2.0.0");
    expect(artVous.map((r) => r.code)).toEqual(["copy.inexact"]);
  }, SLOW);
});

// One coherent schema set (flyingrobots/parley-vous#149, ADR 0001). The core embeds every top-level
// schema under schemas/, the set generated/manifest.json pins as `schemaSetDigest`, and a wrapper
// selects no subset of it. So a draft is outside a distribution only when it is no protocol identity
// of that set: a tool-owned `parley-vous.tooling.*` schema, a bridge payload (no id, no version), or
// a protocol-shaped document that is not under schemas/ and so is neither generated, embedded nor
// bundled. A draft in the set is inside every distribution, whatever a wrapper's inventory lists.
const sha = (bytes: string | Uint8Array) => createHash("sha256").update(bytes).digest("hex");
/** `schemaSetDigest` as scripts/generate.ts defines it: each `schemas/<file>` with its SHA-256, sorted, one per line, hashed. */
const setDigestOf = (dir: string) => sha(readdirSync(join(dir, "schemas")).filter((f) => f.endsWith(".schema.json")).sort()
  .map((f) => `schemas/${f} ${sha(readFileSync(join(dir, "schemas", f)))}\n`).join(""));

describe("release eligibility: one coherent schema set (flyingrobots/parley-vous#149)", () => {
  const TYPES = "packages/parley-vous/src/messages.generated.ts";
  /** generated/manifest.json, reduced to what the release check reads: the set's digest and the generated module a package ships. */
  const writeManifest = (dir: string) => put(dir, "generated/manifest.json", text({
    bundle: { path: "generated/parley-vous.schema.json", schemaSetDigest: setDigestOf(dir) },
    ...(existsSync(join(dir, TYPES)) ? { typescript: { path: TYPES, sha256: sha(readFileSync(join(dir, TYPES))) } } : {}),
  }));
  /** Public types that advertise pairs as packages/parley-vous/src/messages.generated.ts spells them. */
  const typesFor = (pairs: [string, string][]) => pairs.map(([id, version], i) =>
    `export interface Message${i} {\n    _schema: {\n        id: "${id}";\n        /** Full validation is against the schema for this exact id and version (spec §4.5, §4.6). */\n        version: "${version}";\n    };\n}\n`).join("");
  const RELEASED: [string, string][] = [["parley-vous.error", "2.0.0"], ["parley-vous.query", "1.0.0"], ["parley-vous.lens", "1.0.0"]];
  /** Drop a pair from a staged TypeScript bundle together with its pin entry, in the form the sync script writes: an inventory consistent with itself that omits it. */
  function omit(staged: string, id: string, version: string): void {
    const file = join(staged, "src/schemas.ts"), source = readFileSync(file, "utf8");
    const pin = /^export const SCHEMA_SOURCE = \{ commit: ("[0-9a-f]{40}"), files: (\{[\s\S]*?\}) \} as const;$/m.exec(source);
    const all = /^export const SCHEMAS: ReadonlyArray<[^\n]*> = (\[[\s\S]*\]);$/m.exec(source);
    if (!pin || !all) throw new Error("setup: the staged bundle is not in the sync script's form");
    const files = JSON.parse(pin[2] ?? "") as Record<string, string>, entries = JSON.parse(all[1] ?? "") as { id: string; version: string }[];
    const kept = entries.filter((e) => !(e.id === id && e.version === version));
    if (kept.length !== entries.length - 1 || !(`${id}.schema.json` in files)) throw new Error(`setup: the bundle holds no top-level ${id}@${version}`);
    delete files[`${id}.schema.json`];
    writeFileSync(file, [
      "// Generated by scripts/sync-schemas.ts. Do not edit; edit schemas/ at the repository root.",
      `export const SCHEMA_SOURCE = { commit: ${pin[1]}, files: ${JSON.stringify(files, null, 2)} } as const;`,
      `export const SCHEMAS: ReadonlyArray<{ id: string; version: string; schema: Record<string, unknown> }> = ${JSON.stringify(kept, null, 2)};`, "",
    ].join("\n"));
  }
  /** A core's identity record beside the bundle, in the shape scripts/pack-core.ts writes. */
  function withCore(staged: string, schemaSetDigest: string): void {
    mkdirSync(join(staged, "core"), { recursive: true });
    writeFileSync(join(staged, "core/identity.json"), text({ core: "0.1.0", coreSha256: "c".repeat(64), schemaSetDigest, bridgeSetDigest: "b".repeat(64) }));
  }
  /** The released tree with one draft in the set, `parley-vous.lens` 1.1.0, every package synced; with or without the generation manifest. */
  function lensDraft(manifest: boolean): string {
    const dir = fixture("released");
    put(dir, top("parley-vous.lens"), text(schemaDoc("parley-vous.lens", "1.1.0", FOLD)));
    edit(dir, "CHANGELOG.md", "## [Unreleased]\n", "## [Unreleased]\n\n### Added\n\n- `parley-vous.lens` 1.1.0, a draft.\n");
    commit(dir, "draft: parley-vous.lens 1.1.0");
    sync(dir);
    if (manifest) writeManifest(dir);
    commit(dir, "package copies synced from the draft");
    acceptOnMain(dir);
    return dir;
  }
  /** The released tree with generated public types in the TypeScript package and a manifest that pins them and the set. */
  function coherent(): string {
    const dir = fixture("released");
    put(dir, TYPES, typesFor(RELEASED));
    writeManifest(dir);
    commit(dir, "generated types and their manifest");
    acceptOnMain(dir);
    return dir;
  }

  test("RLC-37: a draft genuinely outside the distribution does not block it: a tooling schema, a bridge payload, a protocol-shaped document outside schemas/", () => {
    const dir = fixture("released");
    put(dir, "scripts/example.schema.json", text(schemaDoc("parley-vous.tooling.example", "1.1.0")));
    edit(dir, "packages/parley-vous/src/run.ts", "} as const;", '  example: { id: "parley-vous.tooling.example", version: "1.1.0" },\n} as const;');
    put(dir, "generated/bridge/Example.schema.json", text({ $schema: "https://json-schema.org/draft/2020-12/schema", title: "Example", type: "object" }));
    put(dir, "docs/proposals/parley-vous.future.schema.json", text(schemaDoc("parley-vous.future", "0.1.0")));
    edit(dir, "CHANGELOG.md", "## [Unreleased]\n", "## [Unreleased]\n\n### Proposed\n\n- `parley-vous.future` 0.1.0, a draft outside schemas/.\n");
    writeManifest(dir);
    commit(dir, "unrelated drafts beside the distribution");
    acceptOnMain(dir);
    const artifacts = [pack(dir, "parley-vous"), pack(dir, "parley-read"), join(dir, "packages/parley-vous-py/parley_emit.py")];
    for (const lines of [check({ phase: "publication", repo: dir }), check({ phase: "publication", repo: dir, artifacts })]) {
      expect(refusals(lines)).toEqual([]);
      expect(summary(lines)).toMatchObject({ passed: true, packages: 3, not_eligible: [] });
      for (const p of packages(lines)) expect(p, p.package).toMatchObject({ eligible: true, blocking: [], blockers: [], bundled: 3 });
    }
  }, SLOW);

  test("RLC-38: the same draft under schemas/ is in the set every distribution carries, and blocks each of them", () => {
    const dir = fixture("released");
    put(dir, top("parley-vous.future"), text(schemaDoc("parley-vous.future", "0.1.0")));
    edit(dir, "CHANGELOG.md", "## [Unreleased]\n", "## [Unreleased]\n\n### Added\n\n- `parley-vous.future` 0.1.0, a draft.\n");
    commit(dir, "draft: parley-vous.future 0.1.0");
    sync(dir);
    writeManifest(dir);
    commit(dir, "package copies synced from the draft");
    acceptOnMain(dir);
    const artifacts = [pack(dir, "parley-vous"), pack(dir, "parley-read"), join(dir, "packages/parley-vous-py/parley_emit.py")];
    for (const lines of [check({ phase: "publication", repo: dir }), check({ phase: "publication", repo: dir, artifacts })]) {
      expect(summary(lines)).toMatchObject({ passed: false, eligible: [] });
      for (const p of packages(lines)) expect(p.blocking, p.package).toEqual([{ id: "parley-vous.future", version: "0.1.0", code: "schema.unreleased" }]);
    }
  }, SLOW);

  test("RLC-39: a wrapper that omits a draft its core embeds is refused: the inventory is not the core's set", () => {
    const dir = lensDraft(false);
    const tarball = pack(dir, "parley-vous", (staged) => { omit(staged, "parley-vous.lens", "1.1.0"); withCore(staged, setDigestOf(dir)); });
    const lines = check({ phase: "publication", repo: dir, artifacts: [tarball] });
    expect(refusals(lines).filter((r) => r.code === "inventory.set_differs").map((r) => r.package)).toEqual([VOUS]);
    expect(pkg(lines, VOUS)).toMatchObject({ passed: false, eligible: false });
  }, SLOW);

  test("RLC-40: a wrapper with no core that omits a draft of the generated set is refused: ADR 0001 admits no subset", () => {
    const dir = lensDraft(true);
    const tarball = pack(dir, "parley-vous", (staged) => omit(staged, "parley-vous.lens", "1.1.0"));
    const lines = check({ phase: "publication", repo: dir, artifacts: [tarball] });
    expect(refusals(lines).filter((r) => r.code === "inventory.set_differs").map((r) => r.package)).toEqual([VOUS]);
    expect(pkg(lines, VOUS)).toMatchObject({ passed: false, eligible: false });
  }, SLOW);

  test("RLC-41: a wrapper whose generated types advertise a pair its inventory omits is refused, and the pair blocks it", () => {
    const dir = lensDraft(false);
    const tarball = pack(dir, "parley-vous", (staged) => {
      omit(staged, "parley-vous.lens", "1.1.0");
      writeFileSync(join(staged, "src/messages.generated.ts"), typesFor([["parley-vous.error", "2.0.0"], ["parley-vous.query", "1.0.0"], ["parley-vous.lens", "1.1.0"]]));
    });
    const lines = check({ phase: "publication", repo: dir, artifacts: [tarball] });
    expect(refusals(lines).filter((r) => r.code === "inventory.declared_not_bundled").map((r) => `${r.package} ${r.id}@${r.version}`)).toEqual([`${VOUS} parley-vous.lens@1.1.0`]);
    expect(pkg(lines, VOUS).blocking).toContainEqual({ id: "parley-vous.lens", version: "1.1.0", code: "schema.unreleased" });
    expect(pkg(lines, VOUS).eligible).toBe(false);
    // The Python spelling of the generated types (packages/parley-vous-py/parley_vous_messages.py), in a vendorable file.
    const vendored = join(scratch, `typed_parley_emit_${++made}.py`);
    writeFileSync(vendored, get(dir, "packages/parley-vous-py/parley_emit.py") + "\n_LensSchemaRefRequired = TypedDict('_LensSchemaRefRequired', {'id': Literal['parley-vous.lens'], 'version': Literal['1.2.0']})\n");
    const py = check({ phase: "publication", repo: dir, artifacts: [vendored] });
    expect(refusals(py).filter((r) => r.code === "inventory.declared_not_bundled").map((r) => `${r.id}@${r.version}`)).toEqual(["parley-vous.lens@1.2.0"]);
  }, SLOW);

  test("RLC-42: generated types, the package's pin and its core's identity that agree on the full set pass publication", () => {
    const dir = coherent();
    const tarball = pack(dir, "parley-vous", (staged) => withCore(staged, setDigestOf(dir)));
    const lines = check({ phase: "publication", repo: dir, artifacts: [tarball] });
    expect(refusals(lines)).toEqual([]);
    // The three pairs the types advertise are declared, beside the one run.ts stamps.
    expect(pkg(lines, VOUS)).toMatchObject({ passed: true, eligible: true, bundled: 3, declared: 3 });
  }, SLOW);

  test("RLC-43: a core identity that names another schema set is refused, and one that names none is unreadable", () => {
    const dir = coherent();
    const other = pack(dir, "parley-vous", (staged) => withCore(staged, "d".repeat(64)));
    const differs = check({ phase: "publication", repo: dir, artifacts: [other] });
    expect(refusals(differs).filter((r) => r.code === "inventory.set_differs").map((r) => r.package)).toEqual([VOUS]);
    const none = pack(dir, "parley-vous", (staged) => { withCore(staged, "d".repeat(64)); writeFileSync(join(staged, "core/identity.json"), "{}\n"); });
    const unreadable = check({ phase: "publication", repo: dir, artifacts: [none] });
    expect(codes(unreadable)).toEqual(["inventory.unreadable"]);
  }, SLOW);

  test("RLC-45: a generation manifest that states no schemaSetDigest is refused in every phase, never passed over", () => {
    const dir = fixture("released");
    put(dir, "generated/manifest.json", text({ bundle: { path: "generated/parley-vous.schema.json" } }));
    commit(dir, "a manifest with no set digest");
    for (const phase of PHASES) {
      const r = refusals(check({ phase, repo: dir })).filter((x) => x.code === "inventory.unreadable");
      expect(r.map((x) => `${x.package} ${x.path}`), phase).toEqual(["null generated/manifest.json"]);
    }
  }, SLOW);

  test("RLC-44: generated types in the artifact that are not the ones generated with the set are refused", () => {
    const dir = coherent();
    const tarball = pack(dir, "parley-vous", (staged) => {
      const file = join(staged, "src/messages.generated.ts");
      writeFileSync(file, readFileSync(file, "utf8") + "// edited after generation\n");
    });
    const lines = check({ phase: "publication", repo: dir, artifacts: [tarball] });
    expect(refusals(lines).filter((r) => r.code === "inventory.types_differ").map((r) => `${r.package} ${r.path}`)).toEqual([`${VOUS} ${TYPES}`]);
  }, SLOW);

  test("RLC-46: an artifact that leaves out a generated module the manifest records is refused, not skipped", () => {
    // CodeRabbit on #421: with no digest held for the module, the comparison was skipped and the
    // package passed, while src/index.ts re-exports the missing types.
    const dir = coherent();
    const tarball = pack(dir, "parley-vous", (staged) => rmSync(join(staged, "src/messages.generated.ts")));
    const lines = check({ phase: "publication", repo: dir, artifacts: [tarball] });
    expect(refusals(lines).filter((r) => r.code === "inventory.types_differ").map((r) => `${r.package} ${r.path}`)).toEqual([`${VOUS} ${TYPES}`]);
  }, SLOW);
});

// A Rust crate and a Python wheel (flyingrobots/parley-vous#423). Neither carries a bundle written by
// a sync script. The core crate (`parley-vous-core`) embeds the schema set itself, as files under
// `schema-data/schemas/` with the generation manifest that names it, and its generated Rust types.
// The adapter crate (`parley-vous`) links that core by exact version and states the set it embeds in
// `core-identity.json`. A wheel bundles the core module under `parley_vous/core/` with its
// `identity.json`, beside the generated Python types. So the set a crate or a wheel embeds and emits
// is the core's: read from its files in the core crate, and identified by its digest elsewhere,
// which names exactly the files of the working tree's `schemas/` when it is theirs.
describe("release eligibility: a Rust crate and a Python wheel (flyingrobots/parley-vous#423)", () => {
  const RS = "crates/parley-vous-core/src/messages/generated.rs", PYT = "packages/parley-vous-py/parley_vous_messages.py";
  const CORE = "parley-vous-core", ADAPTER = "parley-vous", WHEEL = "parley-vous", CORE_VERSION = "0.1.0";
  const RELEASED: [string, string][] = [["parley-vous.error", "2.0.0"], ["parley-vous.query", "1.0.0"], ["parley-vous.lens", "1.0.0"]];
  /**
   * Generated Rust types as crates/parley-vous-core/src/messages/generated.rs spells a pair: a doc
   * comment and the two associated constants. `constsOnly` leaves the comment out, so the constants
   * alone advertise the pair.
   */
  const rustTypes = (pairs: [string, string][], constsOnly = false) => pairs.map(([id, version], i) => [
    `pub struct Message${i} {`,
    ...(constsOnly ? [] : [`    /// Always \`{"id": "${id}", "version": "${version}"}\`.`]),
    "    pub schema: SchemaRef,", "}",
    `impl Message${i} {`,
    "    /// The message id this type carries in `_schema.id`.",
    `    pub const SCHEMA_ID: &'static str = "${id}";`,
    "    /// The schema version this type carries in `_schema.version`.",
    `    pub const SCHEMA_VERSION: &'static str = "${version}";`, "}", "",
  ].join("\n")).join("");
  /** Generated Python types as packages/parley-vous-py/parley_vous_messages.py spells a pair. */
  const pyTypes = (pairs: [string, string][]) => pairs.map(([id, version], i) =>
    `_Message${i}SchemaRefRequired = TypedDict('_Message${i}SchemaRefRequired', {'id': Literal['${id}'], 'version': Literal['${version}']})\n`).join("");
  /**
   * The released tree with the two crates' manifests, generated Rust and Python types, and a
   * generation manifest that pins them and the set. `draft` moves `parley-vous.lens` to a draft
   * 1.1.0 in the set; `types` are the pairs the generated types advertise.
   */
  function nativeTree(o: { draft?: boolean; types?: [string, string][] } = {}): string {
    const dir = fixture("released");
    if (o.draft) {
      put(dir, top("parley-vous.lens"), text(schemaDoc("parley-vous.lens", "1.1.0", FOLD)));
      edit(dir, "CHANGELOG.md", "## [Unreleased]\n", "## [Unreleased]\n\n### Added\n\n- `parley-vous.lens` 1.1.0, a draft.\n");
    }
    put(dir, `crates/${CORE}/Cargo.toml`, `[package]\nname = "${CORE}"\nversion = "${CORE_VERSION}"\n`);
    put(dir, `crates/${ADAPTER}/Cargo.toml`, `[package]\nname = "${ADAPTER}"\nversion = "0.1.0"\n\n[dependencies]\n${CORE} = { path = "../${CORE}", version = "=${CORE_VERSION}" }\n`);
    put(dir, RS, rustTypes(o.types ?? RELEASED));
    put(dir, PYT, pyTypes(o.types ?? RELEASED));
    put(dir, "generated/manifest.json", text({
      bundle: { path: "generated/parley-vous.schema.json", schemaSetDigest: setDigestOf(dir) },
      messages: { path: RS, sha256: sha(get(dir, RS)) },
      python: { path: PYT, sha256: sha(get(dir, PYT)) },
    }));
    commit(dir, "crates, generated Rust and Python types, and their manifest");
    acceptOnMain(dir);
    return dir;
  }
  /** A `.crate` as `cargo package` lays one out: every file under `<name>-<version>/`, gzipped tar. */
  function crate(name: string, files: Record<string, string>, mutate?: (root: string) => void): string {
    const stage = join(scratch, `stage-${++made}`), base = `${name}-${CORE_VERSION}`;
    for (const [path, body] of Object.entries(files)) put(join(stage, base), path, body);
    mutate?.(join(stage, base));
    const out = join(scratch, `${name}-${made}.crate`);
    run("tar", ["-czf", out, "-C", stage, base], scratch);
    return out;
  }
  /** The core crate: the set's files and the manifest under `schema-data/`, as scripts/check-rust-packages.py requires, and its generated types. */
  function coreCrate(dir: string, mutate?: (root: string) => void): string {
    const files: Record<string, string> = {
      "Cargo.toml": `[package]\nname = "${CORE}"\nversion = "${CORE_VERSION}"\n`,
      "Cargo.toml.orig": get(dir, `crates/${CORE}/Cargo.toml`),
      "schema-data/generated/manifest.json": get(dir, "generated/manifest.json"),
      "src/lib.rs": "pub mod messages;\n",
      "src/messages/generated.rs": get(dir, RS),
    };
    for (const f of readdirSync(join(dir, "schemas")).filter((x) => x.endsWith(".schema.json"))) files[`schema-data/schemas/${f}`] = get(dir, `schemas/${f}`);
    return crate(CORE, files, mutate);
  }
  /** The adapter crate: an exact registry dependency on the core, the identity it links, and an example that emits a released pair. */
  function adapterCrate(dir: string, o: { digest?: string; core?: string } = {}, mutate?: (root: string) => void): string {
    const core = o.core ?? CORE_VERSION;
    return crate(ADAPTER, {
      "Cargo.toml": `[package]\nname = "${ADAPTER}"\nversion = "0.1.0"\n\n[dependencies.${CORE}]\nversion = "=${core}"\n`,
      "core-identity.json": text({ core, schemaSetDigest: o.digest ?? setDigestOf(dir), bridgeSetDigest: "b".repeat(64) }),
      "src/lib.rs": `pub use parley_vous_core as core;\n`,
      "examples/native_tool.rs": 'fn main() { println!("{}", r#"{"record":{"event":"query","_schema":{"id":"parley-vous.query","version":"1.0.0"}}}"#); }\n',
    }, mutate);
  }
  /** A wheel: the generated Python types at its root, the core module and its identity under `parley_vous/core/`, as scripts/core-artifact.ts reads them. */
  function wheel(dir: string, mutate?: (root: string) => void): string {
    const root = join(scratch, `stage-${++made}`);
    put(root, "parley_vous-0.3.0.dist-info/METADATA", `Metadata-Version: 2.1\nName: ${WHEEL}\nVersion: 0.3.0\n`);
    put(root, "parley_vous-0.3.0.dist-info/RECORD", "");
    put(root, "parley_vous/__init__.py", "");
    put(root, "parley_vous/core/identity.json", text({ core: CORE_VERSION, coreSha256: "c".repeat(64), schemaSetDigest: setDigestOf(dir), bridgeSetDigest: "b".repeat(64) }));
    put(root, "parley_vous/core/parley-vous.wasm", "\0asm\x01\0\0\0");
    put(root, "parley_vous_messages.py", get(dir, PYT));
    mutate?.(root);
    const out = join(scratch, `parley_vous-0.3.0-${made}-py3-none-any.whl`);
    run("python3", ["-I", "-c", [
      "import os, sys, zipfile",
      "with zipfile.ZipFile(sys.argv[1], 'w', zipfile.ZIP_DEFLATED) as z:",
      "    for d, _, fs in sorted(os.walk(sys.argv[2])):",
      "        for f in sorted(fs):",
      "            p = os.path.join(d, f); z.write(p, os.path.relpath(p, sys.argv[2]))",
    ].join("\n"), out, root], scratch);
    return out;
  }
  const line = (lines: Line[], path: string) => { const p = packages(lines).find((x) => x.path === path); if (!p) throw new Error(`no release.package line for ${path}`); return p; };
  const codesOf = (lines: Line[], name: string) => [...new Set(refusals(lines).filter((r) => r.package === name).map((r) => r.code))].sort();
  const DRAFT_TYPE: [string, string] = ["parley-vous.lens", "1.2.0"];

  test("RLC-47: a core crate, an adapter crate and a wheel that carry only released identities pass publication", () => {
    const dir = nativeTree();
    const vendored = wheel(dir, (root) => put(root, "parley_emit.py", get(dir, "packages/parley-vous-py/parley_emit.py")));
    const artifacts = [coreCrate(dir), adapterCrate(dir), wheel(dir), vendored];
    const lines = check({ phase: "publication", repo: dir, artifacts });
    expect(refusals(lines)).toEqual([]);
    expect(summary(lines)).toMatchObject({ passed: true, packages: 4, not_eligible: [] });
    // The core crate's set is its files; the others' is the one their core's identity names. The
    // types advertise the three pairs; the adapter's example emits one; the vendored file stamps one more of them.
    expect(packages(lines).map((p) => [p.package, p.version, p.bundled, p.declared, p.eligible, p.blockers])).toEqual([
      [CORE, CORE_VERSION, 3, 3, true, []], [ADAPTER, "0.1.0", 3, 1, true, []], [WHEEL, "0.3.0", 3, 3, true, []], [WHEEL, "0.3.0", 3, 3, true, []],
    ]);
    expect(line(lines, vendored).pin).toMatch(/^[0-9a-f]{40}$/);
  }, SLOW);

  test("RLC-48: a draft only in the generated types is refused: a core crate's Rust constants, a wheel's Python types, an adapter's example", () => {
    const dir = nativeTree();
    const artifacts = [
      coreCrate(dir, (root) => put(root, "src/messages/generated.rs", rustTypes([...RELEASED, DRAFT_TYPE], true))),
      wheel(dir, (root) => put(root, "parley_vous_messages.py", pyTypes([...RELEASED, DRAFT_TYPE]))),
      adapterCrate(dir, {}, (root) => put(root, "examples/draft.rs", 'const LINE: &str = r#"{"_schema":{"id":"parley-vous.lens","version":"1.2.0"}}"#;\n')),
    ];
    for (const artifact of artifacts) {
      const lines = check({ phase: "publication", repo: dir, artifacts: [artifact] });
      const p = line(lines, artifact);
      expect(p.eligible, artifact).toBe(false);
      expect(p.blocking, artifact).toContainEqual({ id: "parley-vous.lens", version: "1.2.0", code: "schema.unreleased" });
      expect(refusals(lines).filter((r) => r.code === "inventory.declared_not_bundled").map((r) => `${r.id}@${r.version}`), artifact).toEqual(["parley-vous.lens@1.2.0"]);
    }
  }, SLOW);

  test("RLC-48b: #[cfg(test)] inline tests and external #[cfg(test)] mod files inside a Rust crate do not produce false declared_not_bundled refusals, while production declarations still do", () => {
    const dir = nativeTree();
    const withUnitTests = coreCrate(dir, (root) => {
      put(
        root,
        "src/read/mod.rs",
        '#[cfg(test)]\nmod fixture_tests;\n\npub fn ok() -> bool { true }\n\n#[cfg(test)]\nmod tests {\n  const FIXTURE: &str = r#"{"_schema":{"id":"parley-vous.step","version":"99.0.0"}}"#;\n}\n',
      );
      put(
        root,
        "src/read/fixture_tests.rs",
        'const BAD: &str = r#"{"_schema":{"id":"parley-vous.fake","version":"88.0.0"}}"#;\n',
      );
    });
    const clean = check({ phase: "publication", repo: dir, artifacts: [withUnitTests] });
    expect(refusals(clean)).toEqual([]);
    expect(line(clean, withUnitTests).eligible).toBe(true);

    const withProdDraft = coreCrate(dir, (root) => {
      put(
        root,
        "src/read/prod.rs",
        'pub const PROD_LINE: &str = r#"{"_schema":{"id":"parley-vous.lens","version":"1.2.0"}}"#;\n',
      );
    });
    const refused = check({ phase: "publication", repo: dir, artifacts: [withProdDraft] });
    expect(line(refused, withProdDraft).eligible).toBe(false);
    expect(refusals(refused).filter((r) => r.code === "inventory.declared_not_bundled").map((r) => `${r.id}@${r.version}`)).toEqual(["parley-vous.lens@1.2.0"]);

    // #[cfg(test)] struct fields and enum variants (with or without trailing comma) must stop at
    // their field/variant boundary and never strip a subsequent production schema declaration.
    const withGatedFields = coreCrate(dir, (root) => {
      put(
        root,
        "src/read/gated.rs",
        [
          "pub struct Holder {",
          "  #[cfg(test)] pub counter: usize,",
          "  #[cfg(test)] last_only: u8",
          "}",
          "pub enum Kind {",
          "  #[cfg(test)] Tuple(u8, u8),",
          "  #[cfg(test)] Struct { a: u8, b: u8 },",
          "  Prod,",
          "}",
          "pub struct DraftMsg;",
          "impl DraftMsg {",
          '  pub const SCHEMA_ID: &\'static str = "parley-vous.lens";',
          '  pub const SCHEMA_VERSION: &\'static str = "1.2.0";',
          "}",
          "",
        ].join("\n"),
      );
    });
    const gatedRefused = check({ phase: "publication", repo: dir, artifacts: [withGatedFields] });
    expect(line(gatedRefused, withGatedFields).eligible).toBe(false);
    expect(refusals(gatedRefused).filter((r) => r.code === "inventory.declared_not_bundled").map((r) => `${r.id}@${r.version}`)).toEqual(["parley-vous.lens@1.2.0"]);
  }, SLOW);

  test("RLC-49: a draft only in the core is refused: the set a crate embeds or links, and a wheel's core embeds, holds it", () => {
    // The generated types advertise no lens pair, so only the core's set carries the draft.
    const dir = nativeTree({ draft: true, types: RELEASED.filter(([id]) => id !== "parley-vous.lens") });
    for (const artifact of [coreCrate(dir), adapterCrate(dir), wheel(dir)]) {
      const lines = check({ phase: "publication", repo: dir, artifacts: [artifact] });
      expect(codes(lines), artifact).toEqual(["schema.unreleased"]);
      expect(line(lines, artifact), artifact).toMatchObject({ eligible: false, bundled: 3, blocking: [{ id: "parley-vous.lens", version: "1.1.0", code: "schema.unreleased" }], blockers: [] });
    }
  }, SLOW);

  test("RLC-50: a set digest that is not the one generation made is refused: a core identity naming another set, a core crate's manifest unlike its files, a core crate that drops a schema", () => {
    const dir = nativeTree();
    const lensFile = "parley-vous.lens.schema.json";
    const subset = sha(readdirSync(join(dir, "schemas")).filter((f) => f.endsWith(".schema.json") && f !== lensFile).sort()
      .map((f) => `schemas/${f} ${sha(readFileSync(join(dir, "schemas", f)))}\n`).join(""));
    const cases: [string, string][] = [
      ["adapter identity", adapterCrate(dir, { digest: "d".repeat(64) })],
      ["wheel identity", wheel(dir, (root) => put(root, "parley_vous/core/identity.json", text({ core: CORE_VERSION, coreSha256: "c".repeat(64), schemaSetDigest: "d".repeat(64), bridgeSetDigest: "b".repeat(64) })))],
      ["core manifest", coreCrate(dir, (root) => put(root, "schema-data/generated/manifest.json", text({ bundle: { schemaSetDigest: "d".repeat(64) } })))],
      ["core subset", coreCrate(dir, (root) => {
        rmSync(join(root, "schema-data/schemas", lensFile));
        put(root, "schema-data/generated/manifest.json", text({ bundle: { schemaSetDigest: subset } }));
      })],
    ];
    for (const [what, artifact] of cases) {
      const lines = check({ phase: "publication", repo: dir, artifacts: [artifact] });
      expect(refusals(lines).filter((r) => r.code === "inventory.set_differs").length, what).toBeGreaterThan(0);
      expect(line(lines, artifact).eligible, what).toBe(false);
    }
  }, SLOW);

  test("RLC-51: an archive that cannot be read, or that carries no set the checker can identify, is a refusal, never a pass", () => {
    const dir = nativeTree();
    const garbage = (name: string) => { const f = join(scratch, `${++made}-${name}`); writeFileSync(f, "not an archive\n"); return f; };
    const cases: [string, string, Code][] = [
      ["garbage crate", garbage("parley-vous-0.1.0.crate"), "artifact.unreadable"],
      ["garbage wheel", garbage("parley_vous-0.3.0-py3-none-any.whl"), "artifact.unreadable"],
      ["a wheel with no metadata", wheel(dir, (root) => rmSync(join(root, "parley_vous-0.3.0.dist-info/METADATA"))), "artifact.unreadable"],
      ["a crate with neither schema-data nor a core identity", crate(ADAPTER, { "Cargo.toml": `[package]\nname = "${ADAPTER}"\nversion = "0.1.0"\n`, "src/lib.rs": "\n" }), "inventory.unreadable"],
      ["an adapter linking a core this tree does not build", adapterCrate(dir, { core: "0.2.0" }), "inventory.unreadable"],
      ["an adapter whose dependency is not its identity's core", adapterCrate(dir, {}, (root) => put(root, "Cargo.toml", `[package]\nname = "${ADAPTER}"\nversion = "0.1.0"\n\n[dependencies.${CORE}]\nversion = "^${CORE_VERSION}"\n`)), "inventory.unreadable"],
      ["an adapter identity with no set", adapterCrate(dir, {}, (root) => put(root, "core-identity.json", text({ core: CORE_VERSION }))), "inventory.unreadable"],
      ["a core crate with no manifest", coreCrate(dir, (root) => rmSync(join(root, "schema-data/generated/manifest.json"))), "inventory.unreadable"],
      ["a wheel with neither a core nor a bundle", wheel(dir, (root) => rmSync(join(root, "parley_vous/core"), { recursive: true })), "inventory.unreadable"],
      ["a wheel core identity with no set", wheel(dir, (root) => put(root, "parley_vous/core/identity.json", "{}\n")), "inventory.unreadable"],
    ];
    for (const [what, artifact, code] of cases) {
      const lines = check({ phase: "publication", repo: dir, artifacts: [artifact] });
      expect(codes(lines), what).toEqual([code]);
      expect(summary(lines).passed, what).toBe(false);
      expect(line(lines, artifact).eligible, what).toBe(false);
    }
  }, SLOW);

  test("RLC-52: a crate or a wheel that leaves out, or alters, a generated module the manifest records is refused", () => {
    const dir = nativeTree();
    const cases: [string, string, string][] = [
      ["core crate without its Rust types", coreCrate(dir, (root) => rmSync(join(root, "src/messages/generated.rs"))), RS],
      ["core crate with edited Rust types", coreCrate(dir, (root) => put(root, "src/messages/generated.rs", get(dir, RS) + "// edited after generation\n")), RS],
      ["wheel without its Python types", wheel(dir, (root) => rmSync(join(root, "parley_vous_messages.py"))), PYT],
    ];
    for (const [what, artifact, path] of cases) {
      const lines = check({ phase: "publication", repo: dir, artifacts: [artifact] });
      expect(refusals(lines).filter((r) => r.code === "inventory.types_differ").map((r) => r.path), what).toEqual([path]);
      expect(codesOf(lines, line(lines, artifact).package), what).toEqual(["inventory.types_differ"]);
    }
  }, SLOW);

  test("RLC-53: a tree schema whose identity cannot be read is a refusal, never left out of the set a crate or a wheel links", () => {
    // CodeRabbit on #424: the file's bytes were in the set's digest and it was not in the inventory,
    // so an identity the generation manifest and the core both name went unjudged.
    const dir = nativeTree();
    put(dir, top("parley-vous.future"), "{}\n");
    const manifest = JSON.parse(get(dir, "generated/manifest.json")) as { bundle: { schemaSetDigest: string } };
    manifest.bundle.schemaSetDigest = setDigestOf(dir);
    put(dir, "generated/manifest.json", text(manifest));
    commit(dir, "a top-level schema that pins no identity, inside the set");
    acceptOnMain(dir);
    for (const artifact of [adapterCrate(dir), wheel(dir)]) {
      const lines = check({ phase: "publication", repo: dir, artifacts: [artifact] });
      expect(codes(lines), artifact).toEqual(["inventory.unreadable"]);
      expect(refusals(lines)[0]?.problem, artifact).toContain("schemas/parley-vous.future.schema.json");
      expect(line(lines, artifact).eligible, artifact).toBe(false);
    }
  }, SLOW);

  test("RLC-54: only the core crate is judged by the schema files it carries: another crate with schema-data/ still needs its exact core", () => {
    // CodeRabbit on #424: an adapter that carried schema copies skipped core-identity.json and the exact dependency.
    const dir = nativeTree();
    const withCopies = (root: string) => {
      for (const f of readdirSync(join(dir, "schemas")).filter((x) => x.endsWith(".schema.json"))) put(root, `schema-data/schemas/${f}`, get(dir, `schemas/${f}`));
      put(root, "schema-data/generated/manifest.json", get(dir, "generated/manifest.json"));
    };
    const cases: [string, string][] = [
      ["an adapter linking a core this tree does not build", adapterCrate(dir, { core: "0.2.0" }, withCopies)],
      ["an adapter with no core identity", adapterCrate(dir, {}, (root) => { withCopies(root); rmSync(join(root, "core-identity.json")); })],
    ];
    for (const [what, artifact] of cases) {
      const lines = check({ phase: "publication", repo: dir, artifacts: [artifact] });
      expect(codes(lines), what).toEqual(["inventory.unreadable"]);
      expect(line(lines, artifact).eligible, what).toBe(false);
    }
    // The core crate without its schema files is not read through a core identity either.
    const bare = coreCrate(dir, (root) => { rmSync(join(root, "schema-data"), { recursive: true }); put(root, "core-identity.json", text({ core: CORE_VERSION, schemaSetDigest: setDigestOf(dir), bridgeSetDigest: "b".repeat(64) })); });
    expect(codes(check({ phase: "publication", repo: dir, artifacts: [bare] }))).toEqual(["inventory.unreadable"]);
  }, SLOW);

  test("RLC-55: a directory where an archive member should be a file is a refusal for that artifact, and the batch goes on", () => {
    // CodeRabbit on #424: a directory at a wheel's METADATA path threw and aborted every artifact's check.
    const dir = nativeTree();
    const asDir = (path: string) => (root: string) => { rmSync(join(root, path), { force: true }); mkdirSync(join(root, path), { recursive: true }); writeFileSync(join(root, path, "x"), ""); };
    const cases: [string, string, Code][] = [
      ["wheel METADATA", wheel(dir, asDir("parley_vous-0.3.0.dist-info/METADATA")), "artifact.unreadable"],
      ["wheel core identity", wheel(dir, asDir("parley_vous/core/identity.json")), "inventory.unreadable"],
      ["adapter core identity", adapterCrate(dir, {}, asDir("core-identity.json")), "inventory.unreadable"],
      ["core crate manifest", coreCrate(dir, asDir("schema-data/generated/manifest.json")), "inventory.unreadable"],
    ];
    const clean = coreCrate(dir);
    for (const [what, artifact, code] of cases) {
      const lines = check({ phase: "publication", repo: dir, artifacts: [artifact, clean] });
      expect(codesOf(lines, line(lines, artifact).package), what).toEqual([code]);
      expect(line(lines, artifact).eligible, what).toBe(false);
      expect(line(lines, clean).eligible, what).toBe(true);
    }
  }, SLOW);
});

describe("release eligibility: output and the real tree (flyingrobots/parley#145)", () => {
  const cli = (args: string[], cwd = REPO) => spawnSync("bun", ["run", join(REPO, "scripts/release-check.ts"), ...args], { cwd, encoding: "utf8" });
  const parse = (out: string) => out.split("\n").filter(Boolean).map((l) => JSON.parse(l) as Record<string, unknown>);
  const schema = () => JSON.parse(readFileSync(join(REPO, "scripts/release-check.schema.json"), "utf8"));

  test("RLC-18: development on this repository passes, and its report is well-formed", () => {
    const lines = check({ phase: "development", repo: REPO });
    expect(refusals(lines).map((r) => `${r.package} ${r.code} ${r.problem}`)).toEqual([]);
    const s = summary(lines);
    expect(s.passed).toBe(true);
    const names = readdirSync(join(REPO, "packages")).filter((d) => existsSync(join(REPO, "packages", d, "package.json")))
      .map((d) => JSON.parse(readFileSync(join(REPO, "packages", d, "package.json"), "utf8")).name as string).sort();
    expect(packages(lines).map((p) => p.package).sort()).toEqual(names);
    expect(names).toEqual(["@flyingrobots/parley-emit-py", "parley-vous"]);
    expect([...s.eligible, ...s.not_eligible].sort()).toEqual(names);
    for (const p of packages(lines)) {
      expect(p.passed).toBe(true);
      expect(p.bundled).toBeGreaterThan(0);
      // Thin core-backed packages (parley-emit-py) carry no embedded source pin; bundled-copy packages pin a full commit.
      if (p.package === "@flyingrobots/parley-emit-py") expect(p.pin).toBeNull();
      else expect(p.pin).toMatch(/^[0-9a-f]{40}$/);
      // The report states its own reason: a package is eligible exactly when nothing blocks it.
      expect(p.eligible).toBe(p.blocking.length === 0 && p.blockers.length === 0);
      // A blocking draft is a draft: no snapshot of that pair exists in this tree.
      for (const b of p.blocking.filter((x) => x.code === "schema.unreleased")) expect(existsSync(join(REPO, snap(b.id, b.version))), `${b.id}@${b.version}`).toBe(false);
    }
  }, SLOW);

  // The development phase reports a pin finding as a blocker and does not fail on it, because it
  // is the permissive phase: a draft is a blocker too. So this repository's own gate holds the pins
  // to account here: the commit each package's copy names must hold exactly the bytes the copy
  // carries, or the copy names a commit it was not made from. The documented order is generate,
  // commit the schemas, sync-schemas, commit (docs/workflows/change-a-message). `pin.unreachable`
  // is judged against the baseline (origin/main), so on a branch it holds until the pinned commit
  // is merged; what is held here is that the commit is an ancestor of HEAD, and no other pin.*.
  test("RLC-18b: the commit each package pins holds the bytes its copy carries (no pin.* blocker)", () => {
    const lines = check({ phase: "development", repo: REPO });
    for (const p of packages(lines)) {
      expect(p.blockers.filter((c) => c.startsWith("pin.") && c !== "pin.unreachable"), `${p.package} pin ${p.pin}`).toEqual([]);
      if (p.pin === null) continue;
      const anc = spawnSync("git", ["merge-base", "--is-ancestor", p.pin, "HEAD"], { cwd: REPO });
      expect(anc.status, `${p.package}: the pinned commit ${p.pin} is not an ancestor of HEAD`).toBe(0);
    }
  }, SLOW);

  test("RLC-19: the command prints JSON Lines, exits 0 for a pass and 1 for a refusal, and --human switches to prose", () => {
    const dev = cli(["--phase", "development"]);
    expect(dev.status).toBe(0);
    expect(dev.stderr).toBe("");
    const lines = parse(dev.stdout);
    expect(lines[0]?.event).toBe("release.baseline");
    expect(lines[lines.length - 1]).toMatchObject({ event: "release.summary", phase: "development", passed: true });
    const validate = new Ajv2020({ strict: false, allErrors: true }).compile(schema());
    for (const l of lines) expect(validate(l), JSON.stringify(validate.errors) + " for " + JSON.stringify(l)).toBe(true);

    const dir = fixture("drafts");
    const refused = cli(["--phase", "publication", "--repo", dir, "--base", "origin/main"]);
    expect(refused.status).toBe(1);
    expect(parse(refused.stdout).filter((l) => l.event === "release.refusal" && l.code === "schema.unreleased").length).toBe(6);
    const tarball = pack(dir, "parley-read");
    const artifact = cli(["--phase", "development", "--repo", dir, "--artifact", tarball]);
    expect(artifact.status).toBe(0);
    expect(parse(artifact.stdout).filter((l) => l.event === "release.package")).toMatchObject([{ package: READ, source: "artifact", path: tarball, eligible: false }]);

    const prose = cli(["--phase", "publication", "--repo", dir, "--human"]);
    expect(prose.status).toBe(1);
    expect(() => JSON.parse(prose.stdout.split("\n")[0] ?? "")).toThrow();
    expect(prose.stdout).toContain("parley-vous.query@1.1.0");
  }, SLOW);

  test("RLC-20: a usage error is one schema'd line on stderr and exit 2; --help describes the command", () => {
    const validate = new Ajv2020({ strict: false, allErrors: true }).compile(schema());
    for (const args of [[], ["--phase", "stable"], ["--phase", "candidate", "--frobnicate"], ["--phase", "candidate", "--base"]]) {
      const r = cli(args);
      expect(r.status, args.join(" ")).toBe(2);
      expect(r.stdout).toBe("");
      const lines = parse(r.stderr);
      expect(lines).toHaveLength(1);
      expect(lines[0]).toMatchObject({ event: "error", code: "release_check.usage" });
      expect(validate(lines[0])).toBe(true);
    }
    const missing = cli(["--phase", "candidate", "--repo", join(scratch, "not-a-repository")]);
    expect(missing.status).toBe(2);
    expect(parse(missing.stderr)[0]).toMatchObject({ event: "error", code: "release_check.not_a_repository" });
    const help = cli(["--help"]);
    expect(help.status).toBe(0);
    const h = parse(help.stdout);
    expect(h).toHaveLength(1);
    expect(h[0]).toMatchObject({ event: "release.help" });
    expect(validate(h[0])).toBe(true);
  }, SLOW);

  test("RLC-21: a tarball packed from a real package here is read as that package's source tree is", () => {
    const out = mkdtempSync(join(scratch, "packed-"));
    run("bun", ["pm", "pack", "--destination", out, "--quiet"], join(REPO, "packages/parley-vous"));
    const tarball = join(out, readdirSync(out).find((f) => f.endsWith(".tgz")) ?? "missing.tgz");
    const lines = check({ phase: "development", repo: REPO, artifacts: [tarball] });
    expect(refusals(lines)).toEqual([]);
    const tree = check({ phase: "development", repo: REPO });
    for (const [artifact, source] of [[VOUS, VOUS]] as const) {
      const a = pkg(lines, artifact), t = pkg(tree, source);
      expect(a.source).toBe("artifact");
      expect({ version: a.version, pin: a.pin, bundled: a.bundled, declared: a.declared, blocking: a.blocking }).toEqual({ version: t.version, pin: t.pin, bundled: t.bundled, declared: t.declared, blocking: t.blocking });
    }
  }, SLOW);

  // This case reads the lines the cases above produced, so it is meaningful only in a whole-file
  // run: building every refusal a second time here would double the file's cost.
  test("RLC-22: every line the checker emitted in these cases validates against its own schema", () => {
    const validate = new Ajv2020({ strict: false, allErrors: true }).compile(schema());
    expect(everyLine.length).toBeGreaterThan(100);
    const seen = new Set<string>();
    for (const l of everyLine) {
      const line = stamp(l);
      seen.add(l.event === "release.refusal" ? `refusal:${l.code}` : l.event);
      expect(validate(line), JSON.stringify(validate.errors) + " for " + JSON.stringify(line)).toBe(true);
      expect(human(l).length).toBeGreaterThan(0);
    }
    // Every refusal code the schema admits was produced by a case above, and no other.
    const declared: string[] = schema().$defs.code.enum;
    expect([...seen].filter((x) => x.startsWith("refusal:")).map((x) => x.slice(8)).sort()).toEqual([...declared].sort());
    for (const event of ["release.baseline", "release.package", "release.summary"]) expect(seen.has(event)).toBe(true);
  });
});

describe("fixture git helper isolation (flyingrobots/parley-vous#537)", () => {
  test("FIXTURE-537: fixture tags stay lightweight when tag.gpgsign is true via env, global config, or local config, and never touch an inherited GIT_DIR sentinel", () => {
    const dir = fixture("released");
    const sentinel = join(scratch, `sentinel-${++made}`);
    mkdirSync(sentinel, { recursive: true });
    git(sentinel, "init", "-q", "-b", "main");
    put(sentinel, "README.md", "sentinel\n");
    commit(sentinel, "sentinel initial commit");
    const sentinelRefsBefore = git(sentinel, "for-each-ref");

    const globalCfg = join(scratch, `gitconfig-${++made}`);
    writeFileSync(globalCfg, "[tag]\n\tgpgsign = true\n");

    const envKeys = [
      "GIT_DIR",
      "GIT_WORK_TREE",
      "GIT_INDEX_FILE",
      "GIT_OBJECT_DIRECTORY",
      "GIT_COMMON_DIR",
      "GIT_NAMESPACE",
      "GIT_CONFIG_GLOBAL",
      "GIT_CONFIG_COUNT",
      "GIT_CONFIG_KEY_0",
      "GIT_CONFIG_VALUE_0",
    ] as const;
    const saved = Object.fromEntries(envKeys.map((k) => [k, process.env[k]]));

    try {
      // 1. Inherited GIT_DIR + GIT_CONFIG_GLOBAL + GIT_CONFIG_COUNT forcing tag.gpgsign=true.
      process.env.GIT_DIR = join(sentinel, ".git");
      process.env.GIT_WORK_TREE = sentinel;
      process.env.GIT_INDEX_FILE = join(sentinel, ".git", "index");
      process.env.GIT_OBJECT_DIRECTORY = join(sentinel, ".git", "objects");
      process.env.GIT_COMMON_DIR = join(sentinel, ".git");
      process.env.GIT_NAMESPACE = "sentinel-ns";
      process.env.GIT_CONFIG_GLOBAL = globalCfg;
      process.env.GIT_CONFIG_COUNT = "1";
      process.env.GIT_CONFIG_KEY_0 = "tag.gpgsign";
      process.env.GIT_CONFIG_VALUE_0 = "true";

      git(dir, "tag", "fixture-env-on");
      expect(git(dir, "cat-file", "-t", "refs/tags/fixture-env-on")).toBe("commit");

      // 2. Local repository config forcing tag.gpgsign=true.
      git(dir, "config", "tag.gpgsign", "true");
      git(dir, "tag", "fixture-local-on");
      expect(git(dir, "cat-file", "-t", "refs/tags/fixture-local-on")).toBe("commit");

      // 3. Explicit tag.gpgsign=false.
      git(dir, "config", "tag.gpgsign", "false");
      process.env.GIT_CONFIG_VALUE_0 = "false";
      writeFileSync(globalCfg, "[tag]\n\tgpgsign = false\n");
      git(dir, "tag", "fixture-off");
      expect(git(dir, "cat-file", "-t", "refs/tags/fixture-off")).toBe("commit");
    } finally {
      for (const k of envKeys) {
        if (saved[k] === undefined) delete process.env[k];
        else process.env[k] = saved[k];
      }
    }

    // Sentinel repository must be untouched and hold none of the fixture tags.
    expect(git(sentinel, "for-each-ref")).toBe(sentinelRefsBefore);
    expect(git(sentinel, "tag", "--list")).toBe("");
    // Fixture repository must hold all three tags.
    expect(git(dir, "tag", "--list", "fixture-*").split("\n").sort()).toEqual([
      "fixture-env-on",
      "fixture-local-on",
      "fixture-off",
    ]);
  }, SLOW);
});

// The release gate, its report and the clean-consumer check (flyingrobots/parley#147). A release
// workflow cannot be run from a pull request, and a real tag cannot be used for a negative test, so
// the workflows are thin and what they do lives in scripts/release-gate.ts and
// scripts/clean-consumer.ts, exercised here on throwaway repositories with real git history. The
// ledger is docs/topics/release/test-plan.md.
import { liftDefaultTimeout } from "./test-timeout";
import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { checkConsumer, type ConsumerResult } from "./clean-consumer.ts";
import { checkCoreArchive } from "./core-artifact.ts";
import { checkArtifactInventory, checkLockstep, checkReleaseEvidenceReport, cratesOf, previousReleaseTag, runGate, stampGate, type Gate, type GateLine, type Report } from "./release-gate.ts";
import { VOUS, PY, READ, REPO, SLOW, acceptOnMain, addDrafts, buildReleased, commit, edit, get, git, put, releaseDrafts, schemaDoc, snap, sync, text, top } from "./release-fixtures.ts";

liftDefaultTimeout();

const scratch = realpathSync(mkdtempSync(join(tmpdir(), "parley-release-gate-")));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));
let made = 0;

const PACKAGES = [
  { dir: "parley-vous", name: VOUS, version: "0.4.0", previous: "parley-vous-v0.3.0", file: "parley-vous-0.4.0.tgz" },
  { dir: "parley-read", name: READ, version: "0.2.0", previous: "parley-read-v0.1.1", file: "flyingrobots-parley-read-0.2.0.tgz" },
  { dir: "parley-vous-py", name: PY, version: "0.3.0", previous: "parley-vous-py-v0.2.0", file: "parley_emit.py" },
] as const;
const BLOCKED = ["parley-vous.lens@1.1.0", "parley-vous.query@1.1.0"];

/**
 * `drafts` is the default branch as it is on 2026-11-24: every package carries the two drafts, each
 * has a dated changelog heading for its version and a tag for its previous release. `released` is
 * the same after the release pull request merged with a merge commit.
 */
const templates = { drafts: join(scratch, "template-drafts"), released: join(scratch, "template-released") };
beforeAll(() => {
  buildReleased(templates.drafts);
  // The second package depends on parley-vous by range, as the reader depended on the writer
  // before flyingrobots/parley-vous#216: that is what --consumer proves.
  const reader = JSON.parse(get(templates.drafts, "packages/parley-read/package.json"));
  put(templates.drafts, "packages/parley-read/package.json", text({ ...reader, dependencies: { [VOUS]: "^0.4.0" } }));
  commit(templates.drafts, "the reader depends on the writer");
  acceptOnMain(templates.drafts);
  for (const p of PACKAGES) git(templates.drafts, "tag", p.previous);
  addDrafts(templates.drafts);
  for (const p of PACKAGES) put(templates.drafts, `packages/${p.dir}/CHANGELOG.md`, `# Changelog\n\n## [Unreleased]\n\n## [${p.version}] — 2026-11-24\n\n- A release.\n`);
  commit(templates.drafts, "package changelogs");
  acceptOnMain(templates.drafts);
  cpSync(templates.drafts, templates.released, { recursive: true });
  releaseDrafts(templates.released);
  git(templates.released, "checkout", "-q", "main");
  git(templates.released, "merge", "-q", "--no-ff", "-m", "Merge the 0.2.1 release", "release");
  acceptOnMain(templates.released);
}, SLOW);

function fixture(of: keyof typeof templates): string {
  const dir = join(scratch, `repo-${++made}`);
  cpSync(templates[of], dir, { recursive: true });
  return dir;
}
const outDir = () => join(scratch, `out-${++made}`);
const sha = (algorithm: string, file: string) => createHash(algorithm).update(readFileSync(file)).digest("hex");
const schemaOf = (name: string) => JSON.parse(readFileSync(join(REPO, "scripts", name), "utf8"));
const refused = (g: Gate) => g.lines.filter((l): l is Extract<GateLine, { event: "gate.refusal" }> => l.event === "gate.refusal").map((l) => l.code).sort();
const result = (g: Gate) => { const r = g.lines[g.lines.length - 1]; if (r?.event !== "gate.result") throw new Error("the last line is not gate.result"); return r; };
const blockedBy = (g: Gate) => [...new Set(result(g).blocking.map((b) => `${b.id}@${b.version}`))].sort();
const cli = (args: string[], cwd = REPO) => spawnSync("bun", ["run", join(REPO, "scripts/release-gate.ts"), ...args], { cwd, encoding: "utf8" });
const parse = (out: string) => out.split("\n").filter(Boolean).map((l) => JSON.parse(l) as Record<string, unknown>);

const everyLine: GateLine[] = [];
const everyReport: Report[] = [];
function gate(o: Parameters<typeof runGate>[0]): Gate {
  const g = runGate(o);
  everyLine.push(...g.lines);
  everyReport.push(g.report);
  return g;
}

describe("the release gate (flyingrobots/parley#147)", () => {
  test("GATE-1: a package bundling a draft schema is refused, for all three packages, naming the identities", () => {
    const dir = fixture("drafts");
    for (const p of PACKAGES) {
      const out = outDir();
      const g = gate({ package: p.dir, repo: dir, out });
      expect(g.passed, p.dir).toBe(false);
      expect(blockedBy(g), p.dir).toEqual(BLOCKED);
      expect(result(g)).toMatchObject({ event: "gate.result", passed: false, package: p.name, version: p.version });
      // The report says the same, and it is written whatever the verdict, for the job summary.
      expect(g.report.gate.passed).toBe(false);
      expect(JSON.parse(readFileSync(join(out, "release-report.json"), "utf8"))).toEqual(JSON.parse(JSON.stringify(g.report)));
      // By the package's published name too.
      expect(runGate({ package: p.name, repo: dir }).passed).toBe(false);
    }
    // The command the tagger runs: exit 1, and the identities are in its output.
    for (const p of PACKAGES) {
      const r = cli(["--", p.dir, "--repo", dir]);
      expect(r.status, `${p.dir}: ${r.stderr}`).toBe(1);
      expect(r.stderr).toBe("");
      const last = parse(r.stdout).pop();
      expect(last).toMatchObject({ event: "gate.result", passed: false, _schema: { id: "parley-vous.tooling.release_gate" } });
      expect(r.stdout).toContain('"id":"parley-vous.query","version":"1.1.0"');
      expect(r.stdout).toContain('"id":"parley-vous.lens","version":"1.1.0"');
    }
    const prose = cli(["parley-read", "--repo", dir, "--human"]);
    expect(prose.status).toBe(1);
    expect(prose.stdout).toContain("parley-vous.query@1.1.0");
    expect(prose.stdout).toContain("parley-vous.lens@1.1.0");
    expect(() => JSON.parse(prose.stdout.split("\n")[0] ?? "")).toThrow();
  }, 2 * SLOW);

  test("GATE-2: once the schemas are released the gate passes, on one artifact whose digest is in every place it is named", () => {
    const dir = fixture("released");
    for (const p of PACKAGES) {
      const out = outDir();
      const g = gate({ package: p.dir, repo: dir, out, tag: `${p.dir}-v${p.version}` });
      expect(refused(g), p.dir).toEqual([]);
      expect(g.passed, p.dir).toBe(true);
      expect(blockedBy(g)).toEqual([]);
      // One artifact, built once, and nothing else beside it but its digest and its report.
      expect(readdirSync(out).sort()).toEqual(["SHA256SUMS", p.file, "release-report.json"].sort());
      const digest = sha("sha256", join(out, p.file));
      const artifact = g.lines.find((l) => l.event === "gate.artifact");
      expect(artifact).toMatchObject({ file: p.file, path: join(out, p.file), sha256: digest, packed: p.file.endsWith(".tgz") });
      // The checker judged that file, not the tree: its own line carries the same digest.
      const checked = g.lines.find((l) => l.event === "release.package");
      expect(checked).toMatchObject({ source: "artifact", path: join(out, p.file), sha256: digest, passed: true, eligible: true });
      expect(get(out, "SHA256SUMS")).toBe(`${digest}  ${p.file}\n`);
      expect(g.report.artifact).toMatchObject({ file: p.file, sha256: digest, sha1: sha("sha1", join(out, p.file)), integrity: `sha512-${createHash("sha512").update(readFileSync(join(out, p.file))).digest("base64")}` });
      expect(result(g)).toMatchObject({ passed: true, sha256: digest, report: join(out, "release-report.json") });
    }
    // The Python artifact is the file at the commit, byte for byte.
    const out = outDir();
    gate({ package: "parley-vous-py", repo: dir, out });
    expect(readFileSync(join(out, "parley_emit.py")).equals(readFileSync(join(dir, "packages/parley-vous-py/parley_emit.py")))).toBe(true);
    const ok = cli(["parley-vous-py", "--repo", dir]);
    expect(ok.status, ok.stdout + ok.stderr).toBe(0);
  }, 2 * SLOW);

  test("GATE-3: the report names the package, the commit and tree, the spec release, every bundled schema with its snapshot digest, and the gate's result", () => {
    const dir = fixture("released");
    const out = outDir();
    const g = gate({ package: "parley-read", repo: dir, out, tag: "parley-read-v0.2.0" });
    const r = g.report;
    expect(r).toMatchObject({
      package: { name: READ, version: "0.2.0", directory: "packages/parley-read" },
      tag: "parley-read-v0.2.0",
      source: { commit: git(dir, "rev-parse", "HEAD"), tree: git(dir, "rev-parse", "HEAD^{tree}"), on_default_branch: true, clean: true },
      spec_release: { version: "0.2.1", date: "2026-11-24" },
      gate: { phase: "publication", passed: true, frozen_since: "parley-read-v0.1.1", frozen_since_commit: git(dir, "rev-parse", "parley-read-v0.1.1"), refusals: [] },
      consumer: null,
    });
    expect(r.schemas.map((s) => `${s.id}@${s.version}`).sort()).toEqual(["parley-vous.error@2.0.0", "parley-vous.lens@1.0.0", "parley-vous.lens@1.1.0", "parley-vous.query@1.0.0", "parley-vous.query@1.1.0"]);
    for (const s of r.schemas) {
      expect(s.snapshot).toBe(snap(s.id, s.version));
      expect(s.snapshot_sha256, `${s.id}@${s.version}`).toBe(sha("sha256", join(dir, snap(s.id, s.version))));
      // What the digest does not say: the bundle is compared with the snapshot as a JSON value.
      expect(s.definition, `${s.id}@${s.version}`).toBe("same_json_value");
    }
    expect(r.schemas.filter((s) => s.declared).map((s) => `${s.id}@${s.version}`).sort()).toEqual(["parley-vous.lens@1.1.0", "parley-vous.query@1.1.0"]);
    expect(r.schemas.find((s) => s.id === "parley-vous.query" && s.version === "1.1.0")?.released_in).toBe("0.2.1");
    expect(r.schemas.find((s) => s.id === "parley-vous.query" && s.version === "1.0.0")?.released_in).toBe("0.2.0");
    // Each file of the tarball by digest, so a repacked tarball can be compared file by file.
    expect(r.artifact!.files.map((f) => f.path)).toContain("package.json");
    expect(r.artifact!.files.find((f) => f.path === "src/schemas.ts")?.sha256).toBe(sha("sha256", join(dir, "packages/parley-read/src/schemas.ts")));
    // The report is beside the artifact, never inside it.
    expect(r.artifact!.files.some((f) => f.path.includes("release-report"))).toBe(false);

    // A draft has no snapshot digest to report, and the report says the gate refused.
    const draft = gate({ package: "parley-read", repo: fixture("drafts") }).report;
    expect(draft.gate.passed).toBe(false);
    expect(draft.schemas.find((s) => s.id === "parley-vous.query" && s.version === "1.1.0")).toMatchObject({ snapshot_sha256: null, released_in: null, definition: null });
    expect(draft.gate.refusals.filter((x) => x.code === "schema.unreleased").map((x) => `${x.id}@${x.version}`).sort()).toEqual(BLOCKED);

    // A released snapshot holding 1e400, which the TypeScript bundle holds as null: the report
    // says the definition differs, though the snapshot's own digest is still the file's.
    const rounded = fixture("released");
    const bound = text(schemaDoc("parley-vous.error", "2.0.0")).replace(/^\{/, '{\n  "maximum": 1e400,');
    put(rounded, top("parley-vous.error"), bound);
    put(rounded, snap("parley-vous.error", "2.0.0"), bound);
    commit(rounded, "the released error schema holds 1e400");
    sync(rounded);
    commit(rounded, "package copies synced from it");
    acceptOnMain(rounded);
    const differs = gate({ package: "parley-read", repo: rounded }).report;
    expect(differs.schemas.find((s) => s.id === "parley-vous.error" && s.version === "2.0.0")).toMatchObject({ snapshot_sha256: sha("sha256", join(rounded, snap("parley-vous.error", "2.0.0"))), definition: "differs" });
  }, SLOW);

  test("GATE-4: the frozen-since reference is the package's previous release tag on this history, and a merged edit since it is refused", () => {
    const dir = fixture("released");
    const derived = (g: Gate) => g.lines.find((l) => l.event === "gate.frozen_since");
    expect(derived(gate({ package: "parley-read", repo: dir }))).toMatchObject({ ref: "parley-read-v0.1.1", commit: git(dir, "rev-parse", "parley-read-v0.1.1"), how: "derived" });
    // Not the tag of the version being released, not a later version's, not another package's,
    // not one that is no ancestor of HEAD; the highest earlier version, by number and not by name.
    git(dir, "tag", "parley-read-v0.2.0");
    git(dir, "tag", "parley-read-v0.10.0");
    git(dir, "tag", "parley-read-v0.1.10", "parley-read-v0.1.1");
    git(dir, "tag", "parley-read-v0.1.9", "parley-read-v0.1.1");
    git(dir, "tag", "parley-read-v0.1.2-rc.1");
    git(dir, "checkout", "-q", "-b", "elsewhere", "parley-read-v0.1.1");
    commit(dir, "a commit main never had");
    git(dir, "tag", "parley-read-v0.1.99");
    git(dir, "checkout", "-q", "main");
    const g = gate({ package: "parley-read", repo: dir });
    expect(derived(g)).toMatchObject({ ref: "parley-read-v0.1.10", how: "derived" });
    expect(g.passed).toBe(true);
    // Named by hand, it is used as given.
    expect(derived(gate({ package: "parley-read", repo: dir, frozenSince: "parley-vous-v0.3.0" }))).toMatchObject({ ref: "parley-vous-v0.3.0", how: "given" });
    // A package with no earlier release has none, and the gate says so rather than inventing one.
    const first = fixture("released");
    for (const t of ["parley-read-v0.1.1"]) git(first, "tag", "-d", t);
    const none = gate({ package: "parley-read", repo: first });
    expect(derived(none)).toMatchObject({ ref: null, commit: null, how: "none" });
    expect(none.passed).toBe(true);
    expect(none.report.gate.frozen_since).toBeNull();

    // The gap of flyingrobots/parley#153, closed where a release is made: a released snapshot, its
    // top-level file and every copy edited and merged after the previous release.
    const edited = fixture("released");
    const changed = text({ ...schemaDoc("parley-vous.error", "2.0.0"), description: "a released version, edited in place" });
    put(edited, top("parley-vous.error"), changed);
    put(edited, snap("parley-vous.error", "2.0.0"), changed);
    commit(edited, "S': edit a released schema and its snapshot together");
    sync(edited);
    commit(edited, "P': every package copy re-synced from the edit");
    acceptOnMain(edited);
    for (const p of PACKAGES) {
      const bad = gate({ package: p.dir, repo: edited });
      expect(bad.passed, p.dir).toBe(false);
      expect(bad.report.gate.refusals.map((x) => `${x.code} ${x.path}`), p.dir).toEqual([`snapshot.modified ${snap("parley-vous.error", "2.0.0")}`]);
    }
  }, 2 * SLOW);

  test("GATE-5: a tag that is not this version's, a version with no dated changelog heading, a commit off the default branch and a dirty tree are each refused", () => {
    const dir = fixture("released");
    expect(refused(gate({ package: "parley-vous", repo: dir, tag: "parley-vous-v0.4.1" }))).toEqual(["gate.tag_mismatch"]);
    expect(refused(gate({ package: "parley-vous", repo: dir, tag: "parley-read-v0.4.0" }))).toEqual(["gate.tag_mismatch"]);
    expect(refused(gate({ package: "parley-vous-py", repo: dir, tag: "parley-vous-py-v0.3.0" }))).toEqual([]);

    put(dir, "notes.txt", "not committed\n");
    const dirty = gate({ package: "parley-vous", repo: dir });
    expect(refused(dirty)).toEqual(["gate.dirty_tree"]);
    expect(dirty.report.gate.refusals[0]?.problem).toContain("1 path(s) (notes.txt)");
    expect(dirty.report.source.clean).toBe(false);
    rmSync(join(dir, "notes.txt"));

    edit(dir, "packages/parley-vous/CHANGELOG.md", "## [0.4.0] — 2026-11-24", "## [0.4.0]");
    commit(dir, "an undated heading");
    acceptOnMain(dir);
    expect(refused(gate({ package: "parley-vous", repo: dir }))).toEqual(["gate.changelog_heading_missing"]);
    expect(refused(gate({ package: "parley-read", repo: dir }))).toEqual([]);

    // A version moved before its release may say so with the pending form; a release is not cut
    // while it stands, and the refusal says why (flyingrobots/parley-vous#174).
    edit(dir, "packages/parley-vous/CHANGELOG.md", /^## \[0\.4\.0\]$/m, "## [0.4.0] — unreleased");
    commit(dir, "a pending heading");
    acceptOnMain(dir);
    const pending = gate({ package: "parley-vous", repo: dir });
    expect(refused(pending)).toEqual(["gate.changelog_heading_missing"]);
    expect(pending.report.gate.refusals[0]?.problem).toContain("pending");
    expect(pending.report.gate.refusals[0]?.problem).toContain("0.4.0");
    expect(refused(gate({ package: "parley-read", repo: dir }))).toEqual([]);

    const ahead = fixture("released");
    commit(ahead, "a commit the default branch does not have");
    const off = gate({ package: "parley-read", repo: ahead });
    expect(refused(off)).toEqual(["gate.not_on_default_branch"]);
    expect(off.passed).toBe(false);
    expect(off.report.source.on_default_branch).toBe(false);
  }, 2 * SLOW);

  test("GATE-5b: --tag accepts lockstep vX.Y.Z and legacy <pkg>-vX.Y.Z tags and refuses mismatched or malformed tags (#806)", () => {
    const dir = fixture("released");
    // Lockstep vX.Y.Z tag accepted for npm and Python packages, and recorded in the release report.
    const npmLockstep = gate({ package: "parley-vous", repo: dir, tag: "v0.4.0" });
    expect(refused(npmLockstep)).toEqual([]);
    expect(npmLockstep.passed).toBe(true);
    expect(npmLockstep.report.tag).toBe("v0.4.0");

    const pyLockstep = gate({ package: "parley-vous-py", repo: dir, tag: "v0.3.0" });
    expect(refused(pyLockstep)).toEqual([]);
    expect(pyLockstep.passed).toBe(true);
    expect(pyLockstep.report.tag).toBe("v0.3.0");

    // Legacy <pkg>-vX.Y.Z tag remains accepted.
    const npmLegacy = gate({ package: "parley-vous", repo: dir, tag: "parley-vous-v0.4.0" });
    expect(refused(npmLegacy)).toEqual([]);
    expect(npmLegacy.passed).toBe(true);

    // Mismatched version or malformed tags are refused with gate.tag_mismatch.
    for (const badTag of ["v9.9.9", "bad-tag", "v0.4.0-rc.1", "0.4.0", ""]) {
      const bad = gate({ package: "parley-vous", repo: dir, tag: badTag });
      expect(refused(bad), badTag).toEqual(["gate.tag_mismatch"]);
      expect(bad.passed, badTag).toBe(false);
    }

    // CLI invocation validates lockstep vX.Y.Z tags end to end.
    const cliOk = cli(["parley-vous-py", "--repo", dir, "--tag", "v0.3.0"]);
    expect(cliOk.status, cliOk.stdout + cliOk.stderr).toBe(0);
    const cliBad = cli(["parley-vous-py", "--repo", dir, "--tag", "v9.9.9"]);
    expect(cliBad.status).toBe(1);
    expect(cliBad.stdout).toContain('"code":"gate.tag_mismatch"');
  }, 2 * SLOW);

  test("GATE-6: the gate judges the artifact it is given: another package's, a manifest npm would not publish as written, a file that is not there", () => {
    const dir = fixture("released");
    const out = outDir();
    expect(gate({ package: "parley-read", repo: dir, out }).passed).toBe(true);
    const good = join(out, "flyingrobots-parley-read-0.2.0.tgz");
    expect(gate({ package: "parley-read", repo: dir, artifact: good }).passed).toBe(true);
    // Another package's artifact is not this package's release.
    expect(refused(gate({ package: "parley-vous", repo: dir, artifact: good }))).toEqual(["gate.artifact_mismatch"]);
    expect(refused(gate({ package: "parley-read", repo: dir, artifact: join(dir, "packages/parley-vous-py/parley_emit.py") }))).toEqual(["gate.artifact_mismatch"]);
    // A tarball whose manifest is not the repository's: the tree is right and the artifact is not.
    const stage = join(scratch, `stage-${++made}`);
    mkdirSync(stage, { recursive: true });
    expect(spawnSync("tar", ["-xzf", good, "-C", stage]).status).toBe(0);
    const manifest = JSON.parse(readFileSync(join(stage, "package/package.json"), "utf8"));
    writeFileSync(join(stage, "package/package.json"), text({ ...manifest, dependencies: { [VOUS]: "workspace:*" } }));
    const altered = join(scratch, `altered-${made}.tgz`);
    expect(spawnSync("tar", ["-czf", altered, "-C", stage, "package"]).status).toBe(0);
    expect(refused(gate({ package: "parley-read", repo: dir, artifact: altered }))).toEqual(["gate.manifest_differs", "gate.workspace_range"]);
    expect(gate({ package: "parley-read", repo: dir, artifact: join(scratch, "no-such.tgz") }).passed).toBe(false);
  }, 2 * SLOW);

  test("a migrated package cannot release an archive missing its pinned core", () => {
    const dir = fixture("released");
    const manifestPath = "packages/parley-vous/package.json";
    const manifest = JSON.parse(get(dir, manifestPath));
    put(dir, manifestPath, text({ ...manifest, parleyVousCore: "core" }));
    commit(dir, "declare the packaged bridge core");
    acceptOnMain(dir);
    const built = gate({ package: "parley-vous", repo: dir });
    expect(refused(built)).toContain("gate.artifact_mismatch");
    expect(built.passed).toBe(false);
  }, SLOW);

  test("a package shipping native/directories.mjs must carry matching darwin-arm64 and linux-x64 bindings", () => {
    const dir = fixture("released");
    const manifestPath = "packages/parley-vous/package.json";
    const manifest = JSON.parse(get(dir, manifestPath));
    const files = Array.isArray(manifest.files) ? [...manifest.files, "native"] : ["src", "native"];
    put(dir, manifestPath, text({ ...manifest, files }));
    put(dir, "packages/parley-vous/native/directories.mjs", "export function directories() { return undefined; }\n");
    const darwin = Buffer.from("fake-darwin-arm64-binding");
    const linux = Buffer.from("fake-linux-x64-binding");
    const darwinSha = createHash("sha256").update(darwin).digest("hex");
    const linuxSha = createHash("sha256").update(linux).digest("hex");

    // Only one target present -> refused.
    put(dir, "packages/parley-vous/native/darwin-arm64.node", darwin.toString());
    put(dir, "packages/parley-vous/native/darwin-arm64.node.sha256", `${darwinSha}\n`);
    commit(dir, "add partial native bindings");
    acceptOnMain(dir);
    const partial = gate({ package: "parley-vous", repo: dir });
    expect(refused(partial)).toContain("gate.artifact_mismatch");
    expect(partial.passed).toBe(false);

    // Both targets present, mismatched sha256 -> refused.
    put(dir, "packages/parley-vous/native/linux-x64.node", linux.toString());
    put(dir, "packages/parley-vous/native/linux-x64.node.sha256", `${"0".repeat(64)}\n`);
    commit(dir, "add mismatched linux native sha256");
    acceptOnMain(dir);
    const mismatched = gate({ package: "parley-vous", repo: dir });
    expect(refused(mismatched)).toContain("gate.artifact_mismatch");
    expect(mismatched.passed).toBe(false);

    // Both targets present with matching sha256 -> passes.
    put(dir, "packages/parley-vous/native/linux-x64.node.sha256", `${linuxSha}\n`);
    commit(dir, "fix linux native sha256");
    acceptOnMain(dir);
    const valid = gate({ package: "parley-vous", repo: dir });
    expect(valid.passed).toBe(true);
  }, 2 * SLOW);

  test("GATE-11: --consumer runs the clean consumer on the packed tarball once the artifact is otherwise releasable, records the writer in the report, and refuses when it refuses", () => {
    const dir = fixture("released");
    const asked: Parameters<typeof checkConsumer>[0][] = [];
    const answer = (refusals: ConsumerResult["refusals"]) => (o: Parameters<typeof checkConsumer>[0]): ConsumerResult => {
      asked.push(o);
      return { event: "consumer.result", passed: refusals.length === 0, dir: join(scratch, "elsewhere"), installed: true, reader: { name: READ, version: "0.2.0", integrity: "sha512-reader" }, dependency: { name: VOUS, version: "0.4.0", resolved: "https://registry.npmjs.org/parley-vous/-/parley-vous-0.4.0.tgz", integrity: "sha512-writer" }, smoke: null, refusals };
    };
    const out = outDir();
    const ok = gate({ package: "parley-read", repo: dir, out, consumer: true, consumerCheck: answer([]) });
    expect(ok.passed).toBe(true);
    // It was asked about the one tarball, the writer the reader depends on, and this repository.
    expect(asked).toEqual([{ tarball: join(out, "flyingrobots-parley-read-0.2.0.tgz"), dependency: VOUS, workspace: dir }]);
    expect(ok.report.consumer?.dependency).toEqual({ name: VOUS, version: "0.4.0", resolved: "https://registry.npmjs.org/parley-vous/-/parley-vous-0.4.0.tgz", integrity: "sha512-writer" });
    expect(ok.lines.some((l) => l.event === "gate.consumer")).toBe(true);
    const linked = gate({ package: "parley-read", repo: dir, consumer: true, consumerCheck: answer([{ code: "consumer.dependency_linked", problem: "it resolved from the workspace" }]) });
    expect(linked.passed).toBe(false);
    expect(refused(linked)).toEqual(["consumer.dependency_linked"]);
    expect(linked.report.gate.passed).toBe(false);
    // A refused artifact is not installed anywhere: the consumer is not reached.
    asked.length = 0;
    const draft = gate({ package: "parley-read", repo: fixture("drafts"), consumer: true, consumerCheck: answer([]) });
    expect(draft.passed).toBe(false);
    expect(asked).toEqual([]);
    expect(draft.report.consumer).toBeNull();
    // A package that depends on no package here has nothing to prove that way.
    expect(() => runGate({ package: "parley-vous", repo: dir, consumer: true })).toThrow(/depends on none/);
    expect(() => runGate({ package: "parley-vous-py", repo: dir, consumer: true })).toThrow(/depends on none/);
  }, 2 * SLOW);

  test("GATE-7: a usage error is one schema'd line on stderr and exit 2; --help describes the command", () => {
    const validate = new Ajv2020({ strict: false, allErrors: true }).compile(schemaOf("release-gate.schema.json"));
    for (const args of [[], ["parley-nothing"], ["parley-read", "--frobnicate"], ["parley-read", "--out"], ["parley-read", "parley-vous"]]) {
      const r = cli(args);
      expect(r.status, args.join(" ")).toBe(2);
      expect(r.stdout).toBe("");
      const lines = parse(r.stderr);
      expect(lines).toHaveLength(1);
      expect(lines[0]).toMatchObject({ event: "error", code: "release_gate.usage" });
      expect(validate(lines[0]), JSON.stringify(validate.errors)).toBe(true);
    }
    const missing = cli(["parley-read", "--repo", join(scratch, "not-a-repository")]);
    expect(missing.status).toBe(2);
    expect(parse(missing.stderr)[0]).toMatchObject({ event: "error" });
    const help = cli(["--help"]);
    expect(help.status).toBe(0);
    const h = parse(help.stdout);
    expect(h).toHaveLength(1);
    expect(h[0]).toMatchObject({ event: "gate.help" });
    expect(validate(h[0]), JSON.stringify(validate.errors)).toBe(true);
  }, SLOW);
});

describe("the lockstep workflow's gate steps (flyingrobots/parley-vous#224)", () => {
  interface Step { name?: string; uses?: string; run?: string; if?: string; id?: string; env?: Record<string, string>; with?: Record<string, string> }
  interface Job { if?: string; needs?: string | string[]; permissions?: Record<string, string>; steps: Step[] }
  const jobs = (file: string) => (Bun.YAML.parse(readFileSync(join(REPO, ".github/workflows", file), "utf8")) as { jobs: Record<string, Job> }).jobs;

  test("GATE-9: release-lockstep.yml is the sole release workflow and gates publish behind check-lockstep and build-npm/build-python", () => {
    const all = jobs("release-lockstep.yml");
    const gate = all.gate!;
    const checkStep = gate.steps.find((s) => (s.run ?? "").includes("check-lockstep"));
    expect(checkStep, "gate job missing check-lockstep step").toBeDefined();
    expect(checkStep!.run).toContain("--require-publishable");
    expect(all["build-npm"]!.steps.some((s) => (s.run ?? "").includes("release-gate -- parley-vous"))).toBe(true);
    expect(all["build-python"]!.steps.some((s) => (s.run ?? "").includes("release-gate -- parley-vous-py"))).toBe(true);
    expect(all.publish!.steps.some((s) => (s.run ?? "").includes("lockstep-publish.ts publish"))).toBe(true);
  });

  test("GATE-10: release-lockstep.yml verifies artifact digests in publish before recording artifacts.json", () => {
    const publish = jobs("release-lockstep.yml").publish!;
    const verifyIdx = publish.steps.findIndex((s) => (s.run ?? "").includes("sha256sum -c"));
    const manifestIdx = publish.steps.findIndex((s) => (s.run ?? "").includes("lockstep-publish.ts manifest"));
    const publishIdx = publish.steps.findIndex((s) => (s.run ?? "").includes("lockstep-publish.ts publish"));
    expect(verifyIdx).toBeGreaterThanOrEqual(0);
    expect(manifestIdx).toBeGreaterThan(verifyIdx);
    expect(publishIdx).toBeGreaterThan(manifestIdx);
  });

  test("GATE-10b: release-lockstep.yml authenticates all cross-run artifact downloads with actions:read and github-token", () => {
    const all = jobs("release-lockstep.yml");
    for (const jobName of ["build-npm", "build-python", "build-crates", "evidence", "publish", "publish-pypi-only"] as const) {
      const job = all[jobName]!;
      expect(job.permissions?.actions, `${jobName} job must grant actions: read`).toBe("read");
      const downloadSteps = job.steps.filter(
        (s) => (s.uses ?? "").startsWith("actions/download-artifact@") && Boolean(s.with?.["run-id"]),
      );
      expect(downloadSteps.length, `${jobName} job missing cross-run download-artifact step`).toBe(1);
      expect(downloadSteps[0]!.with?.["github-token"], `${jobName} cross-run download must pass github-token`).toBe(
        "${{ secrets.GITHUB_TOKEN }}",
      );
    }
  });

  test("GATE-10c: release workflows wire an in-repo evidence producer, 5-surface crate inventories, candidate reuse, and fail-closed PyPI evidence gating", () => {
    const lockstep = jobs("release-lockstep.yml");
    const upload = jobs("upload-release-evidence.yml");
    const checks = jobs("checks.yml");

    // R-2 / P-6: independent in-repo producer workflow uploads release-evidence/release-evidence.json after checkReleaseEvidenceReport.
    const uploadJob = upload.upload!;
    expect(uploadJob, "upload-release-evidence.yml missing upload job").toBeDefined();
    expect(uploadJob.steps.some((s) => (s.run ?? "").includes("checkReleaseEvidenceReport"))).toBe(true);
    const uploadArt = uploadJob.steps.find((s) => (s.uses ?? "").startsWith("actions/upload-artifact@"));
    expect(uploadArt?.with?.name).toBe("release-evidence");
    expect(uploadArt?.with?.path).toBe("release-evidence/release-evidence.json");

    // R-4 / P-13: all 3 crate inventories are checked in build-crates and in checks.yml cargo job.
    for (const manifest of [
      "scripts/inventories/parley-vous-core.crate.json",
      "scripts/inventories/parley-vous.crate.json",
      "scripts/inventories/wesley-parley-vous.crate.json",
    ]) {
      expect(existsSync(join(REPO, manifest)), `missing ${manifest}`).toBe(true);
      expect(lockstep["build-crates"]!.steps.some((s) => (s.run ?? "").includes(manifest)), `build-crates missing ${manifest}`).toBe(true);
      expect(checks.cargo!.steps.some((s) => (s.run ?? "").includes(manifest)), `checks.yml cargo missing ${manifest}`).toBe(true);
    }

    // R-1 Option 1A: gate verifies candidate_run_id commit and workflow binding when supplied.
    expect(lockstep.gate!.permissions?.actions).toBe("read");
    expect(lockstep.gate!.steps.some((s) => (s.run ?? "").includes("CANDIDATE_RUN_ID"))).toBe(true);

    // R-6 / R-7 / R-9: 5-surface wiring in evidence & publish, dual-input refusal, and publish-pypi-only hardening.
    for (const jobName of ["evidence", "publish"] as const) {
      const joined = lockstep[jobName]!.steps.map((s) => s.run ?? "").join("\n");
      expect(joined).toContain("--crates-wesley");
      expect(joined).toContain("crates-wesley-parley-vous=");
      expect(joined).toContain("--cell crates-wesley");
    }
    for (const jobName of ["evidence", "publish-pypi-only"] as const) {
      const joined = lockstep[jobName]!.steps.map((s) => s.run ?? "").join("\n");
      expect(joined, `${jobName} must reject both evidence_run_id and evidence_report_path`).toContain(
        'if [ -n "$INPUT_RUN_ID" ] && [ -n "$INPUT_REPORT" ]',
      );
    }

    const pypi = lockstep["publish-pypi-only"]!;
    expect(pypi.steps.some((s) => (s.run ?? "").includes("bun install")), "publish-pypi-only should not run bun install").toBe(false);
    expect(pypi.steps.some((s) => (s.run ?? "").includes("needs.build-python.outputs.sha256"))).toBe(true);
    const checkEvidenceIdx = pypi.steps.findIndex((s) => (s.run ?? "").includes("check-evidence") && (s.run ?? "").includes("--cell pypi"));
    const uvPublishIdx = pypi.steps.findIndex((s) => (s.run ?? "").includes("uv publish"));
    expect(checkEvidenceIdx).toBeGreaterThanOrEqual(0);
    expect(uvPublishIdx).toBeGreaterThan(checkEvidenceIdx);
  });

  test("GATE-10d: candidate_run_id dispatch does not transitively skip downstream jobs and respects cancellation", () => {
    const lockstep = jobs("release-lockstep.yml");
    const needsOf = (name: string): string[] => {
      const n = lockstep[name]?.needs;
      return Array.isArray(n) ? n : n ? [n] : [];
    };

    // Build transitive ancestor set for each job to find every job affected when build-core / build-directories skip.
    const skippableUpstream = new Set(["build-core", "build-directories"]);
    const transitiveAncestors = (name: string): Set<string> => {
      const seen = new Set<string>();
      const stack = [...needsOf(name)];
      while (stack.length > 0) {
        const cur = stack.pop()!;
        if (seen.has(cur)) continue;
        seen.add(cur);
        stack.push(...needsOf(cur));
      }
      return seen;
    };

    const downstreamJobs = [
      "build-npm",
      "build-python",
      "evidence",
      "publish",
      "verify",
      "github-release",
      "dry-run-verify",
      "publish-pypi-only",
    ];
    for (const jobName of Object.keys(lockstep)) {
      const anc = transitiveAncestors(jobName);
      const touchesSkippable = [...skippableUpstream].some((u) => anc.has(u));
      if (!touchesSkippable) continue;
      expect(downstreamJobs, `unexpected downstream job ${jobName}`).toContain(jobName);
      const cond = lockstep[jobName]!.if ?? "";
      expect(cond.startsWith("${{") && cond.endsWith("}}"), `${jobName}.if must be wrapped in \${{ ... }}`).toBe(true);
      expect(cond, `${jobName}.if must override default success() with !cancelled()`).toContain("!cancelled()");
      expect(cond, `${jobName}.if must not use always()`).not.toContain("always()");
      for (const dep of needsOf(jobName)) {
        if (skippableUpstream.has(dep)) continue;
        expect(cond, `${jobName}.if must require needs.${dep}.result == 'success'`).toContain(
          `needs.${dep}.result == 'success'`,
        );
      }
    }

    // Confirm candidate-reuse dispatch allows evidence and publish to run when build-core and build-directories are skipped.
    expect(lockstep["build-core"]!.if).toBe("inputs.candidate_run_id == ''");
    expect(lockstep["build-directories"]!.if).toBe("inputs.candidate_run_id == ''");
    expect(lockstep["build-npm"]!.if).toContain("inputs.candidate_run_id != ''");
    expect(lockstep["build-python"]!.if).toContain("inputs.candidate_run_id != ''");
  });

  test("GATE-10e: release-lockstep.yml supports resume_run_id receipt restore, overwrite uploads, crate publication checks, and step summary (#805)", () => {
    const parsed = Bun.YAML.parse(readFileSync(join(REPO, ".github/workflows/release-lockstep.yml"), "utf8")) as {
      on: { workflow_dispatch: { inputs: Record<string, { type?: string; default?: unknown }> } };
      jobs: Record<string, Job & { outputs?: Record<string, string> }>;
    };
    expect(parsed.on.workflow_dispatch.inputs.resume_run_id).toBeDefined();

    const gateRuns = parsed.jobs.gate!.steps.map((s) => s.run ?? "").join("\n");
    expect(gateRuns).toContain("RESUME_RUN_ID");

    const buildCrates = parsed.jobs["build-crates"]!;
    const cratesCheckout = buildCrates.steps.find((s) => (s.uses ?? "").startsWith("actions/checkout@"));
    expect((cratesCheckout?.with as Record<string, unknown> | undefined)?.["fetch-depth"]).toBe(0);
    const cratesRuns = buildCrates.steps.map((s) => s.run ?? "").join("\n");
    expect(cratesRuns).toContain("release-check -- --phase publication");
    expect(cratesRuns).toContain("release-gate -- verify-core");

    const publish = parsed.jobs.publish!;
    const publishRuns = publish.steps.map((s) => s.run ?? "").join("\n");
    expect(publishRuns).toContain("--allow-staged");
    expect(publishRuns).toContain("GITHUB_STEP_SUMMARY");
    const uploadMeta = publish.steps.find(
      (s) => (s.uses ?? "").startsWith("actions/upload-artifact@") && s.with?.name === "lockstep-meta",
    );
    expect((uploadMeta?.with as Record<string, unknown> | undefined)?.overwrite).toBe(true);

    const verify = parsed.jobs.verify!;
    expect(verify.if).toContain("needs.publish.outputs.verdict_status == 'complete'");
    const uploadVerified = verify.steps.find(
      (s) => (s.uses ?? "").startsWith("actions/upload-artifact@") && s.with?.name === "lockstep-verified-meta",
    );
    expect((uploadVerified?.with as Record<string, unknown> | undefined)?.overwrite).toBe(true);

    const dryRunRuns = parsed.jobs["dry-run-verify"]!.steps.map((s) => s.run ?? "").join("\n");
    expect(dryRunRuns).toContain("GITHUB_STEP_SUMMARY");
  });

  test("GATE-10f: build-python builds the wheel once and passes --artifact to release-gate (#804)", () => {
    const buildPython = jobs("release-lockstep.yml")["build-python"]!;
    const buildIdx = buildPython.steps.findIndex((s) => (s.run ?? "").includes("scripts/build-py-wheel.ts"));
    const gateIdx = buildPython.steps.findIndex((s) => (s.run ?? "").includes("release-gate -- parley-vous-py"));
    expect(buildIdx).toBeGreaterThanOrEqual(0);
    expect(gateIdx).toBeGreaterThan(buildIdx);
    const gateRun = buildPython.steps[gateIdx]!.run ?? "";
    expect(gateRun).toContain("--artifact");
    expect(gateRun).toContain('--out "$RUNNER_TEMP/release-py"');
  });

  test("GATE-10g: release-lockstep.yml restores pre-publish sanity checks, wires lockstep --tag, checks root changelog on live dispatch, and removes --clobber (#806)", () => {
    const all = jobs("release-lockstep.yml");

    // gate job runs check, typecheck, sync-schemas freshness, package.json required fields, and live root changelog check.
    const gate = all.gate!;
    const gateRuns = gate.steps.map((s) => s.run ?? "").join("\n");
    expect(gateRuns, "gate missing bun run check").toContain("bun run check");
    expect(gateRuns, "gate missing bun run typecheck").toContain("bun run typecheck");
    expect(gateRuns, "gate missing sync-schemas freshness check").toContain("sync-schemas");
    expect(gateRuns, "gate missing package.json required-field check").toContain("publishConfig");
    const changelogStep = gate.steps.find((s) => (s.run ?? "").includes("changelog-heading"));
    expect(changelogStep?.if).toBe("steps.meta.outputs.dry_run != 'true'");

    // build-npm stages core, runs bun test, verifies npm publish --dry-run manifest rewrite, and passes --tag "v${VERSION}" to release-gate.
    const buildNpm = all["build-npm"]!;
    const stageCoreIdx = buildNpm.steps.findIndex((s) => (s.run ?? "").includes("scripts/pack-core.ts --npm"));
    const bunTestIdx = buildNpm.steps.findIndex((s) => /\bbun test\b/.test(s.run ?? ""));
    const dryRunIdx = buildNpm.steps.findIndex((s) => (s.run ?? "").includes("publish --dry-run"));
    const npmGateIdx = buildNpm.steps.findIndex((s) => (s.run ?? "").includes("release-gate -- parley-vous"));
    expect(stageCoreIdx, "build-npm missing pack-core.ts --npm before bun test").toBeGreaterThanOrEqual(0);
    expect(bunTestIdx, "build-npm missing bun test").toBeGreaterThan(stageCoreIdx);
    expect(dryRunIdx, "build-npm missing npm publish --dry-run manifest check").toBeGreaterThan(bunTestIdx);
    expect(npmGateIdx, "build-npm release-gate must run after pre-publish checks").toBeGreaterThan(dryRunIdx);
    expect(buildNpm.steps[npmGateIdx]!.run).toContain('--tag "v${VERSION}"');
    expect(buildNpm.steps[npmGateIdx]!.env?.VERSION).toBe("${{ needs.gate.outputs.version }}");

    // build-python stages core, runs Python unittest, and passes --tag "v${VERSION}" to release-gate.
    const buildPython = all["build-python"]!;
    const pyCoreIdx = buildPython.steps.findIndex((s) => (s.run ?? "").includes("scripts/pack-core.ts"));
    const pyUnitIdx = buildPython.steps.findIndex((s) => (s.run ?? "").includes("unittest discover -s tests"));
    const pyGateIdx = buildPython.steps.findIndex((s) => (s.run ?? "").includes("release-gate -- parley-vous-py"));
    expect(pyCoreIdx, "build-python missing core staging for Python tests").toBeGreaterThanOrEqual(0);
    expect(pyUnitIdx, "build-python missing Python unittest suite").toBeGreaterThan(pyCoreIdx);
    expect(pyGateIdx, "build-python release-gate must run after Python unittest").toBeGreaterThan(pyUnitIdx);
    expect(buildPython.steps[pyGateIdx]!.run).toContain('--tag "v${VERSION}"');
    expect(buildPython.steps[pyGateIdx]!.env?.VERSION).toBe("${{ needs.gate.outputs.version }}");

    // github-release never uses --clobber, creates a draft before uploading assets for immutable releases (#856), and compares existing assets via gh release download + cmp.
    const ghRelease = all["github-release"]!;
    const ghReleaseRuns = ghRelease.steps.map((s) => s.run ?? "").join("\n");
    const createCmd = ghReleaseRuns.match(/\bgh release create\b(?:\\\n|[^\n])*/)?.[0] ?? "";
    expect(ghReleaseRuns, "github-release must not use --clobber").not.toContain("--clobber");
    expect(createCmd, "github-release must create a draft release before uploading assets").toMatch(/(?:^|\s)--draft(?:\s|$)/);
    expect(ghReleaseRuns, "github-release must publish draft release after uploading assets").toMatch(
      /\bgh release edit\b[^\n]*--draft=false(?:\s|$)/,
    );
    expect(ghReleaseRuns, "github-release must list existing release assets").toContain("gh release view");
    expect(ghReleaseRuns, "github-release must download existing assets for comparison").toContain("gh release download");
    expect(ghReleaseRuns, "github-release must compare existing assets byte-for-byte with cmp").toContain("cmp -s");
  });
});

describe("the clean consumer (flyingrobots/parley#147)", () => {
  // The check proves a packed package against a dependency it names, as npm serves it. No package
  // here depends on another since the writer and the reader became parley-vous
  // (flyingrobots/parley-vous#216), so the consumer here is the fixtures' pair: a reader,
  // `@flyingrobots/parley-read`, that depends on `parley-vous` by range.
  const WRITER = VOUS;
  const WRITER_URL = (v: string) => `https://registry.npmjs.org/${WRITER}/-/${WRITER}-${v}.tgz`;
  const PACKAGE = join(REPO, "packages/parley-vous");
  const writerVersion = () => JSON.parse(readFileSync(join(PACKAGE, "package.json"), "utf8")).version as string;
  const tarball = join(scratch, "reader.tgz");
  const integrity = (file: string) => `sha512-${createHash("sha512").update(readFileSync(file)).digest("base64")}`;
  beforeAll(() => writeFileSync(tarball, "stands in for the packed reader: only its digest is read\n"));

  /**
   * A consumer directory as `npm install <tarball>` leaves it, built by hand so the case needs no
   * registry: this tree's parley-vous as a plain directory, a reader beside it that is this tree's
   * reader under the reader's former name, and a lockfile. `mutate` turns it into the directory a
   * refusal is for.
   */
  function consumer(mutate?: (dir: string, lock: { packages: Record<string, Record<string, unknown>> }) => void, under = scratch): string {
    const dir = join(under, `consumer-${++made}`);
    const reader = join(dir, "node_modules", READ), writer = join(dir, "node_modules", WRITER);
    for (const at of [reader, writer]) {
      mkdirSync(at, { recursive: true });
      cpSync(join(PACKAGE, "src"), join(at, "src"), { recursive: true });
      cpSync(join(PACKAGE, "core"), join(at, "core"), { recursive: true });
      cpSync(join(PACKAGE, "native"), join(at, "native"), { recursive: true });
    }
    cpSync(join(PACKAGE, "package.json"), join(writer, "package.json"));
    writeFileSync(join(reader, "package.json"), text({ name: READ, version: "0.2.0", type: "module", main: "./src/read/index.ts", exports: { ".": "./src/read/index.ts" }, dependencies: { [WRITER]: `^${writerVersion()}` } }));
    // The credential detector is a separate, non-protocol package. Copy its artifact contents
    // into the fixture's node_modules so the real writer runs outside the repository.
    const detector = join(dir, "node_modules", "@flyingrobots", "secret-shapes");
    mkdirSync(detector, { recursive: true });
    cpSync(join(REPO, "shared", "secret-shapes", "src"), join(detector, "src"), { recursive: true });
    cpSync(join(REPO, "shared", "secret-shapes", "package.json"), join(detector, "package.json"));
    // Third-party dependencies are not what the check is about; link the ones this tree installed.
    for (const dep of ["ajv", "ajv-formats"]) symlinkSync(realpathSync(join(REPO, "node_modules", dep)), join(dir, "node_modules", dep));
    writeFileSync(join(dir, "package.json"), text({ name: "clean-consumer", private: true }));
    const lock = { packages: {
      "": { name: "clean-consumer" },
      [`node_modules/${READ}`]: { version: "0.2.0", resolved: `file:${tarball}`, integrity: integrity(tarball) },
      [`node_modules/${WRITER}`]: { version: writerVersion(), resolved: WRITER_URL(writerVersion()), integrity: "sha512-" + "A".repeat(86) + "==" },
    } as Record<string, Record<string, unknown>> };
    mutate?.(dir, lock);
    writeFileSync(join(dir, "package-lock.json"), text({ name: "clean-consumer", lockfileVersion: 3, ...lock }));
    return dir;
  }
  const everyResult: ConsumerResult[] = [];
  const check = (dir: string) => { const r = checkConsumer({ tarball, dir, dependency: WRITER, workspace: REPO, install: false }); everyResult.push(r); return r; };
  const codes = (r: ConsumerResult) => r.refusals.map((x) => x.code).sort();

  test("CONS-1: a reader and a writer installed from the registry into a directory outside the workspace pass, and the writer's version and integrity are recorded", () => {
    const dir = consumer();
    const r = check(dir);
    expect(r.refusals).toEqual([]);
    expect(r.passed).toBe(true);
    expect(r.dependency).toMatchObject({ name: WRITER, version: writerVersion(), resolved: WRITER_URL(writerVersion()), integrity: "sha512-" + "A".repeat(86) + "==" });
    expect(r.reader).toMatchObject({ name: READ, version: "0.2.0", integrity: integrity(tarball) });
    // The smoke read ran there, with the reader's own import of the writer resolving inside it.
    expect(r.smoke).toMatchObject({ ran: true, bundles: 1, records: 2, validated: 2, invalid: 0 });
    expect(r.smoke?.writer_path.startsWith(join(dir, "node_modules", WRITER) + "/")).toBe(true);
  }, SLOW);

  test("CONS-2: a writer that resolved from the workspace is refused: a link in node_modules, a link in the lockfile, a file: resolution, or no entry", () => {
    // What `bun link` or a workspace install leaves: node_modules/<dep> is a link into the repository.
    const linked = consumer((dir) => {
      rmSync(join(dir, "node_modules", WRITER), { recursive: true });
      symlinkSync(PACKAGE, join(dir, "node_modules", WRITER));
    });
    const r = check(linked);
    expect(r.passed).toBe(false);
    expect(codes(r)).toEqual(["consumer.dependency_linked"]);
    expect(r.refusals[0]?.problem).toContain(PACKAGE);
    // The same directory, by the command the workflow's script exposes: exit 1.
    const run = spawnSync("bun", ["run", join(REPO, "scripts/clean-consumer.ts"), "--tarball", tarball, "--dir", linked, "--dependency", WRITER, "--workspace", REPO, "--no-install"], { encoding: "utf8" });
    expect(run.status, run.stdout + run.stderr).toBe(1);
    expect(JSON.parse(run.stdout.trim().split("\n").pop() ?? "")).toMatchObject({ event: "consumer.result", passed: false, _schema: { id: "parley-vous.tooling.clean_consumer" } });

    expect(codes(check(consumer((_d, lock) => { lock.packages[`node_modules/${WRITER}`] = { resolved: "../../packages/parley-vous", link: true }; })))).toEqual(["consumer.dependency_linked"]);
    expect(codes(check(consumer((_d, lock) => { lock.packages[`node_modules/${WRITER}`] = { version: "0.4.0", resolved: "file:../parley-vous-0.4.0.tgz", integrity: "sha512-" + "B".repeat(86) + "==" }; })))).toEqual(["consumer.dependency_not_from_registry"]);
    expect(codes(check(consumer((_d, lock) => { lock.packages[`node_modules/${WRITER}`] = { version: "0.4.0", resolved: WRITER_URL("0.4.0") }; })))).toEqual(["consumer.dependency_not_from_registry"]);
    expect(codes(check(consumer((_d, lock) => { delete lock.packages[`node_modules/${WRITER}`]; })))).toEqual(["consumer.dependency_missing"]);
    // A lockfile that names one version over a directory holding another.
    expect(codes(check(consumer((_d, lock) => { lock.packages[`node_modules/${WRITER}`]!.version = "0.0.1"; })))).toEqual(["consumer.dependency_differs"]);
  }, SLOW);

  test("CONS-3: a directory inside the workspace, a reader that is not the packed tarball, and a failed read are each refused", () => {
    const inside = join(REPO, "node_modules", ".clean-consumer-test");
    mkdirSync(inside, { recursive: true });
    try {
      expect(codes(check(consumer(undefined, inside)))).toContain("consumer.inside_workspace");
    } finally { rmSync(inside, { recursive: true, force: true }); }
    expect(codes(check(consumer((_d, lock) => { lock.packages[`node_modules/${READ}`]!.integrity = "sha512-" + "C".repeat(86) + "=="; })))).toEqual(["consumer.reader_differs"]);
    const broken = check(consumer((dir) => writeFileSync(join(dir, "node_modules", READ, "src/read/index.ts"), "export const loadReceipts = () => ({ counts: { bundles: 0, records: 0, validated: 0, invalid: 0 } });\nexport const SCHEMAS = [];\n")));
    expect(codes(broken)).toEqual(["consumer.smoke_failed"]);
    expect(broken.passed).toBe(false);
    expect(checkConsumer({ tarball, dir: join(scratch, "no-such-consumer"), dependency: WRITER, workspace: REPO, install: false }).passed).toBe(false);
  }, SLOW);

  test("CONS-4: every consumer result validates against its schema, and the command's usage error is a schema'd line", () => {
    const validate = new Ajv2020({ strict: false, allErrors: true }).compile(schemaOf("clean-consumer.schema.json"));
    expect(everyResult.length).toBeGreaterThan(8);
    for (const r of everyResult) expect(validate({ ...r, _schema: { id: "parley-vous.tooling.clean_consumer", version: "1.0.0" } }), JSON.stringify(validate.errors) + " for " + JSON.stringify(r)).toBe(true);
    const usage = spawnSync("bun", ["run", join(REPO, "scripts/clean-consumer.ts"), "--frobnicate"], { encoding: "utf8" });
    expect(usage.status).toBe(2);
    const line = JSON.parse(usage.stderr.trim());
    expect(line).toMatchObject({ event: "error", code: "clean_consumer.usage" });
    expect(validate(line), JSON.stringify(validate.errors)).toBe(true);
  });
});

describe("GATE-12 packed artifact file inventory (flyingrobots/parley-vous#683)", () => {
  test("passes a clean tarball with inventory metrics, and rejects an unexpected file or missing required file", () => {
    const dir = fixture("released");
    const pkgDir = join(dir, "packages/parley-vous");
    const manifestJson = JSON.stringify({
      artifact: VOUS,
      kind: "npm",
      exact: {
        "package.json": "manifest",
        "src/run.ts": "entrypoint",
        "src/schemas.ts": "runtime-module",
        "core/parley-vous.wasm": "wasm-core",
      },
      patterns: [],
      required: ["package.json", "src/run.ts", "core/parley-vous.wasm"],
    }, null, 2) + "\n";
    put(dir, "packages/parley-vous/artifact-inventory.json", manifestJson);
    commit(dir, "add artifact inventory manifest");
    acceptOnMain(dir);

    const makeTarball = (name: string, files: Record<string, string>) => {
      const stage = join(scratch, `inv-${name}-${++made}`);
      mkdirSync(join(stage, "package"), { recursive: true });
      for (const [rel, content] of Object.entries(files)) {
        mkdirSync(join(stage, "package", rel, ".."), { recursive: true });
        writeFileSync(join(stage, "package", rel), content);
      }
      const out = join(stage, `${VOUS}-0.4.0.tgz`);
      const r = spawnSync("tar", ["-czf", out, "-C", stage, "package"], { encoding: "utf8" });
      if (r.status !== 0) throw new Error(`tar failed: ${r.stderr}`);
      return out;
    };
    const pkgJson = readFileSync(join(pkgDir, "package.json"), "utf8");
    const runTs = readFileSync(join(pkgDir, "src/run.ts"), "utf8");
    const schemasTs = readFileSync(join(pkgDir, "src/schemas.ts"), "utf8");

    // 1. Negative control: missing required file (core/parley-vous.wasm).
    const missingWasm = makeTarball("missing-wasm", {
      "package.json": pkgJson,
      "src/run.ts": runTs,
      "src/schemas.ts": schemasTs,
    });
    const gMissing = gate({ package: "parley-vous", repo: dir, artifact: missingWasm });
    expect(gMissing.passed).toBe(false);
    expect(refused(gMissing)).toContain("gate.inventory_missing");
    expect(gMissing.report.artifact?.inventory?.missing).toEqual(["core/parley-vous.wasm"]);
    expect(gMissing.report.artifact?.compressed_bytes).toBeGreaterThan(0);
    expect(gMissing.report.artifact?.unpacked_bytes).toBeGreaterThan(0);

    // 2. Negative control: injected unused file (src/unused.ts) causes gate rejection and non-zero CLI exit.
    const withUnused = makeTarball("unused", {
      "package.json": pkgJson,
      "src/run.ts": runTs,
      "src/schemas.ts": schemasTs,
      "core/parley-vous.wasm": "wasm",
      "src/unused.ts": "export const unused = 1;\n",
    });
    const gUnused = gate({ package: "parley-vous", repo: dir, artifact: withUnused });
    expect(gUnused.passed).toBe(false);
    expect(refused(gUnused)).toContain("gate.inventory_unexpected");
    expect(gUnused.report.artifact?.inventory?.unexpected).toEqual(["src/unused.ts"]);

    const cliRes = cli(["--", "parley-vous", "--repo", dir, "--artifact", withUnused]);
    expect(cliRes.status).toBe(1);
    expect(cliRes.stdout).toContain("gate.inventory_unexpected");

    // 3. Clean inventory passes verification and records hashes, reasons, and sizes.
    const clean = makeTarball("clean", {
      "package.json": pkgJson,
      "src/run.ts": runTs,
      "src/schemas.ts": schemasTs,
      "core/parley-vous.wasm": "wasm",
    });
    const gClean = gate({ package: "parley-vous", repo: dir, artifact: clean });
    expect(refused(gClean)).not.toContain("gate.inventory_unexpected");
    expect(refused(gClean)).not.toContain("gate.inventory_missing");
    expect(gClean.report.artifact?.inventory?.passed).toBe(true);
    expect(gClean.report.artifact?.inventory?.entries.find((e) => e.path === "core/parley-vous.wasm")?.reason).toBe("wasm-core");
    expect(gClean.report.artifact?.dependency_footprint).toEqual({ count: 0, dependencies: [] });
  }, 2 * SLOW);
});

describe("the gate's output (flyingrobots/parley#147)", () => {
  // These read what the cases above produced, so they are meaningful only in a whole-file run.
  test("GATE-8: every line the gate emitted validates against the gate's schema or the checker's, and every report against the report's", () => {
    const ajv = new Ajv2020({ strict: false, allErrors: true });
    const own = ajv.compile(schemaOf("release-gate.schema.json")), checker = ajv.compile(schemaOf("release-check.schema.json")), report = ajv.compile(schemaOf("release-report.schema.json"));
    expect(everyLine.length).toBeGreaterThan(100);
    const seen = new Set<string>();
    for (const l of everyLine) {
      const line = stampGate(l);
      const validate = line._schema.id === "parley-vous.tooling.release_check" ? checker : own;
      expect(validate(line), JSON.stringify(validate.errors) + " for " + JSON.stringify(line)).toBe(true);
      seen.add(l.event === "gate.refusal" ? `refusal:${l.code}` : l.event);
    }
    for (const event of ["gate.artifact", "gate.frozen_since", "gate.result", "release.baseline", "release.package", "release.summary", "release.refusal"]) expect(seen.has(event), event).toBe(true);
    // Every refusal code the gate's schema admits was produced by a case above, and no other.
    const declared: string[] = schemaOf("release-gate.schema.json").$defs.code.enum;
    // The consumer's codes are relayed from scripts/clean-consumer.ts, whose own cases produce them.
    const mine = (c: string) => !c.startsWith("consumer.");
    expect([...seen].filter((x) => x.startsWith("refusal:")).map((x) => x.slice(8)).filter(mine).sort()).toEqual(declared.filter(mine).sort());
    expect(declared.filter((c) => !mine(c)).sort()).toEqual([...schemaOf("clean-consumer.schema.json").oneOf[0].properties.refusals.items.properties.code.enum].sort());
    expect(everyReport.length).toBeGreaterThan(20);
    for (const r of everyReport) expect(report(JSON.parse(JSON.stringify(r))), JSON.stringify(report.errors) + " for " + JSON.stringify(r).slice(0, 400)).toBe(true);
    expect(existsSync(join(REPO, "scripts/release-report.schema.json"))).toBe(true);
  });
});

// The Python release workflow runs the file's own tests before the gate, and Python writes
// bytecode beside what it imports. Found by the first dry run on a runner (2026-11-24): the gate
// refused with gate.dirty_tree for two __pycache__ directories. The repository ignores them, so
// running the tests leaves the tree clean wherever git's own configuration does not.
describe("GATE-11 the tree stays clean after the Python tests", () => {
  const pythonBytecodePaths = [
    "packages/parley-vous-py/__pycache__/parley_emit.cpython-312.pyc",
    "packages/parley-vous-py/tests/__pycache__/x.pyc",
  ] as const;

  function ignoredByTrackedRule(repo: string, path: string): { ok: boolean; source?: string; pattern?: string; reason?: string } {
    // -c core.excludesFile= : ignore machine-global rules; -v -z --stdin reports the exact winning rule.
    const r = Bun.spawnSync(
      ["git", "-C", repo, "-c", "core.excludesFile=", "check-ignore", "-v", "-z", "--no-index", "--stdin"],
      { stdin: Buffer.from(`${path}\0`) },
    );
    if (r.exitCode !== 0) {
      const stderr = r.stderr.toString("utf8").trim();
      return { ok: false, reason: r.exitCode === 1 ? "not ignored" : `git check-ignore failed (${r.exitCode})${stderr ? `: ${stderr}` : ""}` };
    }
    const fields = r.stdout.toString("utf8").split("\0");
    const source = fields[0] ?? "";
    const pattern = fields[2] ?? "";
    if (!source || pattern.startsWith("!")) {
      return { ok: false, source, pattern, reason: pattern.startsWith("!") ? "negated rule" : "missing ignore source" };
    }
    const tracked = Bun.spawnSync(["git", "-C", repo, "ls-files", "--error-unmatch", "--", source]);
    if (tracked.exitCode !== 0) {
      return { ok: false, source, pattern, reason: "ignore source is not tracked in repository" };
    }
    return { ok: true, source, pattern };
  }

  test("git ignores Python bytecode under the Python writer's package, by the repository's own rules", () => {
    for (const path of pythonBytecodePaths) {
      const check = ignoredByTrackedRule(REPO, path);
      expect(check.ok, `${path} is not ignored by a tracked rule (${check.reason}${check.source ? `: ${check.source}` : ""})`).toBe(true);
    }
  });

  test("rejects a repository-local info/exclude rule when the tracked rule is absent, and accepts a tracked rule", () => {
    const dir = join(scratch, `repo-${++made}`);
    mkdirSync(dir, { recursive: true });
    git(dir, "init", "-q");
    writeFileSync(join(dir, ".git", "info", "exclude"), "__pycache__/\n");

    const path = pythonBytecodePaths[0];
    // Raw check-ignore with only core.excludesFile= cleared would be fooled by .git/info/exclude.
    const raw = Bun.spawnSync(["git", "-C", dir, "-c", "core.excludesFile=", "check-ignore", "-q", "--no-index", "--", path]);
    expect(raw.exitCode).toBe(0);
    // The tracked-rule check rejects the local exclude alone.
    const localOnly = ignoredByTrackedRule(dir, path);
    expect(localOnly.ok).toBe(false);
    expect(localOnly.reason).toBe("ignore source is not tracked in repository");

    // Once the rule lives in a tracked .gitignore, the check passes.
    writeFileSync(join(dir, ".gitignore"), "__pycache__/\n");
    git(dir, "add", ".gitignore");
    const withTracked = ignoredByTrackedRule(dir, path);
    expect(withTracked.ok).toBe(true);
    expect(withTracked.source).toBe(".gitignore");
  });
});

describe("LOCKSTEP crates scan (flyingrobots/parley-vous#224)", () => {
  test("cratesOf reads workspace-inherited metadata, publish flags, and internal path pins", () => {
    const crates = cratesOf(REPO);
    const core = crates.find((c) => c.name === "parley-vous-core");
    const host = crates.find((c) => c.name === "parley-vous");
    expect(core).toBeDefined();
    expect(host).toBeDefined();
    expect(core!.license).toBe("Apache-2.0");
    expect(core!.repository).toContain("flyingrobots/parley-vous");
    expect(core!.description).toBeTruthy();
    expect(host!.dependencies.find((d) => d.name === "parley-vous-core")?.version).toBe(`=${core!.version}`);
  });

  test("checkLockstep passes when packages and crates align and catches mismatches, missing metadata, bad pins, and publish = false", () => {
    const root = mkdtempSync(join(tmpdir(), "parley-lockstep-"));
    try {
      const write = (rel: string, content: string) => {
        const full = join(root, rel);
        mkdirSync(join(full, ".."), { recursive: true });
        writeFileSync(full, content);
      };
      write("Cargo.toml", '[workspace.package]\nlicense = "Apache-2.0"\nrepository = "https://example.test/repo"\n');
      write("packages/parley-vous/package.json", JSON.stringify({ name: "parley-vous", version: "0.1.0" }));
      write("packages/parley-vous/src/schemas.ts", "");
      write("packages/parley-vous-py/package.json", JSON.stringify({ name: "parley-vous-py", version: "0.1.0" }));
      write("packages/parley-vous-py/pyproject.toml", '[project]\nname = "parley-vous-py"\nversion = "0.1.0"\n');
      write("crates/parley-vous-core/Cargo.toml", '[package]\nname = "parley-vous-core"\nversion = "0.1.0"\ndescription = "core"\npublish = true\nlicense.workspace = true\nrepository.workspace = true\n');
      write("crates/parley-vous/Cargo.toml", '[package]\nname = "parley-vous"\nversion = "0.1.0"\ndescription = "host"\npublish = false\nlicense.workspace = true\nrepository.workspace = true\n[dependencies]\nparley-vous-core = { path = "../parley-vous-core", version = "=0.1.0" }\n');
      write("crates/wesley-parley-vous/Cargo.toml", '[package]\nname = "wesley-parley-vous"\nversion = "0.1.0"\ndescription = "target"\npublish = true\nlicense.workspace = true\nrepository.workspace = true\n');

      const aligned = checkLockstep(root, { expectedVersion: "0.1.0" });
      expect(aligned.passed).toBe(true);
      expect(aligned.version).toBe("0.1.0");
      expect(aligned.problems).toEqual([]);

      const requirePub = checkLockstep(root, { expectedVersion: "0.1.0", requirePublishable: true });
      expect(requirePub.passed).toBe(false);
      expect(requirePub.problems.map((p) => p.code)).toEqual(["lockstep.not_publishable"]);

      // Introduce version mismatch and stale internal pin.
      write("crates/parley-vous/Cargo.toml", '[package]\nname = "parley-vous"\nversion = "0.2.0"\npublish = true\nlicense.workspace = true\nrepository.workspace = true\n[dependencies]\nparley-vous-core = { path = "../parley-vous-core", version = "=0.0.0" }\n');
      const broken = checkLockstep(root, { expectedVersion: "0.1.0", requirePublishable: true });
      expect(broken.passed).toBe(false);
      const codes = new Set(broken.problems.map((p) => p.code));
      expect(codes.has("lockstep.missing_metadata")).toBe(true);
      expect(codes.has("lockstep.crate_pin_mismatch")).toBe(true);
      expect(codes.has("lockstep.version_mismatch")).toBe(true);

      // CLI check-lockstep against the real repo currently reports version drift (exit 1).
      const cliRes = spawnSync("bun", ["run", join(REPO, "scripts/release-gate.ts"), "check-lockstep", "--repo", root], { encoding: "utf8" });
      expect(cliRes.status).toBe(1);
      expect(JSON.parse(cliRes.stdout.trim()).event).toBe("lockstep.result");
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  test("previousReleaseTag discovers lockstep vX.Y.Z tags alongside legacy <dir>-v* tags", () => {
    const dir = fixture("drafts");
    // Template already has parley-vous-v0.3.0; add a newer lockstep tag below 0.4.0.
    expect(previousReleaseTag(dir, "parley-vous", "0.4.0")).toBe("parley-vous-v0.3.0");
    git(dir, "tag", "v0.3.5");
    expect(previousReleaseTag(dir, "parley-vous", "0.4.0")).toBe("v0.3.5");
    // At the same version, lockstep vX.Y.Z takes precedence over <dir>-vX.Y.Z.
    git(dir, "tag", "parley-vous-v0.3.5");
    expect(previousReleaseTag(dir, "parley-vous", "0.4.0")).toBe("v0.3.5");
    // Pre-release and >= current version tags are ignored.
    git(dir, "tag", "v0.3.9-rc.1");
    git(dir, "tag", "v0.4.0");
    expect(previousReleaseTag(dir, "parley-vous", "0.4.0")).toBe("v0.3.5");
  });
});

describe("packed artifact file inventories (flyingrobots/parley-vous#683)", () => {
  const npmManifest = join(REPO, "scripts/inventories/parley-vous.npm.json");
  const whlManifest = join(REPO, "scripts/inventories/parley-vous-py.whl.json");
  const crateManifest = join(REPO, "scripts/inventories/parley-vous.crate.json");

  function packNpmFixture(files: Record<string, string>): string {
    const stage = join(scratch, `inv-npm-${++made}`);
    const pkg = join(stage, "package");
    mkdirSync(pkg, { recursive: true });
    for (const [rel, content] of Object.entries(files)) {
      const full = join(pkg, rel);
      mkdirSync(join(full, ".."), { recursive: true });
      writeFileSync(full, content);
    }
    const tarball = join(stage, "parley-vous-0.4.0.tgz");
    expect(spawnSync("tar", ["-czf", tarball, "-C", stage, "package"]).status).toBe(0);
    return tarball;
  }

  const baseNpmFiles: Record<string, string> = {
    "package.json": JSON.stringify({ name: "parley-vous", version: "0.4.0" }),
    "README.md": "# parley-vous\n",
    "LICENSE": "Apache-2.0\n",
    "core/parley-vous.wasm": "wasm-bytes",
    "core/identity.json": JSON.stringify({ core: "0.4.0" }),
    "src/index.ts": "export {};\n",
    "src/schemas.ts": "export const SCHEMAS = [];\n",
  };

  test("clean npm tarball passes inventory verification and records sizes, hashes, and §2 reasons", () => {
    const tarball = packNpmFixture(baseNpmFiles);
    const res = checkArtifactInventory(tarball, npmManifest);
    expect(res.passed).toBe(true);
    expect(res.artifact).toBe("parley-vous");
    expect(res.unexpected).toEqual([]);
    expect(res.missing).toEqual([]);
    expect(res.compressedBytes).toBeGreaterThan(0);
    expect(res.unpackedBytes).toBe(Object.values(baseNpmFiles).reduce((sum, s) => sum + Buffer.byteLength(s), 0));
    expect(res.archiveSha256).toBe(sha("sha256", tarball));
    expect(res.files.find((f) => f.path === "core/parley-vous.wasm")).toMatchObject({
      reason: "runtime_asset",
      bytes: Buffer.byteLength("wasm-bytes"),
    });
    const cliRes = cli(["check-inventory", tarball, "--manifest", npmManifest]);
    expect(cliRes.status, cliRes.stderr).toBe(0);
    expect(JSON.parse(cliRes.stdout.trim())).toMatchObject({ event: "inventory.result", passed: true });
  });

  test("injecting an unused file fails the inventory gate with non-zero exit", () => {
    const tarball = packNpmFixture({ ...baseNpmFiles, "src/unused-debug.js": "console.log('leak');\n" });
    const res = checkArtifactInventory(tarball, npmManifest);
    expect(res.passed).toBe(false);
    expect(res.unexpected).toEqual(["src/unused-debug.js"]);
    expect(res.problems.map((p) => p.code)).toContain("inventory.unexpected_file");
    const cliRes = cli(["check-inventory", tarball, "--manifest", npmManifest]);
    expect(cliRes.status).toBe(1);
    expect(JSON.parse(cliRes.stdout.trim()).unexpected).toEqual(["src/unused-debug.js"]);
  });

  test("omitting required core/parley-vous.wasm fails the inventory gate with non-zero exit", () => {
    const { "core/parley-vous.wasm": _dropped, ...withoutWasm } = baseNpmFiles;
    const tarball = packNpmFixture(withoutWasm);
    const res = checkArtifactInventory(tarball, npmManifest);
    expect(res.passed).toBe(false);
    expect(res.missing).toContain("core/parley-vous.wasm");
    expect(res.problems.map((p) => p.code)).toContain("inventory.missing_required");
    const cliRes = cli(["check-inventory", tarball, "--manifest", npmManifest]);
    expect(cliRes.status).toBe(1);
    expect(JSON.parse(cliRes.stdout.trim()).missing).toContain("core/parley-vous.wasm");
  });

  test("clean synthetic wheel and crate archives pass their inventory manifests", () => {
    // Wheel
    const whlStage = join(scratch, `inv-whl-${++made}`);
    const whlFiles: Record<string, string> = {
      "parley_vous/__init__.py": "",
      "parley_vous/py.typed": "",
      "parley_vous/core/parley-vous.wasm": "wasm",
      "parley_vous/core/identity.json": "{}",
      "parley_vous_messages.py": "",
      "parley_vous_bridge.py": "",
      "parley_vous-0.4.0.dist-info/METADATA": "Name: parley-vous\nVersion: 0.4.0\n",
      "parley_vous-0.4.0.dist-info/WHEEL": "Wheel-Version: 1.0\n",
      "parley_vous-0.4.0.dist-info/RECORD": "",
    };
    for (const [rel, content] of Object.entries(whlFiles)) {
      const full = join(whlStage, rel);
      mkdirSync(join(full, ".."), { recursive: true });
      writeFileSync(full, content);
    }
    const whl = join(scratch, `parley_vous-0.4.0-${made}.whl`);
    expect(spawnSync("python3", ["-I", "-c", "import os, sys, zipfile\nroot, out = sys.argv[1], sys.argv[2]\nwith zipfile.ZipFile(out, 'w') as z:\n  for d, _, fs in os.walk(root):\n    for f in sorted(fs):\n      p = os.path.join(d, f)\n      z.write(p, os.path.relpath(p, root))\n", whlStage, whl]).status).toBe(0);
    expect(checkArtifactInventory(whl, whlManifest).passed).toBe(true);

    // Crate
    const crateStage = join(scratch, `inv-crate-${++made}`);
    const crateRoot = join(crateStage, "parley-vous-0.4.0");
    const crateFiles: Record<string, string> = {
      "Cargo.toml": '[package]\nname = "parley-vous"\nversion = "0.4.0"\n',
      "core-identity.json": "{}",
      "LICENSE": "Apache-2.0\n",
      "src/lib.rs": "",
    };
    for (const [rel, content] of Object.entries(crateFiles)) {
      const full = join(crateRoot, rel);
      mkdirSync(join(full, ".."), { recursive: true });
      writeFileSync(full, content);
    }
    const crate = join(crateStage, "parley-vous-0.4.0.crate");
    expect(spawnSync("tar", ["-czf", crate, "-C", crateStage, "parley-vous-0.4.0"]).status).toBe(0);
    expect(checkArtifactInventory(crate, crateManifest).passed).toBe(true);
  });
});

describe("release evidence report gate (flyingrobots/parley-vous#595)", () => {
  const commitSha = "a".repeat(40);
  const otherCommitSha = "b".repeat(40);
  const npmDigest = "1".repeat(64);
  const pyDigest = "2".repeat(64);
  const otherDigest = "9".repeat(64);
  const expectedArtifacts = { "parley-vous": npmDigest, "parley-vous-py": pyDigest };
  const applicableCells = ["ts-bun", "ts-node", "python-3.12", "rust-core"];

  function writeReport(data: unknown): string {
    const file = join(scratch, `evidence-${++made}.json`);
    writeFileSync(file, JSON.stringify(data, null, 2));
    return file;
  }

  function validReport(overrides: Record<string, unknown> = {}) {
    return {
      commit: commitSha,
      artifacts: { ...expectedArtifacts },
      cells: applicableCells.map((id) => ({ id, result: "pass" })),
      commands: [
        { command: "bun run generate:check", exitStatus: 0 },
        { command: "bun run release-gate -- check-lockstep --require-publishable", exitStatus: 0 },
      ],
      findings: [
        {
          id: "F-1",
          state: "verified_closed",
          verified: true,
          verifiedBy: "reviewer-1",
          verifiedCommit: commitSha,
          evidence: "docs/evidence/F-1.md",
        },
        {
          id: "F-2",
          state: "scope_reduction_verified",
          approved: true,
          approvedBy: "maintainer-1",
          verified: true,
          verifiedBy: "reviewer-2",
          evidence: "docs/evidence/F-2.md",
        },
      ],
      ...overrides,
    };
  }

  test("passes a report bound to the exact commit, digests, passing cells, commands, and verified findings", () => {
    const reportPath = writeReport(validReport());
    const res = checkReleaseEvidenceReport({ reportPath, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(res.passed).toBe(true);
    expect(res.checkedCommands).toBe(2);
    expect(res.problems).toEqual([]);
    const cliRes = cli([
      "check-evidence",
      "--report", reportPath,
      "--commit", commitSha,
      "--artifact", `parley-vous=${npmDigest}`,
      "--artifact", `parley-vous-py=${pyDigest}`,
      ...applicableCells.flatMap((c) => ["--cell", c]),
    ]);
    expect(cliRes.status, cliRes.stderr).toBe(0);
    expect(JSON.parse(cliRes.stdout.trim())).toMatchObject({ event: "evidence.result", passed: true });
  });

  test("refuses when the release evidence report is missing", () => {
    const missingPath = join(scratch, `does-not-exist-${++made}.json`);
    const res = checkReleaseEvidenceReport({ reportPath: missingPath, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(res.passed).toBe(false);
    expect(res.problems.map((p) => p.code)).toEqual(["evidence.missing"]);
    const cliRes = cli(["check-evidence", "--report", missingPath, "--commit", commitSha]);
    expect(cliRes.status).toBe(1);
  });

  test("refuses when the report is bound to another commit", () => {
    const reportPath = writeReport(validReport({ commit: otherCommitSha }));
    const res = checkReleaseEvidenceReport({ reportPath, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(res.passed).toBe(false);
    expect(res.problems.map((p) => p.code)).toEqual(["evidence.commit_mismatch"]);
  });

  test("refuses when an artifact digest mismatches or is missing", () => {
    const reportPath = writeReport(validReport({ artifacts: { "parley-vous": otherDigest } }));
    const res = checkReleaseEvidenceReport({ reportPath, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(res.passed).toBe(false);
    expect(res.problems.filter((p) => p.code === "evidence.artifact_digest_mismatch").map((p) => p.subject).sort()).toEqual(["parley-vous", "parley-vous-py"]);
  });

  test("refuses when an applicable cell is missing or did not pass", () => {
    const reportPath = writeReport(validReport({
      cells: [
        { id: "ts-bun", result: "pass" },
        { id: "ts-node", result: "fail" },
        { id: "python-3.12", result: "pass" },
      ],
    }));
    const res = checkReleaseEvidenceReport({ reportPath, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(res.passed).toBe(false);
    expect(res.problems.filter((p) => p.code === "evidence.missing_cell").map((p) => p.subject).sort()).toEqual(["rust-core", "ts-node"]);
  });

  test("refuses duplicate cell IDs even when a later duplicate claims pass (R-8 / P-12)", () => {
    const failThenPass = writeReport(validReport({
      cells: [
        { id: "ts-bun", result: "pass" },
        { id: "ts-node", result: "fail" },
        { id: "ts-node", result: "pass" },
        { id: "python-3.12", result: "pass" },
        { id: "rust-core", result: "pass" },
      ],
    }));
    const res1 = checkReleaseEvidenceReport({ reportPath: failThenPass, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(res1.passed).toBe(false);
    expect(res1.problems.some((p) => p.code === "evidence.invalid" && p.subject === "ts-node")).toBe(true);
    expect(res1.problems.some((p) => p.code === "evidence.missing_cell" && p.subject === "ts-node")).toBe(true);

    const passThenPass = writeReport(validReport({
      cells: [
        ...applicableCells.map((id) => ({ id, result: "pass" })),
        { id: "ts-bun", result: "pass" },
      ],
    }));
    const res2 = checkReleaseEvidenceReport({ reportPath: passThenPass, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(res2.passed).toBe(false);
    expect(res2.problems.map((p) => p.code)).toEqual(["evidence.invalid"]);
  });

  test("refuses when recorded gate commands are missing, empty, invalid, or non-zero", () => {
    const missingCmds = writeReport({ ...validReport(), commands: undefined });
    expect(checkReleaseEvidenceReport({ reportPath: missingCmds, expectedCommit: commitSha, expectedArtifacts, applicableCells }).problems.map((p) => p.code))
      .toEqual(["evidence.missing_commands"]);

    const emptyCmds = writeReport(validReport({ commands: [] }));
    expect(checkReleaseEvidenceReport({ reportPath: emptyCmds, expectedCommit: commitSha, expectedArtifacts, applicableCells }).problems.map((p) => p.code))
      .toEqual(["evidence.missing_commands"]);

    const nonZeroCmd = writeReport(validReport({
      commands: [{ command: "bun run generate:check", exitStatus: 1 }],
    }));
    const nonZeroRes = checkReleaseEvidenceReport({ reportPath: nonZeroCmd, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(nonZeroRes.passed).toBe(false);
    expect(nonZeroRes.problems.map((p) => p.code)).toEqual(["evidence.missing_commands"]);

    const invalidCmd = writeReport(validReport({
      commands: [{ command: " ", exitStatus: 0 }],
    }));
    const invalidRes = checkReleaseEvidenceReport({ reportPath: invalidCmd, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(invalidRes.passed).toBe(false);
    expect(invalidRes.problems.map((p) => p.code)).toEqual(["evidence.invalid"]);
  });

  test("refuses unverified, unapproved, or provenance-less findings across all blocking P3 states", () => {
    for (const bad of [
      { id: "F-open", state: "open" },
      { id: "F-prop", state: "disposition_proposed" },
      { id: "F-appr", state: "scope_reduction_approved", approved: true },
      { id: "F-unver-close", state: "verified_closed", verified: false, verifiedBy: "r", verifiedCommit: commitSha, evidence: "e" },
      { id: "F-close-no-by", state: "verified_closed", verified: true, verifiedCommit: commitSha, evidence: "e" },
      { id: "F-close-no-ev", state: "verified_closed", verified: true, verifiedBy: "r", verifiedCommit: commitSha },
      { id: "F-close-no-ref", state: "verified_closed", verified: true, verifiedBy: "r", evidence: "e" },
      { id: "F-unappr-scope", state: "scope_reduction_verified", approved: false, approvedBy: "m", verified: true, verifiedBy: "r", evidence: "e" },
      { id: "F-scope-no-appr-by", state: "scope_reduction_verified", approved: true, verified: true, verifiedBy: "r", evidence: "e" },
      { id: "F-scope-no-ver-by", state: "scope_reduction_verified", approved: true, approvedBy: "m", verified: true, evidence: "e" },
      { id: "F-scope-no-ev", state: "scope_reduction_verified", approved: true, approvedBy: "m", verified: true, verifiedBy: "r" },
    ]) {
      const reportPath = writeReport(validReport({ findings: [bad] }));
      const res = checkReleaseEvidenceReport({ reportPath, expectedCommit: commitSha, expectedArtifacts, applicableCells });
      expect(res.passed, bad.id).toBe(false);
      expect(res.problems.map((p) => p.code), bad.id).toEqual(["evidence.unverified_finding"]);
    }
  });

  test("accepts verified_closed with verifiedAt instead of verifiedCommit", () => {
    const reportPath = writeReport(validReport({
      findings: [
        { id: "F-at", state: "verified_closed", verified: true, verifiedBy: "reviewer-1", verifiedAt: "2026-12-27T05:00:00Z", evidence: "docs/evidence/F-at.md" },
      ],
    }));
    const res = checkReleaseEvidenceReport({ reportPath, expectedCommit: commitSha, expectedArtifacts, applicableCells });
    expect(res.passed).toBe(true);
    expect(res.problems).toEqual([]);
  });
});

describe("parley-vous-py wheel core verification on clean checkouts (flyingrobots/parley-vous#804)", () => {
  const CORE_VERSION = "0.3.0";
  const BRIDGE_DIGEST = "b".repeat(64);
  const RELEASED_PAIRS: [string, string][] = [
    ["parley-vous.error", "2.0.0"],
    ["parley-vous.query", "1.1.0"],
    ["parley-vous.lens", "1.1.0"],
  ];

  const leb128 = (n: number): number[] => {
    const out: number[] = [];
    let v = n;
    do {
      let b = v & 0x7f;
      v >>>= 7;
      if (v !== 0) b |= 0x80;
      out.push(b);
    } while (v !== 0);
    return out;
  };
  const wasmStr = (s: string): number[] => {
    const bytes = [...new TextEncoder().encode(s)];
    return [...leb128(bytes.length), ...bytes];
  };
  const wasmSection = (id: number, body: number[]): number[] => [id, ...leb128(body.length), ...body];

  /** Minimal valid WebAssembly module implementing the canonical ABI `parley-vous:core/bridge#identity` export. */
  function buildIdentityWasm(
    identity: { core: string; schemaSetDigest: string; bridgeSetDigest: string },
    salt = "",
  ): Uint8Array {
    const payload = new TextEncoder().encode(JSON.stringify(identity));
    const data = new Uint8Array(16 + payload.length);
    const view = new DataView(data.buffer);
    view.setUint32(0, 16, true);
    view.setUint32(4, payload.length, true);
    data.set(payload, 16);

    const bytes: number[] = [
      0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
      // Type section: type 0 = () -> i32; type 1 = (i32) -> ()
      ...wasmSection(1, [0x02, 0x60, 0x00, 0x01, 0x7f, 0x60, 0x01, 0x7f, 0x00]),
      // Function section: func 0 -> type 0, func 1 -> type 1
      ...wasmSection(3, [0x02, 0x00, 0x01]),
      // Memory section: 1 memory, min 1 page
      ...wasmSection(5, [0x01, 0x00, 0x01]),
      // Export section: memory + identity + cabi_post_identity
      ...wasmSection(7, [
        0x03,
        ...wasmStr("memory"), 0x02, 0x00,
        ...wasmStr("parley-vous:core/bridge#identity"), 0x00, 0x00,
        ...wasmStr("cabi_post_parley-vous:core/bridge#identity"), 0x00, 0x01,
      ]),
      // Code section: func 0 returns 0; func 1 is a no-op
      ...wasmSection(10, [0x02, 0x04, 0x00, 0x41, 0x00, 0x0b, 0x02, 0x00, 0x0b]),
      // Data section: active segment at memory 0 offset 0
      ...wasmSection(11, [0x01, 0x00, 0x41, 0x00, 0x0b, ...leb128(data.length), ...data]),
    ];
    if (salt.length > 0) {
      bytes.push(...wasmSection(0, [...wasmStr("salt"), ...new TextEncoder().encode(salt)]));
    }
    return new Uint8Array(bytes);
  }

  const bytesSha256 = (data: Uint8Array | string) => createHash("sha256").update(data).digest("hex");

  const schemaSetDigestOf = (dir: string) => bytesSha256(
    readdirSync(join(dir, "schemas"))
      .filter((f) => f.endsWith(".schema.json"))
      .sort()
      .map((f) => `schemas/${f} ${bytesSha256(readFileSync(join(dir, "schemas", f)))}\n`)
      .join(""),
  );

  const pyMessagesFor = (pairs: [string, string][]) => pairs.map(([id, version], i) =>
    `_Message${i}SchemaRefRequired = TypedDict('_Message${i}SchemaRefRequired', {'id': Literal['${id}'], 'version': Literal['${version}']})\n`,
  ).join("");

  /** Build a valid PEP 561 wheel with accurate RECORD digests and optional custom Wasm/identity bytes. */
  function packWheelFixture(
    destPath: string,
    opts: {
      messagesPy: string;
      bridgePy: string;
      wasmBytes: Uint8Array;
      identityJson: string;
    },
  ): string {
    const stage = join(scratch, `py-wheel-stage-${++made}`);
    const writeFile = (rel: string, content: string | Uint8Array) => {
      const full = join(stage, rel);
      mkdirSync(join(full, ".."), { recursive: true });
      writeFileSync(full, content);
    };
    writeFile("parley_vous/__init__.py", "");
    writeFile("parley_vous/py.typed", "");
    writeFile("parley_vous/core/parley-vous.wasm", opts.wasmBytes);
    writeFile("parley_vous/core/identity.json", opts.identityJson);
    writeFile("parley_vous_messages.py", opts.messagesPy);
    writeFile("parley_vous_messages.pyi", opts.messagesPy);
    writeFile("parley_vous_bridge.py", opts.bridgePy);
    writeFile("parley_vous_bridge.pyi", opts.bridgePy);
    writeFile(`parley_vous-${CORE_VERSION}.dist-info/METADATA`, `Metadata-Version: 2.1\nName: parley-vous\nVersion: ${CORE_VERSION}\n`);
    writeFile(`parley_vous-${CORE_VERSION}.dist-info/WHEEL`, "Wheel-Version: 1.0\nGenerator: fixture\nRoot-Is-Purelib: true\nTag: py3-none-any\n");

    const buildScript = `
import base64, csv, hashlib, io, os, sys, zipfile
root, out = sys.argv[1], sys.argv[2]
record_rel = sys.argv[3]
rows = []
members = []
for d, _, fs in sorted(os.walk(root)):
    for f in sorted(fs):
        p = os.path.join(d, f)
        rel = os.path.relpath(p, root).replace("\\\\", "/")
        data = open(p, "rb").read()
        digest = "sha256=" + base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode("ascii")
        rows.append((rel, digest, str(len(data))))
        members.append((rel, data))
rows.append((record_rel, "", ""))
buf = io.StringIO()
csv.writer(buf, lineterminator="\\n").writerows(rows)
members.append((record_rel, buf.getvalue().encode("utf-8")))
with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED) as z:
    for rel, data in sorted(members):
        z.writestr(rel, data)
`;
    const r = spawnSync("python3", ["-I", "-c", buildScript, stage, destPath, `parley_vous-${CORE_VERSION}.dist-info/RECORD`], { encoding: "utf8" });
    if (r.status !== 0) throw new Error(`failed to build synthetic wheel: ${r.stderr}`);
    return destPath;
  }

  /** Clean checkout repository fixture with tracked `packages/parley-vous/core/identity.json` and NO untracked `packages/parley-vous-py/parley_vous/core/identity.json`. */
  function cleanWheelCheckout() {
    const dir = fixture("released");
    const schemaSetDigest = schemaSetDigestOf(dir);
    const messagesPy = pyMessagesFor(RELEASED_PAIRS);
    const bridgePy = "Identity = dict\n";
    const expectedIdentity = { core: CORE_VERSION, schemaSetDigest, bridgeSetDigest: BRIDGE_DIGEST };
    const goodWasm = buildIdentityWasm(expectedIdentity);
    const goodPin = { ...expectedIdentity, coreSha256: bytesSha256(goodWasm) };
    const tamperedWasm = buildIdentityWasm(expectedIdentity, "tampered-core-bytes");
    const tamperedPin = { ...expectedIdentity, coreSha256: bytesSha256(tamperedWasm) };

    // Convert packages/parley-vous-py into a wheel package (as on main) with NO untracked core/identity.json.
    rmSync(join(dir, "packages/parley-vous-py/parley_emit.py"), { force: true });
    put(dir, "packages/parley-vous-py/package.json", text({ name: "parley-vous-py", version: CORE_VERSION, private: true }));
    put(dir, "packages/parley-vous-py/pyproject.toml", `[project]\nname = "parley-vous"\nversion = "${CORE_VERSION}"\n`);
    put(dir, "packages/parley-vous-py/parley_vous/__init__.py", "");
    put(dir, "packages/parley-vous-py/parley_vous/py.typed", "");
    put(dir, "packages/parley-vous-py/parley_vous_messages.py", messagesPy);
    put(dir, "packages/parley-vous-py/parley_vous_bridge.py", bridgePy);
    put(dir, "crates/parley-vous-core/Cargo.toml", `[package]\nname = "parley-vous-core"\nversion = "${CORE_VERSION}"\n`);
    put(dir, "generated/manifest.json", text({
      bundle: { path: "generated/parley-vous.schema.json", schemaSetDigest },
      bridge: { bridgeSetDigest: BRIDGE_DIGEST },
      python: { path: "packages/parley-vous-py/parley_vous_messages.py", sha256: bytesSha256(messagesPy) },
    }));
    // Tracked canonical core pin lives ONLY under packages/parley-vous/core/identity.json.
    put(dir, "packages/parley-vous/core/identity.json", text(goodPin));
    commit(dir, "wheel package and tracked canonical core identity pin");
    acceptOnMain(dir);

    expect(existsSync(join(dir, "packages/parley-vous/core/identity.json"))).toBe(true);
    expect(existsSync(join(dir, "packages/parley-vous-py/parley_vous/core/identity.json"))).toBe(false);

    const wheelsDir = join(scratch, `py-wheels-${++made}`);
    mkdirSync(wheelsDir, { recursive: true });
    const goodWheel = packWheelFixture(join(wheelsDir, `parley_vous-${CORE_VERSION}-py3-none-any.whl`), {
      messagesPy,
      bridgePy,
      wasmBytes: goodWasm,
      identityJson: text(goodPin),
    });
    // Coordinated tampering: wheel's own identity.json and RECORD match tamperedWasm,
    // so only verification against the tracked repository pin catches the mismatch.
    const tamperedWheel = packWheelFixture(join(wheelsDir, `parley_vous-${CORE_VERSION}-tampered-py3-none-any.whl`), {
      messagesPy,
      bridgePy,
      wasmBytes: tamperedWasm,
      identityJson: text(tamperedPin),
    });
    return { dir, goodWheel, tamperedWheel, goodPin, tamperedPin };
  }

  test("runGate unconditionally verifies wheel Wasm core against tracked pin on a clean checkout", () => {
    const { dir, goodWheel, tamperedWheel } = cleanWheelCheckout();

    const bad = runGate({ package: "parley-vous-py", repo: dir, artifact: tamperedWheel });
    expect(bad.passed).toBe(false);
    expect(refused(bad)).toContain("gate.artifact_mismatch");
    expect(bad.report.gate.refusals.some((r) => r.code === "gate.artifact_mismatch" && r.problem.includes("bundled core check"))).toBe(true);

    const ok = runGate({ package: "parley-vous-py", repo: dir, artifact: goodWheel });
    expect(refused(ok)).toEqual([]);
    expect(ok.passed).toBe(true);
  }, SLOW);

  test("verify-core verifies a wheel on a clean checkout without ENOENT and refuses tampered cores", () => {
    const { dir, goodWheel, tamperedWheel, tamperedPin } = cleanWheelCheckout();

    const ok = cli(["verify-core", goodWheel], dir);
    expect(ok.status, ok.stdout + ok.stderr).toBe(0);
    expect(JSON.parse(ok.stdout.trim())).toMatchObject({ event: "core.checked", file: basename(goodWheel) });

    const bad = cli(["verify-core", tamperedWheel], dir);
    expect(bad.status).toBe(1);
    const badLine = JSON.parse(bad.stdout.trim()) as { event?: string; code?: string; problem?: string };
    expect(badLine).toMatchObject({ event: "error", code: "gate.artifact_mismatch" });
    expect(badLine.problem).toContain("different core SHA-256");
    expect(badLine.problem).not.toContain("ENOENT");

    // Even if an untracked stale packages/parley-vous-py/parley_vous/core/identity.json exists,
    // the tracked canonical packages/parley-vous/core/identity.json still governs verification.
    put(dir, "packages/parley-vous-py/parley_vous/core/identity.json", text(tamperedPin));
    expect(() => checkCoreArchive(dir, tamperedWheel)).toThrow(/different core SHA-256/);
    expect(() => checkCoreArchive(dir, goodWheel)).not.toThrow();
  }, SLOW);

  test("runGate with --artifact already inside --out does not rebuild the wheel and writes SHA256SUMS and release-report.json", () => {
    const { dir, goodWheel } = cleanWheelCheckout();
    const out = outDir();
    mkdirSync(out, { recursive: true });
    const wheelInOut = join(out, basename(goodWheel));
    cpSync(goodWheel, wheelInOut);
    const beforeBytes = readFileSync(wheelInOut);
    const beforeSha = bytesSha256(beforeBytes);

    const g = runGate({ package: "parley-vous-py", repo: dir, artifact: wheelInOut, out });
    expect(refused(g)).toEqual([]);
    expect(g.passed).toBe(true);
    const artifactLine = g.lines.find((l) => l.event === "gate.artifact");
    expect(artifactLine).toMatchObject({ file: basename(wheelInOut), path: wheelInOut, sha256: beforeSha, packed: false });
    expect(readFileSync(wheelInOut).equals(beforeBytes)).toBe(true);
    expect(readdirSync(out).sort()).toEqual(["SHA256SUMS", basename(wheelInOut), "release-report.json"].sort());
    expect(get(out, "SHA256SUMS")).toBe(`${beforeSha}  ${basename(wheelInOut)}\n`);
    expect(JSON.parse(readFileSync(join(out, "release-report.json"), "utf8"))).toEqual(JSON.parse(JSON.stringify(g.report)));
  }, SLOW);
});

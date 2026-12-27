// REL-2 to REL-4 (flyingrobots/parley#85): what a release of this repository needs to hold on every
// pull request, so a tag never finds out first. The release workflows' sanity jobs check the tag.
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { headingState, stalePending, versionHeadings, whyNotReleasable, whyUnstated } from "./changelog-heading.ts";

interface Manifest {
  name: string; version: string; private?: boolean; description?: string; license?: string;
  repository?: unknown; files?: string[]; engines?: unknown; publishConfig?: { access?: string };
  dependencies?: Record<string, string>; devDependencies?: Record<string, string>;
  peerDependencies?: Record<string, string>; optionalDependencies?: Record<string, string>;
}
const PACKAGES = readdirSync("packages").filter((d) => { try { readFileSync(join("packages", d, "package.json")); return true; } catch { return false; } });
const manifest = (d: string) => JSON.parse(readFileSync(join("packages", d, "package.json"), "utf8")) as Manifest;
const byName = new Map(PACKAGES.map((d) => [manifest(d).name, manifest(d)]));

describe("REL-2 publishable manifests", () => {
  test("a publishable manifest has its fields and no workspace range", () => {
    const publishable = PACKAGES.filter((d) => !manifest(d).private);
    expect(publishable.sort()).toEqual(["parley-vous"]);
    for (const d of publishable) {
      const m = manifest(d);
      for (const f of ["name", "version", "description", "license", "repository", "files", "engines", "publishConfig"] as const) expect(m[f], `${d}: ${f}`).toBeTruthy();
      expect(m.files!.length, `${d}: files`).toBeGreaterThan(0);
      expect(m.publishConfig!.access, `${d}: publishConfig.access`).toBe("public");
      for (const map of [m.dependencies, m.peerDependencies, m.optionalDependencies]) {
        for (const [dep, range] of Object.entries(map ?? {})) expect(range.startsWith("workspace:"), `${d}: ${dep}@${range} would be published verbatim`).toBe(false);
      }
    }
  });

  // The reader depended on the writer by range until they became one package
  // (flyingrobots/parley-vous#216). No package here depends on another now; one that comes to must
  // name a range its own version satisfies.
  test("a dependency on a package here admits its own version, and parley-vous depends on none", () => {
    const local: string[] = [];
    for (const d of PACKAGES) {
      for (const [dep, range] of Object.entries(manifest(d).dependencies ?? {})) {
        const here = byName.get(dep);
        if (!here) continue;
        local.push(`${d} -> ${dep}`);
        expect(Bun.semver.satisfies(here.version, range), `${d}: ${dep}@${range} does not admit ${here.version}`).toBe(true);
      }
    }
    expect(local.filter((l) => l.startsWith("parley-vous "))).toEqual([]);
    expect(byName.has("@flyingrobots/parley-emit") || byName.has("@flyingrobots/parley-read")).toBe(false);
  });
});

describe("REL-3 versions and changelogs", () => {
  // A package's version is its latest release, and what has changed since waits under Unreleased.
  // A package that has never been released (parley-vous, flyingrobots/parley-vous#216) has no
  // dated heading of its own yet, and its version is the one its first release will carry.
  test("every package version has a dated or a pending changelog heading, or the package is unreleased at 0.1.0", () => {
    for (const d of PACKAGES) {
      const { version } = manifest(d);
      const log = readFileSync(join("packages", d, "CHANGELOG.md"), "utf8");
      // A package whose changelog has no heading for any version has never been released: its
      // version is the one its first release will carry.
      if (versionHeadings(log).length === 0) { expect(version, `${d}: never released, so its version is its first`).toBe("0.1.0"); continue; }
      expect(whyUnstated(log, version), `${d}: ${version}`).toBeNull();
    }
  });
});

// REL-3a (flyingrobots/parley-vous#174): a version moves in the pull request that makes the change,
// before anyone decides the day it is released, so its heading may say so. `## [X.Y.Z] — unreleased`
// is the pending form: the changelog test accepts it for the manifest's version, and a release tag
// is refused while it stands, since a dated heading is what says a version was cut.
describe("REL-3a a pending changelog heading", () => {
  const pending = "# Changelog\n\n## [Unreleased]\n\n## [1.2.3] — unreleased\n\nA change.\n\n## [1.2.2] — 2026-11-01\n";
  const dated = pending.replace("unreleased", "2026-12-04");

  test("a manifest version with the pending form passes the changelog test and is refused by the tag check", () => {
    expect(headingState(pending, "1.2.3")).toBe("pending");
    expect(whyUnstated(pending, "1.2.3")).toBeNull();
    const why = whyNotReleasable(pending, "1.2.3");
    expect(why).not.toBeNull();
    expect(why).toContain("pending");
    expect(why).toContain("1.2.3");
  });

  test("a dated heading passes both, and a version with no heading at all fails both", () => {
    expect(headingState(dated, "1.2.3")).toBe("dated");
    expect(whyUnstated(dated, "1.2.3")).toBeNull();
    expect(whyNotReleasable(dated, "1.2.3")).toBeNull();
    expect(headingState(pending, "1.2.4")).toBe("missing");
    expect(whyUnstated(pending, "1.2.4")).not.toBeNull();
    expect(whyNotReleasable(pending, "1.2.4")).not.toBeNull();
  });

  test("a pending heading for a version other than the manifest's is refused, as are two headings for one version and an unknown form", () => {
    const other = `${dated}\n## [1.3.0] — unreleased\n`;
    expect(stalePending(other, "1.2.3")).toEqual(["1.3.0"]);
    expect(whyUnstated(other, "1.2.3")).toContain("1.3.0");
    const twice = `${pending}\n## [1.2.3] — 2026-12-04\n`;
    expect(headingState(twice, "1.2.3")).toBe("duplicate");
    expect(whyUnstated(twice, "1.2.3")).not.toBeNull();
    expect(whyNotReleasable(twice, "1.2.3")).not.toBeNull();
    for (const odd of ["## [1.2.3]", "## [1.2.3] — soon", "## [1.2.3] — Unreleased", "## [1.2.3] - unreleased", "## [1.2.3] — 2026-12-4"]) {
      const log = `# Changelog\n\n${odd}\n`;
      expect(headingState(log, "1.2.3"), odd).toBe("malformed");
      expect(whyUnstated(log, "1.2.3"), odd).not.toBeNull();
      expect(whyNotReleasable(log, "1.2.3"), odd).not.toBeNull();
    }
  });

  test("a heading inside a fenced code block is an example, not a heading: it neither blocks a real one nor stands for one", () => {
    // A real dated heading and, in an example, a pending one for the same version: one heading.
    const example = (inside: string) => `# Changelog\n\nHow a heading reads:\n\n\`\`\`markdown\n${inside}\n\`\`\`\n\n`;
    const realPlusFencedPending = `${example("## [1.2.3] — unreleased")}## [1.2.3] — 2026-12-04\n`;
    expect(headingState(realPlusFencedPending, "1.2.3")).toBe("dated");
    expect(whyUnstated(realPlusFencedPending, "1.2.3")).toBeNull();
    expect(whyNotReleasable(realPlusFencedPending, "1.2.3")).toBeNull();
    // A dated heading only in an example does not date the version, for the test or for the tag.
    const onlyFencedDated = example("## [1.2.3] — 2026-12-04");
    expect(headingState(onlyFencedDated, "1.2.3")).toBe("missing");
    expect(whyNotReleasable(onlyFencedDated, "1.2.3")).not.toBeNull();
    expect(versionHeadings(onlyFencedDated)).toEqual([]);
    // A tilde fence, a longer fence, and a fence left open to the end all hide what is inside them.
    expect(versionHeadings("~~~\n## [1.2.3] — unreleased\n~~~\n")).toEqual([]);
    expect(versionHeadings("\`\`\`\`\n\`\`\`\n## [1.2.3] — unreleased\n\`\`\`\n\`\`\`\`\n")).toEqual([]);
    expect(versionHeadings("\`\`\`\n## [1.2.3] — unreleased\n")).toEqual([]);
    // After the fence closes, headings count again.
    expect(versionHeadings("\`\`\`\nx\n\`\`\`\n## [1.2.3] — unreleased\n").map((h) => h.form)).toEqual(["pending"]);
  });

  test("CRLF line endings do not hide a heading, and a line that cannot open or close a fence does not change it", () => {
    expect(versionHeadings("## [1.2.3] — 2026-12-04\r\n").map((h) => h.form)).toEqual(["dated"]);
    expect(versionHeadings("# C\r\n\r\n## [1.2.3] — unreleased\r\n## [1.2.2] — 2026-12-03\r\n").map((h) => h.form)).toEqual(["pending", "dated"]);
    expect(headingState("\r\n## [1.2.3] — unreleased\r\n", "1.2.3")).toBe("pending");
    // A backtick fence's info string holds no backtick, so this line opens nothing and hides nothing.
    expect(versionHeadings("```literal `x`\n## [1.2.3] — unreleased\n").map((h) => h.form)).toEqual(["pending"]);
    // A tilde fence may have a backtick in its info string.
    expect(versionHeadings("~~~ a `b`\n## [1.2.3] — unreleased\n~~~\n")).toEqual([]);
    // A closing delimiter takes only spaces or tabs after it: a no-break space makes it text, so the fence stays open.
    expect(versionHeadings("```\n```\u00a0\n## [1.2.3] — 2026-12-04\n```\n")).toEqual([]);
    expect(versionHeadings("```\n```\t \n## [1.2.3] — 2026-12-04\n").map((h) => h.form)).toEqual(["dated"]);
  });

  test("U+2028 and U+2029 are ordinary characters of a line: they do not end a fence delimiter's info string or a heading", () => {
    for (const sep of ["\u2028", "\u2029"]) {
      // An info string with a backtick after the separator still cannot open a backtick fence.
      expect(versionHeadings(`\`\`\`a${sep}b \`x\`\n## [1.2.3] — unreleased\n`).map((h) => h.form), sep).toEqual(["pending"]);
      // A tilde fence with the separator in its info string opens, and a closing delimiter closes it.
      expect(versionHeadings(`~~~a${sep}b\n## [1.2.3] — unreleased\n~~~\n## [1.2.2] — 2026-12-03\n`).map((h) => h.version), sep).toEqual(["1.2.2"]);
      // A separator after a heading is part of it: the heading is malformed, not skipped.
      expect(versionHeadings(`## [1.2.3] — unreleased${sep}x\n`).map((h) => h.form), sep).toEqual(["malformed"]);
    }
  });

  test("a bare CR ends a line too: CR, LF and CRLF all separate lines", () => {
    expect(versionHeadings("~~~\r~~~\n## [1.2.3] — 2026-12-04\n").map((h) => h.form)).toEqual(["dated"]);
    expect(versionHeadings("# C\r## [1.2.3] — unreleased\r## [1.2.2] — 2026-12-03\r").map((h) => h.version)).toEqual(["1.2.3", "1.2.2"]);
    expect(versionHeadings("~~~\r## [1.2.3] — unreleased\r~~~\r\n## [1.2.2] — 2026-12-03\n").map((h) => h.version)).toEqual(["1.2.2"]);
  });

  // The workflow's own step, run: a pending heading must make it fail and a dated one must not, so
  // a step that calls the rule and ignores its answer does not pass this.
  test("the release workflow's sanity step exits 0 for a dated heading and non-zero for a pending one", () => {
    const w = workflow("release-parley-vous.yml");
    const step = w.jobs.sanity!.steps.find((s) => (s.run ?? "").includes("changelog-heading"));
    expect(step, "the sanity job does not use the changelog heading rule").toBeDefined();
    const root = mkdtempSync(join(tmpdir(), "parley-vous-sanity-"));
    try {
      const attempt = (heading: string, tag = "parley-vous-v1.2.3") => {
        const dir = join(root, "pkg");
        mkdirSync(dir, { recursive: true });
        writeFileSync(join(dir, "CHANGELOG.md"), `# Changelog\n\n## [Unreleased]\n\n${heading}\n\nA change.\n`);
        const r = Bun.spawnSync({ cmd: ["bash", "-c", step!.run!], cwd: process.cwd(), env: { ...process.env, GITHUB_REF_NAME: tag, PACKAGE_DIR: dir }, stdout: "pipe", stderr: "pipe" });
        return { code: r.exitCode, err: r.stderr.toString() };
      };
      expect(attempt("## [1.2.3] — 2026-12-04").code).toBe(0);
      const pending = attempt("## [1.2.3] — unreleased");
      expect(pending.code).not.toBe(0);
      expect(pending.err).toContain("pending");
      expect(attempt("## [1.2.2] — 2026-12-03").code, "no heading for the tagged version").not.toBe(0);
      expect(attempt("## [1.2.3] — 2026-12-04", "parley-vous-v1.2.4").code, "a heading for another version").not.toBe(0);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
});

describe("REL-4 RELEASE.md", () => {
  test("RELEASE.md declares steps footprint can read and names real tags", () => {
    const text = readFileSync("RELEASE.md", "utf8");
    // footprint's rule (its docs/topics/landing): a step is a top-level list item inside a landing
    // section, outside fenced code; the first top-level heading is the title, not a section.
    const lines = text.split("\n");
    let fenced = false, inLanding = false, level = 0;
    const steps: string[] = [];
    lines.forEach((line, i) => {
      if (/^\s{0,3}(```|~~~)/.test(line)) { fenced = !fenced; return; }
      if (fenced) return;
      const h = /^(#{1,6})\s+(.*)$/.exec(line);
      if (h) {
        const l = h[1]!.length;
        if (i === lines.findIndex((x) => /^#\s/.test(x)) && l === 1) return;
        if (inLanding && l > level) return;
        inLanding = /after merge/i.test(h[2]!); level = l;
        return;
      }
      if (inLanding && /^ {0,3}([-*+]|\d+[.)])\s+/.test(line)) steps.push(line);
    });
    expect(steps.length).toBeGreaterThan(0);
    const workflows = readdirSync(".github/workflows").map((f) => readFileSync(join(".github/workflows", f), "utf8"));
    const tags = [...new Set(text.match(/parley-[a-z-]+-v\d+\.\d+\.\d+/g) ?? [])];
    expect(tags.length).toBeGreaterThan(0);
    for (const tag of tags) {
      const prefix = tag.replace(/v\d+\.\d+\.\d+$/, "v");
      const triggered = workflows.some((w) => w.includes(`"${prefix}[0-9]+.[0-9]+.[0-9]+"`));
      expect(triggered, `${tag}: no release workflow is triggered by ${prefix}X.Y.Z`).toBe(true);
    }
  });
});

// REL-8 (flyingrobots/parley#147): a workflow cannot be run from a pull request, so what can be
// held here is its shape: the gate is a job, and nothing public is made by a job that does not
// need it. What the gate itself decides is scripts/release-gate.test.ts.
interface Step { name?: string; uses?: string; run?: string; if?: string; with?: Record<string, unknown> }
interface Job { needs?: string | string[]; if?: string; environment?: string; permissions?: Record<string, string>; steps: Step[]; outputs?: Record<string, string> }
interface Workflow { on: { push?: { tags?: string[] }; workflow_dispatch?: unknown }; jobs: Record<string, Job> }
const RELEASES = [
  { file: "release-parley-vous.yml", pkg: "parley-vous", npm: true },
  { file: "release-parley-emit-py.yml", pkg: "parley-vous-py", npm: false },
] as const;
const workflow = (file: string) => Bun.YAML.parse(readFileSync(join(".github/workflows", file), "utf8")) as Workflow;
const needs = (j: Job) => (j.needs === undefined ? [] : Array.isArray(j.needs) ? j.needs : [j.needs]);
/** Every job a job waits for, directly or not. */
function upstream(w: Workflow, name: string, seen = new Set<string>()): Set<string> {
  for (const n of needs(w.jobs[name]!)) if (!seen.has(n)) { seen.add(n); upstream(w, n, seen); }
  return seen;
}
/** A step that makes something public: a GitHub release, or anything sent to npm that is not a dry run. */
const PUBLIC = /\bgh release (create|upload)\b|\bnpm@?\S* (stage )?publish\b(?![^\n]*--dry-run)/;
const runs = (j: Job) => j.steps.map((s) => s.run ?? "");

describe("REL-9 one spec version", () => {
  // The spec's status line is the authority (spec §4.4); a package that names the spec version it
  // implements must name that one. Found at the 0.2.1 release, when three READMEs and the Python
  // writer's `--vendor-info` still said 0.2.0 (flyingrobots/parley#148).
  test("every package that states the spec version states the spec's own", () => {
    const spec = /^\*\*Spec version:\*\* `(\d+\.\d+\.\d+)`/m.exec(readFileSync("spec/parley-vous-v0.3.md", "utf8"))?.[1];
    expect(spec, "the spec has no status line").toBeDefined();
    for (const d of PACKAGES) {
      const stated = /^Spec version `(\d+\.\d+\.\d+)`/m.exec(readFileSync(join("packages", d, "README.md"), "utf8"))?.[1];
      expect(stated, `packages/${d}/README.md states no spec version`).toBe(spec);
    }
  });
});

describe("REL-8 the release workflows", () => {
  test("each release workflow is triggered by its tag and runs the gate as a job before any job that makes something public", () => {
    for (const { file, pkg } of RELEASES) {
      const w = workflow(file);
      expect(w.on.push?.tags, file).toEqual([`${pkg}-v[0-9]+.[0-9]+.[0-9]+`]);
      const gate = w.jobs.gate;
      expect(gate, `${file}: no gate job`).toBeDefined();
      const at = gate!.steps.findIndex((s) => new RegExp(`\\bbun run release-gate -- ${pkg} `).test(s.run ?? ""));
      expect(at, `${file}: the gate job does not run release-gate for ${pkg}`).toBeGreaterThanOrEqual(0);
      const step = gate!.steps[at]!;
      expect(step.run, file).toContain('--tag "$GITHUB_REF_NAME"');
      expect(step.run, file).toContain("--out ");
      // The gate needs the history: the baseline, the pins and the previous release tag.
      expect(gate!.steps.find((s) => s.uses?.startsWith("actions/checkout@"))?.with?.["fetch-depth"], file).toBe(0);
      // Nothing leaves the gate job before the gate has passed, the workflow artifact included,
      // and no step there is allowed to run after a failure except the summary.
      gate!.steps.forEach((s, i) => {
        expect(PUBLIC.test(s.run ?? ""), `${file}: gate step ${i} makes something public`).toBe(false);
        if (s.uses?.startsWith("actions/upload-artifact@")) expect(i, `${file}: the artifact is uploaded before the gate ran`).toBeGreaterThan(at);
        if (s.if !== undefined) { expect(s.if, file).toBe("always()"); expect(s.run, file).toContain("GITHUB_STEP_SUMMARY"); }
      });
      expect(gate!.steps.some((s) => s.uses?.startsWith("actions/upload-artifact@")), file).toBe(true);
      expect(gate!.steps.some((s) => (s.run ?? "").includes("release-report.json") && (s.run ?? "").includes("GITHUB_STEP_SUMMARY")), `${file}: the report is not printed in the job summary`).toBe(true);
      const makers = Object.entries(w.jobs).filter(([, j]) => runs(j).some((r) => PUBLIC.test(r))).map(([name]) => name);
      expect(makers.length, `${file}: no job releases anything`).toBeGreaterThan(0);
      for (const name of makers) {
        expect(upstream(w, name).has("gate"), `${file}: job ${name} makes something public and does not need the gate`).toBe(true);
        const j = w.jobs[name]!;
        // It releases the file the gate judged: downloaded, and its digest compared with the gate's output.
        expect(j.steps.some((s) => s.uses?.startsWith("actions/download-artifact@")), `${file}: ${name} does not take the gate's artifact`).toBe(true);
        const verify = j.steps.findIndex((s) => (s.run ?? "").includes("needs.gate.outputs.sha256") && (s.run ?? "").includes("sha256sum"));
        const first = j.steps.findIndex((s) => PUBLIC.test(s.run ?? ""));
        expect(verify, `${file}: ${name} does not compare the artifact's digest with the gate's`).toBeGreaterThanOrEqual(0);
        expect(verify, `${file}: ${name} verifies the digest after using the artifact`).toBeLessThan(first);
        // No job that releases builds: the tarball is packed once, by the gate.
        for (const r of runs(j)) expect(/\b(npm|bun pm) pack\b/.test(r), `${file}: ${name} packs again`).toBe(false);
      }
      expect(gate!.outputs?.sha256, file).toBeDefined();
      // The GitHub release carries the artifact, its digest and the report.
      const release = runs(w.jobs.release!).find((r) => /gh release create/.test(r)) ?? "";
      expect(release, file).toContain("release-report.json");
      expect(release, file).toContain("SHA256SUMS");
      expect(release, file).toContain("--verify-tag");
    }
  });

  // Both packages ship copies of the schemas, which are generated from the SDL
  // (flyingrobots/parley-vous#119): before a release's gate, the hermetic image must run and its
  // output must equal the committed files (`bun run generate:check`). It is in the job that runs the
  // gate, or in a job that gate needs, and in the dry run, which stands in for a tag.
  test("each release workflow runs generate:check before its gate, and in its dry run", () => {
    for (const { file, pkg } of RELEASES) {
      const w = workflow(file);
      const has = (job: string, seen = new Set<string>()): boolean => {
        const j = w.jobs[job];
        if (!j || seen.has(job)) return false;
        seen.add(job);
        return runs(j).some((r) => /\bbun run generate:check\b/.test(r)) || needs(j).some((n) => has(n, seen));
      };
      for (const [name, j] of Object.entries(w.jobs)) {
        if (runs(j).some((r) => new RegExp(`\\bbun run release-gate -- ${pkg} `).test(r))) expect(has(name), `${file}: ${name} runs the gate and generate:check does not run before it`).toBe(true);
      }
    }
  });

  // The version policy (spec §4.5, flyingrobots/parley-vous#122) is enforced by the image, so every
  // place that runs `generate:check` enforces it: pull requests, both release gates and both dry
  // runs. Its released history is the baseline's, the merge base with origin/main, which a shallow
  // clone cannot name: so each job that runs it checks out the whole history. The cases that show
  // each rejection run on every pull request.
  test("every job that runs generate:check checks out the full history, in the checks workflow and in both release workflows including their dry runs", () => {
    const files = ["checks.yml", ...RELEASES.map((r) => r.file)];
    let seen = 0;
    for (const file of files) {
      const w = workflow(file);
      for (const [name, j] of Object.entries(w.jobs)) {
        if (!runs(j).some((r) => /\bbun run generate:check\b/.test(r))) continue;
        seen++;
        const checkout = j.steps.find((st) => String((st as { uses?: string }).uses ?? "").startsWith("actions/checkout"));
        expect((checkout as { with?: { "fetch-depth"?: number } } | undefined)?.with?.["fetch-depth"], `${file}: ${name} runs generate:check on a clone with no merge base`).toBe(0);
      }
    }
    // checks.yml's generate job, and in each release workflow the gate's job and the dry run.
    expect(seen).toBe(1 + 2 * RELEASES.length);
  });

  // flyingrobots/parley-vous#470: the TypeScript sanity job runs `bun test`, and RLC-18b asks
  // whether each package pin is an ancestor of HEAD. A depth-1 clone does not contain the parent
  // commit, so that question cannot be answered there. The sanity checkout has to fetch the history.
  test("the TypeScript release sanity job checks out the history the pin ancestry check needs", () => {
    const w = workflow("release-parley-vous.yml");
    const sanity = w.jobs.sanity;
    expect(sanity, "release-parley-vous.yml: no sanity job").toBeDefined();
    expect(runs(sanity!).some((r) => r.trim() === "bun test"), "sanity does not run bun test").toBe(true);
    const checkout = sanity!.steps.find((s) => s.uses?.startsWith("actions/checkout@"));
    expect(checkout?.with?.["fetch-depth"], "sanity checks out a clone with no pin history").toBe(0);

    const root = mkdtempSync(join(tmpdir(), "parley-vous-ancestry-"));
    const git = (cwd: string, ...args: string[]) => spawnSync("git", ["-c", "commit.gpgsign=false", "-c", "user.name=t", "-c", "user.email=t@example.test", ...args], { cwd, encoding: "utf8" });
    try {
      const full = join(root, "full");
      mkdirSync(full);
      expect(git(full, "init", "-q").status).toBe(0);
      writeFileSync(join(full, "f"), "one\n");
      expect(git(full, "add", "f").status).toBe(0);
      expect(git(full, "commit", "-qm", "one").status).toBe(0);
      const parent = git(full, "rev-parse", "HEAD").stdout.trim();
      writeFileSync(join(full, "f"), "two\n");
      expect(git(full, "commit", "-qam", "two").status).toBe(0);
      const shallow = join(root, "shallow");
      const deep = join(root, "deep");
      expect(git(root, "clone", "-q", "--depth", "1", `file://${full}`, shallow).status).toBe(0);
      expect(git(root, "clone", "-q", `file://${full}`, deep).status).toBe(0);
      expect(git(shallow, "merge-base", "--is-ancestor", parent, "HEAD").status, "a depth-1 clone answered the ancestry check").not.toBe(0);
      expect(git(deep, "merge-base", "--is-ancestor", parent, "HEAD").status, "a full clone did not see the parent as an ancestor").toBe(0);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
  test("the checks workflow's generate job runs the version cases after generate:check, on every pull request", () => {
    const w = workflow("checks.yml");
    const steps = runs(w.jobs.generate!);
    const check = steps.findIndex((r) => /\bbun run generate:check\b/.test(r));
    const cases = steps.findIndex((r) => /\bbun run generate:versions-cases\b/.test(r));
    expect(check, "generate:check").toBeGreaterThanOrEqual(0);
    expect(cases, "generate:versions-cases").toBeGreaterThan(check);
    expect("pull_request" in (w.on as object), "runs on pull requests").toBe(true);
  });

  // flyingrobots/parley#156: a tag cannot be taken back, so each workflow can be started by hand
  // as a dry run. It packs, runs the gate with no tag, hands the artifact to a second job that
  // checks its digest, and makes nothing public; the tag-triggered jobs do not run.
  test("each release workflow has a dry run that reaches the artifact hand-off and makes nothing public", () => {
    for (const { file, pkg, npm } of RELEASES) {
      const w = workflow(file);
      expect("workflow_dispatch" in w.on, `${file}: cannot be started by hand`).toBe(true);
      const dry = w.jobs["dry-run"], receive = w.jobs["dry-run-receive"];
      expect(dry, `${file}: no dry-run job`).toBeDefined();
      expect(receive, `${file}: no dry-run-receive job`).toBeDefined();
      expect(dry!.if, file).toBe("github.event_name == 'workflow_dispatch'");
      expect(needs(receive!), file).toEqual(["dry-run"]);
      // The gate runs as it does for a tagger before the tag exists: no --tag.
      const gate = runs(dry!).find((r) => new RegExp(`\\bbun run release-gate -- ${pkg} `).test(r)) ?? "";
      expect(gate, `${file}: the dry run does not run the gate`).toContain("--out ");
      expect(gate, file).not.toContain("--tag");
      expect(dry!.steps.find((s) => s.uses?.startsWith("actions/checkout@"))?.with?.["fetch-depth"], file).toBe(0);
      expect(dry!.steps.some((s) => s.uses?.startsWith("actions/upload-artifact@")), file).toBe(true);
      expect(receive!.steps.some((s) => s.uses?.startsWith("actions/download-artifact@")), file).toBe(true);
      expect(runs(receive!).some((r) => r.includes("needs.dry-run.outputs.sha256") && r.includes("sha256sum")), `${file}: the receiving job does not compare the digest`).toBe(true);
      // An npm workflow also proves npm takes the tarball by path, as a dry run that stages nothing.
      if (npm) expect(runs(receive!).some((r) => /npm@latest stage publish "\$TARBALL" --dry-run/.test(r)), `${file}: the dry run does not offer npm the tarball`).toBe(true);
      for (const [name, j] of Object.entries(w.jobs).filter(([jobName]) => jobName.startsWith("dry-run"))) {
        for (const r of runs(j)) expect(PUBLIC.test(r), `${file}: ${name} makes something public`).toBe(false);
        expect(j.environment, `${file}: ${name} uses a protected environment`).toBeUndefined();
        expect(Object.values(j.permissions ?? {}).every((v) => v === "read" || v === "none"), `${file}: ${name} may write`).toBe(true);
      }
      // Started by hand, nothing but the dry run runs: every other job is the tag's, directly or through what it needs.
      const roots = Object.entries(w.jobs).filter(([name, j]) => !name.startsWith("dry-run") && needs(j).length === 0);
      expect(roots.length, file).toBeGreaterThan(0);
      for (const [name, j] of roots) expect(j.if, `${file}: ${name} would run on a dry run`).toBe("github.event_name == 'push'");
    }
  });

  test("the npm workflow packs nowhere but in the gate and stages the gate's tarball by path", () => {
    for (const { file } of RELEASES.filter((r) => r.npm)) {
      const w = workflow(file);
      for (const [name, j] of Object.entries(w.jobs)) for (const r of runs(j)) for (const line of r.split("\n")) {
        if (/\b(npm|bun pm) pack\b/.test(line)) expect(line, `${file}: ${name} packs a tarball outside the gate`).toContain("--dry-run");
      }
      const publish = w.jobs.publish!;
      expect(publish.environment, file).toBe("npm");
      expect([...upstream(w, "publish")].sort(), file).toEqual(["core-build", "directory-build", "gate", "release", "sanity"]);
      for (const jobName of ["sanity", "gate", "dry-run"] as const) {
        const job = w.jobs[jobName]!;
        const downloads = job.steps.filter((s) => s.uses?.startsWith("actions/download-artifact@"));
        expect(downloads.some((s) => String(s.with?.name ?? "").includes("core-wasm")), `${file}: ${jobName} downloads the Wasm core`).toBe(true);
        expect(downloads.some((s) => String(s.with?.pattern ?? "").includes("directories-")), `${file}: ${jobName} downloads the native directory bindings`).toBe(true);
        expect(
          runs(job).some((r) => r.includes("darwin-arm64") && r.includes("linux-x64") && r.includes("sha256sum -c -")),
          `${file}: ${jobName} verifies both native directory bindings and their SHA-256 digests`,
        ).toBe(true);
      }
      const stage = runs(publish).filter((r) => /stage publish/.test(r));
      expect(stage, file).toHaveLength(1);
      // A tarball path, not a directory: npm stages the bytes it is given and repacks nothing.
      expect(stage[0], file).toMatch(/npm@latest stage publish "\$TARBALL" --access public --provenance/);
      expect(stage[0], file).toContain("${{ needs.gate.outputs.tarball }}");
      // The job stages a file; it has no checkout to pack from, and it never publishes.
      expect(publish.steps.some((s) => s.uses?.startsWith("actions/checkout@")), `${file}: publish checks the repository out`).toBe(false);
      for (const r of runs(publish)) expect(/npm@?\S* publish\b/.test(r.replace(/stage publish/g, "")), `${file}: publish runs npm publish`).toBe(false);
    }
    const gateOf = (file: string) => runs(workflow(file).jobs.gate!).find((r) => /release-gate/.test(r)) ?? "";
    // parley-vous depends on no package here, so there is no writer to prove it against (--consumer).
    expect(gateOf("release-parley-vous.yml")).not.toContain("--consumer");
    expect(readdirSync(".github/workflows").filter((f) => f.startsWith("release-")).sort()).toEqual(["release-lockstep.yml", "release-parley-emit-py.yml", "release-parley-vous.yml"]);
    // The Python file goes to no registry: beside its dry run, its only jobs are the gate and the release.
    expect(Object.keys(workflow("release-parley-emit-py.yml").jobs).filter((n) => !n.startsWith("dry-run")).sort()).toEqual(["gate", "release"]);
  });

  test("RELEASE.md and the release pages say the tag is pushed only after the gate exits 0", () => {
    const release = readFileSync("RELEASE.md", "utf8");
    for (const { pkg } of RELEASES) {
      expect(release, pkg).toContain(`bun run release-gate -- ${pkg}`);
      const page = readFileSync(join("docs/workflows", `release-${pkg}`, "README.md"), "utf8");
      expect(page, pkg).toContain(`bun run release-gate -- ${pkg}`);
      expect(page, pkg).toMatch(/only (after|once) it exits (with )?`?0`?/);
      expect(page, pkg).toContain("cannot verify");
    }
    expect(JSON.parse(readFileSync("package.json", "utf8")).scripts["release-gate"]).toBe("bun run scripts/release-gate.ts");
  });

  test("the lockstep release workflow parses cleanly and gates publish, verify, and GitHub release behind one environment approval", () => {
    const w = workflow("release-lockstep.yml");
    expect(w.on.push?.tags).toEqual(["v[0-9]+.[0-9]+.[0-9]+"]);
    expect("workflow_dispatch" in w.on).toBe(true);
    expect(w.jobs.gate).toBeDefined();
    expect(w.jobs.gate!.steps.find((s) => s.uses?.startsWith("actions/checkout@"))?.with?.["fetch-depth"]).toBe(0);
    expect(runs(w.jobs.gate!).some((r) => /\bbun run generate:check\b/.test(r))).toBe(true);
    expect(runs(w.jobs.gate!).some((r) => /\bbun run release-gate -- check-lockstep\b/.test(r))).toBe(true);
    for (const name of ["build-core", "build-directories", "build-npm", "build-python", "build-crates", "publish", "verify", "github-release", "dry-run-verify"] as const) {
      expect(w.jobs[name], `missing job ${name}`).toBeDefined();
      expect(upstream(w, name).has("gate"), `${name} does not depend on gate`).toBe(true);
    }
    expect(w.jobs.publish!.environment).toBe("release");
    expect(upstream(w, "verify").has("publish")).toBe(true);
    expect(upstream(w, "github-release").has("verify")).toBe(true);
    expect(w.jobs["dry-run-verify"]!.if).toBe("needs.gate.outputs.dry_run == 'true'");
    expect(w.jobs["dry-run-verify"]!.environment).toBeUndefined();
    for (const r of runs(w.jobs["dry-run-verify"]!)) {
      expect(PUBLIC.test(r)).toBe(false);
    }
  });
});

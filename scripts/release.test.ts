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
  test("the lockstep release workflow's changelog step exits 0 for a dated heading and non-zero for a pending one", () => {
    const w = workflow("release-lockstep.yml");
    const step = w.jobs.gate!.steps.find((s) => (s.run ?? "").includes("changelog-heading"));
    expect(step, "the gate job does not use the changelog heading rule").toBeDefined();
    expect(step!.if, "root changelog gate must run on live workflow_dispatch releases too (R-5 / P-9)").toBe("steps.meta.outputs.dry_run != 'true'");
    const tagStep = w.jobs.gate!.steps.find((s) => (s.run ?? "").includes("refs/tags/"));
    expect(tagStep, "gate must verify release tag exists at HEAD before live publication").toBeDefined();
    expect(tagStep!.if).toContain("dry_run != 'true'");
    const root = mkdtempSync(join(tmpdir(), "parley-vous-changelog-"));
    try {
      const attempt = (heading: string, version = "1.2.3") => {
        const dir = join(root, "repo");
        mkdirSync(dir, { recursive: true });
        writeFileSync(join(dir, "CHANGELOG.md"), `# Changelog\n\n## [Unreleased]\n\n${heading}\n\nA change.\n`);
        mkdirSync(join(dir, "scripts"), { recursive: true });
        writeFileSync(join(dir, "scripts", "changelog-heading.ts"), readFileSync("scripts/changelog-heading.ts", "utf8"));
        const r = Bun.spawnSync({ cmd: ["bash", "-c", step!.run!], cwd: dir, env: { ...process.env, VERSION: version }, stdout: "pipe", stderr: "pipe" });
        return { code: r.exitCode, err: r.stderr.toString() };
      };
      expect(attempt("## [1.2.3] — 2026-12-04").code).toBe(0);
      const pending = attempt("## [1.2.3] — unreleased");
      expect(pending.code).not.toBe(0);
      expect(pending.err).toContain("pending");
      expect(attempt("## [1.2.2] — 2026-12-03").code, "no heading for the tagged version").not.toBe(0);
      expect(attempt("## [1.2.3] — 2026-12-04", "1.2.4").code, "a heading for another version").not.toBe(0);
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
    expect(text).toContain("release-lockstep.yml");
    expect(workflows.some((w) => w.includes('"v[0-9]+.[0-9]+.[0-9]+"'))).toBe(true);
  });
});

// REL-8 (flyingrobots/parley#147): a workflow cannot be run from a pull request, so what can be
// held here is its shape: the gate is a job, and nothing public is made by a job that does not
// need it. What the gate itself decides is scripts/release-gate.test.ts.
interface Step { name?: string; uses?: string; run?: string; if?: string; with?: Record<string, unknown> }
interface Job { needs?: string | string[]; if?: string; environment?: string; "runs-on"?: string | string[]; permissions?: Record<string, string>; steps: Step[]; outputs?: Record<string, string> }
interface Workflow { on: { push?: { tags?: string[] }; workflow_dispatch?: unknown }; jobs: Record<string, Job> }
const RELEASES = [
  { file: "release-lockstep.yml", pkg: "parley-vous" },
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
  test("release-lockstep.yml is the single release workflow and runs generate:check with full history", () => {
    expect(readdirSync(".github/workflows").filter((f) => f.startsWith("release-")).sort()).toEqual(["release-lockstep.yml"]);
    const w = workflow("release-lockstep.yml");
    expect(w.on.push?.tags).toEqual(["v[0-9]+.[0-9]+.[0-9]+"]);
    expect("workflow_dispatch" in w.on).toBe(true);
    const gate = w.jobs.gate;
    expect(gate, "no gate job").toBeDefined();
    expect(gate!.steps.find((s) => s.uses?.startsWith("actions/checkout@"))?.with?.["fetch-depth"]).toBe(0);
    expect(runs(gate!).some((r) => /\bbun run generate:check\b/.test(r))).toBe(true);
    expect(runs(gate!).some((r) => /\bbun run release-gate -- check-lockstep\b/.test(r))).toBe(true);
    for (const r of runs(gate!)) expect(PUBLIC.test(r)).toBe(false);
  });

  test("every job that runs generate:check checks out the full history, in checks.yml and release-lockstep.yml", () => {
    const files = ["checks.yml", ...RELEASES.map((r) => r.file)];
    let seen = 0;
    for (const file of files) {
      const w = workflow(file);
      for (const [name, j] of Object.entries(w.jobs)) {
        // `evidence` records gate's `bun run generate:check` exit status in JSON rather than running it.
        if (name === "evidence") continue;
        if (!runs(j).some((r) => /\bbun run generate:check\b/.test(r))) continue;
        seen++;
        const checkout = j.steps.find((st) => String((st as { uses?: string }).uses ?? "").startsWith("actions/checkout"));
        expect((checkout as { with?: { "fetch-depth"?: number } } | undefined)?.with?.["fetch-depth"], `${file}: ${name} runs generate:check on a clone with no merge base`).toBe(0);
      }
    }
    expect(seen).toBe(2);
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

  test("RELEASE.md and the release pages say the tag is pushed only after the gate exits 0", () => {
    const release = readFileSync("RELEASE.md", "utf8");
    for (const pkg of ["parley-vous", "parley-vous-py"] as const) {
      expect(release, pkg).toContain(`bun run release-gate -- ${pkg}`);
      const page = readFileSync(join("docs/workflows", `release-${pkg}`, "README.md"), "utf8");
      expect(page, pkg).toContain(`bun run release-gate -- ${pkg}`);
      expect(page, pkg).toMatch(/only (after|once) it exits (with )?`?0`?/);
      expect(page, pkg).toContain("cannot verify");
    }
    expect(JSON.parse(readFileSync("package.json", "utf8")).scripts["release-gate"]).toBe("bun run scripts/release-gate.ts");
  });

  test("the lockstep release workflow isolates privileged jobs on ubuntu-latest and wires scripts/lockstep-publish.ts", () => {
    const raw = readFileSync(".github/workflows/release-lockstep.yml", "utf8");
    expect(raw).toContain("https://docs.npmjs.com/trusted-publishers/");
    const w = workflow("release-lockstep.yml");
    expect(w.on.push?.tags).toEqual(["v[0-9]+.[0-9]+.[0-9]+"]);
    expect("workflow_dispatch" in w.on).toBe(true);
    for (const name of ["build-core", "build-directories", "build-npm", "build-python", "build-crates", "evidence", "publish", "verify", "github-release", "dry-run-verify"] as const) {
      expect(w.jobs[name], `missing job ${name}`).toBeDefined();
      expect(upstream(w, name).has("gate"), `${name} does not depend on gate`).toBe(true);
    }
    expect(upstream(w, "publish").has("evidence")).toBe(true);
    // D3: all privileged publication jobs run strictly on GitHub-hosted ubuntu-latest.
    for (const name of ["publish", "verify", "github-release"] as const) {
      expect(w.jobs[name]!["runs-on"], `${name} must run on ubuntu-latest`).toBe("ubuntu-latest");
    }
    expect(w.jobs.publish!.environment).toBe("release");
    expect(runs(w.jobs.publish!).some((r) => r.includes("scripts/lockstep-publish.ts manifest"))).toBe(true);
    expect(runs(w.jobs.publish!).some((r) => r.includes("scripts/lockstep-publish.ts verify-local"))).toBe(true);
    expect(runs(w.jobs.publish!).some((r) => r.includes("scripts/lockstep-publish.ts preflight"))).toBe(true);
    expect(runs(w.jobs.publish!).some((r) => r.includes("scripts/lockstep-publish.ts publish"))).toBe(true);
    expect(runs(w.jobs.verify!).some((r) => r.includes("scripts/lockstep-publish.ts verify"))).toBe(true);
    expect(upstream(w, "verify").has("publish")).toBe(true);
    expect(upstream(w, "github-release").has("verify")).toBe(true);
    const releaseCmd = runs(w.jobs["github-release"]!).find((r) => r.includes("gh release create")) ?? "";
    expect(releaseCmd).toContain("release-meta/artifacts.json");
    expect(releaseCmd).toContain("release-meta/verdict.json");
    expect(releaseCmd).toContain("release-meta/receipts/*.json");
    expect(w.jobs["dry-run-verify"]!.if).toContain("needs.gate.outputs.dry_run == 'true'");
    expect(w.jobs["dry-run-verify"]!.if).toContain("!cancelled()");
    expect(w.jobs["dry-run-verify"]!.environment).toBeUndefined();
    for (const r of runs(w.jobs["dry-run-verify"]!)) {
      expect(PUBLIC.test(r)).toBe(false);
    }
  });
});

// flyingrobots/parley-vous#507: the 0.2.0 root changelog entry must distinguish the 2026-11-22
// spec/schema source cut from npm registry publication for the legacy packages.
describe("historical 0.2.0 release record", () => {
  test("distinguishes the 0.2.0 source cut from npm publication of legacy packages", () => {
    const root = readFileSync("CHANGELOG.md", "utf8");
    const section = root.match(/## \[0\.2\.0\] — 2026-11-22([\s\S]*?)### Changed in a draft schema/);
    expect(section).not.toBeNull();
    const entry = section![1]!.replace(/\s+/g, " ");
    expect(entry).not.toContain("`@flyingrobots/parley-emit` 0.2.0 and `@flyingrobots/parley-read` 0.1.0 on npm");
    expect(entry).toContain("`parley-emit-v0.2.0`");
    expect(entry).toContain("never reached npm");
    expect(entry).toContain("`parley-read-v0.1.0`");
    expect(entry).toContain("2026-11-24T01:01:49.941Z");

    const pkg = readFileSync("packages/parley-vous/CHANGELOG.md", "utf8");
    const readHistory = pkg.slice(pkg.indexOf("### `@flyingrobots/parley-read`"));
    const pkgSection = readHistory.match(/#### \[0\.1\.0\] — 2026-11-22([\s\S]*?)##### Added/);
    expect(pkgSection).not.toBeNull();
    const pkgEntry = pkgSection![1]!.replace(/\s+/g, " ");
    expect(pkgEntry).not.toContain("so parley-emit 0.2.0 is published first");
    expect(pkgEntry).toContain("never reached npm");
    expect(pkgEntry).toContain("0.2.4");
  });
});

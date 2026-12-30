// REL-2 to REL-4 (flyingrobots/parley#85): what a release of this repository needs to hold on every
// pull request, so a tag never finds out first. The release workflows' sanity jobs check the tag.
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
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
interface Step { name?: string; uses?: string; run?: string; if?: string; env?: Record<string, string>; with?: Record<string, unknown> }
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
const PUBLIC = /\bgh release (create|upload|edit)\b|\bnpm@?\S* (stage )?publish\b(?![^\n]*--dry-run)/;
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

  test("REL-8c: github-release step uploads missing assets without --clobber, skips identical existing assets, and fails closed on differing bytes (#806)", () => {
    const w = workflow("release-lockstep.yml");
    const step = w.jobs["github-release"]!.steps.find((s) => (s.run ?? "").includes("gh release create"));
    expect(step, "github-release missing Create GitHub release step").toBeDefined();
    const script = step!.run!;
    expect(script, "Create GitHub release must not use --clobber").not.toContain("--clobber");
    expect(script, "Create GitHub release should pass workflow outputs via env rather than inline expressions").not.toContain("${{");

    const root = mkdtempSync(join(tmpdir(), "parley-gh-release-step-"));
    try {
      const fakeBin = join(root, "bin");
      const store = join(root, "store");
      const logFile = join(root, "gh.log");
      mkdirSync(fakeBin, { recursive: true });
      mkdirSync(store, { recursive: true });

      // Fake `gh` CLI backing a local directory store and logging every invocation.
      const fakeGh = join(fakeBin, "gh");
      writeFileSync(fakeGh, `#!/usr/bin/env bash
set -euo pipefail
printf '%s\\n' "$*" >> "$FAKE_GH_LOG"
for arg in "$@"; do
  if [ "$arg" = "--clobber" ]; then
    echo "FORBIDDEN --clobber passed to gh" >&2
    exit 99
  fi
done
if [ "$1" != "release" ]; then
  echo "unexpected gh command: $*" >&2
  exit 2
fi
sub="$2"; shift 2
case "$sub" in
  view)
    tag="$1"; shift
    rel_dir="$FAKE_GH_STORE/$tag"
    jq_filter=""
    json_fields=""
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --json) json_fields="$2"; shift 2 ;;
        --jq) jq_filter="$2"; shift 2 ;;
        *) shift ;;
      esac
    done
    if [ -n "$json_fields" ]; then
      IFS=',' read -r -a _fields <<< "$json_fields"
      for _f in "\${_fields[@]}"; do
        case "$_f" in
          isDraft|isImmutable|assets) ;;
          *) echo "Unknown JSON field: \"$_f\"" >&2; exit 1 ;;
        esac
      done
    fi
    if [ ! -d "$rel_dir" ]; then
      echo "release not found" >&2
      exit 1
    fi
    is_draft="false"
    if [ -f "$rel_dir/is_draft" ]; then is_draft="true"; fi
    if [ -n "$json_fields" ]; then
      shopt -s nullglob
      names=()
      for f in "$rel_dir/assets"/*; do
        [ -f "$f" ] || continue
        names+=("$(basename -- "$f")")
      done
      if [ "\${#names[@]}" -gt 0 ]; then
        assets_json="$(printf '%s\\n' "\${names[@]}" | jq -Rsc 'split("\\n")[:-1] | map({name: .})')"
      else
        assets_json="[]"
      fi
      payload="$(jq -nc --argjson d "$is_draft" --argjson a "$assets_json" '{isDraft: $d, isImmutable: false, assets: $a}')"
      if [ -n "$jq_filter" ]; then
        jq -r "$jq_filter" <<< "$payload"
      else
        printf '%s\\n' "$payload"
      fi
    fi
    ;;
  create)
    tag="$1"; shift
    mkdir -p "$FAKE_GH_STORE/$tag/assets"
    for arg in "$@"; do
      if [ "$arg" = "--draft" ]; then
        touch "$FAKE_GH_STORE/$tag/is_draft"
      fi
    done
    ;;
  edit)
    tag="$1"; shift
    rel_dir="$FAKE_GH_STORE/$tag"
    if [ ! -d "$rel_dir" ]; then exit 1; fi
    for arg in "$@"; do
      if [ "$arg" = "--draft=false" ]; then
        rm -f "$rel_dir/is_draft"
      fi
    done
    ;;
  download)
    tag="$1"; shift
    pattern=""
    dir="."
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --pattern) pattern="$2"; shift 2 ;;
        --dir) dir="$2"; shift 2 ;;
        *) shift ;;
      esac
    done
    src="$FAKE_GH_STORE/$tag/assets/$pattern"
    if [ ! -f "$src" ]; then
      echo "asset not found: $pattern" >&2
      exit 1
    fi
    mkdir -p "$dir"
    cp "$src" "$dir/$pattern"
    ;;
  upload)
    tag="$1"; shift
    rel_dir="$FAKE_GH_STORE/$tag/assets"
    if [ ! -d "$rel_dir" ]; then exit 1; fi
    for f in "$@"; do
      name="$(basename -- "$f")"
      if [ -f "$rel_dir/$name" ]; then
        echo "asset already exists: $name" >&2
        exit 1
      fi
      cp "$f" "$rel_dir/$name"
    done
    ;;
  *)
    echo "unexpected gh release subcommand: $sub" >&2
    exit 2
    ;;
esac
`);
      chmodSync(fakeGh, 0o755);

      const prepareWork = (name: string) => {
        const work = join(root, name);
        const runnerTemp = join(work, "runner-temp");
        mkdirSync(join(work, "release-assets/npm"), { recursive: true });
        mkdirSync(join(work, "release-assets/python"), { recursive: true });
        mkdirSync(join(work, "release-assets/crates"), { recursive: true });
        mkdirSync(join(work, "release-meta/receipts"), { recursive: true });
        mkdirSync(runnerTemp, { recursive: true });
        writeFileSync(join(work, "release-assets/npm/parley-vous-0.4.0.tgz"), "npm-tarball-bytes-v040\n");
        writeFileSync(join(work, "release-assets/npm/SHA256SUMS"), "1111  parley-vous-0.4.0.tgz\n");
        writeFileSync(join(work, "release-assets/npm/release-report.json"), '{"pkg":"npm"}\n');
        writeFileSync(join(work, "release-assets/python/parley_vous-0.4.0-py3-none-any.whl"), "wheel-bytes-v040\n");
        writeFileSync(join(work, "release-assets/python/SHA256SUMS"), "2222  parley_vous-0.4.0-py3-none-any.whl\n");
        writeFileSync(join(work, "release-assets/python/release-report.json"), '{"pkg":"py"}\n');
        writeFileSync(join(work, "release-assets/crates/parley-vous-core-0.4.0.crate"), "crate-core-bytes\n");
        writeFileSync(join(work, "release-assets/crates/SHA256SUMS"), "3333  parley-vous-core-0.4.0.crate\n");
        writeFileSync(join(work, "release-meta/artifacts.json"), '{"artifacts":[]}\n');
        writeFileSync(join(work, "release-meta/verdict.json"), '{"status":"complete"}\n');
        writeFileSync(join(work, "release-meta/receipts/npm.json"), '{"surface":"npm"}\n');
        writeFileSync(join(runnerTemp, "release-notes.md"), "Release v0.4.0\n");
        return { work, runnerTemp };
      };

      const runStep = (work: string, runnerTemp: string) => {
        writeFileSync(logFile, "");
        const r = Bun.spawnSync({
          cmd: ["bash", "-c", script],
          cwd: work,
          env: {
            ...process.env,
            PATH: `${fakeBin}:${process.env.PATH ?? ""}`,
            RUNNER_TEMP: runnerTemp,
            FAKE_GH_STORE: store,
            FAKE_GH_LOG: logFile,
            VERSION: "0.4.0",
            NPM_TARBALL: "parley-vous-0.4.0.tgz",
            PY_WHEEL: "parley_vous-0.4.0-py3-none-any.whl",
          },
          stdout: "pipe",
          stderr: "pipe",
        });
        return {
          code: r.exitCode,
          out: r.stdout.toString(),
          err: r.stderr.toString(),
          calls: readFileSync(logFile, "utf8").split("\n").filter(Boolean),
        };
      };

      // (a) Fresh release: creates release and uploads all assets without --clobber.
      const runA = prepareWork("run-a");
      const resA = runStep(runA.work, runA.runnerTemp);
      expect(resA.code, resA.err + resA.out).toBe(0);
      expect(resA.calls.some((c) => c.startsWith("release create v0.4.0"))).toBe(true);
      expect(resA.calls.some((c) => c.startsWith("release upload v0.4.0"))).toBe(true);
      expect(resA.calls.some((c) => c.includes("--clobber"))).toBe(false);
      const uploadedNames = readdirSync(join(store, "v0.4.0/assets")).sort();
      expect(uploadedNames).toContain("parley-vous-0.4.0.tgz");
      expect(uploadedNames).toContain("parley_vous-0.4.0-py3-none-any.whl");
      expect(uploadedNames).toContain("artifacts.json");
      expect(uploadedNames).toContain("verdict.json");
      expect(uploadedNames).toContain("npm.json");

      // (b1) Re-run when all assets already match byte-for-byte: downloads + compares, skips upload entirely.
      const runB1 = prepareWork("run-b1");
      const resB1 = runStep(runB1.work, runB1.runnerTemp);
      expect(resB1.code, resB1.err + resB1.out).toBe(0);
      expect(resB1.calls.some((c) => c.startsWith("release create"))).toBe(false);
      expect(resB1.calls.some((c) => c.startsWith("release download v0.4.0"))).toBe(true);
      expect(resB1.calls.some((c) => c.startsWith("release upload"))).toBe(false);

      // (b2) Partial existing release: identical assets skipped, only missing asset uploaded without --clobber.
      rmSync(join(store, "v0.4.0/assets/verdict.json"));
      const runB2 = prepareWork("run-b2");
      const resB2 = runStep(runB2.work, runB2.runnerTemp);
      expect(resB2.code, resB2.err + resB2.out).toBe(0);
      const uploadCallsB2 = resB2.calls.filter((c) => c.startsWith("release upload v0.4.0"));
      expect(uploadCallsB2).toHaveLength(1);
      expect(uploadCallsB2[0]).toContain("verdict.json");
      expect(uploadCallsB2[0]).not.toContain("parley-vous-0.4.0.tgz");

      // (c) Differing bytes on an existing asset: fails closed with exit non-zero and never calls gh release upload.
      writeFileSync(join(store, "v0.4.0/assets/parley-vous-0.4.0.tgz"), "TAMPERED-npm-tarball-bytes\n");
      rmSync(join(store, "v0.4.0/assets/verdict.json"));
      const runC = prepareWork("run-c");
      const resC = runStep(runC.work, runC.runnerTemp);
      expect(resC.code).not.toBe(0);
      expect(resC.err).toContain("::error::");
      expect(resC.err).toContain("parley-vous-0.4.0.tgz");
      expect(resC.calls.some((c) => c.startsWith("release upload"))).toBe(false);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  test("REL-8e: github-release creates a draft, uploads all assets, and publishes only after assets are attached so immutable releases never 422 (#856)", () => {
    const w = workflow("release-lockstep.yml");
    const step = w.jobs["github-release"]!.steps.find((s) => s.name === "Create GitHub release");
    expect(step?.run, "github-release missing Create GitHub release step").toBeDefined();
    const script = step!.run!;

    const root = mkdtempSync(join(tmpdir(), "parley-gh-immutable-release-"));
    try {
      const fakeBin = join(root, "bin");
      const store = join(root, "store");
      const logFile = join(root, "gh.log");
      mkdirSync(fakeBin, { recursive: true });
      mkdirSync(store, { recursive: true });

      // Fake `gh` CLI enforcing GitHub Immutable Releases semantics:
      // - non-draft `release create` or `release edit --draft=false` locks the release immutable;
      // - `release upload` against a published immutable release fails with HTTP 422;
      // - `release view --json ...` emits real JSON so jq expressions are exercised verbatim.
      const fakeGh = join(fakeBin, "gh");
      writeFileSync(fakeGh, `#!/usr/bin/env bash
set -euo pipefail
printf '%s\\n' "$*" >> "$FAKE_GH_LOG"
for arg in "$@"; do
  if [ "$arg" = "--clobber" ]; then
    echo "FORBIDDEN --clobber passed to gh" >&2
    exit 99
  fi
done
if [ "$1" != "release" ]; then
  echo "unexpected gh command: $*" >&2
  exit 2
fi
sub="$2"; shift 2
case "$sub" in
  view)
    tag="$1"; shift
    rel_dir="$FAKE_GH_STORE/$tag"
    jq_filter=""
    json_fields=""
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --json) json_fields="$2"; shift 2 ;;
        --jq) jq_filter="$2"; shift 2 ;;
        *) shift ;;
      esac
    done
    if [ -n "$json_fields" ]; then
      IFS=',' read -r -a _fields <<< "$json_fields"
      for _f in "\${_fields[@]}"; do
        case "$_f" in
          isDraft|isImmutable|assets) ;;
          *) echo "Unknown JSON field: \"$_f\"" >&2; exit 1 ;;
        esac
      done
    fi
    if [ -n "\${FAKE_GH_VIEW_FAIL_STDERR:-}" ]; then
      printf '%s\\n' "$FAKE_GH_VIEW_FAIL_STDERR" >&2
      exit 1
    fi
    if [ -n "\${FAKE_GH_VIEW_STDOUT_MODE:-}" ]; then
      case "$FAKE_GH_VIEW_STDOUT_MODE" in
        empty) exit 0 ;;
        malformed) printf '{not-json\\n'; exit 0 ;;
      esac
    fi
    if [ ! -d "$rel_dir" ]; then
      echo "release not found" >&2
      exit 1
    fi
    is_draft="false"
    is_immutable="true"
    if [ -f "$rel_dir/is_draft" ]; then
      is_draft="true"
      is_immutable="false"
    fi
    if [ -n "$json_fields" ]; then
      shopt -s nullglob
      names=()
      for f in "$rel_dir/assets"/*; do
        [ -f "$f" ] || continue
        names+=("$(basename -- "$f")")
      done
      if [ "\${#names[@]}" -gt 0 ]; then
        assets_json="$(printf '%s\\n' "\${names[@]}" | jq -Rsc 'split("\\n")[:-1] | map({name: .})')"
      else
        assets_json="[]"
      fi
      payload="$(jq -nc --argjson d "$is_draft" --argjson i "$is_immutable" --argjson a "$assets_json" '{isDraft: $d, isImmutable: $i, assets: $a}')"
      if [ -n "$jq_filter" ]; then
        jq -r "$jq_filter" <<< "$payload"
      else
        printf '%s\\n' "$payload"
      fi
    fi
    ;;
  create)
    tag="$1"; shift
    rel_dir="$FAKE_GH_STORE/$tag"
    if [ -d "$rel_dir" ]; then
      echo "HTTP 422: release already exists for $tag" >&2
      exit 1
    fi
    mkdir -p "$rel_dir/assets"
    draft="false"
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --draft) draft="true"; shift ;;
        --title|--notes-file) shift 2 ;;
        --verify-tag) shift ;;
        *) shift ;;
      esac
    done
    if [ "$draft" = "true" ]; then
      touch "$rel_dir/is_draft"
    fi
    ;;
  edit)
    tag="$1"; shift
    rel_dir="$FAKE_GH_STORE/$tag"
    if [ ! -d "$rel_dir" ]; then exit 1; fi
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --draft=false)
          rm -f "$rel_dir/is_draft"
          shift
          ;;
        *) shift ;;
      esac
    done
    ;;
  download)
    tag="$1"; shift
    pattern=""
    dir="."
    while [ "$#" -gt 0 ]; do
      case "$1" in
        --pattern) pattern="$2"; shift 2 ;;
        --dir) dir="$2"; shift 2 ;;
        *) shift ;;
      esac
    done
    src="$FAKE_GH_STORE/$tag/assets/$pattern"
    if [ ! -f "$src" ]; then
      echo "asset not found: $pattern" >&2
      exit 1
    fi
    mkdir -p "$dir"
    cp "$src" "$dir/$pattern"
    ;;
  upload)
    tag="$1"; shift
    rel_dir="$FAKE_GH_STORE/$tag"
    if [ ! -d "$rel_dir/assets" ]; then exit 1; fi
    if [ ! -f "$rel_dir/is_draft" ]; then
      echo "HTTP 422: Cannot upload assets to an immutable release." >&2
      exit 1
    fi
    for f in "$@"; do
      name="$(basename -- "$f")"
      if [ -f "$rel_dir/assets/$name" ]; then
        echo "asset already exists: $name" >&2
        exit 1
      fi
      cp "$f" "$rel_dir/assets/$name"
    done
    ;;
  *)
    echo "unexpected gh release subcommand: $sub" >&2
    exit 2
    ;;
esac
`);
      chmodSync(fakeGh, 0o755);

      const prepareWork = (name: string) => {
        const work = join(root, name);
        const runnerTemp = join(work, "runner-temp");
        mkdirSync(join(work, "release-assets/npm"), { recursive: true });
        mkdirSync(join(work, "release-assets/python"), { recursive: true });
        mkdirSync(join(work, "release-assets/crates"), { recursive: true });
        mkdirSync(join(work, "release-meta/receipts"), { recursive: true });
        mkdirSync(runnerTemp, { recursive: true });
        writeFileSync(join(work, "release-assets/npm/parley-vous-0.5.0.tgz"), "npm-tarball-bytes-v050\n");
        writeFileSync(join(work, "release-assets/npm/SHA256SUMS"), "1111  parley-vous-0.5.0.tgz\n");
        writeFileSync(join(work, "release-assets/npm/release-report.json"), '{"pkg":"npm"}\n');
        writeFileSync(join(work, "release-assets/python/parley_vous-0.5.0-py3-none-any.whl"), "wheel-bytes-v050\n");
        writeFileSync(join(work, "release-assets/python/SHA256SUMS"), "2222  parley_vous-0.5.0-py3-none-any.whl\n");
        writeFileSync(join(work, "release-assets/python/release-report.json"), '{"pkg":"py"}\n');
        writeFileSync(join(work, "release-assets/crates/parley-vous-core-0.5.0.crate"), "crate-core-bytes\n");
        writeFileSync(join(work, "release-assets/crates/SHA256SUMS"), "3333  parley-vous-core-0.5.0.crate\n");
        writeFileSync(join(work, "release-meta/artifacts.json"), '{"artifacts":[]}\n');
        writeFileSync(join(work, "release-meta/verdict.json"), '{"status":"complete"}\n');
        writeFileSync(join(work, "release-meta/receipts/npm.json"), '{"surface":"npm"}\n');
        writeFileSync(join(runnerTemp, "release-notes.md"), "Release v0.5.0\n");
        return { work, runnerTemp };
      };

      const runStep = (work: string, runnerTemp: string, extraEnv: Record<string, string> = {}) => {
        writeFileSync(logFile, "");
        const r = Bun.spawnSync({
          cmd: ["bash", "-c", script],
          cwd: work,
          env: {
            ...process.env,
            PATH: `${fakeBin}:${process.env.PATH ?? ""}`,
            RUNNER_TEMP: runnerTemp,
            FAKE_GH_STORE: store,
            FAKE_GH_LOG: logFile,
            VERSION: "0.5.0",
            NPM_TARBALL: "parley-vous-0.5.0.tgz",
            PY_WHEEL: "parley_vous-0.5.0-py3-none-any.whl",
            ...extraEnv,
          },
          stdout: "pipe",
          stderr: "pipe",
        });
        return {
          code: r.exitCode,
          out: r.stdout.toString(),
          err: r.stderr.toString(),
          calls: readFileSync(logFile, "utf8").split("\n").filter(Boolean),
        };
      };

      // (a) Fresh release on an immutable-releases repo: creates draft -> uploads all assets -> publishes (--draft=false).
      const runA = prepareWork("run-a");
      const resA = runStep(runA.work, runA.runnerTemp);
      expect(resA.code, resA.err + resA.out).toBe(0);
      const createIdx = resA.calls.findIndex((c) => c.startsWith("release create v0.5.0") && c.includes("--draft"));
      const uploadIdx = resA.calls.findIndex((c) => c.startsWith("release upload v0.5.0"));
      const editIdx = resA.calls.findIndex((c) => c.startsWith("release edit v0.5.0") && c.includes("--draft=false"));
      expect(createIdx, "must create release as draft first").toBeGreaterThanOrEqual(0);
      expect(uploadIdx, "must upload assets while release is still a draft").toBeGreaterThan(createIdx);
      expect(editIdx, "must publish draft only after assets are uploaded").toBeGreaterThan(uploadIdx);
      expect(existsSync(join(store, "v0.5.0/is_draft")), "release must be published (no longer draft)").toBe(false);
      expect(readdirSync(join(store, "v0.5.0/assets"))).toContain("parley-vous-0.5.0.tgz");
      expect(readdirSync(join(store, "v0.5.0/assets"))).toContain("verdict.json");

      // (b1) Re-run on an already-published immutable release with all identical assets: succeeds without upload or edit.
      const runB1 = prepareWork("run-b1");
      const resB1 = runStep(runB1.work, runB1.runnerTemp);
      expect(resB1.code, resB1.err + resB1.out).toBe(0);
      expect(resB1.calls.some((c) => c.startsWith("release upload"))).toBe(false);
      expect(resB1.calls.some((c) => c.startsWith("release edit"))).toBe(false);

      // (b2) Published immutable release missing an asset: fails closed with diagnostic before calling upload.
      rmSync(join(store, "v0.5.0/assets/verdict.json"));
      const runB2 = prepareWork("run-b2");
      const resB2 = runStep(runB2.work, runB2.runnerTemp);
      expect(resB2.code).not.toBe(0);
      expect(resB2.err).toContain("::error::");
      expect(resB2.err).toContain("immutable");
      expect(resB2.err).toContain("verdict.json");
      expect(resB2.calls.some((c) => c.startsWith("release upload"))).toBe(false);

      // (b3) Interrupted partial draft release: uploads only missing asset and then publishes draft.
      writeFileSync(join(store, "v0.5.0/is_draft"), "");
      const runB3 = prepareWork("run-b3");
      const resB3 = runStep(runB3.work, runB3.runnerTemp);
      expect(resB3.code, resB3.err + resB3.out).toBe(0);
      const uploadCallsB3 = resB3.calls.filter((c) => c.startsWith("release upload v0.5.0"));
      expect(uploadCallsB3).toHaveLength(1);
      expect(uploadCallsB3[0]).toContain("verdict.json");
      expect(uploadCallsB3[0]).not.toContain("parley-vous-0.5.0.tgz");
      expect(resB3.calls.some((c) => c.startsWith("release edit v0.5.0") && c.includes("--draft=false"))).toBe(true);
      expect(existsSync(join(store, "v0.5.0/is_draft"))).toBe(false);

      // (c) Draft release with tampered asset bytes: fails closed, never uploads or publishes draft.
      writeFileSync(join(store, "v0.5.0/is_draft"), "");
      writeFileSync(join(store, "v0.5.0/assets/parley-vous-0.5.0.tgz"), "TAMPERED\n");
      const runC = prepareWork("run-c");
      const resC = runStep(runC.work, runC.runnerTemp);
      expect(resC.code).not.toBe(0);
      expect(resC.err).toContain("::error::");
      expect(resC.err).toContain("parley-vous-0.5.0.tgz");
      expect(resC.calls.some((c) => c.startsWith("release upload"))).toBe(false);
      expect(resC.calls.some((c) => c.startsWith("release edit"))).toBe(false);
      expect(existsSync(join(store, "v0.5.0/is_draft")), "failed check must leave draft unpublished").toBe(true);

      // (d) Complete draft resume (all assets already uploaded while draft): skips upload, publishes draft.
      writeFileSync(join(store, "v0.5.0/assets/parley-vous-0.5.0.tgz"), "npm-tarball-bytes-v050\n");
      const runD = prepareWork("run-d");
      const resD = runStep(runD.work, runD.runnerTemp);
      expect(resD.code, resD.err + resD.out).toBe(0);
      expect(resD.calls.some((c) => c.startsWith("release create"))).toBe(false);
      expect(resD.calls.some((c) => c.startsWith("release upload"))).toBe(false);
      expect(resD.calls.some((c) => c.startsWith("release edit v0.5.0") && c.includes("--draft=false"))).toBe(true);
      expect(existsSync(join(store, "v0.5.0/is_draft"))).toBe(false);

      // (e) Published immutable release with tampered asset bytes: fails closed with 0 upload and 0 edit.
      writeFileSync(join(store, "v0.5.0/assets/parley-vous-0.5.0.tgz"), "TAMPERED\n");
      const runE = prepareWork("run-e");
      const resE = runStep(runE.work, runE.runnerTemp);
      expect(resE.code).not.toBe(0);
      expect(resE.err).toContain("::error::");
      expect(resE.err).toContain("parley-vous-0.5.0.tgz");
      expect(resE.calls.some((c) => c.startsWith("release upload"))).toBe(false);
      expect(resE.calls.some((c) => c.startsWith("release edit"))).toBe(false);

      // (f) Non-404 gh release view failure (e.g. HTTP 502): fails closed without creating a duplicate draft.
      const runF = prepareWork("run-f");
      const resF = runStep(runF.work, runF.runnerTemp, {
        FAKE_GH_VIEW_FAIL_STDERR: "HTTP 502: Bad Gateway",
      });
      expect(resF.code).not.toBe(0);
      expect(resF.err).toContain("HTTP 502: Bad Gateway");
      expect(resF.err).toContain("::error::");
      expect(resF.calls.some((c) => c.startsWith("release create"))).toBe(false);
      expect(resF.calls.some((c) => c.startsWith("release upload"))).toBe(false);
      expect(resF.calls.some((c) => c.startsWith("release edit"))).toBe(false);

      // (g) Empty or malformed stdout from exit-0 gh release view: fails closed with 0 create/upload/edit.
      for (const mode of ["empty", "malformed"] as const) {
        const runG = prepareWork(`run-g-${mode}`);
        const resG = runStep(runG.work, runG.runnerTemp, { FAKE_GH_VIEW_STDOUT_MODE: mode });
        expect(resG.code, `mode=${mode}`).not.toBe(0);
        expect(resG.err, `mode=${mode}`).toContain("::error::");
        expect(resG.calls.some((c) => c.startsWith("release create"))).toBe(false);
        expect(resG.calls.some((c) => c.startsWith("release upload"))).toBe(false);
        expect(resG.calls.some((c) => c.startsWith("release edit"))).toBe(false);
      }
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  }, 15_000);

  test("REL-8d: gate package.json/sync-schemas steps and build-npm manifest dry-run step execute and fail closed on defects (#806)", () => {
    const w = workflow("release-lockstep.yml");
    const pkgStep = w.jobs.gate!.steps.find((s) => (s.run ?? "").includes("publishConfig"));
    const syncStep = w.jobs.gate!.steps.find((s) => (s.run ?? "").includes("sync-schemas"));
    const dryRunStep = w.jobs["build-npm"]!.steps.find((s) => (s.run ?? "").includes("publish --dry-run"));
    expect(pkgStep, "gate missing package.json required-field step").toBeDefined();
    expect(syncStep, "gate missing sync-schemas freshness step").toBeDefined();
    expect(dryRunStep, "build-npm missing npm publish --dry-run step").toBeDefined();

    const root = mkdtempSync(join(tmpdir(), "parley-release-sanity-steps-"));
    try {
      // 1. package.json required-field step
      const pkgCheck = (manifestObj: Record<string, unknown>) => {
        const dir = join(root, `pkg-${Math.random().toString(36).slice(2)}`);
        mkdirSync(join(dir, "packages/parley-vous"), { recursive: true });
        writeFileSync(join(dir, "packages/parley-vous/package.json"), JSON.stringify(manifestObj, null, 2));
        return Bun.spawnSync({ cmd: ["bash", "-c", pkgStep!.run!], cwd: dir, stdout: "pipe", stderr: "pipe" });
      };
      const goodManifest = {
        name: "parley-vous",
        version: "0.4.0",
        description: "desc",
        license: "Apache-2.0",
        repository: { type: "git", url: "https://example.test/repo.git" },
        files: ["src"],
        engines: { bun: ">=1.2.5" },
        publishConfig: { access: "public" },
      };
      expect(pkgCheck(goodManifest).exitCode).toBe(0);
      expect(pkgCheck({ ...goodManifest, license: "" }).exitCode).not.toBe(0);
      expect(pkgCheck({ ...goodManifest, files: [] }).exitCode).not.toBe(0);
      expect(pkgCheck({ ...goodManifest, publishConfig: { access: "restricted" } }).exitCode).not.toBe(0);
      expect(pkgCheck({ ...goodManifest, dependencies: { foo: "workspace:*" } }).exitCode).not.toBe(0);

      // 2. sync-schemas freshness step in an isolated git repo
      const cleanEnv: NodeJS.ProcessEnv = { ...process.env };
      for (const k of ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"]) delete cleanEnv[k];
      const gitRun = (cwd: string, ...args: string[]) => {
        const r = spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", ...args], { cwd, env: cleanEnv, encoding: "utf8" });
        if (r.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${r.stderr}`);
      };
      const syncRepo = join(root, "sync-repo");
      const syncTemp = join(root, "sync-temp");
      mkdirSync(join(syncRepo, "schemas"), { recursive: true });
      mkdirSync(join(syncRepo, "packages/parley-vous/scripts"), { recursive: true });
      mkdirSync(join(syncRepo, "packages/parley-vous/src"), { recursive: true });
      mkdirSync(syncTemp, { recursive: true });
      writeFileSync(join(syncRepo, "schemas/parley-vous.error.schema.json"), readFileSync("schemas/parley-vous.error.schema.json"));
      writeFileSync(join(syncRepo, "packages/parley-vous/scripts/sync-schemas.ts"), readFileSync("packages/parley-vous/scripts/sync-schemas.ts"));
      writeFileSync(join(syncRepo, "packages/parley-vous/package.json"), JSON.stringify({ name: "parley-vous", scripts: { "sync-schemas": "bun run scripts/sync-schemas.ts" } }));
      gitRun(syncRepo, "init", "-q", "-b", "main");
      gitRun(syncRepo, "add", ".");
      gitRun(syncRepo, "commit", "-q", "-m", "init");
      // Generate fresh src/schemas.ts and commit it.
      const gen = Bun.spawnSync({ cmd: ["bun", "run", "sync-schemas"], cwd: join(syncRepo, "packages/parley-vous"), env: cleanEnv, stdout: "pipe", stderr: "pipe" });
      expect(gen.exitCode, gen.stderr.toString()).toBe(0);
      gitRun(syncRepo, "add", "packages/parley-vous/src/schemas.ts");
      gitRun(syncRepo, "commit", "-q", "-m", "sync schemas");

      const freshRes = Bun.spawnSync({ cmd: ["bash", "-c", syncStep!.run!], cwd: syncRepo, env: { ...cleanEnv, RUNNER_TEMP: syncTemp }, stdout: "pipe", stderr: "pipe" });
      expect(freshRes.exitCode, freshRes.stderr.toString()).toBe(0);

      // Corrupt src/schemas.ts (stale bundle) and confirm the step fails closed.
      writeFileSync(join(syncRepo, "packages/parley-vous/src/schemas.ts"), readFileSync(join(syncRepo, "packages/parley-vous/src/schemas.ts"), "utf8").replace("parley-vous.error", "parley-vous.stale"));
      const staleRes = Bun.spawnSync({ cmd: ["bash", "-c", syncStep!.run!], cwd: syncRepo, env: { ...cleanEnv, RUNNER_TEMP: syncTemp }, stdout: "pipe", stderr: "pipe" });
      expect(staleRes.exitCode).not.toBe(0);
      expect(staleRes.stderr.toString()).toContain("::error::");

      // 3. npm publish --dry-run manifest-rewrite step against a fake npx shim
      const fakeBin = join(root, "npx-bin");
      const npxWork = join(root, "npx-work");
      const npxTemp = join(root, "npx-temp");
      mkdirSync(fakeBin, { recursive: true });
      mkdirSync(join(npxWork, "packages/parley-vous"), { recursive: true });
      mkdirSync(npxTemp, { recursive: true });
      const fakeNpx = join(fakeBin, "npx");
      writeFileSync(fakeNpx, `#!/usr/bin/env bash
printf '%s\\n' "$FAKE_NPX_OUTPUT"
exit "$FAKE_NPX_EXIT"
`);
      chmodSync(fakeNpx, 0o755);
      const runDryRun = (output: string, exitCode: number) => Bun.spawnSync({
        cmd: ["bash", "-c", dryRunStep!.run!],
        cwd: npxWork,
        env: { ...process.env, PATH: `${fakeBin}:${process.env.PATH ?? ""}`, RUNNER_TEMP: npxTemp, FAKE_NPX_OUTPUT: output, FAKE_NPX_EXIT: String(exitCode) },
        stdout: "pipe",
        stderr: "pipe",
      });
      expect(runDryRun("npm notice Publishing to https://registry.npmjs.org/", 0).exitCode).toBe(0);
      expect(runDryRun("npm error 403 You cannot publish over the previously published versions: 0.4.0.", 1).exitCode).toBe(0);
      expect(runDryRun("npm warn publish auto-corrected some errors in your package.json", 0).exitCode).not.toBe(0);
      expect(runDryRun("npm warn publish bin entry was removed", 0).exitCode).not.toBe(0);
      expect(runDryRun("npm error E401 Unauthorized", 1).exitCode).not.toBe(0);
    } finally {
      rmSync(root, { recursive: true, force: true });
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

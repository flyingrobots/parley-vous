import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const SYNC_SCRIPT = resolve(import.meta.dir, "../scripts/sync-schemas.ts");
const SAMPLE_SCHEMA = readFileSync(resolve(import.meta.dir, "../../../schemas/parley-vous.error.schema.json"));

const GIT_ENV_KEYS = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"] as const;

function cleanGitEnv(): NodeJS.ProcessEnv {
  const env = { ...process.env };
  for (const key of GIT_ENV_KEYS) delete env[key];
  return env;
}

function git(cwd: string, ...args: string[]): string {
  const r = spawnSync(
    "git",
    ["-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", ...args],
    { cwd, encoding: "utf8", env: cleanGitEnv() },
  );
  if (r.status !== 0) {
    throw new Error(`git ${args.join(" ")} failed (${String(r.status)}): ${r.stderr}${r.stdout}`);
  }
  return r.stdout.trim();
}

function sha256(bytes: Buffer): string {
  return createHash("sha256").update(bytes).digest("hex");
}

function readSchemaSource(filePath: string): { commit: string; files: Record<string, string> } {
  const text = readFileSync(filePath, "utf8");
  const match = text.match(/^export const SCHEMA_SOURCE = \{ commit: ("[^"]*"), files: (\{[\s\S]*?\}) \} as const;$/m);
  if (!match) throw new Error(`no SCHEMA_SOURCE found in ${filePath}`);
  return {
    commit: JSON.parse(match[1]!) as string,
    files: JSON.parse(match[2]!) as Record<string, string>,
  };
}

function withFixtureRepo(fn: (ctx: { root: string; pkgDir: string; schemasTs: string; schemaPath: string }) => void): void {
  const root = mkdtempSync(join(tmpdir(), "parley-vous-sync-provenance-"));
  try {
    const schemasDir = join(root, "schemas");
    const pkgDir = join(root, "packages", "parley-vous");
    const scriptsDir = join(pkgDir, "scripts");
    const srcDir = join(pkgDir, "src");
    mkdirSync(schemasDir, { recursive: true });
    mkdirSync(scriptsDir, { recursive: true });
    mkdirSync(srcDir, { recursive: true });

    const schemaPath = join(schemasDir, "parley-vous.error.schema.json");
    writeFileSync(schemaPath, SAMPLE_SCHEMA);
    writeFileSync(join(scriptsDir, "sync-schemas.ts"), readFileSync(SYNC_SCRIPT));

    git(root, "init", "-q", "-b", "main");
    git(root, "add", "schemas/parley-vous.error.schema.json");
    git(root, "commit", "-q", "-m", "initial schema");

    fn({ root, pkgDir, schemasTs: join(srcDir, "schemas.ts"), schemaPath });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function runSync(pkgDir: string) {
  return Bun.spawnSync({
    cmd: ["bun", "run", "scripts/sync-schemas.ts"],
    cwd: pkgDir,
    env: cleanGitEnv(),
    stdout: "pipe",
    stderr: "pipe",
  });
}

describe("sync-schemas provenance (flyingrobots/parley-vous#495)", () => {
  test("clean source emits fingerprints that match the recorded Git commit", () => {
    withFixtureRepo(({ root, pkgDir, schemasTs }) => {
      const head = git(root, "rev-parse", "HEAD");
      const r = runSync(pkgDir);
      expect([r.exitCode, r.stderr.toString()]).toEqual([0, ""]);
      expect(JSON.parse(r.stdout.toString())).toEqual({ event: "sync-schemas", commit: head, files: 1 });

      const source = readSchemaSource(schemasTs);
      expect(source.commit).toBe(head);
      for (const [file, digest] of Object.entries(source.files)) {
        const committed = spawnSync("git", ["-C", root, "show", `${source.commit}:schemas/${file}`], { env: cleanGitEnv() });
        expect(committed.status, file).toBe(0);
        expect(digest, file).toBe(sha256(committed.stdout));
      }
    });
  });

  test("refuses before writing output when a tracked schema is modified in the working tree", () => {
    withFixtureRepo(({ root, pkgDir, schemasTs, schemaPath }) => {
      expect(runSync(pkgDir).exitCode).toBe(0);
      const before = readFileSync(schemasTs, "utf8");

      const doc = JSON.parse(readFileSync(schemaPath, "utf8")) as Record<string, unknown>;
      doc.description = "uncommitted draft modification";
      writeFileSync(schemaPath, JSON.stringify(doc, null, 2) + "\n");

      const r = runSync(pkgDir);
      expect(r.exitCode).not.toBe(0);
      expect(r.stderr.toString()).toContain("schemas/");
      expect(readFileSync(schemasTs, "utf8")).toBe(before);

      // Even after staging, until committed, sync still refuses before writing.
      git(root, "add", "schemas/parley-vous.error.schema.json");
      const staged = runSync(pkgDir);
      expect(staged.exitCode).not.toBe(0);
      expect(staged.stderr.toString()).toContain("schemas/");
      expect(readFileSync(schemasTs, "utf8")).toBe(before);
    });
  });

  test("refuses before writing output when an untracked schema file exists under schemas/", () => {
    withFixtureRepo(({ root, pkgDir, schemasTs }) => {
      expect(runSync(pkgDir).exitCode).toBe(0);
      const before = readFileSync(schemasTs, "utf8");

      const extraPath = join(root, "schemas", "parley-vous.extra.schema.json");
      writeFileSync(extraPath, SAMPLE_SCHEMA);

      const r = runSync(pkgDir);
      expect(r.exitCode).not.toBe(0);
      expect(r.stderr.toString()).toContain("schemas/");
      expect(readFileSync(schemasTs, "utf8")).toBe(before);
    });
  });
});

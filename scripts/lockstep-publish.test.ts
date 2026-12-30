import { afterEach, describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  buildArtifactManifest,
  LOCKSTEP_SURFACES,
  loadArtifactManifest,
  runLockstepPublish,
  runVerifyOnly,
  verifyLocalArtifacts,
  type ArtifactManifest,
  type ObservedVersion,
  type PublicationReceipt,
  type RegistryAdapter,
} from "./lockstep-publish.ts";

const tempDirs: string[] = [];
function makeTmp(prefix: string): string {
  const dir = mkdtempSync(join(tmpdir(), prefix));
  tempDirs.push(dir);
  return dir;
}

afterEach(() => {
  while (tempDirs.length > 0) {
    const dir = tempDirs.pop()!;
    rmSync(dir, { recursive: true, force: true });
  }
});

function stageArtifacts(dir: string, version = "0.4.0"): { artifactsDir: string; manifest: ArtifactManifest } {
  const artifactsDir = join(dir, "artifacts");
  mkdirSync(join(artifactsDir, "npm"), { recursive: true });
  mkdirSync(join(artifactsDir, "python"), { recursive: true });
  mkdirSync(join(artifactsDir, "crates"), { recursive: true });

  const npmFile = join(artifactsDir, "npm", `parley-vous-${version}.tgz`);
  const pyFile = join(artifactsDir, "python", `parley_vous-${version}-py3-none-any.whl`);
  const coreFile = join(artifactsDir, "crates", `parley-vous-core-${version}.crate`);
  const mainFile = join(artifactsDir, "crates", `parley-vous-${version}.crate`);
  const wesleyFile = join(artifactsDir, "crates", `wesley-parley-vous-${version}.crate`);

  writeFileSync(npmFile, `npm-artifact-${version}\n`);
  writeFileSync(pyFile, `py-artifact-${version}\n`);
  writeFileSync(coreFile, `crates-core-artifact-${version}\n`);
  writeFileSync(mainFile, `crates-main-artifact-${version}\n`);
  writeFileSync(wesleyFile, `crates-wesley-artifact-${version}\n`);

  const manifestPath = join(dir, "artifacts.json");
  const manifest = buildArtifactManifest({
    version,
    files: {
      "npm-parley-vous": npmFile,
      "pypi-parley-vous": pyFile,
      "crates-parley-vous-core": coreFile,
      "crates-parley-vous": mainFile,
      "crates-wesley-parley-vous": wesleyFile,
    },
    outPath: manifestPath,
    now: () => "2026-12-26T20:00:00.000Z",
  });
  return { artifactsDir, manifest: loadArtifactManifest(manifestPath) };
}

function createFakeRegistry(
  initial: Record<string, ObservedVersion> = {},
  options: { failPublish?: Set<string>; preflightFail?: string } = {},
): {
  adapter: RegistryAdapter;
  state: Map<string, ObservedVersion>;
  events: string[];
} {
  const state = new Map<string, ObservedVersion>(Object.entries(initial));
  const events: string[] = [];
  const adapter: RegistryAdapter = {
    async preflight(surface) {
      events.push(`preflight:${surface.id}`);
      if (options.preflightFail === surface.id) {
        return { ok: false, firstPublication: true, authMode: "missing", error: "missing auth" };
      }
      return { ok: true, firstPublication: !state.get(surface.id)?.published, authMode: "oidc" };
    },
    async inspect(surface) {
      events.push(`inspect:${surface.id}`);
      return state.get(surface.id) ?? { published: false };
    },
    async publish(entry) {
      events.push(`publish:${entry.id}`);
      if (options.failPublish?.has(entry.id)) {
        throw new Error(`injected failure for ${entry.id}`);
      }
      state.set(entry.id, { published: true, sha256: entry.sha256 });
    },
    async verify(entry) {
      events.push(`verify:${entry.id}`);
      return state.get(entry.id) ?? { published: false };
    },
  };
  return { adapter, state, events };
}

const readReceipt = (receiptsDir: string, id: string) =>
  JSON.parse(readFileSync(join(receiptsDir, `${id}.json`), "utf8")) as PublicationReceipt;

describe("lockstep-publish manifest and local verification", () => {
  test("records SHA-256 digests for all 5 surfaces and detects local tampering", () => {
    const dir = makeTmp("lockstep-manifest-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    expect(manifest.artifacts.map((a) => a.id)).toEqual(LOCKSTEP_SURFACES.map((s) => s.id));
    expect(verifyLocalArtifacts(manifest, artifactsDir)).toEqual([]);

    writeFileSync(join(artifactsDir, "npm", "parley-vous-0.4.0.tgz"), "tampered\n");
    const errors = verifyLocalArtifacts(manifest, artifactsDir);
    expect(errors).toHaveLength(1);
    expect(errors[0]).toContain("npm-parley-vous");
    expect(errors[0]).toContain("digest mismatch");
  });

  test("fails closed when preflight fails for any surface", async () => {
    const dir = makeTmp("lockstep-preflight-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const fake = createFakeRegistry({}, { preflightFail: "crates-parley-vous-core" });
    const res = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir: join(dir, "receipts"),
      verdictPath: join(dir, "verdict.json"),
      adapter: fake.adapter,
    });
    expect(res.exitCode).toBe(1);
    expect(res.verdict.status).toBe("incomplete");
    expect(fake.events.some((e) => e.startsWith("publish:"))).toBe(false);
  });
});

describe("lockstep-publish fault-injection and resume (#224)", () => {
  test("Run 1 fails at parley-vous-core, Run 2 resumes from same artifacts.json and declares complete", async () => {
    const dir = makeTmp("lockstep-fault-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receipts1 = join(dir, "receipts-run1");
    const verdict1 = join(dir, "verdict-run1.json");

    // Run 1: npm succeeds, PyPI succeeds, parley-vous-core fails.
    const fake1 = createFakeRegistry({}, { failPublish: new Set(["crates-parley-vous-core"]) });
    const run1 = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir: receipts1,
      verdictPath: verdict1,
      adapter: fake1.adapter,
      now: () => "2026-12-26T20:01:00.000Z",
    });

    expect(run1.exitCode).toBe(1);
    expect(run1.verdict.status).toBe("incomplete");
    expect(JSON.parse(readFileSync(verdict1, "utf8")).status).toBe("incomplete");
    expect(readReceipt(receipts1, "npm-parley-vous").status).toBe("published");
    expect(readReceipt(receipts1, "pypi-parley-vous").status).toBe("published");
    expect(readReceipt(receipts1, "crates-parley-vous-core").status).toBe("failed");
    // parley-vous MUST NOT be attempted before parley-vous-core is verified available.
    expect(fake1.events).not.toContain("publish:crates-parley-vous");

    // Run 2: resume against the same registry state and same immutable artifacts.json.
    const receipts2 = join(dir, "receipts-run2");
    const verdict2 = join(dir, "verdict-run2.json");
    const fake2 = createFakeRegistry(Object.fromEntries(fake1.state.entries()));
    const run2 = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir: receipts2,
      verdictPath: verdict2,
      adapter: fake2.adapter,
      now: () => "2026-12-26T20:02:00.000Z",
    });

    expect(run2.exitCode).toBe(0);
    expect(run2.verdict.status).toBe("complete");
    expect(run2.verdict.surfaces.every((s) => s.verified)).toBe(true);
    expect(JSON.parse(readFileSync(verdict2, "utf8")).status).toBe("complete");

    // Skipped npm & PyPI because their observed digests matched artifacts.json.
    expect(fake2.events).not.toContain("publish:npm-parley-vous");
    expect(fake2.events).not.toContain("publish:pypi-parley-vous");
    expect(readReceipt(receipts2, "npm-parley-vous").status).toBe("skipped_matching");
    expect(readReceipt(receipts2, "pypi-parley-vous").status).toBe("skipped_matching");

    // Published core and verified it BEFORE publishing parley-vous.
    const pubCoreIdx = fake2.events.indexOf("publish:crates-parley-vous-core");
    const verifyCoreIdx = fake2.events.indexOf("verify:crates-parley-vous-core");
    const pubMainIdx = fake2.events.indexOf("publish:crates-parley-vous");
    expect(pubCoreIdx).toBeGreaterThanOrEqual(0);
    expect(verifyCoreIdx).toBeGreaterThan(pubCoreIdx);
    expect(pubMainIdx).toBeGreaterThan(verifyCoreIdx);

    expect(readReceipt(receipts2, "crates-parley-vous-core").status).toBe("published");
    expect(readReceipt(receipts2, "crates-parley-vous").status).toBe("published");
  });

  test("Run 3 fails closed when an already-published version has a mismatched digest", async () => {
    const dir = makeTmp("lockstep-mismatch-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");

    const badDigest = "0".repeat(64);
    const fake = createFakeRegistry({
      "npm-parley-vous": { published: true, sha256: badDigest },
    });

    const run3 = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter: fake.adapter,
    });

    expect(run3.exitCode).toBe(1);
    expect(run3.verdict.status).toBe("incomplete");
    expect(readReceipt(receiptsDir, "npm-parley-vous").status).toBe("digest_mismatch");
    expect(readReceipt(receiptsDir, "npm-parley-vous").observedSha256).toBe(badDigest);
    // Must NOT skip or overwrite the mismatched version, and must NOT publish anything downstream.
    expect(fake.events.some((e) => e.startsWith("publish:"))).toBe(false);
    expect(fake.state.get("npm-parley-vous")?.sha256).toBe(badDigest);
  });

  test("verify-only declares complete only when all 5 surfaces match recorded digests", async () => {
    const dir = makeTmp("lockstep-verify-only-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const allPublished = Object.fromEntries(
      manifest.artifacts.map((a) => [a.id, { published: true, sha256: a.sha256 }]),
    );
    const fake = createFakeRegistry(allPublished);
    const ok = await runVerifyOnly({
      manifest,
      verdictPath: join(dir, "verdict-ok.json"),
      receiptsDir: join(dir, "receipts"),
      adapter: fake.adapter,
    });
    expect(ok.exitCode).toBe(0);
    expect(ok.verdict.status).toBe("complete");

    const missingOne = { ...allPublished };
    delete missingOne["crates-parley-vous"];
    const fakeMissing = createFakeRegistry(missingOne);
    const bad = await runVerifyOnly({
      manifest,
      verdictPath: join(dir, "verdict-bad.json"),
      adapter: fakeMissing.adapter,
    });
    expect(bad.exitCode).toBe(1);
    expect(bad.verdict.status).toBe("incomplete");
  });

  test("staged npm publish records status=staged without polling, skips re-staging, and completes after approval", async () => {
    const dir = makeTmp("lockstep-staged-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");

    // Adapter where npm stages instead of publishing immediately.
    const state = new Map<string, ObservedVersion>();
    const makeAdapter = () => {
      const events: string[] = [];
      const adapter: RegistryAdapter = {
        async preflight(surface) {
          events.push(`preflight:${surface.id}`);
          return { ok: true, firstPublication: !state.get(surface.id)?.published, authMode: "oidc" };
        },
        async inspect(surface) {
          events.push(`inspect:${surface.id}`);
          return state.get(surface.id) ?? { published: false };
        },
        async publish(entry) {
          events.push(`publish:${entry.id}`);
          if (entry.registry === "npm") return { staged: true };
          state.set(entry.id, { published: true, sha256: entry.sha256 });
        },
        async verify(entry) {
          events.push(`verify:${entry.id}`);
          return state.get(entry.id) ?? { published: false };
        },
      };
      return { adapter, events };
    };

    // Run 1: npm is staged awaiting approval; no immediate verify poll for npm.
    const a1 = makeAdapter();
    const run1 = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter: a1.adapter,
      now: () => "2026-12-26T20:05:00.000Z",
    });
    expect(run1.exitCode).toBe(1);
    expect(run1.verdict.status).toBe("incomplete");
    expect(readReceipt(receiptsDir, "npm-parley-vous").status).toBe("staged");
    expect(a1.events).toContain("publish:npm-parley-vous");
    expect(a1.events).not.toContain("verify:npm-parley-vous");
    expect(run1.errors.some((e) => e.includes("staged awaiting approval"))).toBe(true);

    // Run 2: still awaiting approval — must NOT re-stage or poll npm.
    const a2 = makeAdapter();
    const run2 = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter: a2.adapter,
      now: () => "2026-12-26T20:06:00.000Z",
    });
    expect(run2.exitCode).toBe(1);
    expect(run2.verdict.status).toBe("incomplete");
    expect(readReceipt(receiptsDir, "npm-parley-vous").status).toBe("staged");
    expect(a2.events).not.toContain("publish:npm-parley-vous");
    expect(a2.events).not.toContain("verify:npm-parley-vous");

    // Run 3: human approves staged npm package -> registry now serves exact digest -> complete.
    const npmEntry = manifest.artifacts.find((a) => a.id === "npm-parley-vous")!;
    state.set("npm-parley-vous", { published: true, sha256: npmEntry.sha256 });
    const a3 = makeAdapter();
    const run3 = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter: a3.adapter,
      now: () => "2026-12-26T20:07:00.000Z",
    });
    expect(run3.exitCode).toBe(0);
    expect(run3.verdict.status).toBe("complete");
    expect(readReceipt(receiptsDir, "npm-parley-vous").status).toBe("skipped_matching");
    expect(a3.events).not.toContain("publish:npm-parley-vous");
  });

  test("CLI manifest requires --crates-wesley and verify-local rejects legacy 4-surface manifests (R-9 / P-11)", () => {
    const dir = makeTmp("lockstep-cli-5surface-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.1");
    const manifestPath = join(dir, "artifacts-5.json");
    const missingWesleyCli = Bun.spawnSync({
      cmd: [
        "bun",
        "scripts/lockstep-publish.ts",
        "manifest",
        "--version", "0.4.1",
        "--npm", join(artifactsDir, "npm/parley-vous-0.4.1.tgz"),
        "--python", join(artifactsDir, "python/parley_vous-0.4.1-py3-none-any.whl"),
        "--crates-core", join(artifactsDir, "crates/parley-vous-core-0.4.1.crate"),
        "--crates-main", join(artifactsDir, "crates/parley-vous-0.4.1.crate"),
        "--out", manifestPath,
      ],
      stdout: "pipe",
      stderr: "pipe",
    });
    expect(missingWesleyCli.exitCode).toBe(2);

    const okManifestCli = Bun.spawnSync({
      cmd: [
        "bun",
        "scripts/lockstep-publish.ts",
        "manifest",
        "--version", "0.4.1",
        "--npm", join(artifactsDir, "npm/parley-vous-0.4.1.tgz"),
        "--python", join(artifactsDir, "python/parley_vous-0.4.1-py3-none-any.whl"),
        "--crates-core", join(artifactsDir, "crates/parley-vous-core-0.4.1.crate"),
        "--crates-main", join(artifactsDir, "crates/parley-vous-0.4.1.crate"),
        "--crates-wesley", join(artifactsDir, "crates/wesley-parley-vous-0.4.1.crate"),
        "--out", manifestPath,
      ],
      stdout: "pipe",
      stderr: "pipe",
    });
    expect(okManifestCli.exitCode, okManifestCli.stderr.toString()).toBe(0);

    const verifyOk = Bun.spawnSync({
      cmd: ["bun", "scripts/lockstep-publish.ts", "verify-local", "--manifest", manifestPath, "--artifacts-dir", artifactsDir],
      stdout: "pipe",
      stderr: "pipe",
    });
    expect(verifyOk.exitCode, verifyOk.stderr.toString()).toBe(0);

    const legacy4Path = join(dir, "artifacts-legacy4.json");
    writeFileSync(
      legacy4Path,
      JSON.stringify({
        ...manifest,
        artifacts: manifest.artifacts.filter((a) => a.id !== "crates-wesley-parley-vous"),
      }),
    );
    const verifyLegacy = Bun.spawnSync({
      cmd: ["bun", "scripts/lockstep-publish.ts", "verify-local", "--manifest", legacy4Path, "--artifacts-dir", artifactsDir],
      stdout: "pipe",
      stderr: "pipe",
    });
    expect(verifyLegacy.exitCode).toBe(1);
    expect(verifyLegacy.stderr.toString() + verifyLegacy.stdout.toString()).toContain("crates-wesley-parley-vous");
  });
});

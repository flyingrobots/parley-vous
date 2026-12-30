import { afterEach, describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  buildArtifactManifest,
  cratesSparseIndexUrl,
  createLiveAdapter,
  formatStepSummary,
  isTransientError,
  LOCKSTEP_SURFACES,
  loadArtifactManifest,
  runLockstepPublish,
  runVerifyOnly,
  verifyLocalArtifacts,
  type ArtifactManifest,
  type ObservedVersion,
  type PublicationReceipt,
  type RegistryAdapter,
  type RetryPolicy,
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

const NO_SLEEP_RETRY: RetryPolicy = {
  maxAttempts: 4,
  baseDelayMs: 1,
  maxDelayMs: 10,
  sleep: async () => {},
};

const jsonResponse = (status: number, body?: unknown, headers?: Record<string, string>): Response =>
  new Response(body === undefined ? "" : JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json", ...headers },
  });

describe("lockstep-publish resilient retries, staging resume, and verification (#805)", () => {
  test("live adapter retries transient HTTP 500, HTTP 429, and network errors in inspect and verify", async () => {
    const dir = makeTmp("lockstep-http-retry-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const cratesCore = manifest.artifacts.find((a) => a.id === "crates-parley-vous-core")!;

    let calls = 0;
    const sleepCalls: number[] = [];
    const adapter = createLiveAdapter({
      fetchImpl: async () => {
        calls++;
        if (calls === 1) return new Response("upstream error", { status: 500 });
        if (calls === 2) return new Response("rate limited", { status: 429, headers: { "retry-after": "0" } });
        if (calls === 3) throw new TypeError("fetch failed: ECONNRESET");
        return jsonResponse(200, { version: { checksum: cratesCore.sha256 } });
      },
      retryPolicy: {
        maxAttempts: 4,
        baseDelayMs: 5,
        maxDelayMs: 50,
        sleep: async (ms) => {
          sleepCalls.push(ms);
        },
      },
      verifyPoll: { attempts: 2, delayMs: 1, sleep: async () => {} },
    });

    const observed = await adapter.inspect(cratesCore, "0.4.0");
    expect(observed).toEqual({ published: true, sha256: cratesCore.sha256 });
    expect(calls).toBe(4);
    expect(sleepCalls).toEqual([5, 10, 20]);
  });

  test("live adapter does not retry permanent HTTP 403 errors", async () => {
    const dir = makeTmp("lockstep-http-403-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const cratesCore = manifest.artifacts.find((a) => a.id === "crates-parley-vous-core")!;

    let calls = 0;
    const adapter = createLiveAdapter({
      fetchImpl: async () => {
        calls++;
        return new Response("forbidden", { status: 403 });
      },
      retryPolicy: NO_SLEEP_RETRY,
    });

    await expect(adapter.inspect(cratesCore, "0.4.0")).rejects.toThrow(/HTTP 403/);
    expect(calls).toBe(1);
  });

  test("runLockstepPublish retries transient inspect and verify throws without losing receipts", async () => {
    const dir = makeTmp("lockstep-adapter-retry-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");

    const base = createFakeRegistry();
    let inspectFlakes = 0;
    let verifyFlakes = 0;
    const flakyAdapter: RegistryAdapter = {
      preflight: base.adapter.preflight,
      async inspect(surface, version) {
        if (surface.id === "pypi-parley-vous" && inspectFlakes < 2) {
          inspectFlakes++;
          throw new Error("HTTP 503 for https://pypi.org/pypi/parley-vous/0.4.0/json");
        }
        return base.adapter.inspect(surface, version);
      },
      publish: base.adapter.publish,
      async verify(entry, version) {
        if (entry.id === "crates-parley-vous-core" && verifyFlakes < 2) {
          verifyFlakes++;
          throw new Error("HTTP 429 for https://crates.io/api/v1/crates/parley-vous-core/0.4.0");
        }
        return base.adapter.verify(entry, version);
      },
    };

    const res = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter: flakyAdapter,
      retryPolicy: NO_SLEEP_RETRY,
      now: () => "2026-12-30T00:00:00.000Z",
    });

    expect(res.exitCode).toBe(0);
    expect(res.verdict.status).toBe("complete");
    expect(inspectFlakes).toBe(2);
    expect(verifyFlakes).toBe(2);
    for (const s of LOCKSTEP_SURFACES) {
      expect(readReceipt(receiptsDir, s.id).status).toBe("published");
    }
  });

  test("runLockstepPublish catches final adapter throws and still writes failing receipt and incomplete verdict", async () => {
    const dir = makeTmp("lockstep-catch-throw-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");

    const base = createFakeRegistry();
    const failingAdapter: RegistryAdapter = {
      preflight: base.adapter.preflight,
      async inspect(surface, version) {
        if (surface.id === "pypi-parley-vous") {
          throw new Error("HTTP 502 for https://pypi.org/pypi/parley-vous/0.4.0/json");
        }
        return base.adapter.inspect(surface, version);
      },
      publish: base.adapter.publish,
      verify: base.adapter.verify,
    };

    const res = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter: failingAdapter,
      retryPolicy: { maxAttempts: 2, baseDelayMs: 0, maxDelayMs: 0, sleep: async () => {} },
    });

    expect(res.exitCode).toBe(1);
    expect(res.verdict.status).toBe("incomplete");
    expect(JSON.parse(readFileSync(verdictPath, "utf8")).status).toBe("incomplete");
    expect(readReceipt(receiptsDir, "npm-parley-vous").status).toBe("published");
    expect(readReceipt(receiptsDir, "pypi-parley-vous").status).toBe("failed");
    expect(readReceipt(receiptsDir, "pypi-parley-vous").error).toContain("HTTP 502");
  });

  test("runVerifyOnly retries transient verify throws and writes failing receipt and verdict when exhausted", async () => {
    const dir = makeTmp("lockstep-verify-retry-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");
    mkdirSync(receiptsDir, { recursive: true });

    const allPublished = Object.fromEntries(
      manifest.artifacts.map((a) => [a.id, { published: true, sha256: a.sha256 }]),
    );
    const base = createFakeRegistry(allPublished);
    const npmEntry = manifest.artifacts.find((a) => a.id === "npm-parley-vous")!;
    // Pre-seed a stale positive receipt for npm-parley-vous.
    writeFileSync(
      join(receiptsDir, "npm-parley-vous.json"),
      JSON.stringify({
        schema: "parley-lockstep-receipt/1",
        id: "npm-parley-vous",
        package: "parley-vous",
        registry: "npm",
        version: "0.4.0",
        artifactSha256: npmEntry.sha256,
        observedSha256: npmEntry.sha256,
        status: "published",
      }),
    );

    let pypiAttempts = 0;
    const adapter: Pick<RegistryAdapter, "verify"> = {
      async verify(entry, version) {
        if (entry.id === "npm-parley-vous") {
          throw new Error("HTTP 503 for https://registry.npmjs.org/parley-vous/0.4.0");
        }
        if (entry.id === "pypi-parley-vous" && pypiAttempts < 2) {
          pypiAttempts++;
          throw new Error("ECONNRESET");
        }
        return base.adapter.verify(entry, version);
      },
    };

    const res = await runVerifyOnly({
      manifest,
      verdictPath,
      receiptsDir,
      adapter,
      retryPolicy: { maxAttempts: 3, baseDelayMs: 0, maxDelayMs: 0, sleep: async () => {} },
    });

    expect(res.exitCode).toBe(1);
    expect(res.verdict.status).toBe("incomplete");
    expect(pypiAttempts).toBe(2);
    expect(JSON.parse(readFileSync(verdictPath, "utf8")).status).toBe("incomplete");
    expect(readReceipt(receiptsDir, "npm-parley-vous").status).toBe("failed");
    expect(readReceipt(receiptsDir, "npm-parley-vous").error).toContain("HTTP 503");
    expect(readReceipt(receiptsDir, "pypi-parley-vous").status).toBe("verified");
  });

  test("live adapter verify preserves published: true without sha256 instead of collapsing to published: false", async () => {
    const dir = makeTmp("lockstep-missing-digest-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const npmEntry = manifest.artifacts.find((a) => a.id === "npm-parley-vous")!;

    let calls = 0;
    const adapter = createLiveAdapter({
      fetchImpl: async () => {
        calls++;
        // Registry reports version exists, but dist.tarball is omitted -> sha256 undefined.
        return jsonResponse(200, { name: "parley-vous", version: "0.4.0", dist: {} });
      },
      retryPolicy: NO_SLEEP_RETRY,
      verifyPoll: { attempts: 3, delayMs: 0, sleep: async () => {} },
    });

    const res = await adapter.verify(npmEntry, "0.4.0");
    expect(calls).toBe(3);
    expect(res.published).toBe(true);
    expect(res.sha256).toBeUndefined();
  });

  test("runLockstepPublish step 4 overwrites stale positive receipt when final verify fails", async () => {
    const dir = makeTmp("lockstep-stale-receipt-pub-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");

    const base = createFakeRegistry();
    const verifyCount = new Map<string, number>();
    const badDigest = "f".repeat(64);
    const adapter: RegistryAdapter = {
      preflight: base.adapter.preflight,
      inspect: base.adapter.inspect,
      publish: base.adapter.publish,
      async verify(entry, version) {
        const count = (verifyCount.get(entry.id) ?? 0) + 1;
        verifyCount.set(entry.id, count);
        // Step 3 post-publish verify succeeds; Step 4 independent final verify detects mismatch on pypi and unavailable on wesley.
        if (entry.id === "pypi-parley-vous" && count >= 2) {
          return { published: true, sha256: badDigest };
        }
        if (entry.id === "crates-wesley-parley-vous" && count >= 2) {
          return { published: false };
        }
        return base.adapter.verify(entry, version);
      },
    };

    const res = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter,
      retryPolicy: NO_SLEEP_RETRY,
    });

    expect(res.exitCode).toBe(1);
    expect(res.verdict.status).toBe("incomplete");
    expect(readReceipt(receiptsDir, "pypi-parley-vous").status).toBe("digest_mismatch");
    expect(readReceipt(receiptsDir, "pypi-parley-vous").observedSha256).toBe(badDigest);
    expect(readReceipt(receiptsDir, "crates-wesley-parley-vous").status).toBe("failed");
    expect(readReceipt(receiptsDir, "crates-wesley-parley-vous").error).toContain("not available");
  });

  test("runVerifyOnly overwrites stale positive receipt when verify reports unavailable or digest mismatch", async () => {
    const dir = makeTmp("lockstep-stale-receipt-verify-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    mkdirSync(receiptsDir, { recursive: true });

    for (const entry of manifest.artifacts) {
      writeFileSync(
        join(receiptsDir, `${entry.id}.json`),
        JSON.stringify({
          schema: "parley-lockstep-receipt/1",
          id: entry.id,
          package: entry.package,
          registry: entry.registry,
          version: "0.4.0",
          artifactSha256: entry.sha256,
          observedSha256: entry.sha256,
          status: "published",
          publishedAt: "2026-12-30T00:00:00.000Z",
        }),
      );
    }

    const badDigest = "e".repeat(64);
    const state: Record<string, ObservedVersion> = Object.fromEntries(
      manifest.artifacts.map((a) => [a.id, { published: true, sha256: a.sha256 }]),
    );
    state["pypi-parley-vous"] = { published: true, sha256: badDigest };
    state["crates-parley-vous"] = { published: false };
    const fake = createFakeRegistry(state);

    const res = await runVerifyOnly({
      manifest,
      verdictPath: join(dir, "verdict.json"),
      receiptsDir,
      adapter: fake.adapter,
      retryPolicy: NO_SLEEP_RETRY,
    });

    expect(res.exitCode).toBe(1);
    expect(readReceipt(receiptsDir, "pypi-parley-vous").status).toBe("digest_mismatch");
    expect(readReceipt(receiptsDir, "pypi-parley-vous").observedSha256).toBe(badDigest);
    expect(readReceipt(receiptsDir, "crates-parley-vous").status).toBe("failed");
    expect(readReceipt(receiptsDir, "crates-parley-vous").observedSha256).toBeUndefined();
    expect(readReceipt(receiptsDir, "npm-parley-vous").status).toBe("published");
  });

  test("live adapter PyPI inspect and verify match exact entry.file and reject a different bdist_wheel", async () => {
    const dir = makeTmp("lockstep-pypi-exact-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const pypiEntry = manifest.artifacts.find((a) => a.id === "pypi-parley-vous")!;
    const otherDigest = "a".repeat(64);

    // PyPI serves a different wheel filename first, and does NOT serve entry.file.
    const wrongWheelAdapter = createLiveAdapter({
      fetchImpl: async () =>
        jsonResponse(200, {
          urls: [
            {
              filename: "parley_vous-0.4.0-cp312-cp312-manylinux_2_17_x86_64.whl",
              packagetype: "bdist_wheel",
              digests: { sha256: pypiEntry.sha256 },
            },
          ],
        }),
      retryPolicy: NO_SLEEP_RETRY,
      verifyPoll: { attempts: 2, delayMs: 0, sleep: async () => {} },
    });

    const wrongObserved = await wrongWheelAdapter.inspect(pypiEntry, "0.4.0");
    expect(wrongObserved.published).toBe(true);
    expect(wrongObserved.sha256).toBeUndefined();

    // PyPI serves another bdist_wheel FIRST, and the exact entry.file SECOND -> must select entry.file's digest.
    const secondWheelAdapter = createLiveAdapter({
      fetchImpl: async () =>
        jsonResponse(200, {
          urls: [
            {
              filename: "parley_vous-0.4.0-cp312-cp312-manylinux_2_17_x86_64.whl",
              packagetype: "bdist_wheel",
              digests: { sha256: otherDigest },
            },
            {
              filename: pypiEntry.file,
              packagetype: "bdist_wheel",
              digests: { sha256: pypiEntry.sha256 },
            },
          ],
        }),
      retryPolicy: NO_SLEEP_RETRY,
      verifyPoll: { attempts: 2, delayMs: 0, sleep: async () => {} },
    });

    const exactObserved = await secondWheelAdapter.verify(pypiEntry, "0.4.0");
    expect(exactObserved).toEqual({ published: true, sha256: pypiEntry.sha256 });
  });

  test("cratesSparseIndexUrl computes canonical Cargo sparse index paths", () => {
    expect(cratesSparseIndexUrl("a")).toBe("https://index.crates.io/1/a");
    expect(cratesSparseIndexUrl("ab")).toBe("https://index.crates.io/2/ab");
    expect(cratesSparseIndexUrl("abc")).toBe("https://index.crates.io/3/a/abc");
    expect(cratesSparseIndexUrl("parley-vous-core")).toBe("https://index.crates.io/pa/rl/parley-vous-core");
    expect(cratesSparseIndexUrl("Parley-Vous")).toBe("https://index.crates.io/pa/rl/parley-vous");
  });

  test("live adapter waitForIndexReady polls sparse index until parley-vous-core version and checksum match", async () => {
    const dir = makeTmp("lockstep-sparse-index-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const coreEntry = manifest.artifacts.find((a) => a.id === "crates-parley-vous-core")!;

    const requestedUrls: string[] = [];
    let attempt = 0;
    const adapter = createLiveAdapter({
      fetchImpl: async (input) => {
        requestedUrls.push(String(input));
        attempt++;
        if (attempt === 1) return new Response("not found", { status: 404 });
        if (attempt === 2) {
          return new Response(
            JSON.stringify({ name: "parley-vous-core", vers: "0.3.9", cksum: "1".repeat(64), yanked: false }) + "\n",
            { status: 200 },
          );
        }
        return new Response(
          [
            JSON.stringify({ name: "parley-vous-core", vers: "0.3.9", cksum: "1".repeat(64), yanked: false }),
            JSON.stringify({ name: "parley-vous-core", vers: "0.4.0", cksum: coreEntry.sha256, yanked: false }),
          ].join("\n") + "\n",
          { status: 200 },
        );
      },
      retryPolicy: NO_SLEEP_RETRY,
      indexPoll: { attempts: 5, delayMs: 0, sleep: async () => {} },
    });

    const readiness = await adapter.waitForIndexReady!(coreEntry, "0.4.0");
    expect(readiness).toEqual({ ready: true, sha256: coreEntry.sha256 });
    expect(requestedUrls).toEqual([
      "https://index.crates.io/pa/rl/parley-vous-core",
      "https://index.crates.io/pa/rl/parley-vous-core",
      "https://index.crates.io/pa/rl/parley-vous-core",
    ]);
  });

  test("live adapter waitForIndexReady fails closed immediately on sparse index checksum mismatch", async () => {
    const dir = makeTmp("lockstep-sparse-mismatch-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const coreEntry = manifest.artifacts.find((a) => a.id === "crates-parley-vous-core")!;
    const badCksum = "b".repeat(64);

    let calls = 0;
    const adapter = createLiveAdapter({
      fetchImpl: async () => {
        calls++;
        return new Response(
          JSON.stringify({ name: "parley-vous-core", vers: "0.4.0", cksum: badCksum, yanked: false }) + "\n",
          { status: 200 },
        );
      },
      retryPolicy: NO_SLEEP_RETRY,
      indexPoll: { attempts: 5, delayMs: 0, sleep: async () => {} },
    });

    const readiness = await adapter.waitForIndexReady!(coreEntry, "0.4.0");
    expect(calls).toBe(1);
    expect(readiness.ready).toBe(false);
    expect(readiness.sha256).toBe(badCksum);
    expect(readiness.error).toContain("checksum mismatch");
  });

  test("runLockstepPublish waits for parley-vous-core sparse index readiness before publishing crates-parley-vous", async () => {
    const dir = makeTmp("lockstep-index-order-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");

    const base = createFakeRegistry();
    const adapter: RegistryAdapter = {
      ...base.adapter,
      async waitForIndexReady(entry, version) {
        base.events.push(`index-ready:${entry.id}@${version}`);
        return { ready: true, sha256: entry.sha256 };
      },
    };

    const res = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter,
      retryPolicy: NO_SLEEP_RETRY,
    });

    expect(res.exitCode).toBe(0);
    const verifyCoreIdx = base.events.indexOf("verify:crates-parley-vous-core");
    const indexReadyIdx = base.events.indexOf("index-ready:crates-parley-vous-core@0.4.0");
    const pubMainIdx = base.events.indexOf("publish:crates-parley-vous");
    expect(verifyCoreIdx).toBeGreaterThanOrEqual(0);
    expect(indexReadyIdx).toBeGreaterThan(verifyCoreIdx);
    expect(pubMainIdx).toBeGreaterThan(indexReadyIdx);
  });

  test("runLockstepPublish refuses to publish crates-parley-vous when sparse index readiness fails", async () => {
    const dir = makeTmp("lockstep-index-fail-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");

    const base = createFakeRegistry();
    const adapter: RegistryAdapter = {
      ...base.adapter,
      async waitForIndexReady() {
        return { ready: false, error: "parley-vous-core@0.4.0 not yet visible in crates.io sparse index" };
      },
    };

    const res = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter,
      retryPolicy: NO_SLEEP_RETRY,
    });

    expect(res.exitCode).toBe(1);
    expect(res.verdict.status).toBe("incomplete");
    expect(base.events).not.toContain("publish:crates-parley-vous");
    expect(readReceipt(receiptsDir, "crates-parley-vous").status).toBe("failed");
    expect(readReceipt(receiptsDir, "crates-parley-vous").error).toContain("sparse index");
  });

  test("allowStaged returns exitCode 0 with verdict status incomplete and staged list when only npm is staged", async () => {
    const dir = makeTmp("lockstep-allow-staged-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");

    const state = new Map<string, ObservedVersion>();
    const makeAdapter = (): RegistryAdapter => ({
      async preflight(surface) {
        return { ok: true, firstPublication: !state.get(surface.id)?.published, authMode: "oidc" };
      },
      async inspect(surface) {
        return state.get(surface.id) ?? { published: false };
      },
      async publish(entry) {
        if (entry.registry === "npm") return { staged: true };
        state.set(entry.id, { published: true, sha256: entry.sha256 });
      },
      async verify(entry) {
        return state.get(entry.id) ?? { published: false };
      },
    });

    // Run 1: npm staged, other 4 published and verified -> exitCode 0, verdict incomplete with staged list.
    const run1 = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter: makeAdapter(),
      allowStaged: true,
      retryPolicy: NO_SLEEP_RETRY,
    });
    expect(run1.exitCode).toBe(0);
    expect(run1.verdict.status).toBe("incomplete");
    expect(run1.verdict.staged).toEqual(["npm-parley-vous"]);
    expect(run1.errors).toEqual([]);
    expect(readReceipt(receiptsDir, "npm-parley-vous").status).toBe("staged");
    expect(readReceipt(receiptsDir, "pypi-parley-vous").status).toBe("published");
    expect(readReceipt(receiptsDir, "crates-wesley-parley-vous").status).toBe("published");

    // Run 2 after human 2FA approval -> exitCode 0, verdict complete, staged omitted.
    const npmEntry = manifest.artifacts.find((a) => a.id === "npm-parley-vous")!;
    state.set("npm-parley-vous", { published: true, sha256: npmEntry.sha256 });
    const run2 = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter: makeAdapter(),
      allowStaged: true,
      retryPolicy: NO_SLEEP_RETRY,
    });
    expect(run2.exitCode).toBe(0);
    expect(run2.verdict.status).toBe("complete");
    expect(run2.verdict.staged).toBeUndefined();
  });

  test("allowStaged still returns exitCode 1 when a non-staged surface fails", async () => {
    const dir = makeTmp("lockstep-allow-staged-fail-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");

    const state = new Map<string, ObservedVersion>();
    const adapter: RegistryAdapter = {
      async preflight() {
        return { ok: true, firstPublication: true, authMode: "oidc" };
      },
      async inspect(surface) {
        return state.get(surface.id) ?? { published: false };
      },
      async publish(entry) {
        if (entry.registry === "npm") return { staged: true };
        if (entry.id === "pypi-parley-vous") throw new Error("PyPI rejected wheel");
        state.set(entry.id, { published: true, sha256: entry.sha256 });
      },
      async verify(entry) {
        return state.get(entry.id) ?? { published: false };
      },
    };

    const res = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter,
      allowStaged: true,
      retryPolicy: NO_SLEEP_RETRY,
    });

    expect(res.exitCode).toBe(1);
    expect(res.verdict.status).toBe("incomplete");
    expect(res.errors.some((e) => e.includes("PyPI rejected wheel"))).toBe(true);
  });

  test("formatStepSummary renders 5-surface Markdown digest table and resume guidance when staged", () => {
    const dir = makeTmp("lockstep-summary-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    mkdirSync(receiptsDir, { recursive: true });
    const npmEntry = manifest.artifacts.find((a) => a.id === "npm-parley-vous")!;
    writeFileSync(
      join(receiptsDir, "npm-parley-vous.json"),
      JSON.stringify({
        schema: "parley-lockstep-receipt/1",
        ...npmEntry,
        version: "0.4.0",
        artifactSha256: npmEntry.sha256,
        status: "staged",
      }),
    );

    const md = formatStepSummary({
      manifest,
      receiptsDir,
      verdict: {
        schema: "parley-lockstep-verdict/1",
        status: "incomplete",
        version: "0.4.0",
        checkedAt: "2026-12-30T00:00:00.000Z",
        staged: ["npm-parley-vous"],
        surfaces: manifest.artifacts.map((a) => ({
          id: a.id,
          package: a.package,
          registry: a.registry,
          verified: a.id !== "npm-parley-vous",
          artifactSha256: a.sha256,
          ...(a.id !== "npm-parley-vous" ? { observedSha256: a.sha256 } : {}),
        })),
      },
      runId: "123456789",
    });

    expect(md).toContain("| Surface | Package | Registry | File | Status | Artifact SHA-256 | Observed SHA-256 |");
    for (const a of manifest.artifacts) {
      expect(md).toContain(a.id);
      expect(md).toContain(a.sha256);
    }
    expect(md).toContain("staged");
    expect(md).toContain("resume_run_id");
    expect(md).toContain("123456789");
  });

  test("waitForLive surfaces the latest transient error when poll 1 saw missing digest and later polls failed with 503", async () => {
    const dir = makeTmp("lockstep-unready-then-503-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const pypiEntry = manifest.artifacts.find((a) => a.id === "pypi-parley-vous")!;
    let calls = 0;

    const adapter = createLiveAdapter({
      fetchImpl: async () => {
        calls++;
        if (calls === 1) return jsonResponse(200, { urls: [] });
        return new Response("service unavailable", { status: 503 });
      },
      retryPolicy: NO_SLEEP_RETRY,
      verifyPoll: { attempts: 3, delayMs: 0, sleep: async () => {} },
    });

    await expect(adapter.verify(pypiEntry, "0.4.0")).rejects.toThrow(/HTTP 503/);
    expect(calls).toBe(3);
  });

  test("createLiveAdapter with runVerifyOnly does not multiply retries across outer and inner layers", async () => {
    const dir = makeTmp("lockstep-no-retry-amplification-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");
    let fetchCalls = 0;

    const adapter = createLiveAdapter({
      fetchImpl: async () => {
        fetchCalls++;
        return new Response("service unavailable", { status: 503 });
      },
      retryPolicy: { maxAttempts: 4, baseDelayMs: 0, maxDelayMs: 0, sleep: async () => {} },
      verifyPoll: { attempts: 3, delayMs: 0, sleep: async () => {} },
    });

    const res = await runVerifyOnly({
      manifest,
      receiptsDir,
      verdictPath,
      adapter,
      retryPolicy: { maxAttempts: 4, baseDelayMs: 0, maxDelayMs: 0, sleep: async () => {} },
    });

    expect(res.exitCode).toBe(1);
    // 5 surfaces * 3 poll attempts = 15 total HTTP requests (not 5 * 4 * 3 * 4 = 240).
    expect(fetchCalls).toBe(15);
  });

  test("runLockstepPublish preserves staged receipt on transient inspect failure so resume does not double-stage", async () => {
    const dir = makeTmp("lockstep-preserve-staged-on-inspect-err-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");
    mkdirSync(receiptsDir, { recursive: true });

    const npmEntry = manifest.artifacts.find((a) => a.id === "npm-parley-vous")!;
    writeFileSync(
      join(receiptsDir, "npm-parley-vous.json"),
      JSON.stringify({
        schema: "parley-lockstep-receipt/1",
        ...npmEntry,
        version: "0.4.0",
        artifactSha256: npmEntry.sha256,
        status: "staged",
        publishedAt: "2026-12-30T00:00:00.000Z",
      }),
    );

    const base = createFakeRegistry();
    const adapter: RegistryAdapter = {
      ...base.adapter,
      async inspect(surface, version) {
        if (surface.id === "npm-parley-vous") {
          throw new Error("HTTP 503 temporary npm outage");
        }
        return base.adapter.inspect(surface, version);
      },
    };

    const res = await runLockstepPublish({
      manifest,
      artifactsDir,
      receiptsDir,
      verdictPath,
      adapter,
      allowStaged: true,
      retryPolicy: { maxAttempts: 2, baseDelayMs: 0, maxDelayMs: 0, sleep: async () => {} },
    });

    expect(res.exitCode).toBe(1);
    const npmReceipt = JSON.parse(readFileSync(join(receiptsDir, "npm-parley-vous.json"), "utf8")) as PublicationReceipt;
    expect(npmReceipt.status).toBe("staged");
    expect(npmReceipt.publishedAt).toBe("2026-12-30T00:00:00.000Z");
    expect(npmReceipt.error).toContain("HTTP 503");
  });

  test("live adapter keeps polling when npm metadata returns 200 before tarball CDN finishes propagating (404 -> 200)", async () => {
    const dir = makeTmp("lockstep-npm-cdn-404-");
    const { artifactsDir, manifest } = stageArtifacts(dir, "0.4.0");
    const npmEntry = manifest.artifacts.find((a) => a.id === "npm-parley-vous")!;
    const tarballBytes = readFileSync(join(artifactsDir, "npm", npmEntry.file));
    let tarballCalls = 0;

    const adapter = createLiveAdapter({
      fetchImpl: async (input) => {
        const url = String(input);
        if (url.endsWith(".tgz")) {
          tarballCalls++;
          if (tarballCalls === 1) return new Response("not found", { status: 404 });
          return new Response(tarballBytes, { status: 200 });
        }
        return jsonResponse(200, { dist: { tarball: `https://registry.npmjs.org/parley-vous/-/${npmEntry.file}` } });
      },
      retryPolicy: NO_SLEEP_RETRY,
      verifyPoll: { attempts: 3, delayMs: 0, sleep: async () => {} },
    });

    const obs = await adapter.verify(npmEntry, "0.4.0");
    expect(tarballCalls).toBe(2);
    expect(obs).toEqual({ published: true, sha256: npmEntry.sha256 });
  });

  test("isTransientError recognizes DOMException TimeoutError from AbortSignal.timeout()", () => {
    expect(isTransientError(new DOMException("The operation timed out.", "TimeoutError"))).toBe(true);
    expect(isTransientError(new DOMException("Aborted", "AbortError"))).toBe(true);
    expect(isTransientError(new Error("permanent validation error"))).toBe(false);
  });

  test("live adapter waitForIndexReady fails fast on yanked sparse index entry without burning all polls", async () => {
    const dir = makeTmp("lockstep-sparse-yanked-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const coreEntry = manifest.artifacts.find((a) => a.id === "crates-parley-vous-core")!;
    let calls = 0;

    const adapter = createLiveAdapter({
      fetchImpl: async () => {
        calls++;
        return new Response(
          JSON.stringify({ name: "parley-vous-core", vers: "0.4.0", cksum: coreEntry.sha256, yanked: true }) + "\n",
          { status: 200 },
        );
      },
      retryPolicy: NO_SLEEP_RETRY,
      indexPoll: { attempts: 5, delayMs: 0, sleep: async () => {} },
    });

    const readiness = await adapter.waitForIndexReady!(coreEntry, "0.4.0");
    expect(calls).toBe(1);
    expect(readiness.ready).toBe(false);
    expect(readiness.error).toContain("yanked");
  });

  test("runVerifyOnly does not carry over status or publishedAt from a prior receipt for a different version", async () => {
    const dir = makeTmp("lockstep-verify-cross-version-");
    const { manifest } = stageArtifacts(dir, "0.4.0");
    const receiptsDir = join(dir, "receipts");
    const verdictPath = join(dir, "verdict.json");
    mkdirSync(receiptsDir, { recursive: true });

    const npmEntry = manifest.artifacts.find((a) => a.id === "npm-parley-vous")!;
    writeFileSync(
      join(receiptsDir, "npm-parley-vous.json"),
      JSON.stringify({
        schema: "parley-lockstep-receipt/1",
        ...npmEntry,
        version: "0.3.9",
        artifactSha256: "f".repeat(64),
        status: "published",
        publishedAt: "2026-12-01T00:00:00.000Z",
      }),
    );

    const res = await runVerifyOnly({
      manifest,
      receiptsDir,
      verdictPath,
      adapter: {
        verify: async (entry) => ({ published: true, sha256: entry.sha256 }),
      },
      retryPolicy: NO_SLEEP_RETRY,
    });

    expect(res.exitCode).toBe(0);
    const npmReceipt = JSON.parse(readFileSync(join(receiptsDir, "npm-parley-vous.json"), "utf8")) as PublicationReceipt;
    expect(npmReceipt.status).toBe("verified");
    expect(npmReceipt.publishedAt).toBeUndefined();
  });
});

// Unified lockstep publication helper for flyingrobots/parley-vous#224 and #805.
//
// Enforces:
//   1. Build-once immutable artifact manifest (`artifacts.json`) with SHA-256 digests.
//   2. Preflight verification of registry auth and first-publication prerequisites for all 5 surfaces.
//   3. Ordered publication: `parley-vous-core` is published, verified available, and confirmed in the
//      crates.io sparse index before publishing `parley-vous`.
//   4. Per-surface receipt JSON (`receipts/<id>.json`), invalidating stale positive receipts on any
//      verification failure or exhausted transient error.
//   5. Partial-publication resume from the same approved artifacts: skip an already-published version
//      ONLY when its observed artifact SHA-256 matches `artifacts.json`; fail closed on any discrepancy.
//   6. Completion verdict (`verdict.json` with `status: "complete"`) emitted ONLY after independently
//      verifying all five published surfaces.

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";

export type RegistryName = "npm" | "pypi" | "crates.io";

export interface SurfaceId {
  /** Unique id across registries (used for receipt filenames and manifest lookup). */
  id: string;
  package: string;
  registry: RegistryName;
}

/**
 * Canonical lockstep surfaces in required publication order.
 * `crates-parley-vous-core` MUST precede `crates-parley-vous` and be verified available first.
 */
export const LOCKSTEP_SURFACES: readonly SurfaceId[] = [
  { id: "npm-parley-vous", package: "parley-vous", registry: "npm" },
  { id: "pypi-parley-vous", package: "parley-vous", registry: "pypi" },
  { id: "crates-parley-vous-core", package: "parley-vous-core", registry: "crates.io" },
  { id: "crates-parley-vous", package: "parley-vous", registry: "crates.io" },
  { id: "crates-wesley-parley-vous", package: "wesley-parley-vous", registry: "crates.io" },
] as const;

export interface ArtifactEntry extends SurfaceId {
  file: string;
  sha256: string;
}

export interface ArtifactManifest {
  schema: "parley-lockstep-artifacts/1";
  version: string;
  createdAt: string;
  artifacts: ArtifactEntry[];
}

export type ReceiptStatus = "published" | "staged" | "skipped_matching" | "verified" | "failed" | "digest_mismatch";

export interface PublicationReceipt extends SurfaceId {
  schema: "parley-lockstep-receipt/1";
  version: string;
  artifactSha256: string;
  observedSha256?: string;
  status: ReceiptStatus;
  publishedAt?: string;
  verifiedAt?: string;
  error?: string;
}

export interface RetryPolicy {
  maxAttempts: number;
  baseDelayMs: number;
  maxDelayMs: number;
  sleep?: (ms: number) => Promise<void>;
}

export interface PollPolicy {
  attempts: number;
  delayMs: number;
  sleep?: (ms: number) => Promise<void>;
}

export interface IndexReadiness {
  ready: boolean;
  sha256?: string;
  error?: string;
}

export type FetchLike = (input: string | URL, init?: RequestInit) => Promise<Response>;

export interface LiveAdapterOptions {
  fetchImpl?: FetchLike;
  retryPolicy?: RetryPolicy;
  verifyPoll?: PollPolicy;
  indexPoll?: PollPolicy;
  runCmdImpl?: (cmd: string, args: string[], env?: NodeJS.ProcessEnv) => void;
}

export interface CompletionVerdict {
  schema: "parley-lockstep-verdict/1";
  status: "complete" | "incomplete";
  version: string;
  checkedAt: string;
  staged?: string[];
  surfaces: Array<{
    id: string;
    package: string;
    registry: RegistryName;
    verified: boolean;
    artifactSha256: string;
    observedSha256?: string;
  }>;
}

export interface PreflightResult {
  ok: boolean;
  firstPublication: boolean;
  authMode: string;
  error?: string;
}

export interface ObservedVersion {
  published: boolean;
  /** Lowercase hex SHA-256 of the published artifact as served by the registry. */
  sha256?: string;
}

export interface PublishOutcome {
  /** True when the registry queued the artifact for approval instead of publishing immediately. */
  staged?: boolean;
}

export interface RegistryAdapter {
  /**
   * When true, the adapter already manages its own retry/poll loops (e.g. `createLiveAdapter`),
   * so outer callers (`runLockstepPublish`, `runVerifyOnly`) will not nest a second retry layer.
   */
  readonly handlesRetries?: boolean;
  preflight(surface: SurfaceId, version: string): Promise<PreflightResult>;
  inspect(surface: SurfaceId & { file?: string }, version: string): Promise<ObservedVersion>;
  publish(entry: ArtifactEntry, artifactPath: string, version: string): Promise<PublishOutcome | void>;
  verify(entry: ArtifactEntry, version: string): Promise<ObservedVersion>;
  waitForIndexReady?(entry: ArtifactEntry, version: string): Promise<IndexReadiness>;
}

export class HttpStatusError extends Error {
  readonly status: number;
  readonly url: string;
  readonly retryAfterMs?: number;

  constructor(status: number, url: string, message?: string, retryAfterMs?: number) {
    super(message ?? `HTTP ${status} for ${url}`);
    this.name = "HttpStatusError";
    this.status = status;
    this.url = url;
    if (retryAfterMs !== undefined) {
      this.retryAfterMs = retryAfterMs;
    }
  }
}

const SHA256_HEX = /^[0-9a-f]{64}$/;
const USER_AGENT = "parley-vous-lockstep-publish/1";

const DEFAULT_RETRY_POLICY: Readonly<RetryPolicy> = Object.freeze({
  maxAttempts: 4,
  baseDelayMs: 1_000,
  maxDelayMs: 10_000,
});

const SINGLE_ATTEMPT_POLICY: Readonly<RetryPolicy> = Object.freeze({
  maxAttempts: 1,
  baseDelayMs: 0,
  maxDelayMs: 0,
});

const DEFAULT_VERIFY_POLL: Readonly<PollPolicy> = Object.freeze({
  attempts: 6,
  delayMs: 10_000,
});

const DEFAULT_INDEX_POLL: Readonly<PollPolicy> = Object.freeze({
  attempts: 18,
  delayMs: 10_000,
});

const TRANSIENT_HTTP_RE = /\bHTTP\s+(?:408|429|5\d\d)\b/i;
const TRANSIENT_NET_RE =
  /\b(?:ECONNRESET|ETIMEDOUT|ENOTFOUND|EAI_AGAIN|ECONNREFUSED|EPIPE|UND_ERR_[A-Z_]+|socket hang up|fetch failed|network error|connection reset)\b/i;

function defaultSleep(ms: number): Promise<void> {
  return new Promise((resolvePromise) => setTimeout(resolvePromise, ms));
}

function errorMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

function parseRetryAfterMs(header: string | null): number | undefined {
  if (!header) return undefined;
  const trimmed = header.trim();
  if (/^\d+$/.test(trimmed)) {
    return Number(trimmed) * 1000;
  }
  const parsed = Date.parse(trimmed);
  if (!Number.isNaN(parsed)) {
    return Math.max(0, parsed - Date.now());
  }
  return undefined;
}

export function isTransientError(err: unknown): boolean {
  if (err instanceof HttpStatusError) {
    return err.status === 408 || err.status === 429 || (err.status >= 500 && err.status <= 599);
  }
  if (err instanceof Error || (typeof DOMException !== "undefined" && err instanceof DOMException)) {
    if (err.name === "TypeError" || err.name === "AbortError" || err.name === "TimeoutError") return true;
    if (TRANSIENT_HTTP_RE.test(err.message) || TRANSIENT_NET_RE.test(err.message)) return true;
  }
  return false;
}

async function withRetry<T>(fn: () => Promise<T>, policy: RetryPolicy): Promise<T> {
  const maxAttempts = Math.max(1, policy.maxAttempts);
  const sleep = policy.sleep ?? defaultSleep;
  for (let attempt = 1; ; attempt++) {
    try {
      return await fn();
    } catch (err: unknown) {
      if (attempt >= maxAttempts || !isTransientError(err)) {
        throw err;
      }
      const expDelay = Math.min(policy.maxDelayMs, policy.baseDelayMs * 2 ** (attempt - 1));
      const retryAfter = err instanceof HttpStatusError ? err.retryAfterMs : undefined;
      const delay = retryAfter === undefined ? expDelay : Math.min(policy.maxDelayMs, Math.max(expDelay, retryAfter));
      await sleep(delay);
    }
  }
}

export function sha256File(path: string): string {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}

function normalizeDigest(digest: string | undefined): string | undefined {
  if (digest === undefined) return undefined;
  const lower = digest.trim().toLowerCase();
  return SHA256_HEX.test(lower) ? lower : undefined;
}

function writeJson(path: string, value: unknown): void {
  writeFileSync(path, JSON.stringify(value, null, 2) + "\n", "utf8");
}

export function cratesSparseIndexUrl(crateName: string): string {
  const name = crateName.trim().toLowerCase();
  if (!name || !/^[a-z0-9_-]+$/.test(name)) {
    throw new Error(`Invalid crates.io package name: ${JSON.stringify(crateName)}`);
  }
  if (name.length === 1) return `https://index.crates.io/1/${name}`;
  if (name.length === 2) return `https://index.crates.io/2/${name}`;
  if (name.length === 3) return `https://index.crates.io/3/${name[0]}/${name}`;
  return `https://index.crates.io/${name.slice(0, 2)}/${name.slice(2, 4)}/${name}`;
}

export function buildArtifactManifest(options: {
  version: string;
  files: Record<string, string>;
  outPath?: string;
  now?: () => string;
}): ArtifactManifest {
  const now = options.now ?? (() => new Date().toISOString());
  const artifacts: ArtifactEntry[] = [];
  for (const surface of LOCKSTEP_SURFACES) {
    const filePath = options.files[surface.id];
    if (!filePath || !existsSync(filePath)) {
      throw new Error(`Missing artifact file for ${surface.id}: ${filePath ?? "(unset)"}`);
    }
    artifacts.push({
      ...surface,
      file: basename(filePath),
      sha256: sha256File(filePath),
    });
  }
  const manifest: ArtifactManifest = {
    schema: "parley-lockstep-artifacts/1",
    version: options.version,
    createdAt: now(),
    artifacts,
  };
  if (options.outPath) {
    writeJson(options.outPath, manifest);
  }
  return manifest;
}

export function loadArtifactManifest(path: string): ArtifactManifest {
  const parsed = JSON.parse(readFileSync(path, "utf8")) as ArtifactManifest;
  if (parsed.schema !== "parley-lockstep-artifacts/1") {
    throw new Error(`Unsupported manifest schema: ${String((parsed as { schema?: unknown }).schema)}`);
  }
  const seen = new Set<string>();
  for (const entry of parsed.artifacts) {
    if (!SHA256_HEX.test(entry.sha256)) {
      throw new Error(`Invalid sha256 digest for ${entry.id}: ${entry.sha256}`);
    }
    seen.add(entry.id);
  }
  for (const surface of LOCKSTEP_SURFACES) {
    if (!seen.has(surface.id)) {
      throw new Error(`Manifest missing required surface: ${surface.id}`);
    }
  }
  return parsed;
}

function findArtifactPath(artifactsDir: string, entry: ArtifactEntry): string {
  const direct = join(artifactsDir, entry.file);
  if (existsSync(direct)) return direct;
  for (const sub of ["npm", "python", "crates"]) {
    const candidate = join(artifactsDir, sub, entry.file);
    if (existsSync(candidate)) return candidate;
  }
  return direct;
}

export function verifyLocalArtifacts(manifest: ArtifactManifest, artifactsDir: string): string[] {
  const errors: string[] = [];
  for (const surface of LOCKSTEP_SURFACES) {
    const entry = manifest.artifacts.find((a) => a.id === surface.id);
    if (!entry) {
      errors.push(`manifest missing surface ${surface.id}`);
      continue;
    }
    const artifactPath = findArtifactPath(artifactsDir, entry);
    if (!existsSync(artifactPath)) {
      errors.push(`${entry.id}: missing artifact file ${artifactPath}`);
      continue;
    }
    const actual = sha256File(artifactPath);
    if (actual !== entry.sha256.toLowerCase()) {
      errors.push(`${entry.id}: local digest mismatch (expected ${entry.sha256}, got ${actual})`);
    }
  }
  return errors;
}

export interface LockstepRunResult {
  exitCode: 0 | 1;
  verdict: CompletionVerdict;
  receipts: PublicationReceipt[];
  errors: string[];
}

function makeIncompleteVerdict(
  manifest: ArtifactManifest,
  verifiedIds: Map<string, string | undefined>,
  checkedAt: string,
  stagedIds: ReadonlySet<string>,
): CompletionVerdict {
  return {
    schema: "parley-lockstep-verdict/1",
    status: "incomplete",
    version: manifest.version,
    checkedAt,
    ...(stagedIds.size > 0 ? { staged: [...stagedIds] } : {}),
    surfaces: LOCKSTEP_SURFACES.map((s) => {
      const entry = manifest.artifacts.find((a) => a.id === s.id)!;
      const observedSha256 = verifiedIds.get(s.id);
      return {
        id: s.id,
        package: s.package,
        registry: s.registry,
        verified: verifiedIds.has(s.id),
        artifactSha256: entry.sha256,
        ...(observedSha256 === undefined ? {} : { observedSha256 }),
      };
    }),
  };
}

function writeReceipt(receiptsDir: string, receipt: PublicationReceipt): void {
  writeJson(join(receiptsDir, `${receipt.id}.json`), receipt);
}

function readExistingReceipt(receiptsDir: string, id: string): Partial<PublicationReceipt> | null {
  const path = join(receiptsDir, `${id}.json`);
  if (!existsSync(path)) return null;
  try {
    return JSON.parse(readFileSync(path, "utf8")) as Partial<PublicationReceipt>;
  } catch {
    return null;
  }
}

export async function runLockstepPublish(options: {
  manifest: ArtifactManifest;
  artifactsDir: string;
  receiptsDir: string;
  verdictPath?: string;
  adapter: RegistryAdapter;
  now?: () => string;
  allowStaged?: boolean;
  retryPolicy?: RetryPolicy;
}): Promise<LockstepRunResult> {
  const { manifest, artifactsDir, receiptsDir, adapter } = options;
  const now = options.now ?? (() => new Date().toISOString());
  const retryPolicy = adapter.handlesRetries ? SINGLE_ATTEMPT_POLICY : (options.retryPolicy ?? DEFAULT_RETRY_POLICY);
  const allowStaged = options.allowStaged === true;
  const errors: string[] = [];
  const receiptsById = new Map<string, PublicationReceipt>();
  const verifiedDuringRun = new Map<string, string | undefined>();
  const stagedIds = new Set<string>();
  const recordedStatus = new Map<string, { status: "published" | "skipped_matching"; publishedAt?: string }>();

  mkdirSync(receiptsDir, { recursive: true });

  const recordReceipt = (receipt: PublicationReceipt): void => {
    receiptsById.set(receipt.id, receipt);
    writeReceipt(receiptsDir, receipt);
  };

  const orderedReceipts = (): PublicationReceipt[] =>
    LOCKSTEP_SURFACES.flatMap((s) => {
      const r = receiptsById.get(s.id);
      return r ? [r] : [];
    });

  const finishIncomplete = (
    verifiedMap: Map<string, string | undefined> = verifiedDuringRun,
    exitCode: 0 | 1 = 1,
  ): LockstepRunResult => {
    const verdict = makeIncompleteVerdict(manifest, verifiedMap, now(), stagedIds);
    if (options.verdictPath) writeJson(options.verdictPath, verdict);
    return { exitCode, verdict, receipts: orderedReceipts(), errors };
  };

  // 1. Verify local build-once artifacts match recorded SHA-256 digests.
  const localErrors = verifyLocalArtifacts(manifest, artifactsDir);
  if (localErrors.length > 0) {
    errors.push(...localErrors);
    return finishIncomplete();
  }

  // 2. Preflight auth and first-publication prerequisites for all 5 surfaces.
  for (const surface of LOCKSTEP_SURFACES) {
    try {
      const pre = await withRetry(() => adapter.preflight(surface, manifest.version), retryPolicy);
      if (!pre.ok) {
        errors.push(`preflight failed for ${surface.id}: ${pre.error ?? "unknown error"}`);
      }
    } catch (err: unknown) {
      errors.push(`preflight failed for ${surface.id}: ${errorMessage(err)}`);
    }
  }
  if (errors.length > 0) {
    return finishIncomplete();
  }

  // 3. Ordered publication with digest-verified partial-publication resume.
  let coreVerified = false;
  for (const surface of LOCKSTEP_SURFACES) {
    const entry = manifest.artifacts.find((a) => a.id === surface.id)!;
    const expected = entry.sha256.toLowerCase();

    if (surface.id === "crates-parley-vous" && !coreVerified) {
      const msg = "refusing to publish crates-parley-vous before crates-parley-vous-core is verified available";
      errors.push(msg);
      recordReceipt({
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: manifest.version,
        artifactSha256: expected,
        status: "failed",
        error: msg,
      });
      return finishIncomplete();
    }

    const prior = readExistingReceipt(receiptsDir, surface.id);
    const matchingPriorStaged =
      prior?.status === "staged" && prior.version === manifest.version && prior.artifactSha256 === expected
        ? prior
        : null;

    let observed: ObservedVersion;
    try {
      observed = await withRetry(() => adapter.inspect(entry, manifest.version), retryPolicy);
    } catch (err: unknown) {
      const msg = `inspect failed for ${surface.id}@${manifest.version}: ${errorMessage(err)}`;
      errors.push(msg);
      if (matchingPriorStaged) {
        // Preserve `staged` status on transient inspect errors so a subsequent resume does not double-stage.
        recordReceipt({
          schema: "parley-lockstep-receipt/1",
          ...surface,
          version: manifest.version,
          artifactSha256: expected,
          status: "staged",
          ...(matchingPriorStaged.publishedAt === undefined ? {} : { publishedAt: matchingPriorStaged.publishedAt }),
          error: msg,
        });
      } else {
        recordReceipt({
          schema: "parley-lockstep-receipt/1",
          ...surface,
          version: manifest.version,
          artifactSha256: expected,
          status: "failed",
          error: msg,
        });
      }
      return finishIncomplete();
    }

    if (observed.published) {
      const observedDigest = normalizeDigest(observed.sha256);
      if (!observedDigest || observedDigest !== expected) {
        const msg = `digest discrepancy for already-published ${surface.id}@${manifest.version}: expected ${expected}, observed ${observed.sha256 ?? "missing"}`;
        errors.push(msg);
        recordReceipt({
          schema: "parley-lockstep-receipt/1",
          ...surface,
          version: manifest.version,
          artifactSha256: expected,
          ...(observed.sha256 === undefined ? {} : { observedSha256: observed.sha256 }),
          status: "digest_mismatch",
          error: msg,
        });
        return finishIncomplete();
      }
      const verifiedAt = now();
      recordReceipt({
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: manifest.version,
        artifactSha256: expected,
        observedSha256: observedDigest,
        status: "skipped_matching",
        verifiedAt,
      });
      recordedStatus.set(surface.id, { status: "skipped_matching" });
      verifiedDuringRun.set(surface.id, observedDigest);
      if (surface.id === "crates-parley-vous-core") coreVerified = true;
      continue;
    }

    if (matchingPriorStaged) {
      recordReceipt({
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: manifest.version,
        artifactSha256: expected,
        status: "staged",
        ...(matchingPriorStaged.publishedAt === undefined ? {} : { publishedAt: matchingPriorStaged.publishedAt }),
      });
      stagedIds.add(surface.id);
      continue;
    }

    if (surface.id === "crates-parley-vous" && adapter.waitForIndexReady) {
      const coreEntry = manifest.artifacts.find((a) => a.id === "crates-parley-vous-core")!;
      let readiness: IndexReadiness;
      try {
        readiness = await withRetry(() => adapter.waitForIndexReady!(coreEntry, manifest.version), retryPolicy);
      } catch (err: unknown) {
        const msg = `crates.io sparse index check failed for ${coreEntry.package}@${manifest.version}: ${errorMessage(err)}`;
        errors.push(msg);
        recordReceipt({
          schema: "parley-lockstep-receipt/1",
          ...surface,
          version: manifest.version,
          artifactSha256: expected,
          status: "failed",
          error: msg,
        });
        return finishIncomplete();
      }
      if (!readiness.ready) {
        const msg =
          readiness.error ??
          `crates.io sparse index did not list ${coreEntry.package}@${manifest.version} before publishing ${surface.id}`;
        errors.push(msg);
        recordReceipt({
          schema: "parley-lockstep-receipt/1",
          ...surface,
          version: manifest.version,
          artifactSha256: expected,
          status: "failed",
          error: msg,
        });
        return finishIncomplete();
      }
    }

    const artifactPath = findArtifactPath(artifactsDir, entry);
    let outcome: PublishOutcome | void;
    try {
      outcome = await adapter.publish(entry, artifactPath, manifest.version);
    } catch (err: unknown) {
      const msg = `publish failed for ${surface.id}@${manifest.version}: ${errorMessage(err)}`;
      errors.push(msg);
      recordReceipt({
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: manifest.version,
        artifactSha256: expected,
        status: "failed",
        error: msg,
      });
      return finishIncomplete();
    }

    const publishedAt = now();
    if (outcome?.staged) {
      recordReceipt({
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: manifest.version,
        artifactSha256: expected,
        status: "staged",
        publishedAt,
      });
      stagedIds.add(surface.id);
      continue;
    }

    let afterPublish: ObservedVersion;
    try {
      afterPublish = await withRetry(() => adapter.verify(entry, manifest.version), retryPolicy);
    } catch (err: unknown) {
      const msg = `post-publish verification failed for ${surface.id}@${manifest.version}: ${errorMessage(err)}`;
      errors.push(msg);
      recordReceipt({
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: manifest.version,
        artifactSha256: expected,
        status: "failed",
        publishedAt,
        error: msg,
      });
      return finishIncomplete();
    }

    const afterDigest = normalizeDigest(afterPublish.sha256);
    if (!afterPublish.published || !afterDigest || afterDigest !== expected) {
      const msg = !afterPublish.published
        ? `post-publish verification failed: ${surface.id}@${manifest.version} is not available`
        : `post-publish digest discrepancy for ${surface.id}@${manifest.version}: expected ${expected}, observed ${afterPublish.sha256 ?? "missing"}`;
      errors.push(msg);
      recordReceipt({
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: manifest.version,
        artifactSha256: expected,
        ...(afterPublish.sha256 === undefined ? {} : { observedSha256: afterPublish.sha256 }),
        status: afterPublish.published ? "digest_mismatch" : "failed",
        publishedAt,
        error: msg,
      });
      return finishIncomplete();
    }

    const verifiedAt = now();
    recordReceipt({
      schema: "parley-lockstep-receipt/1",
      ...surface,
      version: manifest.version,
      artifactSha256: expected,
      observedSha256: afterDigest,
      status: "published",
      publishedAt,
      verifiedAt,
    });
    recordedStatus.set(surface.id, { status: "published", publishedAt });
    verifiedDuringRun.set(surface.id, afterDigest);
    if (surface.id === "crates-parley-vous-core") coreVerified = true;
  }

  // 4. Independent final verification across all 5 published surfaces before declaring `complete`.
  const finalVerified = new Map<string, string | undefined>();
  const nonStagedErrors: string[] = [];
  for (const surface of LOCKSTEP_SURFACES) {
    if (stagedIds.has(surface.id)) {
      if (!allowStaged) {
        errors.push(`staged awaiting approval: ${surface.id}@${manifest.version} is not yet publicly available`);
      }
      continue;
    }
    const entry = manifest.artifacts.find((a) => a.id === surface.id)!;
    const expected = entry.sha256.toLowerCase();
    const prev = recordedStatus.get(surface.id);

    let check: ObservedVersion;
    try {
      check = await withRetry(() => adapter.verify(entry, manifest.version), retryPolicy);
    } catch (err: unknown) {
      const msg = `final verification failed for ${surface.id}@${manifest.version}: ${errorMessage(err)}`;
      errors.push(msg);
      nonStagedErrors.push(msg);
      recordReceipt({
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: manifest.version,
        artifactSha256: expected,
        status: "failed",
        ...(prev?.publishedAt === undefined ? {} : { publishedAt: prev.publishedAt }),
        error: msg,
      });
      continue;
    }

    const observedDigest = normalizeDigest(check.sha256);
    if (!check.published || !observedDigest || observedDigest !== expected) {
      const msg = !check.published
        ? `final verification failed: ${surface.id}@${manifest.version} is not available`
        : `final verification digest mismatch for ${surface.id}@${manifest.version}: expected ${expected}, observed ${check.sha256 ?? "missing"}`;
      errors.push(msg);
      nonStagedErrors.push(msg);
      recordReceipt({
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: manifest.version,
        artifactSha256: expected,
        ...(check.sha256 === undefined ? {} : { observedSha256: check.sha256 }),
        status: check.published ? "digest_mismatch" : "failed",
        ...(prev?.publishedAt === undefined ? {} : { publishedAt: prev.publishedAt }),
        error: msg,
      });
      continue;
    }

    finalVerified.set(surface.id, observedDigest);
    recordReceipt({
      schema: "parley-lockstep-receipt/1",
      ...surface,
      version: manifest.version,
      artifactSha256: expected,
      observedSha256: observedDigest,
      status: prev?.status ?? "verified",
      ...(prev?.publishedAt === undefined ? {} : { publishedAt: prev.publishedAt }),
      verifiedAt: now(),
    });
  }

  if (nonStagedErrors.length > 0 || finalVerified.size + stagedIds.size !== LOCKSTEP_SURFACES.length) {
    return finishIncomplete(finalVerified, 1);
  }

  if (stagedIds.size > 0) {
    return finishIncomplete(finalVerified, allowStaged ? 0 : 1);
  }

  const verdict: CompletionVerdict = {
    schema: "parley-lockstep-verdict/1",
    status: "complete",
    version: manifest.version,
    checkedAt: now(),
    surfaces: LOCKSTEP_SURFACES.map((s) => {
      const entry = manifest.artifacts.find((a) => a.id === s.id)!;
      const observedSha256 = finalVerified.get(s.id);
      return {
        id: s.id,
        package: s.package,
        registry: s.registry,
        verified: true,
        artifactSha256: entry.sha256,
        ...(observedSha256 === undefined ? {} : { observedSha256 }),
      };
    }),
  };
  if (options.verdictPath) writeJson(options.verdictPath, verdict);
  return { exitCode: 0, verdict, receipts: orderedReceipts(), errors };
}

export async function runVerifyOnly(options: {
  manifest: ArtifactManifest;
  verdictPath?: string;
  receiptsDir?: string;
  adapter: Pick<RegistryAdapter, "verify" | "handlesRetries">;
  now?: () => string;
  retryPolicy?: RetryPolicy;
}): Promise<{ exitCode: 0 | 1; verdict: CompletionVerdict; errors: string[] }> {
  const now = options.now ?? (() => new Date().toISOString());
  const retryPolicy = options.adapter.handlesRetries ? SINGLE_ATTEMPT_POLICY : (options.retryPolicy ?? DEFAULT_RETRY_POLICY);
  const errors: string[] = [];
  const verified = new Map<string, string | undefined>();
  if (options.receiptsDir) {
    mkdirSync(options.receiptsDir, { recursive: true });
  }

  for (const surface of LOCKSTEP_SURFACES) {
    const entry = options.manifest.artifacts.find((a) => a.id === surface.id)!;
    const expected = entry.sha256.toLowerCase();
    const rawPrev = options.receiptsDir ? readExistingReceipt(options.receiptsDir, surface.id) : null;
    const prev =
      rawPrev && rawPrev.version === options.manifest.version && rawPrev.artifactSha256 === expected
        ? rawPrev
        : null;

    let check: ObservedVersion;
    try {
      check = await withRetry(() => options.adapter.verify(entry, options.manifest.version), retryPolicy);
    } catch (err: unknown) {
      const msg = `verify failed for ${surface.id}@${options.manifest.version}: ${errorMessage(err)}`;
      errors.push(msg);
      if (options.receiptsDir) {
        writeReceipt(options.receiptsDir, {
          schema: "parley-lockstep-receipt/1",
          ...surface,
          version: options.manifest.version,
          artifactSha256: expected,
          status: "failed",
          ...(prev?.publishedAt === undefined ? {} : { publishedAt: prev.publishedAt }),
          error: msg,
        });
      }
      continue;
    }

    const observedDigest = normalizeDigest(check.sha256);
    if (!check.published || !observedDigest || observedDigest !== expected) {
      const msg = !check.published
        ? `verify failed: ${surface.id}@${options.manifest.version} is not available`
        : `verify digest mismatch for ${surface.id}@${options.manifest.version}: expected ${expected}, observed ${check.sha256 ?? "missing"}`;
      errors.push(msg);
      if (options.receiptsDir) {
        writeReceipt(options.receiptsDir, {
          schema: "parley-lockstep-receipt/1",
          ...surface,
          version: options.manifest.version,
          artifactSha256: expected,
          ...(check.sha256 === undefined ? {} : { observedSha256: check.sha256 }),
          status: check.published ? "digest_mismatch" : "failed",
          ...(prev?.publishedAt === undefined ? {} : { publishedAt: prev.publishedAt }),
          error: msg,
        });
      }
      continue;
    }

    verified.set(surface.id, observedDigest);
    if (options.receiptsDir) {
      writeReceipt(options.receiptsDir, {
        schema: "parley-lockstep-receipt/1",
        ...surface,
        version: options.manifest.version,
        artifactSha256: expected,
        observedSha256: observedDigest,
        status: prev?.status === "published" || prev?.status === "skipped_matching" ? prev.status : "verified",
        ...(prev?.publishedAt === undefined ? {} : { publishedAt: prev.publishedAt }),
        verifiedAt: now(),
      });
    }
  }

  const complete = errors.length === 0 && verified.size === LOCKSTEP_SURFACES.length;
  const verdict: CompletionVerdict = {
    schema: "parley-lockstep-verdict/1",
    status: complete ? "complete" : "incomplete",
    version: options.manifest.version,
    checkedAt: now(),
    surfaces: LOCKSTEP_SURFACES.map((s) => {
      const entry = options.manifest.artifacts.find((a) => a.id === s.id)!;
      const observedSha256 = verified.get(s.id);
      return {
        id: s.id,
        package: s.package,
        registry: s.registry,
        verified: verified.has(s.id),
        artifactSha256: entry.sha256,
        ...(observedSha256 === undefined ? {} : { observedSha256 }),
      };
    }),
  };
  if (options.verdictPath) writeJson(options.verdictPath, verdict);
  return { exitCode: complete ? 0 : 1, verdict, errors };
}

function registryPackageUrl(surface: SurfaceId): string {
  switch (surface.registry) {
    case "npm":
      return `https://registry.npmjs.org/${encodeURIComponent(surface.package)}`;
    case "pypi":
      return `https://pypi.org/pypi/${encodeURIComponent(surface.package)}/json`;
    case "crates.io":
      return `https://crates.io/api/v1/crates/${encodeURIComponent(surface.package)}`;
  }
}

function runCmd(cmd: string, args: string[], env?: NodeJS.ProcessEnv): void {
  const res = spawnSync(cmd, args, { stdio: "inherit", env: { ...process.env, ...env } });
  if (res.status !== 0) {
    throw new Error(`${cmd} ${args.join(" ")} exited with status ${res.status ?? "null"}`);
  }
}

export function createLiveAdapter(options?: LiveAdapterOptions): RegistryAdapter {
  const fetchImpl: FetchLike = options?.fetchImpl ?? ((input, init) => fetch(input, init));
  const retryPolicy: RetryPolicy = options?.retryPolicy ?? DEFAULT_RETRY_POLICY;
  const verifyPoll: PollPolicy = options?.verifyPoll ?? DEFAULT_VERIFY_POLL;
  const indexPoll: PollPolicy = options?.indexPoll ?? DEFAULT_INDEX_POLL;
  const runCmdImpl = options?.runCmdImpl ?? runCmd;

  const fetchJson = async (
    url: string,
    policy: RetryPolicy = retryPolicy,
  ): Promise<{ status: number; body?: Record<string, unknown> }> =>
    withRetry(async () => {
      const res = await fetchImpl(url, { headers: { "User-Agent": USER_AGENT } });
      if (res.status === 404) return { status: 404 };
      if (!res.ok) {
        throw new HttpStatusError(res.status, url, `HTTP ${res.status} for ${url}`, parseRetryAfterMs(res.headers.get("retry-after")));
      }
      return { status: res.status, body: (await res.json()) as Record<string, unknown> };
    }, policy);

  const fetchText = async (
    url: string,
    policy: RetryPolicy = retryPolicy,
  ): Promise<{ status: number; text?: string }> =>
    withRetry(async () => {
      const res = await fetchImpl(url, { headers: { "User-Agent": USER_AGENT } });
      if (res.status === 404) return { status: 404 };
      if (!res.ok) {
        throw new HttpStatusError(res.status, url, `HTTP ${res.status} for ${url}`, parseRetryAfterMs(res.headers.get("retry-after")));
      }
      return { status: res.status, text: await res.text() };
    }, policy);

  const fetchSha256 = async (url: string, policy: RetryPolicy = retryPolicy): Promise<string> =>
    withRetry(async () => {
      const res = await fetchImpl(url, { headers: { "User-Agent": USER_AGENT } });
      if (!res.ok) {
        throw new HttpStatusError(
          res.status,
          url,
          `HTTP ${res.status} fetching artifact ${url}`,
          parseRetryAfterMs(res.headers.get("retry-after")),
        );
      }
      const buf = Buffer.from(await res.arrayBuffer());
      return createHash("sha256").update(buf).digest("hex");
    }, policy);

  const inspectLive = async (
    surface: SurfaceId & { file?: string },
    version: string,
    policy: RetryPolicy = retryPolicy,
  ): Promise<ObservedVersion> => {
    switch (surface.registry) {
      case "npm": {
        const url = `https://registry.npmjs.org/${encodeURIComponent(surface.package)}/${encodeURIComponent(version)}`;
        const res = await fetchJson(url, policy);
        if (res.status === 404) return { published: false };
        const dist = (res.body?.dist ?? {}) as { tarball?: string };
        if (!dist.tarball) return { published: true };
        try {
          const sha256 = await fetchSha256(dist.tarball, policy);
          return { published: true, sha256 };
        } catch (err: unknown) {
          // Tarball CDN propagation can lag briefly behind metadata 200; treat 404 as digest not yet available.
          if (err instanceof HttpStatusError && err.status === 404) {
            return { published: true };
          }
          throw err;
        }
      }
      case "pypi": {
        const url = `https://pypi.org/pypi/${encodeURIComponent(surface.package)}/${encodeURIComponent(version)}/json`;
        const res = await fetchJson(url, policy);
        if (res.status === 404) return { published: false };
        const urls = Array.isArray(res.body?.urls)
          ? (res.body!.urls as Array<{ filename?: string; packagetype?: string; digests?: { sha256?: string } }>)
          : [];
        const wheel = surface.file
          ? urls.find((u) => u.filename === surface.file)
          : urls.find((u) => u.packagetype === "bdist_wheel");
        const sha256 = wheel?.digests?.sha256;
        return { published: true, ...(sha256 === undefined ? {} : { sha256 }) };
      }
      case "crates.io": {
        const url = `https://crates.io/api/v1/crates/${encodeURIComponent(surface.package)}/${encodeURIComponent(version)}`;
        const res = await fetchJson(url, policy);
        if (res.status === 404) return { published: false };
        const ver = (res.body?.version ?? {}) as { checksum?: string };
        return { published: true, ...(ver.checksum === undefined ? {} : { sha256: ver.checksum }) };
      }
    }
  };

  const waitForLive = async (surface: SurfaceId & { file?: string }, version: string): Promise<ObservedVersion> => {
    const attempts = Math.max(1, verifyPoll.attempts);
    const sleep = verifyPoll.sleep ?? defaultSleep;
    let lastOutcome: { kind: "observed"; value: ObservedVersion } | { kind: "error"; error: unknown } | null = null;

    for (let i = 0; i < attempts; i++) {
      try {
        // Single-attempt fetch inside poll loop so retries are not multiplied across layers.
        const res = await inspectLive(surface, version, SINGLE_ATTEMPT_POLICY);
        lastOutcome = { kind: "observed", value: res };
        if (res.published && res.sha256) return res;
      } catch (err: unknown) {
        if (!isTransientError(err)) throw err;
        lastOutcome = { kind: "error", error: err };
      }
      if (i < attempts - 1) {
        await sleep(verifyPoll.delayMs);
      }
    }
    if (lastOutcome?.kind === "error") throw lastOutcome.error;
    if (lastOutcome?.kind === "observed" && lastOutcome.value.published) return lastOutcome.value;
    return { published: false };
  };

  const waitForIndexReady = async (entry: ArtifactEntry, version: string): Promise<IndexReadiness> => {
    const url = cratesSparseIndexUrl(entry.package);
    const expected = entry.sha256.toLowerCase();
    const attempts = Math.max(1, indexPoll.attempts);
    const sleep = indexPoll.sleep ?? defaultSleep;
    let lastError: unknown = undefined;

    for (let i = 0; i < attempts; i++) {
      try {
        const res = await fetchText(url, SINGLE_ATTEMPT_POLICY);
        lastError = undefined;
        if (res.status !== 404 && res.text) {
          for (const rawLine of res.text.split("\n")) {
            const line = rawLine.trim();
            if (!line) continue;
            let parsed: { vers?: unknown; cksum?: unknown; yanked?: unknown };
            try {
              parsed = JSON.parse(line) as { vers?: unknown; cksum?: unknown; yanked?: unknown };
            } catch {
              continue;
            }
            if (parsed.vers !== version) continue;
            if (parsed.yanked === true) {
              return {
                ready: false,
                error: `crates.io sparse index lists ${entry.package}@${version} as yanked`,
              };
            }
            const rawCksum = typeof parsed.cksum === "string" ? parsed.cksum : undefined;
            const normalized = normalizeDigest(rawCksum);
            if (normalized === expected) {
              return { ready: true, sha256: normalized };
            }
            return {
              ready: false,
              ...(rawCksum === undefined ? {} : { sha256: rawCksum }),
              error: `crates.io sparse index checksum mismatch for ${entry.package}@${version}: expected ${expected}, observed ${rawCksum ?? "missing"}`,
            };
          }
        }
      } catch (err: unknown) {
        if (!isTransientError(err)) throw err;
        lastError = err;
      }
      if (i < attempts - 1) {
        await sleep(indexPoll.delayMs);
      }
    }

    if (lastError !== undefined) {
      return {
        ready: false,
        error: `crates.io sparse index unavailable for ${entry.package}@${version}: ${errorMessage(lastError)}`,
      };
    }
    return {
      ready: false,
      error: `${entry.package}@${version} not yet visible in crates.io sparse index (${url}) after ${attempts} attempt(s)`,
    };
  };

  const hasOidc = Boolean(process.env.ACTIONS_ID_TOKEN_REQUEST_URL && process.env.ACTIONS_ID_TOKEN_REQUEST_TOKEN);
  return {
    handlesRetries: true,
    async preflight(surface, _version) {
      let status: number;
      try {
        const res = await fetchJson(registryPackageUrl(surface));
        status = res.status;
      } catch (err: unknown) {
        return { ok: false, firstPublication: false, authMode: "unreachable", error: errorMessage(err) };
      }
      const firstPublication = status === 404;
      if (surface.registry === "npm") {
        if (!hasOidc && !process.env.NODE_AUTH_TOKEN) {
          return {
            ok: false,
            firstPublication,
            authMode: "missing",
            error: "npm requires GitHub OIDC (hosted runner) or NODE_AUTH_TOKEN",
          };
        }
        return { ok: true, firstPublication, authMode: hasOidc ? "oidc" : "token" };
      }
      if (surface.registry === "pypi") {
        if (!hasOidc && !process.env.UV_PUBLISH_TOKEN) {
          return {
            ok: false,
            firstPublication,
            authMode: "missing",
            error: "PyPI requires GitHub OIDC or UV_PUBLISH_TOKEN",
          };
        }
        return { ok: true, firstPublication, authMode: hasOidc ? "oidc" : "token" };
      }
      if (!process.env.CARGO_REGISTRY_TOKEN) {
        return { ok: false, firstPublication, authMode: "missing", error: "crates.io requires CARGO_REGISTRY_TOKEN" };
      }
      return { ok: true, firstPublication, authMode: "token" };
    },
    inspect: inspectLive,
    async publish(entry, artifactPath, version) {
      if (entry.registry === "npm") {
        runCmdImpl("npx", ["-y", "npm@latest", "stage", "publish", artifactPath, "--access", "public", "--provenance"]);
        return { staged: true };
      }
      if (entry.registry === "pypi") {
        const args = ["publish", artifactPath];
        if (!process.env.UV_PUBLISH_TOKEN) args.push("--trusted-publishing", "always");
        runCmdImpl("uv", args);
        return;
      }
      const approvedDigest = sha256File(artifactPath);
      if (approvedDigest !== entry.sha256) {
        throw new Error(`approved crate archive digest mismatch for ${entry.id}: expected ${entry.sha256}, got ${approvedDigest}`);
      }
      const packaged = resolve("target", "package", `${entry.package}-${version}.crate`);
      runCmdImpl("cargo", ["package", "-p", entry.package, "--locked", "--no-verify"]);
      const repackagedDigest = sha256File(packaged);
      if (repackagedDigest !== entry.sha256) {
        throw new Error(
          `repackaged crate digest mismatch for ${entry.id}: expected approved ${entry.sha256}, got ${repackagedDigest} — refusing to publish unapproved bytes`,
        );
      }
      runCmdImpl("cargo", ["publish", "-p", entry.package, "--locked", "--no-verify"]);
    },
    verify: (entry, version) => waitForLive(entry, version),
    waitForIndexReady,
  };
}

export function formatStepSummary(options: {
  manifest: ArtifactManifest;
  receiptsDir?: string;
  verdict?: CompletionVerdict;
  runId?: string;
}): string {
  const { manifest, receiptsDir, verdict, runId } = options;
  const lines: string[] = [];
  lines.push(`### Lockstep publication summary (\`v${manifest.version}\`)`);
  lines.push("");
  if (verdict) {
    const stagedLabel =
      verdict.staged && verdict.staged.length > 0 ? ` (staged awaiting approval: ${verdict.staged.join(", ")})` : "";
    lines.push(`- **Verdict:** \`${verdict.status}\`${stagedLabel}`);
    lines.push(`- **Checked at:** \`${verdict.checkedAt}\``);
    lines.push("");
  }
  lines.push("| Surface | Package | Registry | File | Status | Artifact SHA-256 | Observed SHA-256 |");
  lines.push("| --- | --- | --- | --- | --- | --- | --- |");

  for (const surface of LOCKSTEP_SURFACES) {
    const entry = manifest.artifacts.find((a) => a.id === surface.id);
    if (!entry) continue;
    const receipt = receiptsDir ? readExistingReceipt(receiptsDir, surface.id) : null;
    const verdictSurface = verdict?.surfaces.find((s) => s.id === surface.id);
    const status = receipt?.status ?? (verdictSurface?.verified ? "verified" : "pending");
    const observed = receipt?.observedSha256 ?? verdictSurface?.observedSha256 ?? "—";
    lines.push(
      `| \`${entry.id}\` | \`${entry.package}\` | ${entry.registry} | \`${entry.file}\` | \`${status}\` | \`${entry.sha256}\` | ${observed === "—" ? "—" : `\`${observed}\``} |`,
    );
  }

  if (verdict?.staged && verdict.staged.length > 0) {
    lines.push("");
    lines.push("#### Next step: approve staged npm release and resume");
    lines.push("");
    lines.push(`1. Approve the staged release (${verdict.staged.map((s) => `\`${s}\``).join(", ")}) in npm with 2FA.`);
    lines.push(
      `2. Re-dispatch \`release-lockstep.yml\` at tag \`v${manifest.version}\` with \`dry_run: false\` and \`resume_run_id: ${runId ?? "<this-run-id>"}\` (plus the same \`candidate_run_id\` and \`evidence_run_id\`) to verify all five surfaces and create the GitHub release.`,
    );
  }

  lines.push("");
  return lines.join("\n");
}

function getFlag(args: string[], name: string): string | undefined {
  const idx = args.indexOf(name);
  if (idx === -1 || idx + 1 >= args.length) return undefined;
  return args[idx + 1];
}

async function main(argv: string[]): Promise<void> {
  const [cmd, ...rest] = argv;
  if (cmd === "manifest") {
    const version = getFlag(rest, "--version");
    const npm = getFlag(rest, "--npm");
    const python = getFlag(rest, "--python");
    const cratesCore = getFlag(rest, "--crates-core");
    const cratesMain = getFlag(rest, "--crates-main");
    const cratesWesley = getFlag(rest, "--crates-wesley");
    const outPath = getFlag(rest, "--out");
    if (!version || !npm || !python || !cratesCore || !cratesMain || !cratesWesley || !outPath) {
      console.error("usage: lockstep-publish.ts manifest --version V --npm F --python F --crates-core F --crates-main F --crates-wesley F --out artifacts.json");
      process.exit(2);
    }
    const manifest = buildArtifactManifest({
      version,
      files: {
        "npm-parley-vous": resolve(npm),
        "pypi-parley-vous": resolve(python),
        "crates-parley-vous-core": resolve(cratesCore),
        "crates-parley-vous": resolve(cratesMain),
        "crates-wesley-parley-vous": resolve(cratesWesley),
      },
      outPath: resolve(outPath),
    });
    console.log(JSON.stringify({ event: "lockstep.manifest", version: manifest.version, count: manifest.artifacts.length, outPath: resolve(outPath) }));
    return;
  }

  if (cmd === "verify-local") {
    const manifestPath = getFlag(rest, "--manifest");
    const artifactsDir = getFlag(rest, "--artifacts-dir");
    if (!manifestPath || !artifactsDir) {
      console.error("usage: lockstep-publish.ts verify-local --manifest artifacts.json --artifacts-dir DIR");
      process.exit(2);
    }
    const manifest = loadArtifactManifest(resolve(manifestPath));
    const errors = verifyLocalArtifacts(manifest, resolve(artifactsDir));
    if (errors.length > 0) {
      for (const e of errors) console.error(`ERROR: ${e}`);
      process.exit(1);
    }
    console.log(JSON.stringify({ event: "lockstep.verify_local", ok: true, version: manifest.version }));
    return;
  }

  if (cmd === "preflight") {
    const manifestPath = getFlag(rest, "--manifest");
    if (!manifestPath) {
      console.error("usage: lockstep-publish.ts preflight --manifest artifacts.json");
      process.exit(2);
    }
    const manifest = loadArtifactManifest(resolve(manifestPath));
    const adapter = createLiveAdapter();
    let ok = true;
    for (const surface of LOCKSTEP_SURFACES) {
      const res = await adapter.preflight(surface, manifest.version);
      console.log(JSON.stringify({ event: "lockstep.preflight", id: surface.id, ...res }));
      if (!res.ok) ok = false;
    }
    process.exit(ok ? 0 : 1);
  }

  if (cmd === "publish") {
    const manifestPath = getFlag(rest, "--manifest");
    const artifactsDir = getFlag(rest, "--artifacts-dir");
    const receiptsDir = getFlag(rest, "--receipts-dir");
    const verdictPath = getFlag(rest, "--verdict");
    const allowStaged = rest.includes("--allow-staged");
    if (!manifestPath || !artifactsDir || !receiptsDir) {
      console.error(
        "usage: lockstep-publish.ts publish --manifest artifacts.json --artifacts-dir DIR --receipts-dir DIR [--verdict verdict.json] [--allow-staged]",
      );
      process.exit(2);
    }
    const manifest = loadArtifactManifest(resolve(manifestPath));
    const res = await runLockstepPublish({
      manifest,
      artifactsDir: resolve(artifactsDir),
      receiptsDir: resolve(receiptsDir),
      ...(verdictPath ? { verdictPath: resolve(verdictPath) } : {}),
      adapter: createLiveAdapter(),
      allowStaged,
    });
    for (const e of res.errors) console.error(`ERROR: ${e}`);
    console.log(
      JSON.stringify({
        event: "lockstep.publish",
        status: res.verdict.status,
        ...(res.verdict.staged ? { staged: res.verdict.staged } : {}),
        version: manifest.version,
        errors: res.errors.length,
      }),
    );
    process.exit(res.exitCode);
  }

  if (cmd === "verify") {
    const manifestPath = getFlag(rest, "--manifest");
    const receiptsDir = getFlag(rest, "--receipts-dir");
    const verdictPath = getFlag(rest, "--verdict");
    if (!manifestPath || !verdictPath) {
      console.error("usage: lockstep-publish.ts verify --manifest artifacts.json --verdict verdict.json [--receipts-dir DIR]");
      process.exit(2);
    }
    const manifest = loadArtifactManifest(resolve(manifestPath));
    const res = await runVerifyOnly({
      manifest,
      verdictPath: resolve(verdictPath),
      ...(receiptsDir ? { receiptsDir: resolve(receiptsDir) } : {}),
      adapter: createLiveAdapter(),
    });
    for (const e of res.errors) console.error(`ERROR: ${e}`);
    console.log(JSON.stringify({ event: "lockstep.verify", status: res.verdict.status, version: manifest.version, errors: res.errors.length }));
    process.exit(res.exitCode);
  }

  if (cmd === "summary") {
    const manifestPath = getFlag(rest, "--manifest");
    const receiptsDir = getFlag(rest, "--receipts-dir");
    const verdictPath = getFlag(rest, "--verdict");
    const runId = getFlag(rest, "--run-id");
    if (!manifestPath) {
      console.error("usage: lockstep-publish.ts summary --manifest artifacts.json [--receipts-dir DIR] [--verdict verdict.json] [--run-id ID]");
      process.exit(2);
    }
    const manifest = loadArtifactManifest(resolve(manifestPath));
    let verdict: CompletionVerdict | undefined;
    if (verdictPath && existsSync(resolve(verdictPath))) {
      verdict = JSON.parse(readFileSync(resolve(verdictPath), "utf8")) as CompletionVerdict;
    }
    process.stdout.write(
      formatStepSummary({
        manifest,
        ...(receiptsDir ? { receiptsDir: resolve(receiptsDir) } : {}),
        ...(verdict ? { verdict } : {}),
        ...(runId ? { runId } : {}),
      }),
    );
    return;
  }

  console.error("usage: lockstep-publish.ts <manifest|verify-local|preflight|publish|verify|summary> ...");
  process.exit(2);
}

if (import.meta.main) {
  await main(process.argv.slice(2));
}

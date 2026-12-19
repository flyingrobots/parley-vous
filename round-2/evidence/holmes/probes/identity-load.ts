// Identity/readiness probes against the canonical loader. Scratch copies only.
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { CoreIdentityError, loadBundledCore, loadVerifiedCore } from "$TMPDIR/…";
import { identityOnly } from "$TMPDIR/…";

const scratch = "$TMPDIR/…";
mkdirSync(scratch, { recursive: true });

const identityPath = "$TMPDIR/…";
const artifactPath = "$TMPDIR/…";
const identity = JSON.parse(readFileSync(identityPath, "utf8"));
const artifact = readFileSync(artifactPath);
const digest = createHash("sha256").update(artifact).digest("hex");

const results: Record<string, unknown>[] = [];

function record(name: string, fn: () => unknown) {
  try {
    const value = fn();
    results.push({ name, outcome: "accepted", value });
  } catch (error) {
    const err = error as Error & { code?: string };
    results.push({ name, outcome: "refused", code: err.code ?? null, name_of_error: err.name, message: err.message });
  }
}

record("hash_matches_pin", () => {
  if (digest !== identity.coreSha256) throw new Error(`digest ${digest} != pin ${identity.coreSha256}`);
  return { digest, pin: identity.coreSha256 };
});

record("loadVerifiedCore_linux_artifact_with_committed_pin", () => {
  const bridge = loadVerifiedCore(artifact, identity, identityOnly);
  const raw = new TextDecoder().decode(bridge.identity());
  return { identity: JSON.parse(raw) };
});

record("loadVerifiedCore_one_byte_mutation", () => {
  const mutated = Buffer.from(artifact);
  mutated[mutated.length - 1] = mutated[mutated.length - 1]! ^ 0xff;
  loadVerifiedCore(mutated, identity, identityOnly);
  return "unexpectedly accepted";
});

record("loadVerifiedCore_truncated_bytes", () => {
  loadVerifiedCore(artifact.subarray(0, 16), identity, identityOnly);
  return "unexpectedly accepted";
});

const bundled = join(scratch, "bundled");
mkdirSync(bundled, { recursive: true });
writeFileSync(join(bundled, "identity.json"), readFileSync(identityPath));
copyFileSync(artifactPath, join(bundled, "parley-vous.wasm"));

record("loadBundledCore_complete_scratch_copy", () => {
  const bridge = loadBundledCore(pathToFileURL(bundled + "/"), identityOnly);
  return { identity: JSON.parse(new TextDecoder().decode(bridge.identity())) };
});

const missing = join(scratch, "missing-wasm");
mkdirSync(missing, { recursive: true });
writeFileSync(join(missing, "identity.json"), readFileSync(identityPath));
record("loadBundledCore_missing_wasm", () => {
  loadBundledCore(pathToFileURL(missing + "/"), identityOnly);
  return "unexpectedly accepted";
});

const mismatch = join(scratch, "mismatch");
mkdirSync(mismatch, { recursive: true });
writeFileSync(join(mismatch, "identity.json"), readFileSync(identityPath));
const mutated = Buffer.from(artifact);
mutated[0] = mutated[0]! ^ 0xff;
writeFileSync(join(mismatch, "parley-vous.wasm"), mutated);
record("loadBundledCore_byte_mismatch", () => {
  loadBundledCore(pathToFileURL(mismatch + "/"), identityOnly);
  return "unexpectedly accepted";
});

const unread = join(scratch, "unreadable-identity");
mkdirSync(unread, { recursive: true });
writeFileSync(join(unread, "identity.json"), "{");
copyFileSync(artifactPath, join(unread, "parley-vous.wasm"));
record("loadBundledCore_unreadable_identity", () => {
  loadBundledCore(pathToFileURL(unread + "/"), identityOnly);
  return "unexpectedly accepted";
});

console.log(JSON.stringify({ digest, pin: identity.coreSha256, results }, null, 2));
if (results.some((r) => r.name !== "hash_matches_pin" && r.outcome === "accepted" && String(r.name).includes("mismatch"))) {
  process.exitCode = 1;
}
void CoreIdentityError;

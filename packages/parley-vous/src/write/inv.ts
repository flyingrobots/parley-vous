// `inv` (spec §2.2): the identity of a question. This package's derivation, which the spec asks
// every supplier to document:
//
//   inv = SHA-256 over the canonical JSON (keys sorted, no whitespace, UTF-8) of
//     { tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }
//
// A `bigint` in `resolved` is canonical as its exact digits, the JSON number it is written as
// (flyingrobots/parley#171), so two questions that differ in an integer beyond the safe range
// have two identities. Integer-valued numbers use their shortest JSON decimal expanded to digits.
//
// `resolved` is the interpretation after defaults, with every declared secret already replaced by
// `[redacted]`, so the fact of supply enters by name and the value never does; the input
// descriptors in the preimage are the redacted ones for the same reason. Input digests are over
// bytes, never paths alone; a `tree` input digests its regular files in sorted path order,
// skipping every `.parley-vous` directory and every path under the declaration's `exclude` list. The
// working directory, the run id, the receipt path, the session and the clock are not in the
// preimage. If any declared input could not be read, there is no `inv`.
import { createHash } from "node:crypto";
import { exactNoHooks, plain, unwritableClause, unwritablePlain } from "./exact.ts";
import { readFileSync, statSync } from "node:fs";
import { resolve } from "node:path";
import type { CanonicalOutcome, CanonicalRequest, ComputeInvOutcome, ComputeInvRequest, DigestTreeOutcome, DigestTreeRequest } from "../bridge.generated.ts";
import { nodePorts } from "../core/node-host.ts";
import { response } from "../core/opened-run.ts";
import { callStandaloneBridge, loadWriterBridge } from "../core/writer-plan.ts";
import type { InputDescriptor } from "../messages.generated.ts";

const utf8 = new TextEncoder();

/**
 * The canonical JSON of a value as the serialiser would write it (`plain`): a `Date` is its
 * string, a boxed number its number, and a function has no member. So the identity is of what
 * the receipt holds, and two values written differently are never one `inv`. `key` is the name
 * the value sits under, which a `toJSON` hook is called with; `""` for a whole document.
 */
export function canonical(v: unknown, key = ""): string { return canonicalPlain(plain(v, key)); }

/** `canonical` for a value that is plain data already (`plain`'s result): no hook is called. */
export function canonicalPlain(v: unknown): string {
  const fault = unwritablePlain(v, false);
  if (fault !== undefined) throw new TypeError(unwritableClause(fault));
  const request: CanonicalRequest = { valueJson: exactNoHooks(v) };
  const reply = response<CanonicalOutcome>(
    callStandaloneBridge((bridge) => bridge.canonical(utf8.encode(exactNoHooks(request)))),
  );
  if (reply.outcome.code !== "inv.canonicalized" || typeof reply.text !== "string") {
    throw Object.assign(new TypeError(reply.outcome.code), { outcome: reply.outcome });
  }
  return reply.text;
}

export function sha256(bytes: Uint8Array | string): string { return createHash("sha256").update(bytes).digest("hex"); }

export interface InputDecl {
  path: string;
  role?: string;
  /** Ask the core to digest this input at settlement without a fallback acquisition warning. */
  digestAtEnd?: boolean;
  /** Relative paths under a `tree` input to leave out of its digest, such as a credential file. */
  exclude?: readonly string[];
}
/** One declared input as the head and `receipt.inputs` carry it: the generated message part. */
export type { InputDescriptor };

export function computeInv(pre: { tool: string; v: string; command: string; resolved: unknown; inputs: InputDescriptor[] }): string | undefined {
  if (pre.inputs.some((i) => i.sha256 === undefined)) return undefined;
  return computeInvPlain({ ...pre, resolved: plain(pre.resolved, "resolved") });
}

const isPlainObject = (v: unknown): v is Record<string, unknown> =>
  v !== null && typeof v === "object" && !Array.isArray(v);

/** `computeInv` for a preimage whose `resolved` is plain data already; the writer's own call. */
export function computeInvPlain(pre: { tool: string; v: string; command: string; resolved: unknown; inputs: InputDescriptor[] }): string | undefined {
  if (pre.inputs.some((i) => i.sha256 === undefined)) return undefined;
  const fault = unwritablePlain(pre.resolved, false);
  if (fault !== undefined) throw new TypeError(unwritableClause(fault));
  if (!isPlainObject(pre.resolved)) {
    const inputs = pre.inputs.map((i) => ({
      path: i.path,
      ...(i.role !== undefined ? { role: i.role } : {}),
      ...(i.sha256 !== undefined ? { sha256: i.sha256 } : {}),
    }));
    return sha256(canonicalPlain({
      tool: pre.tool,
      v: pre.v,
      command: pre.command,
      ...(pre.resolved !== undefined ? { resolved: pre.resolved } : {}),
      inputs,
    }));
  }
  const request: ComputeInvRequest = {
    tool: pre.tool,
    v: pre.v,
    command: pre.command,
    resolved: pre.resolved,
    inputs: pre.inputs.map((i) => ({
      path: i.path,
      ...(i.role !== undefined ? { role: i.role } : {}),
      ...(i.sha256 !== undefined ? { sha256: i.sha256 } : {}),
      ...(i.error !== undefined ? { error: i.error } : {}),
    })),
  };
  const reply = response<ComputeInvOutcome>(
    callStandaloneBridge((bridge) => bridge.computeInv(utf8.encode(exactNoHooks(request)))),
  );
  if (reply.outcome.code === "inv.computed" && typeof reply.inv === "string") return reply.inv;
  if (reply.outcome.code === "inv.unavailable") return undefined;
  throw Object.assign(new TypeError(reply.outcome.code), { outcome: reply.outcome });
}

/** Digest a directory through the core's held-directory walk, with no symbolic links followed. */
export function digestTree(root: string, exclude: readonly string[] = []): string {
  const cwd = process.cwd();
  const bridge = loadWriterBridge(nodePorts({ cwd }));
  const request: DigestTreeRequest = { root: resolve(cwd, root), exclude: [...exclude] };
  const reply = response<DigestTreeOutcome>(bridge.digestTree(Buffer.from(exactNoHooks(request))));
  if (reply.outcome.code !== "tree.digested" || typeof reply.digest !== "string") {
    throw new Error(reply.outcome.code);
  }
  return reply.digest;
}

/** Digest a declared input by role; an unreadable input yields an `error` code and no digest. A relative path is resolved against `cwd`; an absolute one stands. */
export function digestInput(cwd: string, input: InputDecl, supplied?: Uint8Array): InputDescriptor {
  const base: InputDescriptor = { path: input.path, ...(input.role ? { role: input.role } : {}) };
  try {
    if (input.role === "stdin") return supplied ? { ...base, sha256: sha256(supplied) } : { ...base, error: "input.unread" };
    if (supplied) return { ...base, sha256: sha256(supplied) };
    const p = resolve(cwd, input.path);
    const st = statSync(p);
    if (st.isDirectory() || input.role === "tree") return { ...base, sha256: digestTree(p, input.exclude ?? []) };
    return { ...base, sha256: sha256(readFileSync(p)) };
  } catch {
    return { ...base, error: "input.unreadable" };
  }
}

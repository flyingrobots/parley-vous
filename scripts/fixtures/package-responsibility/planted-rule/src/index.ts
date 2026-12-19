// A planted copy of the invocation rule (spec §2.2). The check must fail on this module.
import { createHash } from "node:crypto";

export function computeInv(pre: {
  tool: string;
  v: string;
  command: string;
  resolved: unknown;
  inputs: { path: string; role?: string; sha256?: string }[];
}): string | undefined {
  if (pre.inputs.some((input) => input.sha256 === undefined)) return undefined;
  const canonical = JSON.stringify({
    tool: pre.tool,
    v: pre.v,
    command: pre.command,
    resolved: pre.resolved,
    inputs: pre.inputs.map((input) => ({ path: input.path, role: input.role, sha256: input.sha256 })),
  });
  return createHash("sha256").update(canonical).digest("hex");
}

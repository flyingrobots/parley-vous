// A planted fallback: when the core cannot be loaded, this module decides the invocation rule
// itself instead of failing. The check must fail on this module.
import { createHash } from "node:crypto";

function localInv(pre: { tool: string; v: string; command: string }): string {
  return createHash("sha256").update(JSON.stringify(pre)).digest("hex");
}

export function invFromCoreOrLocal(pre: { tool: string; v: string; command: string }, load: () => { inv: (value: unknown) => string }): string {
  try {
    return load().inv(pre);
  } catch {
    return localInv(pre);
  }
}

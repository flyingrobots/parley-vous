// A built-in history transform (flyingrobots/parley#59): keep a declared set of strings off the
// shared timeline that are fine in a local receipt and wrong on a stream other people and tools
// read — a username in a path, a hostname, a private repository name.
import type { HistoryTransform } from "../../core/contracts.ts";
import { DIGEST_KEYS } from "../run.ts";

const MARK = "[redacted]";

function replaceLongestFirst(text: string, ordered: readonly string[]): string {
  let out = text;
  for (const v of ordered) {
    if (out.includes(v)) out = out.split(v).join(MARK);
  }
  return out;
}

function projectValue(v: unknown, ordered: readonly string[], skipKeys: ReadonlySet<string>): unknown {
  if (typeof v === "string") return replaceLongestFirst(v, ordered);
  if (Array.isArray(v)) return v.map((item) => projectValue(item, ordered, skipKeys));
  if (v !== null && typeof v === "object") {
    const out: Record<string, unknown> = {};
    for (const [k, child] of Object.entries(v)) {
      const nextKey = replaceLongestFirst(k, ordered);
      out[nextKey] = skipKeys.has(k) ? child : projectValue(child, ordered, skipKeys);
    }
    return out;
  }
  return v;
}

/**
 * A projection that replaces `values` inside the stream copy's body (longest value first, keys
 * included) while leaving the §1.3 envelope and `DIGEST_KEYS` untouched.
 */
export function declaredProjection(values: readonly string[]): HistoryTransform | undefined {
  const ordered = [...new Set(values)].filter((v) => v.length > 0).sort((a, b) => b.length - a.length);
  if (ordered.length === 0) return undefined;
  return function declaredProjection(record: Record<string, unknown>): Record<string, unknown> {
    const { event, t, seq, run, producer, _schema, ...body } = record;
    const projected = projectValue(body, ordered, DIGEST_KEYS) as Record<string, unknown>;
    return { event, t, seq, run, ...(producer !== undefined ? { producer } : {}), ...projected, _schema };
  };
}

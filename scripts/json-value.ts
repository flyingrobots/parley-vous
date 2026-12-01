// What a schema text states, and whether two state the same JSON value: rule (A) of spec §4.5.
// One module, used by the schema loader (scripts/check-examples.ts), scripts/schemas.test.ts and
// the release-eligibility checker (scripts/release-check.ts), so the three cannot come to read a
// released version differently.

/** A schema text read for comparison, or why it states no single value. */
export type SchemaRead =
  | { readonly ok: true; readonly value: unknown }
  | { readonly ok: false; readonly problem: string; readonly at: readonly string[]; readonly partial: unknown };

/** Read a schema text for comparison. Throws exactly when `JSON.parse` throws. */
export function readSchemaText(text: string): SchemaRead {
  return { ok: true, value: JSON.parse(text) as unknown };
}

/**
 * Whether two values read by `readSchemaText` are one JSON value: objects equal member for member
 * whatever their order, arrays equal item for item in order, and scalars equal.
 */
export function sameJsonValue(a: unknown, b: unknown): boolean {
  if (Array.isArray(a) || Array.isArray(b)) {
    return Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((x, i) => sameJsonValue(x, b[i]));
  }
  if (a !== null && b !== null && typeof a === "object" && typeof b === "object") {
    const ka = Object.keys(a), kb = Object.keys(b);
    return ka.length === kb.length && ka.every((k) => Object.hasOwn(b, k) && sameJsonValue((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k]));
  }
  return a === b;
}

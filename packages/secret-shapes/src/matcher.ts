import type { SecretPattern } from "./index.ts";

export type SecretShapeMatcher = (value: string) => string | null;

// Compile each list once. The callable keeps the expressions private and has no global cursor.
const compiledFor = new WeakMap<readonly SecretPattern[], SecretShapeMatcher>();

export function compileSecretPatterns(patterns: readonly SecretPattern[]): SecretShapeMatcher {
  const cached = compiledFor.get(patterns);
  if (cached !== undefined) return cached;
  const compiled = patterns.map((pattern) => ({ name: pattern.name, re: new RegExp(pattern.regex) }));
  const match = (value: string): string | null => {
    for (const pattern of compiled) {
      if (pattern.re.test(value)) return pattern.name;
    }
    return null;
  };
  compiledFor.set(patterns, match);
  return match;
}

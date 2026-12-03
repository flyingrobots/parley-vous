import type { SecretPattern } from "./index.ts";

export type SecretShapeMatcher = ((value: string) => string | null) & {
  readonly isEmpty: boolean;
};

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
  const matcher = Object.freeze(Object.assign(match, { isEmpty: compiled.length === 0 }));
  compiledFor.set(patterns, matcher);
  return matcher;
}

import type { SecretPattern } from "./index.ts";

export interface CompiledSecretPattern {
  readonly name: string;
  readonly re: RegExp;
}

// Compile each list once. Each regex is case-sensitive and has no global cursor.
const compiledFor = new WeakMap<readonly SecretPattern[], readonly CompiledSecretPattern[]>();

export function compileSecretPatterns(patterns: readonly SecretPattern[]): readonly CompiledSecretPattern[] {
  const cached = compiledFor.get(patterns);
  if (cached !== undefined) return cached;
  const compiled = patterns.map((pattern) => ({ name: pattern.name, re: new RegExp(pattern.regex) }));
  compiledFor.set(patterns, compiled);
  return compiled;
}

export function matchCompiledSecretShape(value: string, patterns: readonly CompiledSecretPattern[]): string | null {
  for (const pattern of patterns) {
    if (pattern.re.test(value)) return pattern.name;
  }
  return null;
}

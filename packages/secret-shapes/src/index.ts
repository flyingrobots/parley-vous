import patterns from "./patterns.json";
import { compileSecretPatterns, matchCompiledSecretShape } from "./matcher.ts";

/** One published or recognizable credential shape. */
export interface SecretPattern {
  readonly name: string;
  readonly regex: string;
  readonly why: string;
}

export const SECRET_PATTERNS: readonly SecretPattern[] = Object.freeze(patterns);

/** Return the first supported detector name, or null. The match text stays with the caller. */
export function findSecretShape(value: string): string | null {
  return matchCompiledSecretShape(value, compileSecretPatterns(SECRET_PATTERNS));
}

export interface SecretPattern {
  readonly name: string;
  readonly regex: string;
  readonly why: string;
}

export const SECRET_PATTERNS: readonly SecretPattern[] = [];

export function findSecretShape(_value: string): string | null {
  return null;
}

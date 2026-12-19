// The package responsibility check (flyingrobots/parley-vous#314). A migrated package's
// production modules are walked from its entry points. The body of the check is not written yet.

export interface Finding {
  readonly file: string;
  readonly rule: string;
  readonly detail: string;
}

/** Walk one package directory and report protocol logic outside the allowed responsibilities. */
export function checkPackage(_packageRoot: string): Finding[] {
  throw new Error("not implemented");
}

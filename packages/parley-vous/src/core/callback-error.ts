// Describe host exceptions without trusting their message or stack accessors.
export function describeException(thrown: unknown): { problem: string; stack?: string } {
  try {
    const error = thrown instanceof Error ? thrown : new Error(String(thrown));
    let stack: string | undefined;
    try { if (typeof error.stack === "string") stack = error.stack; } catch { /* optional host evidence */ }
    return { problem: `uncaught ${error.name}: ${error.message || "(no message)"}`, ...(stack === undefined ? {} : { stack }) };
  } catch {
    return { problem: "uncaught value that could not be described" };
  }
}

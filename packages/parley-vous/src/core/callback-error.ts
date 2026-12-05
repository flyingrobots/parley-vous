// Describe host exceptions without trusting their message or stack accessors.
export function describeHandlerException(thrown: unknown, prefix = "uncaught "): { problem: string; stack?: string } {
  const error = thrown instanceof Error ? thrown : new Error(String(thrown));
  let stack: string | undefined;
  try {
    const held = error.stack;
    if (typeof held === "string") stack = held;
  } catch { /* optional host evidence */ }
  return {problem: `${prefix}${error.name}: ${error.message || "(no message)"}`, ...(stack === undefined ? {} : {stack})};
}

export function describeException(thrown: unknown, prefix = "uncaught "): { problem: string; stack?: string } {
  try { return describeHandlerException(thrown, prefix); }
  catch { return {problem: prefix + "value that could not be described"}; }
}

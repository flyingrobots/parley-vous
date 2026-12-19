// Read-only YAML parse of the TypeScript release workflow at the sealed worktree.
// Records how Bun.YAML.parse sees sanity checkout fetch-depth and generate:check steps.

const workflowPath = "$TMPDIR/…";
const text = await Bun.file(workflowPath).text();
const parsed = Bun.YAML.parse(text) as {
  jobs: Record<string, { steps: Array<{ uses?: string; run?: unknown; with?: Record<string, unknown> }> }>;
};

function describeRun(run: unknown): string {
  if (run === undefined) return "undefined";
  if (typeof run === "string") return JSON.stringify(run);
  return `non-string:${typeof run}:${JSON.stringify(run)}`;
}

const sanity = parsed.jobs.sanity;
if (!sanity) {
  console.log("NO_SANITY_JOB");
  process.exit(1);
}

const checkout = sanity.steps.find((s) => String(s.uses ?? "").startsWith("actions/checkout@"));
console.log("sanity.checkout.uses=", checkout?.uses);
console.log("sanity.checkout.with=", JSON.stringify(checkout?.with ?? null));
console.log("sanity.checkout.fetch-depth=", JSON.stringify(checkout?.with?.["fetch-depth"]));
console.log("sanity.checkout.fetch-depth.typeof=", typeof checkout?.with?.["fetch-depth"]);

console.log("--- sanity steps ---");
for (const [i, step] of sanity.steps.entries()) {
  console.log(`sanity.step[${i}].uses=`, step.uses ?? "");
  console.log(`sanity.step[${i}].run=`, describeRun(step.run));
}

console.log("--- generate:check visibility ---");
for (const [jobName, job] of Object.entries(parsed.jobs)) {
  for (const [i, step] of job.steps.entries()) {
    const run = step.run;
    const asRunsHelper = typeof run === "string" ? run : "";
    const matchedByExistingTest = /\bbun run generate:check\b/.test(asRunsHelper);
    if (
      matchedByExistingTest ||
      (typeof run === "string" && run.includes("generate:check")) ||
      (run !== undefined && typeof run !== "string" && JSON.stringify(run).includes("generate"))
    ) {
      console.log(
        JSON.stringify({
          job: jobName,
          step: i,
          runType: typeof run,
          run: describeRun(run),
          matchedByExistingGenerateCheckTest: matchedByExistingTest,
        }),
      );
    }
  }
}

const bunTestExact = sanity.steps.map((s) => (typeof s.run === "string" ? s.run : "")).some((r) => r.trim() === "bun test");
console.log("sanity.runs.bun.test.exact=", bunTestExact);

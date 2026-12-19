const files = [
  "checks.yml",
  "release-parley-vous.yml",
  "release-parley-emit-py.yml",
];
const root = "$TMPDIR/…";

let seen = 0;
for (const file of files) {
  const parsed = Bun.YAML.parse(await Bun.file(`${root}/${file}`).text()) as {
    jobs: Record<string, { steps: Array<{ uses?: string; run?: unknown; with?: Record<string, unknown> }> }>;
  };
  for (const [name, job] of Object.entries(parsed.jobs)) {
    const runs = job.steps.map((s) => (typeof s.run === "string" ? s.run : ""));
    if (!runs.some((r) => /\bbun run generate:check\b/.test(r))) continue;
    seen++;
    const checkout = job.steps.find((s) => String(s.uses ?? "").startsWith("actions/checkout"));
    console.log(
      JSON.stringify({
        file,
        job: name,
        fetchDepth: checkout?.with?.["fetch-depth"] ?? null,
      }),
    );
  }
}
console.log(`seen=${seen}`);
console.log(`legacy_expected=${1 + 2 * 2}`);

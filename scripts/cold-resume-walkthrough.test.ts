import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { runColdResume } from "../examples/cold-resume/run.ts";

const REPO_ROOT = join(import.meta.dir, "..");
const DOC_PATH = join(REPO_ROOT, "docs/topics/reader/cold-resume-walkthrough.md");
const CORE_WASM = join(REPO_ROOT, "packages/parley-vous/core/parley-vous.wasm");
const REQUIRE_WASM = process.env.PARLEY_VOUS_REQUIRE_WASM === "1";

describe("cold-resume walkthrough (#139)", () => {
  test.skipIf(!REQUIRE_WASM && !existsSync(CORE_WASM))(
    "replays two tools, failure, warning, interrupted run, and divergent pair",
    async () => {
      if (REQUIRE_WASM && !existsSync(CORE_WASM)) {
        throw new Error(`PARLEY_VOUS_REQUIRE_WASM=1 requires ${CORE_WASM}`);
      }
      const result = await runColdResume();

    // Six total runs produced by the two tools.
    expect(result.runs).toHaveLength(6);
    expect(new Set(result.runs.map((r) => r.tool))).toEqual(new Set(["check-note", "word-count"]));

    // check-note: one clean success, one warning+success, one meaningful failure.
    const clean = result.runs.find((r) => r.label === "check-note-clean");
    const warned = result.runs.find((r) => r.label === "check-note-warning");
    const failed = result.runs.find((r) => r.label === "check-note-empty-failure");
    expect(clean?.exitStatus).toBe(0);
    expect(warned?.exitStatus).toBe(0);
    expect(warned?.warnings).toBeGreaterThanOrEqual(1);
    expect(failed?.exitStatus).toBe(2);
    expect(failed?.errorCodes).toContain("note.empty");

    // word-count: one interrupted run with no end record.
    const interrupted = result.runs.find((r) => r.label === "word-count-interrupted");
    expect(interrupted).toBeDefined();
    expect(interrupted?.hasEnd).toBe(false);

    // word-count: divergent pair shares the exact same inv and produces different results.
    const divA = result.runs.find((r) => r.label === "word-count-divergent-a");
    const divB = result.runs.find((r) => r.label === "word-count-divergent-b");
    expect(divA?.exitStatus).toBe(0);
    expect(divB?.exitStatus).toBe(0);
    expect(typeof divA?.inv).toBe("string");
    expect(divA?.inv.length).toBeGreaterThan(0);
    expect(divA?.inv).toBe(divB?.inv);
    expect(divA?.wordCount).not.toBe(divB?.wordCount);

    // Reader what-ran digest sees all 6 runs and does NOT fold the divergent pair.
    const whatRan = result.reads.find((r) => r.kind === "query" && r.view === "what-ran");
    expect(whatRan).toBeDefined();
    expect(whatRan?.bytesReturned).toBeGreaterThan(0);
    const runSections = whatRan?.digest?.runs ?? [];
    expect(runSections).toHaveLength(6);

    const divASection = runSections.find((s) => s.run === divA?.runId) as Record<string, unknown> | undefined;
    const divBSection = runSections.find((s) => s.run === divB?.runId) as Record<string, unknown> | undefined;
    expect((divASection?.assessment as { status?: string } | undefined)?.status).toBe("succeeded");
    expect((divBSection?.assessment as { status?: string } | undefined)?.status).toBe("succeeded");
    expect(divASection?.folded).toBeUndefined();
    expect(divBSection?.folded).toBeUndefined();

    const interruptedSection = runSections.find((s) => s.run === interrupted?.runId) as Record<string, unknown> | undefined;
    expect((interruptedSection?.assessment as { status?: string } | undefined)?.status).toBe("not_established");
    expect((interruptedSection?.assessment as { reason?: string } | undefined)?.reason).toBe("no_terminal_in_window");

    // Reader drill-down opens supporting records and records bytes returned.
    const drillDown = result.reads.find((r) => r.kind === "open");
    expect(drillDown).toBeDefined();
    expect(drillDown?.bytesReturned).toBeGreaterThan(0);
    expect(drillDown?.openedCount).toBe(drillDown?.askedCount);
    expect(drillDown?.openedCount).toBeGreaterThanOrEqual(4);

    // Every read records the actual query emitted and positive byte count.
    expect(result.reads.length).toBeGreaterThanOrEqual(3);
    for (const read of result.reads) {
      expect(read.bytesReturned).toBeGreaterThan(0);
    }
  });

  test("walkthrough doc documents the single command, divergent pair, and what history cannot establish", () => {
    const doc = readFileSync(DOC_PATH, "utf8");
    expect(doc).toContain("bun run examples/cold-resume/run.ts");
    expect(doc).toContain("note.empty");
    expect(doc).toContain("no_end_in_window");
    expect(doc).toContain("cannot establish");
    expect(doc).toContain("not folded");
    expect(doc).toContain("```jsonl");
  });
});

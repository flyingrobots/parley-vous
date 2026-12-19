import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { run } from "./conformance.ts";

const DIR = join(import.meta.dir, "..", "conformance", "og", "OG-51", "host-context");

interface HostContextCase {
  readonly id: string;
  readonly name: string;
  readonly polarity: "positive" | "negative";
  readonly setup: { readonly kind: string; readonly config_file?: string };
  readonly expected: { readonly status: "established" | "not_established"; readonly reason?: string };
  readonly because: string;
}

interface HostContextCorpus {
  readonly case: string;
  readonly portion: string;
  readonly task: string;
  readonly issue: string;
  readonly author: string;
  readonly config_format: string;
  readonly config_relative_path: string;
  readonly cases: readonly HostContextCase[];
}

describe("OG-51 host-context fixtures (#580, T8b1)", () => {
  test("cases.json defines positive and negative host-context cases with valid config payloads", () => {
    const corpus = JSON.parse(readFileSync(join(DIR, "cases.json"), "utf8")) as HostContextCorpus;
    expect(corpus.case).toBe("OG-51");
    expect(corpus.portion).toBe("host-context fixtures");
    expect(corpus.task).toBe("T8b1");
    expect(corpus.issue).toBe("flyingrobots/parley-vous#580");
    expect(corpus.config_format).toBe("parley-vous.host-config/1");
    expect(corpus.config_relative_path).toBe(".config/parley-vous/host.json");
    expect(corpus.author.toLowerCase()).toContain("hand-authored");

    const ids = new Set<string>();
    const names = new Set<string>();
    let positive = 0;
    let negative = 0;

    for (const c of corpus.cases) {
      expect(ids.has(c.id)).toBe(false);
      ids.add(c.id);
      expect(names.has(c.name)).toBe(false);
      names.add(c.name);
      expect(c.because.trim().length).toBeGreaterThan(0);

      if (c.polarity === "positive") {
        positive++;
        expect(c.expected.status).toBe("established");
      } else {
        negative++;
        expect(c.expected.status).toBe("not_established");
        expect(typeof c.expected.reason).toBe("string");
        expect((c.expected.reason ?? "").length).toBeGreaterThan(0);
      }

      if (c.setup.config_file) {
        const full = join(DIR, c.setup.config_file);
        expect(existsSync(full)).toBe(true);
        expect(() => JSON.parse(readFileSync(full, "utf8"))).not.toThrow();
      }
    }

    // Required by #580 Acceptance: at least one positive case, launch-only negative case,
    // untrusted caller-supplied path negative case, and trust-check failure cases.
    expect(positive).toBeGreaterThanOrEqual(2);
    expect(negative).toBeGreaterThanOrEqual(19);
    expect(corpus.cases.some((c) => c.setup.kind === "launch_only_no_config")).toBe(true);
    expect(corpus.cases.some((c) => c.setup.kind === "caller_supplied_decoy_path")).toBe(true);
    expect(corpus.cases.some((c) => c.expected.reason === "untrusted_file_permissions")).toBe(true);
    expect(corpus.cases.some((c) => c.expected.reason === "symlink_not_allowed")).toBe(true);
    expect(corpus.cases.some((c) => c.expected.reason === "hard_link_not_allowed")).toBe(true);
  });

  test("conformance runner reports zero index problems with OG-51 host-context files present", async () => {
    const lines = await run({ root: join(import.meta.dir, ".."), phase: "development" });
    const problems = lines.filter((line) => line.event === "index.problem");
    expect(problems).toEqual([]);
    const summary = lines.find((line) => line.event === "summary");
    expect(summary && summary.event === "summary" ? summary.passed : false).toBe(true);
  });
});

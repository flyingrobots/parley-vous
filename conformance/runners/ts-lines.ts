#!/usr/bin/env bun
/**
 * Thin conformance runner for the TypeScript reader (`packages/parley-vous`).
 *
 * Implements the runner contract in `conformance/README.md`:
 * reads JSON Lines cases from the path passed on argv[2], runs each line through
 * `readReceiptFile`, and prints `<name><TAB>accepted` or `<name><TAB>refused` in
 * file order with nothing else on stdout. Exits 0 when every case ran (whatever
 * the verdicts) and 2 when it could not.
 */
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { exactJson, readReceiptFile } from "../../packages/parley-vous/src/read/index.ts";

interface LineCase {
  name: string;
  line: string;
  field?: string;
  value?: string;
  pair?: string;
}

function fail(message: string): never {
  process.stderr.write(`ts-lines: ${message}\n`);
  process.exit(2);
}

const filePath = process.argv[2];
if (!filePath || process.argv.length !== 3) {
  fail("usage: bun conformance/runners/ts-lines.ts <cases.jsonl>");
}

let raw: string;
try {
  raw = readFileSync(filePath, "utf8");
} catch (error) {
  fail(`cannot read ${filePath}: ${error instanceof Error ? error.message : String(error)}`);
}

const lines = raw.split(/\r?\n/).filter((line) => line.length > 0);
const workDir = mkdtempSync(join(tmpdir(), "pv-conformance-ts-"));
const authority = {
  selection: { kind: "named" as const, id: "local-user", version: "1.0.0" },
  host: { kind: "established" as const, sources: [workDir], allowBuiltinDiscovery: false },
  sources: { explicitSources: [workDir], builtinDiscovery: false },
};
try {
  for (let i = 0; i < lines.length; i += 1) {
    let parsed: unknown;
    try {
      parsed = JSON.parse(lines[i]!);
    } catch (error) {
      fail(`line ${i + 1}: invalid JSON: ${error instanceof Error ? error.message : String(error)}`);
    }
    if (typeof parsed !== "object" || parsed === null) {
      fail(`line ${i + 1}: expected JSON object`);
    }
    const c = parsed as Partial<LineCase>;
    if (typeof c.name !== "string" || c.name.length === 0 || typeof c.line !== "string") {
      fail(`line ${i + 1}: case must have string 'name' and 'line' fields`);
    }

    const receiptPath = join(workDir, `case-${i}.jsonl`);
    writeFileSync(receiptPath, `${c.line}\n`, "utf8");
    let loaded: ReturnType<typeof readReceiptFile>;
    try {
      loaded = readReceiptFile(receiptPath, { authority });
    } catch (error) {
      fail(`line ${i + 1} (${c.name}): readReceiptFile failed: ${error instanceof Error ? error.message : String(error)}`);
    }
    const { bundles, quarantined } = loaded;
    const records = bundles.flatMap((b) => b.records);
    const defects = bundles.flatMap((b) => b.defects).filter((d) => d.code !== "line.quarantined");
    let accepted =
      quarantined.length === 0 &&
      records.length === 1 &&
      records[0]!.validation.state !== "invalid" &&
      defects.every((d) => c.pair === "unknown" && d.code === "record.unknown_pair");

    if (accepted && typeof c.field === "string" && typeof c.value === "string") {
      const recordObj = records[0]!.record as Record<string, unknown>;
      if (exactJson(recordObj[c.field] as Parameters<typeof exactJson>[0]) !== c.value) {
        accepted = false;
      }
    }

    process.stdout.write(`${c.name}\t${accepted ? "accepted" : "refused"}\n`);
  }
} finally {
  rmSync(workDir, { recursive: true, force: true });
}

// The one package (flyingrobots/parley-vous#216): `parley-vous` is the writer and the reader that
// were `@flyingrobots/parley-emit` and `@flyingrobots/parley-read`. The writer is `parley-vous/write`,
// the reader `parley-vous/read`, and the root re-exports both. Each subpath exports exactly what its
// former package exported: these lists are those packages' runtime exports at 7d281c6, the head of
// flyingrobots/parley-vous#233. Nothing may be dropped or renamed; adding a name is a deliberate
// change to this file. The imports go through the package's own name, as a consumer's do.
import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import * as root from "parley-vous";
import * as read from "parley-vous/read";
import * as write from "parley-vous/write";
import { changelogEntries } from "../../../scripts/release-check.ts";

const PACKAGE = resolve(import.meta.dir, "..");
const REPO = resolve(PACKAGE, "../..");

const WRITER = ["DIGEST_KEYS", "HISTORY_DAYS_ENV", "HISTORY_DEFAULT_DAYS", "HISTORY_ENV", "HISTORY_MAX_DAYS", "MAX_EXACT_DIGITS", "ParleyClosed", "ParleyRedactionConflict", "ParleyRedactionUnchecked", "REDACTED", "REDACTION_CONFLICT_CODE", "REDACTION_UNCHECKED_CODE", "Run", "SCHEMAS", "SCHEMA_IDS", "SCHEMA_SOURCE", "SECRET_PATTERNS", "SIDECAR_THRESHOLD", "SUSPECTED_SECRET_CODE", "UNREPRESENTABLE", "bookkeepingFor", "canonical", "carriesSecret", "checkRecord", "chooseLocation", "classifySecrets", "collectSecretValues", "computeInv", "declaredProjection", "defineTool", "digestTree", "exactJson", "exactText", "findSuspectedSecret", "historyBookkeeping", "historyDays", "historyProjection", "holdsExact", "isHistoryFailure", "isHistoryRefusal", "isHistorySink", "isLocationFailure", "main", "mainInteractive", "openHistory", "parseExact", "redactArgv", "refuse", "refuseSuspectedSecrets", "repoRoot", "resolveHistory", "retainHistory", "schemaSubsetGap", "scrub", "segmentName", "sha256", "stateBase", "transformDigest", "transformName", "ulid", "writeWholeLine"];
const READER = ["BEYOND_READER_LIMIT", "CHANGE_VIEWS", "CHUNK_BYTES", "DEFAULT_BUDGET", "DROPPABLE", "Deadline", "ENVELOPE", "LENS_SCHEMA", "LineBuffer", "MAX_EXACT_DIGITS", "MONOTONIC", "NO_RETENTION", "NUMBER_UNREPRESENTABLE", "OUTCOMES", "OVER_BUDGET", "PROTOCOL_PREFIX", "QUARANTINE_CODES", "QUERY_SCHEMA", "RUN_SECTION_BYTES", "SCHEMAS", "SCHEMA_SOURCE", "TIERS", "UNDETERMINED_REASONS", "UNREPRESENTABLE_WARNING", "VIEWS", "applyBudget", "declineOnRun", "digestBytes", "digestFor", "digestLine", "envelopeGaps", "exactJson", "exactText", "foldRuns", "heldBackRuns", "impliesChange", "isDirectory", "isFile", "lensEntry", "loadReceipts", "onFailureSurface", "onViewSurface", "openOne", "openRecords", "openedBytes", "planOpen", "planQuery", "queryReceipts", "queryRecord", "rankRecords", "readFileLines", "readHistorySegment", "readReceiptFile", "receiptLocations", "recordBytes", "repoReceiptDir", "runOutcomes", "runSection", "schemaRef", "splitLines", "stateReceiptDir", "sufficientBytes", "validator"];

// The one type both former packages exported under one name as two declarations: the writer's
// `type SchemaRef` and the reader's `interface SchemaRef`, both `{ readonly id: string; readonly
// version: string }`. The root exports the writer's. These assignments fail `bun run typecheck`
// if the two ever stop being the same shape, or the root's stops being either.
const fromWriter: write.SchemaRef = { id: "parley-vous.end", version: "1.0.0" };
const fromReader: read.SchemaRef = fromWriter;
const atRoot: root.SchemaRef = fromReader;
const backToWriter: write.SchemaRef = atRoot;
void backToWriter;

interface Manifest { name: string; version: string; private?: boolean; license?: string; files?: string[]; exports?: Record<string, string | Record<string, string>>; main?: string; types?: string; dependencies?: Record<string, string>; repository?: { directory?: string } }
const manifest = () => JSON.parse(readFileSync(join(PACKAGE, "package.json"), "utf8")) as Manifest;

describe("PV-1 one package, two subpaths", () => {
  test("parley-vous/write retains the former writer exports and exposes interactive routing", () => {
    expect(Object.keys(write).sort()).toEqual(WRITER);
  });

  test("parley-vous/read exports exactly what @flyingrobots/parley-read exported", () => {
    expect(Object.keys(read).sort()).toEqual(READER);
  });

  test("the root exports both, and every name both subpaths share is one value", () => {
    expect(Object.keys(root).sort()).toEqual([...new Set([...WRITER, ...READER])].sort());
    const shared = WRITER.filter((n) => READER.includes(n));
    expect(shared).toEqual(["MAX_EXACT_DIGITS", "SCHEMAS", "SCHEMA_SOURCE", "exactJson", "exactText"]);
    const r = root as Record<string, unknown>, w = write as Record<string, unknown>, d = read as Record<string, unknown>;
    for (const n of shared) {
      expect(w[n], n).toBe(d[n]);
      expect(r[n], n).toBe(w[n]);
    }
    for (const n of WRITER) expect(r[n], n).toBe(w[n]);
    for (const n of READER) expect(r[n], n).toBe(d[n]);
  });

  test("the writer and the reader ship one schema bundle: the reader's, every message and every other released version of it", () => {
    expect(write.SCHEMAS).toBe(read.SCHEMAS);
    expect(write.SCHEMA_SOURCE).toBe(read.SCHEMA_SOURCE);
    expect(Object.keys(write.SCHEMA_SOURCE.files)).toHaveLength(write.SCHEMAS.length);
  });
});

describe("PV-2 the manifest", () => {
  test("is the unscoped parley-vous at 0.1.0, Apache-2.0, with the three entry points and no dependency on a former package", () => {
    const m = manifest();
    expect(m.name).toBe("parley-vous");
    expect(m.version).toBe("0.1.0");
    expect(m.private).toBeUndefined();
    expect(m.license).toBe("Apache-2.0");
    expect(m.exports).toEqual({
      ".": "./src/index.ts",
      "./write": { types: "./src/write/index.ts", bun: "./src/write/index.ts", node: "./dist/write.js", default: "./src/write/index.ts" },
      "./read": "./src/read/index.ts",
    });
    expect(m.main).toBe("./src/index.ts");
    expect(m.types).toBe("./src/index.ts");
    expect(m.repository?.directory).toBe("packages/parley-vous");
    for (const f of ["src", "README.md", "CHANGELOG.md", "LICENSE", "NOTICE"]) expect(m.files, f).toContain(f);
    expect(Object.keys(m.dependencies ?? {}).filter((d) => d.startsWith("@flyingrobots/"))).toEqual(["@flyingrobots/secret-shapes"]);
    for (const f of ["LICENSE", "NOTICE"]) expect(existsSync(join(PACKAGE, f)), f).toBe(true);
    expect(readFileSync(join(PACKAGE, "LICENSE"), "utf8")).toContain("Apache License");
  });

  test("the former packages are gone from packages/", () => {
    for (const d of ["parley-emit", "parley-read"]) expect(existsSync(join(REPO, "packages", d)), d).toBe(false);
  });
});

describe("PV-3 one changelog", () => {
  const log = () => readFileSync(join(PACKAGE, "CHANGELOG.md"), "utf8");

  test("it keeps both former packages' histories", () => {
    const text = log();
    expect(text).toMatch(/^#+ `@flyingrobots\/parley-emit`/m);
    expect(text).toMatch(/^#+ `@flyingrobots\/parley-read`/m);
    // The newest and the oldest release of each.
    for (const v of ["0.5.0", "0.1.0"]) expect(text, `parley-emit ${v}`).toMatch(new RegExp(`^#### \\[${v.replace(/\./g, "\\.")}\\] — \\d{4}-\\d{2}-\\d{2}$`, "m"));
    for (const v of ["0.3.0", "0.1.0"]) expect(text, `parley-read ${v}`).toMatch(new RegExp(`^#### \\[${v.replace(/\./g, "\\.")}\\] — \\d{4}-\\d{2}-\\d{2}$`, "m"));
  });

  test("archived package headings never supply a Parley-vous release", () => {
    const [current, former] = log().split("## The former packages");
    expect(former).toBeDefined();
    expect(changelogEntries(former!).releases).toEqual([]);
    const versions = (text: string) => changelogEntries(text).releases.map(({ version }) => version);
    expect(versions(log())).toEqual(versions(current!));
    expect(versions(log())).toContain("0.1.0");
    expect(log()).toMatch(/^## \[Unreleased\]$/m);
  });
});

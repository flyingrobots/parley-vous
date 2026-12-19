// Conformance tests for receipt, artifact and evidence-set identity encodings and vectors
// (RFC 0001 task T15a, flyingrobots/parley-vous#561; gate rows F2, F5, F6 under ADR 0010).
// Oracles: docs/rfc/0001-contracts.md Identity contracts (Tables 7, 7a, 8, 9, 10),
// hand-written vectors under conformance/identity/, and spec/parley-vous-v0.3.md.
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
const IDENTITY_DIR = join(ROOT, "conformance", "identity");
const ORACLES_DIR = join(IDENTITY_DIR, "oracles");
const OG_DIR = join(ROOT, "conformance", "og");
const SPEC_PATH = join(ROOT, "spec", "parley-vous-v0.3.md");

const RECEIPT_VECTORS_PATH = join(IDENTITY_DIR, "receipt-vectors.jsonl");
const MANIFEST_VECTORS_PATH = join(IDENTITY_DIR, "manifest-vectors.jsonl");

const BASH_ORACLE = join(ORACLES_DIR, "oracle.sh");
const TS_ORACLE = join(ORACLES_DIR, "oracle.ts");
const PY_ORACLE = join(ORACLES_DIR, "oracle.py");

type JsonRecord = Record<string, unknown>;

interface ReceiptVector {
  name: string;
  table10?: string[];
  table7a_row?: number;
  cases: string[];
  file: string;
  bytes: number;
  raw_sha256: string;
  artifact_bytes_1: string;
  framing: "framed" | "not_framed";
  failed_step?: number;
  may_undecide?: boolean;
  receipt_bytes_1: string | null;
  expected_commitment?: string;
  commitment_matches?: boolean;
  structural_validity: "valid" | "invalid" | "partial" | "undecided";
  reuse_eligible: boolean;
  differs_from?: string[];
  m2_catalogs?: {
    catalog_with_9_9_9: {
      framing: "framed" | "not_framed" | "undecided";
      receipt_bytes_1: string;
      structural_validity: "valid" | "invalid" | "partial" | "undecided";
      reuse_eligible: boolean;
    };
    catalog_without_9_9_9: {
      framing: "framed" | "not_framed" | "undecided";
      receipt_bytes_1: string;
      structural_validity: "valid" | "invalid" | "partial" | "undecided";
      reuse_eligible: boolean;
    };
  };
  because: string;
}

interface ManifestVector {
  name: string;
  table10?: string;
  cases: string[];
  about: string;
  because: string;
  input: JsonRecord;
  expected: {
    built: boolean;
    reason?: string;
    differs_from?: string[];
    equals_digest_of?: string;
    manifest_bytes?: string;
    evidence_set_1_hex?: string;
    lens_identity_disclosing?: string;
    lens_identity_withholding?: string;
    loss_by_disclosing?: JsonRecord[];
    loss_by_withheld_run?: JsonRecord[];
    receipt_identity?: {
      file: string;
      over: string;
      alg: string;
      hex: string;
    };
  };
}

interface OracleReceiptResult {
  oracle: string;
  name: string;
  bytes: number;
  raw_sha256: string;
  artifact_bytes_1: string;
  framing: "framed" | "not_framed" | "undecided";
  failed_step: number | null;
  receipt_bytes_1: string | null;
  structural_validity: "valid" | "invalid" | "partial" | "undecided";
  reuse_eligible: boolean;
}

interface OracleManifestResult {
  oracle: string;
  name: string;
  built: boolean;
  reason: string | null;
  manifest_bytes: string | null;
  evidence_set_1_hex: string | null;
  lens_identity_disclosing: string;
  lens_identity_withholding: string;
  receipt_bytes_1?: string | null;
}

function isRecord(value: unknown): value is JsonRecord {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function expectString(rec: JsonRecord, key: string, ctx: string): string {
  const val = rec[key];
  if (typeof val !== "string") throw new Error(`${ctx}: expected string for ${key}`);
  return val;
}

function expectNumber(rec: JsonRecord, key: string, ctx: string): number {
  const val = rec[key];
  if (typeof val !== "number") throw new Error(`${ctx}: expected number for ${key}`);
  return val;
}

function expectBoolean(rec: JsonRecord, key: string, ctx: string): boolean {
  const val = rec[key];
  if (typeof val !== "boolean") throw new Error(`${ctx}: expected boolean for ${key}`);
  return val;
}

function expectNullableString(rec: JsonRecord, key: string, ctx: string): string | null {
  const val = rec[key];
  if (val === null) return null;
  if (typeof val !== "string") throw new Error(`${ctx}: expected string|null for ${key}`);
  return val;
}

function expectNullableNumber(rec: JsonRecord, key: string, ctx: string): number | null {
  const val = rec[key];
  if (val === null) return null;
  if (typeof val !== "number") throw new Error(`${ctx}: expected number|null for ${key}`);
  return val;
}

function expectStringArray(rec: JsonRecord, key: string, ctx: string): string[] {
  const val = rec[key];
  if (!Array.isArray(val) || !val.every((item): item is string => typeof item === "string")) {
    throw new Error(`${ctx}: expected string[] for ${key}`);
  }
  return val;
}

function parseJsonLines(text: string, source: string): JsonRecord[] {
  const trimmed = text.trim();
  if (trimmed === "") return [];
  return trimmed.split("\n").map((line, index) => {
    const parsed: unknown = JSON.parse(line);
    if (!isRecord(parsed)) throw new Error(`${source}:${index + 1}: expected JSON object`);
    return parsed;
  });
}

function loadReceiptVectors(): ReceiptVector[] {
  const raw = readFileSync(RECEIPT_VECTORS_PATH, "utf8");
  return parseJsonLines(raw, RECEIPT_VECTORS_PATH).map((rec, idx) => {
    const ctx = `receipt-vectors.jsonl:${idx + 1}`;
    const framing = expectString(rec, "framing", ctx);
    if (framing !== "framed" && framing !== "not_framed") {
      throw new Error(`${ctx}: invalid framing ${framing}`);
    }
    const validity = expectString(rec, "structural_validity", ctx);
    if (validity !== "valid" && validity !== "invalid" && validity !== "partial" && validity !== "undecided") {
      throw new Error(`${ctx}: invalid structural_validity ${validity}`);
    }
    const vector: ReceiptVector = {
      name: expectString(rec, "name", ctx),
      cases: expectStringArray(rec, "cases", ctx),
      file: expectString(rec, "file", ctx),
      bytes: expectNumber(rec, "bytes", ctx),
      raw_sha256: expectString(rec, "raw_sha256", ctx),
      artifact_bytes_1: expectString(rec, "artifact_bytes_1", ctx),
      framing,
      receipt_bytes_1: expectNullableString(rec, "receipt_bytes_1", ctx),
      structural_validity: validity,
      reuse_eligible: expectBoolean(rec, "reuse_eligible", ctx),
      because: expectString(rec, "because", ctx),
    };
    if (rec.table10 !== undefined) vector.table10 = expectStringArray(rec, "table10", ctx);
    if (rec.table7a_row !== undefined) vector.table7a_row = expectNumber(rec, "table7a_row", ctx);
    if (rec.failed_step !== undefined) vector.failed_step = expectNumber(rec, "failed_step", ctx);
    if (rec.may_undecide !== undefined) vector.may_undecide = expectBoolean(rec, "may_undecide", ctx);
    if (rec.expected_commitment !== undefined) vector.expected_commitment = expectString(rec, "expected_commitment", ctx);
    if (rec.commitment_matches !== undefined) vector.commitment_matches = expectBoolean(rec, "commitment_matches", ctx);
    if (rec.differs_from !== undefined) vector.differs_from = expectStringArray(rec, "differs_from", ctx);
    if (isRecord(rec.m2_catalogs)) {
      const with999 = rec.m2_catalogs.catalog_with_9_9_9;
      const without999 = rec.m2_catalogs.catalog_without_9_9_9;
      if (!isRecord(with999) || !isRecord(without999)) {
        throw new Error(`${ctx}: invalid m2_catalogs`);
      }
      const withFraming = expectString(with999, "framing", `${ctx}.with_9_9_9`);
      const withValidity = expectString(with999, "structural_validity", `${ctx}.with_9_9_9`);
      const withoutFraming = expectString(without999, "framing", `${ctx}.without_9_9_9`);
      const withoutValidity = expectString(without999, "structural_validity", `${ctx}.without_9_9_9`);
      if (
        (withFraming !== "framed" && withFraming !== "not_framed" && withFraming !== "undecided") ||
        (withoutFraming !== "framed" && withoutFraming !== "not_framed" && withoutFraming !== "undecided")
      ) {
        throw new Error(`${ctx}: invalid m2_catalogs framing`);
      }
      if (
        (withValidity !== "valid" && withValidity !== "invalid" && withValidity !== "partial" && withValidity !== "undecided") ||
        (withoutValidity !== "valid" && withoutValidity !== "invalid" && withoutValidity !== "partial" && withoutValidity !== "undecided")
      ) {
        throw new Error(`${ctx}: invalid m2_catalogs structural_validity`);
      }
      vector.m2_catalogs = {
        catalog_with_9_9_9: {
          framing: withFraming,
          receipt_bytes_1: expectString(with999, "receipt_bytes_1", `${ctx}.with_9_9_9`),
          structural_validity: withValidity,
          reuse_eligible: expectBoolean(with999, "reuse_eligible", `${ctx}.with_9_9_9`),
        },
        catalog_without_9_9_9: {
          framing: withoutFraming,
          receipt_bytes_1: expectString(without999, "receipt_bytes_1", `${ctx}.without_9_9_9`),
          structural_validity: withoutValidity,
          reuse_eligible: expectBoolean(without999, "reuse_eligible", `${ctx}.without_9_9_9`),
        },
      };
    }
    return vector;
  });
}

function loadManifestVectors(): ManifestVector[] {
  const raw = readFileSync(MANIFEST_VECTORS_PATH, "utf8");
  return parseJsonLines(raw, MANIFEST_VECTORS_PATH).map((rec, idx) => {
    const ctx = `manifest-vectors.jsonl:${idx + 1}`;
    const input = rec.input;
    const expected = rec.expected;
    if (!isRecord(input) || !isRecord(expected)) {
      throw new Error(`${ctx}: input and expected must be objects`);
    }
    const vector: ManifestVector = {
      name: expectString(rec, "name", ctx),
      cases: expectStringArray(rec, "cases", ctx),
      about: expectString(rec, "about", ctx),
      because: expectString(rec, "because", ctx),
      input,
      expected: {
        built: expectBoolean(expected, "built", `${ctx}.expected`),
      },
    };
    if (rec.table10 !== undefined) vector.table10 = expectString(rec, "table10", ctx);
    if (expected.reason !== undefined) vector.expected.reason = expectString(expected, "reason", `${ctx}.expected`);
    if (expected.differs_from !== undefined) {
      vector.expected.differs_from = expectStringArray(expected, "differs_from", `${ctx}.expected`);
    }
    if (expected.equals_digest_of !== undefined) {
      vector.expected.equals_digest_of = expectString(expected, "equals_digest_of", `${ctx}.expected`);
    }
    if (expected.manifest_bytes !== undefined) {
      vector.expected.manifest_bytes = expectString(expected, "manifest_bytes", `${ctx}.expected`);
    }
    if (expected.evidence_set_1_hex !== undefined) {
      vector.expected.evidence_set_1_hex = expectString(expected, "evidence_set_1_hex", `${ctx}.expected`);
    }
    if (expected.lens_identity_disclosing !== undefined) {
      vector.expected.lens_identity_disclosing = expectString(expected, "lens_identity_disclosing", `${ctx}.expected`);
    }
    if (expected.lens_identity_withholding !== undefined) {
      vector.expected.lens_identity_withholding = expectString(expected, "lens_identity_withholding", `${ctx}.expected`);
    }
    if (Array.isArray(expected.loss_by_disclosing) && expected.loss_by_disclosing.every(isRecord)) {
      vector.expected.loss_by_disclosing = expected.loss_by_disclosing;
    }
    if (Array.isArray(expected.loss_by_withheld_run) && expected.loss_by_withheld_run.every(isRecord)) {
      vector.expected.loss_by_withheld_run = expected.loss_by_withheld_run;
    }
    if (isRecord(expected.receipt_identity)) {
      vector.expected.receipt_identity = {
        file: expectString(expected.receipt_identity, "file", `${ctx}.expected.receipt_identity`),
        over: expectString(expected.receipt_identity, "over", `${ctx}.expected.receipt_identity`),
        alg: expectString(expected.receipt_identity, "alg", `${ctx}.expected.receipt_identity`),
        hex: expectString(expected.receipt_identity, "hex", `${ctx}.expected.receipt_identity`),
      };
    }
    return vector;
  });
}

function runCommand(
  cmd: string[],
  opts?: { cwd?: string; env?: Record<string, string | undefined> },
): { stdout: string; stderr: string; exitCode: number } {
  const proc = Bun.spawnSync(cmd, {
    cwd: opts?.cwd ?? ROOT,
    stdout: "pipe",
    stderr: "pipe",
    env: { ...process.env, LC_ALL: "C", ...opts?.env },
  });
  return {
    stdout: new TextDecoder().decode(proc.stdout),
    stderr: new TextDecoder().decode(proc.stderr),
    exitCode: proc.exitCode,
  };
}

function parseOracleReceipts(stdout: string, label: string): OracleReceiptResult[] {
  return parseJsonLines(stdout, label).map((rec, idx) => {
    const ctx = `${label}:${idx + 1}`;
    const framing = expectString(rec, "framing", ctx);
    if (framing !== "framed" && framing !== "not_framed" && framing !== "undecided") {
      throw new Error(`${ctx}: invalid framing ${framing}`);
    }
    const validity = expectString(rec, "structural_validity", ctx);
    if (validity !== "valid" && validity !== "invalid" && validity !== "partial" && validity !== "undecided") {
      throw new Error(`${ctx}: invalid structural_validity ${validity}`);
    }
    return {
      oracle: expectString(rec, "oracle", ctx),
      name: expectString(rec, "name", ctx),
      bytes: expectNumber(rec, "bytes", ctx),
      raw_sha256: expectString(rec, "raw_sha256", ctx),
      artifact_bytes_1: expectString(rec, "artifact_bytes_1", ctx),
      framing,
      failed_step: expectNullableNumber(rec, "failed_step", ctx),
      receipt_bytes_1: expectNullableString(rec, "receipt_bytes_1", ctx),
      structural_validity: validity,
      reuse_eligible: expectBoolean(rec, "reuse_eligible", ctx),
    };
  });
}

function parseOracleManifests(stdout: string, label: string): OracleManifestResult[] {
  return parseJsonLines(stdout, label).map((rec, idx) => {
    const ctx = `${label}:${idx + 1}`;
    const result: OracleManifestResult = {
      oracle: expectString(rec, "oracle", ctx),
      name: expectString(rec, "name", ctx),
      built: expectBoolean(rec, "built", ctx),
      reason: expectNullableString(rec, "reason", ctx),
      manifest_bytes: expectNullableString(rec, "manifest_bytes", ctx),
      evidence_set_1_hex: expectNullableString(rec, "evidence_set_1_hex", ctx),
      lens_identity_disclosing: expectString(rec, "lens_identity_disclosing", ctx),
      lens_identity_withholding: expectString(rec, "lens_identity_withholding", ctx),
    };
    if (rec.receipt_bytes_1 !== undefined) {
      result.receipt_bytes_1 = expectNullableString(rec, "receipt_bytes_1", ctx);
    }
    return result;
  });
}

function section(text: string, start: string, ends: string[]): string {
  const lines = text.split("\n");
  const from = lines.findIndex((line) => line.startsWith(start));
  if (from === -1) throw new Error(`no line starts with ${JSON.stringify(start)}`);
  let to = lines.length;
  for (let i = from + 1; i < lines.length; i++) {
    if (ends.some((end) => (lines[i] ?? "").startsWith(end))) {
      to = i;
      break;
    }
  }
  return lines.slice(from, to).join("\n");
}

const RECEIPT_VECTORS = loadReceiptVectors();
const MANIFEST_VECTORS = loadManifestVectors();

test("raw vector files preserve exact byte invariants on disk without pre-decoding or normalisation", () => {
  // Oracle: docs/rfc/0001-contracts.md Identity contracts, Table 10, and flyingrobots/parley-vous#561.
  const seenNames = new Set<string>();
  const coveredTable7aRows = new Set<number>();

  for (const vec of RECEIPT_VECTORS) {
    expect(seenNames.has(vec.name)).toBe(false);
    seenNames.add(vec.name);
    if (vec.table7a_row !== undefined) coveredTable7aRows.add(vec.table7a_row);
    const fullPath = join(IDENTITY_DIR, vec.file);
    expect(existsSync(fullPath)).toBe(true);
    expect(readFileSync(fullPath).length).toBe(vec.bytes);
  }
  expect(RECEIPT_VECTORS.length).toBe(40);
  for (let row = 1; row <= 11; row++) {
    expect([row, coveredTable7aRows.has(row)]).toEqual([row, true]);
  }

  // R1 (682 B) and R1cut (681 B, exact prefix missing final 0x0A).
  const r1 = readFileSync(join(IDENTITY_DIR, "files", "r1.jsonl"));
  const r1Cut = readFileSync(join(IDENTITY_DIR, "files", "r1-cut.jsonl"));
  expect(r1.length).toBe(682);
  expect(r1[r1.length - 1]).toBe(0x0a);
  expect(r1Cut.length).toBe(681);
  expect(r1.subarray(0, 681).equals(r1Cut)).toBe(true);

  // Escaped run holds literal 6 ASCII chars \u0041 on line 2 (never pre-decoded by an editor).
  const escapedRun = readFileSync(join(IDENTITY_DIR, "files", "bytes-escaped-run.jsonl"), "latin1");
  expect(escapedRun).toContain('"run":"A"');
  expect(escapedRun).toContain('"run":"\\u0041"');

  // Unpaired surrogate run holds literal \ud800.
  const loneSurrogate = readFileSync(join(IDENTITY_DIR, "files", "bytes-unpaired-surrogate-run.jsonl"), "latin1");
  expect(loneSurrogate).toContain("\\ud800");

  // Raw byte 0xFF present verbatim in bytes-raw-0xff.jsonl.
  const rawFf = readFileSync(join(IDENTITY_DIR, "files", "bytes-raw-0xff.jsonl"));
  expect(rawFf.includes(0xff)).toBe(true);

  // Raw byte 0x00 (NUL) present verbatim in bytes-raw-nul.jsonl.
  const rawNul = readFileSync(join(IDENTITY_DIR, "files", "bytes-raw-nul.jsonl"));
  expect(rawNul.includes(0x00)).toBe(true);

  // OG-14 tampered required sidecar exists on disk with matching byte count (16) and mismatching SHA-256.
  const tamperedSidecarPath = join(IDENTITY_DIR, "files", "01M81NYC9E28S33150VJB8ZP7E", "2.json");
  expect(existsSync(tamperedSidecarPath)).toBe(true);
  const tamperedSidecarBytes = readFileSync(tamperedSidecarPath);
  expect(tamperedSidecarBytes.length).toBe(16);
  const tamperedSidecarSha = createHash("sha256").update(tamperedSidecarBytes).digest("hex");
  expect(tamperedSidecarSha).not.toBe("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");

  // UTF-8 BOM EF BB BF present verbatim at start of og45-bom.jsonl.
  const bom = readFileSync(join(IDENTITY_DIR, "files", "og45-bom.jsonl"));
  expect([bom[0], bom[1], bom[2]]).toEqual([0xef, 0xbb, 0xbf]);

  // Valid end exceeds retention's 8192-byte tail read (crates/parley-vous-core/src/write/retain/candidates.rs CHUNK = 8192).
  const longEnd = readFileSync(join(IDENTITY_DIR, "files", "og45-long-valid-end.jsonl"));
  expect(longEnd.length).toBeGreaterThan(8192);

  // CRLF file carries \r\n on every line.
  const crlf = readFileSync(join(IDENTITY_DIR, "files", "r1-crlf.jsonl"));
  expect(crlf.includes(Buffer.from("\r\n"))).toBe(true);

  // Repeated grammar-read members appear twice on one line in raw text (defeating keep-first and keep-last parsers).
  const repeatChecks: [string, string][] = [
    ["repeat-top-run.jsonl", '"run":'],
    ["repeat-top-schema.jsonl", '"_schema":'],
    ["repeat-schema-id.jsonl", '"id":'],
    ["repeat-interior-schema-version.jsonl", '"version":'],
  ];
  for (const [fileName, token] of repeatChecks) {
    const content = readFileSync(join(IDENTITY_DIR, "files", fileName), "utf8");
    const hasRepeatedOnOneLine = content.split("\n").some((line) => line.split(token).length - 1 >= 2);
    expect([fileName, hasRepeatedOnOneLine]).toEqual([fileName, true]);
  }
});

test("manifest vectors cover every required acceptance edge and unusable sidecar path rule", () => {
  // Oracle: flyingrobots/parley-vous#561 Acceptance criteria and docs/rfc/0001-contracts.md Table 8, Table 9, Table 3d row 3.
  const byName = new Map<string, ManifestVector>();
  for (const vec of MANIFEST_VECTORS) {
    expect(byName.has(vec.name)).toBe(false);
    byName.set(vec.name, vec);
  }
  expect(MANIFEST_VECTORS.length).toBe(26);

  const requiredNames = [
    "v3-m1-round2",
    "v4-m2-round2",
    "v5-m3-astral-order-round2",
    "string-control-chars",
    "string-quote-and-backslash",
    "string-unpaired-surrogate",
    "membership-duplicate-entry",
    "membership-equal-bytes-two-sources",
    "membership-swapped-sources-a",
    "membership-swapped-sources-b",
    "membership-same-relative-name-two-sources",
    "membership-projected-copy",
    "membership-conflicting-entries-one-unit",
    "membership-unit-not-utf8",
    "membership-inventory-unit-unopened",
    "sidecar-single-failed",
    "sidecar-two-failed-one-receipt",
    "sidecar-two-receipts-same-missing-path",
    "sidecar-one-receipt-same-missing-path-twice",
    "sidecar-inventory-entry-with-receipt-unit-refused",
    "sidecar-receipt-entry-with-receipt-unit-refused",
    "sidecar-path-escapes-directory",
    "sidecar-path-missing",
    "sidecar-path-empty",
    "sidecar-path-not-string",
    "og14-required-sidecar-tampered",
  ];
  for (const name of requiredNames) {
    expect([name, byName.has(name)]).toEqual([name, true]);
  }

  // Unusable sidecar path vectors state Table 3 loss.by, empty loss.by for a withheld run (Table 3d row 3),
  // and the receipt's preserved receipt-bytes/1 identity.
  const receiptByFile = new Map(RECEIPT_VECTORS.map((r) => [r.file, r]));
  for (const name of ["sidecar-path-escapes-directory", "sidecar-path-missing", "sidecar-path-empty", "sidecar-path-not-string"]) {
    const vec = byName.get(name);
    expect(vec).toBeDefined();
    expect(vec?.expected.built).toBe(false);
    expect(vec?.expected.lens_identity_disclosing).toBe("unidentified");
    expect(vec?.expected.lens_identity_withholding).toBe("withheld");
    expect(vec?.expected.loss_by_disclosing).toEqual([{ kind: "invalid", unit: "sidecar", quantity: "exact", count: 1 }]);
    expect(vec?.expected.loss_by_withheld_run).toEqual([]);
    const receiptId = vec?.expected.receipt_identity;
    expect(receiptId).toBeDefined();
    const receiptVec = receiptByFile.get(receiptId?.file ?? "");
    expect(receiptVec?.framing).toBe("framed");
    expect(receiptVec?.receipt_bytes_1).toBe(receiptId?.hex ?? "");
  }
});

test("OG-14, OG-24, OG-25 and OG-45 index rows and hand-written fixtures cross-check cleanly", () => {
  // Oracle: conformance/og/index.jsonl and conformance/og/OG-{14,24,25,45}/vectors.json.
  const indexRows = parseJsonLines(readFileSync(join(OG_DIR, "index.jsonl"), "utf8"), "conformance/og/index.jsonl");
  const indexByCase = new Map(indexRows.map((row) => [expectString(row, "case", "index"), row]));
  for (const caseId of ["OG-14", "OG-24", "OG-25", "OG-45"]) {
    const row = indexByCase.get(caseId);
    expect(row).toBeDefined();
    expect(row?.owner).toBe("T15a");
    expect(row?.issue).toBe("flyingrobots/parley-vous#561");
    expect(existsSync(join(OG_DIR, caseId, ".keep"))).toBe(false);
    const fixturePath = join(OG_DIR, caseId, "vectors.json");
    expect(existsSync(fixturePath)).toBe(true);
    const parsed: unknown = JSON.parse(readFileSync(fixturePath, "utf8"));
    expect(isRecord(parsed)).toBe(true);
    if (!isRecord(parsed)) continue;
    expect(parsed.case).toBe(caseId);
    expect(parsed.owner).toBe("T15a");
    crossCheckOgFixtures(caseId, parsed);
  }
});

test("spec/parley-vous-v0.3.md states the three domains, framing grammar with Table 7a, and canonical manifest encoding", () => {
  // Oracle: flyingrobots/parley-vous#561 Acceptance criteria and docs/rfc/0001-contracts.md Identity contracts.
  const spec = readFileSync(SPEC_PATH, "utf8").replaceAll("\r\n", "\n");
  const sec2 = section(spec, "## 2. Identity", ["## 3."]);

  expect(sec2.toLowerCase()).not.toContain("as the reference implementation does");

  // Three domains and domain-separated hash formula.
  for (const token of [
    "receipt-bytes/1",
    "artifact-bytes/1",
    "evidence-set/1",
    'ASCII("parley-vous:" + over) || 0x00 || bytes',
  ]) {
    expect([token, sec2.includes(token)]).toEqual([token, true]);
  }

  // Framing grammar, four grammar-read members, no schema/catalog, byte-level JSON, undecided rule, Table 7a.
  for (const phrase of [
    "parley-vous.receipt.head",
    "parley-vous.end",
    "no schema",
    "schema catalog",
    "1e400",
    "200 deep",
    "\\ud800",
    "\\u0041",
    "never reports the file as not framed",
    "A byte-order mark",
    "A second protocol `end`",
    "No final LF",
    "A tool's own record named `end` as the last line",
  ]) {
    expect([phrase, sec2.includes(phrase)]).toEqual([phrase, true]);
  }

  // Canonical manifest membership, sidecar rules, rules 1-6, Table 8, Table 9.
  for (const phrase of [
    "receipt_unit",
    "sidecar.escapes_bundle",
    "unidentified",
    "withheld",
    "0|[1-9][0-9]*",
    "unsigned bytes, a proper prefix first",
    "unpaired surrogate",
    "conformance/identity/",
  ]) {
    expect([phrase, sec2.includes(phrase)]).toEqual([phrase, true]);
  }
});

test("the bash oracle is executable and uses only printf, shasum, and bash builtins", () => {
  // Oracle: flyingrobots/parley-vous#561 ("a bash script using only printf and shasum").
  expect(existsSync(BASH_ORACLE)).toBe(true);
  const mode = statSync(BASH_ORACLE).mode;
  expect((mode & 0o111) !== 0).toBe(true);

  const script = readFileSync(BASH_ORACLE, "utf8");
  expect(bashScriptUsesOnlyPermittedCommands(script)).toBe(true);
});

test("all three independent oracles agree on every receipt vector (default catalog)", () => {
  // Oracle: conformance/identity/receipt-vectors.jsonl and docs/rfc/0001-contracts.md Table 7, Table 7a, Table 10.
  expect(existsSync(BASH_ORACLE)).toBe(true);
  expect(existsSync(TS_ORACLE)).toBe(true);
  expect(existsSync(PY_ORACLE)).toBe(true);

  const invocations: [string, string[]][] = [
    ["bash", [BASH_ORACLE, "receipts"]],
    ["typescript", ["bun", "run", TS_ORACLE, "receipts"]],
    ["python", ["python3", PY_ORACLE, "receipts"]],
  ];

  const byOracle = new Map<string, Map<string, OracleReceiptResult>>();

  for (const [label, cmd] of invocations) {
    const res = runCommand(cmd);
    if (res.exitCode !== 0) {
      throw new Error(`${label} oracle exited ${res.exitCode}: ${res.stderr}`);
    }
    const rows = parseOracleReceipts(res.stdout, label);
    expect([label, rows.length]).toEqual([label, RECEIPT_VECTORS.length]);
    const map = new Map<string, OracleReceiptResult>();
    for (const row of rows) {
      expect(row.oracle).toBe(label);
      map.set(row.name, row);
    }
    byOracle.set(label, map);

    for (const expected of RECEIPT_VECTORS) {
      const actual = map.get(expected.name);
      expect([label, expected.name, actual !== undefined]).toEqual([label, expected.name, true]);
      if (!actual) continue;
      expect([label, expected.name, "bytes", actual.bytes]).toEqual([label, expected.name, "bytes", expected.bytes]);
      expect([label, expected.name, "raw_sha256", actual.raw_sha256]).toEqual([label, expected.name, "raw_sha256", expected.raw_sha256]);
      expect([label, expected.name, "artifact_bytes_1", actual.artifact_bytes_1]).toEqual([
        label,
        expected.name,
        "artifact_bytes_1",
        expected.artifact_bytes_1,
      ]);
      expect([label, expected.name, "framing", actual.framing]).toEqual([label, expected.name, "framing", expected.framing]);
      expect([label, expected.name, "failed_step", actual.failed_step]).toEqual([
        label,
        expected.name,
        "failed_step",
        expected.failed_step ?? null,
      ]);
      expect([label, expected.name, "receipt_bytes_1", actual.receipt_bytes_1]).toEqual([
        label,
        expected.name,
        "receipt_bytes_1",
        expected.receipt_bytes_1,
      ]);
      expect([label, expected.name, "structural_validity", actual.structural_validity]).toEqual([
        label,
        expected.name,
        "structural_validity",
        expected.structural_validity,
      ]);
      expect([label, expected.name, "reuse_eligible", actual.reuse_eligible]).toEqual([
        label,
        expected.name,
        "reuse_eligible",
        expected.reuse_eligible,
      ]);
      if (expected.expected_commitment !== undefined && expected.commitment_matches === false) {
        expect(actual.receipt_bytes_1).not.toBe(expected.expected_commitment);
      }
    }

    // Domain separation on R1: V1a != V1b != V1c.
    const v1 = map.get("v1-r1");
    expect(v1).toBeDefined();
    expect(v1?.raw_sha256).not.toBe(v1?.receipt_bytes_1);
    expect(v1?.raw_sha256).not.toBe(v1?.artifact_bytes_1);
    expect(v1?.receipt_bytes_1).not.toBe(v1?.artifact_bytes_1);

    // Every differs_from pair yields distinct receipt or artifact digests.
    for (const expected of RECEIPT_VECTORS) {
      if (!expected.differs_from) continue;
      const lhs = map.get(expected.name);
      for (const otherName of expected.differs_from) {
        const rhs = map.get(otherName);
        expect(lhs?.artifact_bytes_1).not.toBe(rhs?.artifact_bytes_1);
        if (lhs?.receipt_bytes_1 !== null && rhs?.receipt_bytes_1 !== null) {
          expect(lhs?.receipt_bytes_1).not.toBe(rhs?.receipt_bytes_1);
        }
      }
    }
  }

  // Exact three-way agreement across bash, typescript, and python.
  const bashMap = byOracle.get("bash");
  const tsMap = byOracle.get("typescript");
  const pyMap = byOracle.get("python");
  for (const vec of RECEIPT_VECTORS) {
    const stripOracle = (r: OracleReceiptResult | undefined): Omit<OracleReceiptResult, "oracle"> | undefined => {
      if (!r) return undefined;
      const { oracle: _ignored, ...rest } = r;
      return rest;
    };
    expect(stripOracle(tsMap?.get(vec.name))).toEqual(stripOracle(bashMap?.get(vec.name)));
    expect(stripOracle(pyMap?.get(vec.name))).toEqual(stripOracle(bashMap?.get(vec.name)));
  }
}, 30_000);

test("M2 schema-catalog independence: different schema catalogs agree on framing and digest while diverging on validity and reuse", () => {
  // Oracle: docs/rfc/0001-contracts.md Table 7a row 4, final design review M2, and OG-45.
  const m2Vector = RECEIPT_VECTORS.find((v) => v.name === "og45-unknown-version-m2");
  expect(m2Vector?.m2_catalogs).toBeDefined();

  const catalogs: {
    flag: "with-9.9.9" | "default";
    expected: NonNullable<ReceiptVector["m2_catalogs"]>["catalog_with_9_9_9"];
  }[] = [
    { flag: "with-9.9.9", expected: m2Vector!.m2_catalogs!.catalog_with_9_9_9 },
    { flag: "default", expected: m2Vector!.m2_catalogs!.catalog_without_9_9_9 },
  ];

  const seen = new Map<string, { framing: string; receipt_bytes_1: string | null }>();
  for (const catalog of catalogs) {
    const invocations: [string, string[]][] = [
      ["bash", [BASH_ORACLE, "receipts", "--catalog", catalog.flag]],
      ["typescript", ["bun", "run", TS_ORACLE, "receipts", "--catalog", catalog.flag]],
      ["python", ["python3", PY_ORACLE, "receipts", "--catalog", catalog.flag]],
    ];
    for (const [label, cmd] of invocations) {
      const res = runCommand(cmd);
      if (res.exitCode !== 0) {
        throw new Error(`${label} oracle (--catalog ${catalog.flag}) exited ${res.exitCode}: ${res.stderr}`);
      }
      const rows = parseOracleReceipts(res.stdout, `${label}:${catalog.flag}`);
      const actual = rows.find((r) => r.name === "og45-unknown-version-m2");
      expect(actual).toBeDefined();
      expect([label, catalog.flag, "framing", actual?.framing]).toEqual([
        label,
        catalog.flag,
        "framing",
        catalog.expected.framing,
      ]);
      expect([label, catalog.flag, "receipt_bytes_1", actual?.receipt_bytes_1]).toEqual([
        label,
        catalog.flag,
        "receipt_bytes_1",
        catalog.expected.receipt_bytes_1,
      ]);
      expect([label, catalog.flag, "structural_validity", actual?.structural_validity]).toEqual([
        label,
        catalog.flag,
        "structural_validity",
        catalog.expected.structural_validity,
      ]);
      expect([label, catalog.flag, "reuse_eligible", actual?.reuse_eligible]).toEqual([
        label,
        catalog.flag,
        "reuse_eligible",
        catalog.expected.reuse_eligible,
      ]);
      const prior = seen.get(label);
      if (prior) {
        expect([label, "framing-agrees", actual?.framing]).toEqual([label, "framing-agrees", prior.framing]);
        expect([label, "digest-agrees", actual?.receipt_bytes_1]).toEqual([
          label,
          "digest-agrees",
          prior.receipt_bytes_1,
        ]);
      } else if (actual) {
        seen.set(label, { framing: actual.framing, receipt_bytes_1: actual.receipt_bytes_1 });
      }
    }
  }
}, 30_000);

test("limit-bound implementations report undecided rather than not_framed on byte-level stress inputs", () => {
  // Oracle: docs/rfc/0001-contracts.md byte-level JSON rule ("never reports the file as not framed").
  const cases: [string, string[], string][] = [
    ["depth-127", ["--max-depth", "127"], "bytes-nested-200"],
    ["finite-numbers", ["--no-unbounded-numbers"], "bytes-1e400"],
    ["scalar-strings", ["--no-lone-surrogates"], "bytes-unpaired-surrogate-run"],
  ];

  for (const [caseLabel, flags, vectorName] of cases) {
    for (const [oracleLabel, baseCmd] of [
      ["typescript", ["bun", "run", TS_ORACLE, "receipts"]],
      ["python", ["python3", PY_ORACLE, "receipts"]],
    ] as const) {
      const res = runCommand([...baseCmd, ...flags]);
      if (res.exitCode !== 0) {
        throw new Error(`${oracleLabel} (${caseLabel}) exited ${res.exitCode}: ${res.stderr}`);
      }
      const rows = parseOracleReceipts(res.stdout, `${oracleLabel}:${caseLabel}`);
      const row = rows.find((r) => r.name === vectorName);
      expect([oracleLabel, caseLabel, vectorName, row?.framing]).toEqual([
        oracleLabel,
        caseLabel,
        vectorName,
        "undecided",
      ]);
      expect(row?.framing).not.toBe("not_framed");
      expect(row?.structural_validity).toBe("undecided");
      expect(row?.structural_validity).not.toBe("invalid");
      expect(row?.receipt_bytes_1).toBeNull();
    }
  }
}, 30_000);

test("all three oracles agree on targeted edge cases (raw NUL, sidecar digest, backslash path, schema & manifest checks)", () => {
  // Oracle: spec/parley-vous-v0.3.md §1.5, §2.1, §2.4, §2.5, §3.3, §4.7, §5, §5.3.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-identity-edges-"));
  try {
    const assessAllThree = (filePath: string): Record<string, OracleReceiptResult> => {
      const results: Record<string, OracleReceiptResult> = {};
      for (const [label, cmd] of [
        ["bash", [BASH_ORACLE, "assess-file", filePath]],
        ["typescript", ["bun", "run", TS_ORACLE, "assess-file", filePath]],
        ["python", ["python3", PY_ORACLE, "assess-file", filePath]],
      ] as const) {
        const res = runCommand([...cmd]);
        if (res.exitCode !== 0) {
          throw new Error(`${label} assess-file failed (${res.exitCode}): ${res.stderr}`);
        }
        const rows = parseOracleReceipts(res.stdout, `${label}:assess-file`);
        expect(rows.length).toBe(1);
        const first = rows[0];
        if (!first) throw new Error(`${label}: missing result`);
        results[label] = first;
      }
      const strip = (r: OracleReceiptResult | undefined): Omit<OracleReceiptResult, "oracle"> | undefined => {
        if (!r) return undefined;
        const { oracle: _ignored, ...rest } = r;
        return rest;
      };
      expect(strip(results.typescript)).toEqual(strip(results.bash));
      expect(strip(results.python)).toEqual(strip(results.bash));
      return results;
    };

    // 1. Raw NUL inserted immediately before R1's first LF: exact byte count 683, failed_step 2.
    const r1Bytes = readFileSync(join(IDENTITY_DIR, "files", "r1.jsonl"));
    const firstLf = r1Bytes.indexOf(0x0a);
    const r1WithNul = Buffer.concat([r1Bytes.subarray(0, firstLf), Buffer.from([0x00]), r1Bytes.subarray(firstLf)]);
    const nulPath = join(tmpDir, "r1-nul-before-lf.jsonl");
    writeFileSync(nulPath, r1WithNul);
    const nulRes = assessAllThree(nulPath);
    expect(nulRes.bash?.bytes).toBe(683);
    expect(nulRes.bash?.framing).toBe("not_framed");
    expect(nulRes.bash?.failed_step).toBe(2);

    // 2. Sidecar integrity calibration with genuine §5 sequence layout (head seq: 1, oversized step at seq: 2
    // stored in sidecar, sidecar event seq: 3 source: 2, end seq: 4): matching sidecar flips reuse_eligible to true.
    const scDir = join(tmpDir, "01M81NYC9E28S33150VJB8ZP7E");
    mkdirSync(scDir, { recursive: true });
    const bigStepPayload = Buffer.from(
      `{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"big","because":"over 65536 bytes","detail":{"blob":"${"x".repeat(66024)}"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n`,
      "utf8",
    );
    expect(bigStepPayload.length).toBeGreaterThan(65536);
    const bigStepSha = createHash("sha256").update(bigStepPayload).digest("hex");
    writeFileSync(join(scDir, "2.json"), bigStepPayload);
    const scPayload = Buffer.from(
      '{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"ok","because":"valid restored step","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n',
      "utf8",
    );
    const scSha = createHash("sha256").update(scPayload).digest("hex");
    const scOkPath = join(tmpDir, "sidecar-verified.jsonl");
    writeFileSync(
      scOkPath,
      [
        '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
        `{"event":"sidecar","t":1795326412360,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","source":2,"path":"01M81NYC9E28S33150VJB8ZP7E/2.json","bytes":${bigStepPayload.length},"sha256":"${bigStepSha}","_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}`,
        '{"event":"end","t":1795326412400,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
      ].join("\n") + "\n",
    );
    const scOkRes = assessAllThree(scOkPath);
    expect(scOkRes.bash?.framing).toBe("framed");
    expect(scOkRes.bash?.structural_validity).toBe("valid");
    expect(scOkRes.bash?.reuse_eligible).toBe(true);

    // 2b. Slashless relative script path and slashless receipt filename work cleanly in oracle.sh.
    const slashlessScriptRes = runCommand(["bash", "oracle.sh", "assess-file", scOkPath], { cwd: ORACLES_DIR });
    expect(slashlessScriptRes.exitCode).toBe(0);
    expect(parseOracleReceipts(slashlessScriptRes.stdout, "bash:slashless-script")[0]?.reuse_eligible).toBe(true);

    const slashlessFileRes = runCommand([BASH_ORACLE, "assess-file", "sidecar-verified.jsonl"], { cwd: tmpDir });
    expect(slashlessFileRes.exitCode).toBe(0);
    expect(parseOracleReceipts(slashlessFileRes.stdout, "bash:slashless-file")[0]?.reuse_eligible).toBe(true);

    // 3. Empty run ("") passes framing step 2, fails §2.1 structural validation.
    const emptyRunPath = join(tmpDir, "empty-run.jsonl");
    writeFileSync(
      emptyRunPath,
      [
        '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
        '{"event":"end","t":1795326412400,"seq":2,"run":"","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
      ].join("\n") + "\n",
    );
    const emptyRunRes = assessAllThree(emptyRunPath);
    expect(emptyRunRes.bash?.framing).toBe("framed");
    expect(emptyRunRes.bash?.structural_validity).toBe("invalid");
    expect(emptyRunRes.bash?.reuse_eligible).toBe(false);

    // 4. Leading backslash and ".."-prefixed sidecar filenames (..payload.json, ..\payload.json) are allowed on POSIX per §4.7.
    if (process.platform !== "win32") {
      const bsDir = join(tmpDir, "\\bs");
      mkdirSync(bsDir, { recursive: true });
      writeFileSync(join(bsDir, "ok.json"), scPayload);
      writeFileSync(join(tmpDir, "..payload.json"), scPayload);
      writeFileSync(join(tmpDir, "..\\payload.json"), scPayload);
      for (const [label, jsonPath] of [
        ["leading-bs", "\\\\bs/ok.json"],
        ["dotdot-prefix", "..payload.json"],
        ["dotdot-bs-prefix", "..\\\\payload.json"],
      ] as const) {
        const p = join(tmpDir, `sidecar-${label}.jsonl`);
        writeFileSync(
          p,
          [
            '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
            `{"event":"sidecar","t":1795326412360,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","source":2,"path":"${jsonPath}","bytes":${scPayload.length},"sha256":"${scSha}","_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}`,
            '{"event":"end","t":1795326412400,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
          ].join("\n") + "\n",
        );
        const res = assessAllThree(p);
        expect(res.bash?.framing).toBe("framed");
        expect(res.bash?.structural_validity).toBe("valid");
        expect(res.bash?.reuse_eligible).toBe(true);
      }

      // 4b. Symlink containment (§4.7): an in-bundle leaf symlink is accepted in all 3 oracles,
      // while leaf and directory symlinks resolving outside the receipt directory refuse reuse.
      const outsideDir = mkdtempSync(join(tmpdir(), "parley-outside-"));
      try {
        const outsideFile = join(outsideDir, "secret.json");
        writeFileSync(outsideFile, scPayload);
        const bundleDir = join(tmpDir, "sym-bundle");
        mkdirSync(bundleDir, { recursive: true });
        writeFileSync(join(bundleDir, "inside.json"), scPayload);
        symlinkSync(join(bundleDir, "inside.json"), join(bundleDir, "inside-link.json"));
        symlinkSync(outsideFile, join(bundleDir, "link.json"));
        symlinkSync(outsideDir, join(bundleDir, "sub"));
        for (const [label, scRel, wantReuse] of [
          ["contained-leaf-symlink", "inside-link.json", true],
          ["leaf-symlink", "link.json", false],
          ["dir-symlink", "sub/secret.json", false],
        ] as const) {
          const symReceipt = join(bundleDir, `${label}.jsonl`);
          writeFileSync(
            symReceipt,
            [
              '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
              `{"event":"sidecar","t":1795326412360,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","source":2,"path":"${scRel}","bytes":${scPayload.length},"sha256":"${scSha}","_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}`,
              '{"event":"end","t":1795326412400,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
            ].join("\n") + "\n",
          );
          const symRes = assessAllThree(symReceipt);
          expect(symRes.bash?.framing).toBe("framed");
          expect(symRes.bash?.structural_validity).toBe("valid");
          expect(symRes.bash?.reuse_eligible).toBe(wantReuse);
        }
      } finally {
        rmSync(outsideDir, { recursive: true, force: true });
      }
    }

    // 4d. Restored sidecar record validation (§5 & §5.3): matching bytes/sha256 alone is not enough
    // for reuse when the sidecar holds malformed JSON, a non-record, wrong seq/run, a smuggled
    // redaction event (with end.redacted: false), or a schema-invalid record.
    const smuggledRedactionPayload = Buffer.from(
      `{"event":"redaction","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","in":1,"at":"/resolved/${"a".repeat(66024)}","_schema":{"id":"parley-vous.redaction","version":"1.0.0"}}\n`,
      "utf8",
    );
    expect(smuggledRedactionPayload.length).toBeGreaterThan(65536);
    for (const [label, badBody] of [
      ["malformed-json", Buffer.from('{"broken":', "utf8")],
      ["non-record-json", Buffer.from('{"verified":123}', "utf8")],
      [
        "wrong-seq",
        Buffer.from(
          '{"event":"receipt.step","t":1795326412352,"seq":99,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"d","because":"b","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n',
          "utf8",
        ),
      ],
      [
        "wrong-run",
        Buffer.from(
          '{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7F","decision":"d","because":"b","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n',
          "utf8",
        ),
      ],
      ["smuggled-redaction", smuggledRedactionPayload],
      [
        "invalid-step-schema",
        Buffer.from(
          '{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","because":"missing decision","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n',
          "utf8",
        ),
      ],
    ] as const) {
      const badScName = `bad-sc-${label}.json`;
      writeFileSync(join(tmpDir, badScName), badBody);
      const badSha = createHash("sha256").update(badBody).digest("hex");
      const badReceipt = join(tmpDir, `bad-sc-${label}.jsonl`);
      writeFileSync(
        badReceipt,
        [
          '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
          `{"event":"sidecar","t":1795326412360,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","source":2,"path":"${badScName}","bytes":${badBody.length},"sha256":"${badSha}","_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}`,
          '{"event":"end","t":1795326412400,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
        ].join("\n") + "\n",
      );
      const badRes = assessAllThree(badReceipt);
      expect(badRes.bash?.framing).toBe("framed");
      expect(badRes.bash?.structural_validity).toBe("valid");
      expect(badRes.bash?.reuse_eligible).toBe(false);
    }

    // 4c. Sidecar sequence negative cases: source == seq, unaccounted gap beside sidecar, and source colliding with inline seq.
    for (const [label, lines] of [
      [
        "sidecar-self-source",
        [
          '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
          `{"event":"sidecar","t":1795326412360,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","source":2,"path":"01M81NYC9E28S33150VJB8ZP7E/2.json","bytes":${bigStepPayload.length},"sha256":"${bigStepSha}","_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}`,
          '{"event":"end","t":1795326412400,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
        ],
      ],
      [
        "sidecar-with-gap",
        [
          '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
          `{"event":"sidecar","t":1795326412360,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","source":2,"path":"01M81NYC9E28S33150VJB8ZP7E/2.json","bytes":${bigStepPayload.length},"sha256":"${bigStepSha}","_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}`,
          '{"event":"end","t":1795326412400,"seq":5,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
        ],
      ],
      [
        "sidecar-source-collides-inline",
        [
          '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
          '{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"d","because":"b","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}',
          `{"event":"sidecar","t":1795326412360,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","source":2,"path":"01M81NYC9E28S33150VJB8ZP7E/2.json","bytes":${bigStepPayload.length},"sha256":"${bigStepSha}","_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}`,
          '{"event":"end","t":1795326412400,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
        ],
      ],
    ] as const) {
      const p = join(tmpDir, `${label}.jsonl`);
      writeFileSync(p, lines.join("\n") + "\n");
      const r = assessAllThree(p);
      expect(r.bash?.framing).toBe("framed");
      expect(r.bash?.structural_validity).toBe("invalid");
      expect(r.bash?.reuse_eligible).toBe(false);
    }

    // 5. Escaped control character (\n) in sidecar.path is rejected per §4.7 (with valid §5 sequence layout).
    const ctrlPath = join(tmpDir, "sidecar-ctrl-path.jsonl");
    writeFileSync(
      ctrlPath,
      [
        '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
        `{"event":"sidecar","t":1795326412360,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","source":2,"path":"a\\nb.json","bytes":${scPayload.length},"sha256":"${scSha}","_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}`,
        '{"event":"end","t":1795326412400,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
      ].join("\n") + "\n",
    );
    const ctrlRes = assessAllThree(ctrlPath);
    expect(ctrlRes.bash?.framing).toBe("framed");
    expect(ctrlRes.bash?.structural_validity).toBe("invalid");
    expect(ctrlRes.bash?.reuse_eligible).toBe(false);

    // 6. Escaped non-ASCII tool name ("\u00e9") is non-empty and valid.
    const unicodeToolPath = join(tmpDir, "unicode-tool.jsonl");
    writeFileSync(
      unicodeToolPath,
      [
        '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"\\u00e9","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
        '{"event":"end","t":1795326412400,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
      ].join("\n") + "\n",
    );
    const unicodeToolRes = assessAllThree(unicodeToolPath);
    expect(unicodeToolRes.bash?.framing).toBe("framed");
    expect(unicodeToolRes.bash?.structural_validity).toBe("valid");
    expect(unicodeToolRes.bash?.reuse_eligible).toBe(true);

    // 7. Escaped control character in event ("en\nd") does not match "end".
    const ctrlEventPath = join(tmpDir, "ctrl-event.jsonl");
    writeFileSync(
      ctrlEventPath,
      [
        '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
        '{"event":"en\\nd","t":1795326412400,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
      ].join("\n") + "\n",
    );
    const ctrlEventRes = assessAllThree(ctrlEventPath);
    expect(ctrlEventRes.bash?.framing).toBe("framed");
    expect(ctrlEventRes.bash?.structural_validity).toBe("invalid");
    expect(ctrlEventRes.bash?.reuse_eligible).toBe(false);

    // 8. Non-string element in receipt.head.argv ([42]) is schema-invalid.
    const badArgvPath = join(tmpDir, "bad-argv.jsonl");
    writeFileSync(
      badArgvPath,
      [
        '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":[42],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
        '{"event":"end","t":1795326412400,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
      ].join("\n") + "\n",
    );
    const badArgvRes = assessAllThree(badArgvPath);
    expect(badArgvRes.bash?.framing).toBe("framed");
    expect(badArgvRes.bash?.structural_validity).toBe("invalid");
    expect(badArgvRes.bash?.reuse_eligible).toBe(false);

    // 9. Invalid receipt.head.inputs descriptor (both sha256 and error) is schema-invalid.
    const badInputsPath = join(tmpDir, "bad-inputs.jsonl");
    writeFileSync(
      badInputsPath,
      [
        `{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[{"path":"a.txt","sha256":"${scSha}","error":"io.failed"}],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}`,
        '{"event":"end","t":1795326412400,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
      ].join("\n") + "\n",
    );
    const badInputsRes = assessAllThree(badInputsPath);
    expect(badInputsRes.bash?.framing).toBe("framed");
    expect(badInputsRes.bash?.structural_validity).toBe("invalid");
    expect(badInputsRes.bash?.reuse_eligible).toBe(false);

    // 10. end.status == 3 is forbidden by parley-vous.end 1.0.0.
    const status3Path = join(tmpDir, "status-3.jsonl");
    writeFileSync(
      status3Path,
      [
        '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
        '{"event":"end","t":1795326412400,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","status":3,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
      ].join("\n") + "\n",
    );
    const status3Res = assessAllThree(status3Path);
    expect(status3Res.bash?.framing).toBe("framed");
    expect(status3Res.bash?.structural_validity).toBe("invalid");
    expect(status3Res.bash?.reuse_eligible).toBe(false);

    // 11. Sticky redaction (§5.3): head.redacted with end.redacted: false is invalid and bars reuse.
    const stickyRedactedPath = join(tmpDir, "sticky-redacted.jsonl");
    writeFileSync(
      stickyRedactedPath,
      [
        '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"redacted":{"env":["API_TOKEN"]},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}',
        '{"event":"end","t":1795326412400,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
      ].join("\n") + "\n",
    );
    const stickyRedactedRes = assessAllThree(stickyRedactedPath);
    expect(stickyRedactedRes.bash?.framing).toBe("framed");
    expect(stickyRedactedRes.bash?.structural_validity).toBe("invalid");
    expect(stickyRedactedRes.bash?.reuse_eligible).toBe(false);

    // 11b. Known-catalog schema validation for receipt.inputs, error, warning, redaction, and escaped controls in end.receipt.
    const headLine =
      '{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t"],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}';
    const endLineSeq3 =
      '{"event":"end","t":1795326412400,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}';
    const endLineSeq3Redacted =
      '{"event":"end","t":1795326412400,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/r.jsonl","redacted":true,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}';
    for (const [label, mid, endL, wantValidity, wantReuse] of [
      [
        "inputs-valid",
        '{"event":"receipt.inputs","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","inputs":[{"path":"a.txt"}],"_schema":{"id":"parley-vous.receipt.inputs","version":"1.0.0"}}',
        endLineSeq3,
        "valid",
        true,
      ],
      [
        "inputs-missing-field",
        '{"event":"receipt.inputs","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","_schema":{"id":"parley-vous.receipt.inputs","version":"1.0.0"}}',
        endLineSeq3,
        "invalid",
        false,
      ],
      [
        "error-valid",
        '{"event":"error","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","code":"io.failed","problem":"read failed","retryable":false,"_schema":{"id":"parley-vous.error","version":"1.0.0"}}',
        endLineSeq3,
        "valid",
        true,
      ],
      [
        "error-bad-code",
        '{"event":"error","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","code":"notacode","problem":"read failed","_schema":{"id":"parley-vous.error","version":"1.0.0"}}',
        endLineSeq3,
        "invalid",
        false,
      ],
      [
        "error-bad-retryable",
        '{"event":"error","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","code":"io.failed","problem":"read failed","retryable":"no","_schema":{"id":"parley-vous.error","version":"1.0.0"}}',
        endLineSeq3,
        "invalid",
        false,
      ],
      [
        "warning-valid",
        '{"event":"warning","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","code":"io.slow","problem":"slow disk","_schema":{"id":"parley-vous.warning","version":"1.0.0"}}',
        endLineSeq3,
        "valid",
        true,
      ],
      [
        "warning-empty-problem",
        '{"event":"warning","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","code":"io.slow","problem":"","_schema":{"id":"parley-vous.warning","version":"1.0.0"}}',
        endLineSeq3,
        "invalid",
        false,
      ],
      [
        "redaction-valid",
        '{"event":"redaction","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","in":1,"at":"/resolved/token~1key","_schema":{"id":"parley-vous.redaction","version":"1.0.0"}}',
        endLineSeq3Redacted,
        "valid",
        false,
      ],
      [
        "redaction-bad-pointer",
        '{"event":"redaction","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","in":1,"at":"/~2","_schema":{"id":"parley-vous.redaction","version":"1.0.0"}}',
        endLineSeq3Redacted,
        "invalid",
        false,
      ],
      [
        "end-receipt-escaped-newline",
        '{"event":"receipt.step","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"d","because":"b","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}',
        '{"event":"end","t":1795326412400,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/a\\nb.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}',
        "valid",
        true,
      ],
    ] as const) {
      const p = join(tmpDir, `schema-${label}.jsonl`);
      writeFileSync(p, [headLine, mid, endL].join("\n") + "\n");
      const r = assessAllThree(p);
      expect(r.bash?.framing).toBe("framed");
      expect(r.bash?.structural_validity).toBe(wantValidity);
      expect(r.bash?.reuse_eligible).toBe(wantReuse);
    }

    // 11c. Empty _schema.version / _schema.id goes through catalog lookup and classifies as partial in all 3 oracles.
    for (const [label, mid] of [
      [
        "empty-schema-version",
        '{"event":"receipt.step","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"d","because":"b","_schema":{"id":"parley-vous.receipt.step","version":""}}',
      ],
      [
        "empty-schema-id",
        '{"event":"receipt.step","t":1795326412355,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"d","because":"b","_schema":{"id":"","version":"1.0.0"}}',
      ],
    ] as const) {
      const p = join(tmpDir, `${label}.jsonl`);
      writeFileSync(p, [headLine, mid, endLineSeq3].join("\n") + "\n");
      const r = assessAllThree(p);
      expect(r.bash?.framing).toBe("framed");
      expect(r.bash?.structural_validity).toBe("partial");
      expect(r.bash?.reuse_eligible).toBe(false);
    }

    // 11d. --max-depth 256 carries through to structural validation in TS and Python oracles.
    const nested200Path = join(IDENTITY_DIR, "files", "bytes-nested-200.jsonl");
    for (const [label, cmd] of [
      ["typescript", ["bun", "run", TS_ORACLE, "assess-file", nested200Path, "--max-depth", "256"]],
      ["python", ["python3", PY_ORACLE, "assess-file", nested200Path, "--max-depth", "256"]],
    ] as const) {
      const res = runCommand([...cmd]);
      expect(res.exitCode).toBe(0);
      const row = parseOracleReceipts(res.stdout, `${label}:max-depth-256`)[0];
      expect([label, row?.framing, row?.structural_validity, row?.reuse_eligible]).toEqual([
        label,
        "framed",
        "valid",
        true,
      ]);
    }

    // 12. Closed manifest checks in all 3 oracles (including Bash) derive outcomes dynamically from manifest-vectors.jsonl:
    // reject locators, unlisted units, orphan sidecars, bad commitments, and null receipt_unit, and build custom vectors.
    const negCorpus = join(tmpDir, "neg-manifests");
    mkdirSync(negCorpus, { recursive: true });
    const customVectors = [
      {
        name: "abs-inventory-unit",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          stable: "unknown",
          inventory_units: [{ source: "repository", unit: "/private/receipts/run.jsonl" }],
          entries: [{ kind: "defect", origin: "inventory", source: "repository", unit: "/private/receipts/run.jsonl", code: "unavailable" }],
        },
        expectedBuilt: false,
        expectedReason: "invalid_inventory_unit",
      },
      {
        name: "unlisted-inventory-unit",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          stable: "unknown",
          inventory_units: [{ source: "repository", unit: "a.jsonl" }],
          entries: [
            { kind: "defect", origin: "inventory", source: "repository", unit: "a.jsonl", code: "unavailable" },
            { kind: "defect", origin: "inventory", source: "repository", unit: "unlisted.jsonl", code: "unavailable" },
          ],
        },
        expectedBuilt: false,
        expectedReason: "unlisted_inventory_unit",
      },
      {
        name: "orphan-sidecar-receipt",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          stable: "unknown",
          inventory_units: [{ source: "repository", unit: "a.jsonl" }],
          entries: [
            { kind: "defect", origin: "inventory", source: "repository", unit: "a.jsonl", code: "unavailable" },
            { kind: "defect", origin: "sidecar", source: "repository", receipt_unit: "missing.jsonl", unit: "a/2.json", code: "unavailable" },
          ],
        },
        expectedBuilt: false,
        expectedReason: "unknown_sidecar_receipt",
      },
      {
        name: "wrong-commitment-domain",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          stable: "unknown",
          inventory_units: [{ source: "repository", unit: "a.jsonl" }],
          entries: [
            {
              kind: "receipt",
              origin: "inventory",
              source: "repository",
              unit: "a.jsonl",
              id: { over: "artifact-bytes/1", alg: "sha256", hex: scSha },
            },
          ],
        },
        expectedBuilt: false,
        expectedReason: "invalid_commitment",
      },
      {
        name: "null-receipt-unit-on-inventory-entry",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          stable: "unknown",
          inventory_units: [{ source: "repository", unit: "a.jsonl" }],
          entries: [
            {
              kind: "defect",
              origin: "inventory",
              source: "repository",
              receipt_unit: null,
              unit: "a.jsonl",
              code: "unavailable",
            },
          ],
        },
        expectedBuilt: false,
        expectedReason: "inventory_entry_forbids_receipt_unit",
      },
      {
        name: "escaped-control-in-stable",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          stable: "sta\nble",
          inventory_units: [{ source: "repository", unit: "a.jsonl" }],
          entries: [{ kind: "defect", origin: "inventory", source: "repository", unit: "a.jsonl", code: "unavailable" }],
        },
        expectedBuilt: false,
        expectedReason: "invalid_stable",
      },
      {
        name: "escaped-control-in-inventory",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "est\nablished",
          stable: "unknown",
          inventory_units: [{ source: "repository", unit: "a.jsonl" }],
          entries: [{ kind: "defect", origin: "inventory", source: "repository", unit: "a.jsonl", code: "unavailable" }],
        },
        expectedBuilt: false,
        expectedReason: "invalid_inventory",
      },
      {
        name: "escaped-control-in-member-key",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          "st\nable": "stable",
          inventory_units: [{ source: "repository", unit: "a.jsonl" }],
          entries: [{ kind: "defect", origin: "inventory", source: "repository", unit: "a.jsonl", code: "unavailable" }],
        },
        expectedBuilt: false,
        expectedReason: "invalid_stable",
      },
      {
        name: "dynamic-custom-built",
        input: {
          sources: [{ key: "custom-src", kind: "receipts", location: "configured" }],
          inventory: "established",
          stable: "stable",
          inventory_units: [{ source: "custom-src", unit: "dyn.jsonl" }],
          entries: [{ kind: "defect", origin: "inventory", source: "custom-src", unit: "dyn.jsonl", code: "unavailable" }],
        },
        expectedBuilt: true,
        expectedReason: null,
      },
    ];
    writeFileSync(
      join(negCorpus, "manifest-vectors.jsonl"),
      customVectors.map((v) => JSON.stringify({ name: v.name, input: v.input })).join("\n") + "\n",
    );
    const customBuiltByOracle = new Map<string, OracleManifestResult>();
    for (const [label, cmd] of [
      ["bash", [BASH_ORACLE, "manifests", "--corpus", negCorpus]],
      ["typescript", ["bun", "run", TS_ORACLE, "manifests", "--corpus", negCorpus]],
      ["python", ["python3", PY_ORACLE, "manifests", "--corpus", negCorpus]],
    ] as const) {
      const res = runCommand([...cmd]);
      if (res.exitCode !== 0) throw new Error(`${label} neg-manifests failed: ${res.stderr}`);
      const rows = parseOracleManifests(res.stdout, `${label}:neg-manifests`);
      expect(rows.length).toBe(customVectors.length);
      for (let i = 0; i < customVectors.length; i++) {
        const expected = customVectors[i];
        const actual = rows[i];
        expect([label, actual?.name, actual?.built, actual?.reason]).toEqual([
          label,
          expected?.name,
          expected?.expectedBuilt,
          expected?.expectedReason,
        ]);
        if (actual?.name === "dynamic-custom-built") {
          customBuiltByOracle.set(label, actual);
        }
      }
    }
    const tsDyn = customBuiltByOracle.get("typescript");
    expect(customBuiltByOracle.get("bash")?.manifest_bytes).toBe(tsDyn?.manifest_bytes);
    expect(customBuiltByOracle.get("bash")?.evidence_set_1_hex).toBe(tsDyn?.evidence_set_1_hex);
    expect(customBuiltByOracle.get("python")?.manifest_bytes).toBe(tsDyn?.manifest_bytes);
    expect(customBuiltByOracle.get("python")?.evidence_set_1_hex).toBe(tsDyn?.evidence_set_1_hex);

    // 13. Python oracle emits UTF-8 cleanly even under PYTHONUTF8=0 and LC_ALL=C.
    const pyAsciiLocale = runCommand(["python3", PY_ORACLE, "manifests"], { env: { PYTHONUTF8: "0", LC_ALL: "C" } });
    expect(pyAsciiLocale.exitCode).toBe(0);
    const pyAsciiRows = parseOracleManifests(pyAsciiLocale.stdout, "python:PYTHONUTF8=0");
    expect(pyAsciiRows.length).toBe(MANIFEST_VECTORS.length);
    const astralExpected = MANIFEST_VECTORS.find((v) => v.name === "v5-m3-astral-order-round2");
    const astralActual = pyAsciiRows.find((r) => r.name === "v5-m3-astral-order-round2");
    expect(astralActual?.manifest_bytes).toBe(astralExpected?.expected.manifest_bytes);
    expect(astralActual?.evidence_set_1_hex).toBe(astralExpected?.expected.evidence_set_1_hex);
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("all three independent oracles agree on every manifest vector", () => {
  // Oracle: conformance/identity/manifest-vectors.jsonl and docs/rfc/0001-contracts.md Tables 8, 9, 10.
  expect(existsSync(BASH_ORACLE)).toBe(true);
  expect(existsSync(TS_ORACLE)).toBe(true);
  expect(existsSync(PY_ORACLE)).toBe(true);

  const invocations: [string, string[]][] = [
    ["bash", [BASH_ORACLE, "manifests"]],
    ["typescript", ["bun", "run", TS_ORACLE, "manifests"]],
    ["python", ["python3", PY_ORACLE, "manifests"]],
  ];

  const byOracle = new Map<string, Map<string, OracleManifestResult>>();

  for (const [label, cmd] of invocations) {
    const res = runCommand(cmd);
    if (res.exitCode !== 0) {
      throw new Error(`${label} oracle (manifests) exited ${res.exitCode}: ${res.stderr}`);
    }
    const rows = parseOracleManifests(res.stdout, `${label}:manifests`);
    expect([label, rows.length]).toEqual([label, MANIFEST_VECTORS.length]);
    const map = new Map<string, OracleManifestResult>();
    for (const row of rows) {
      expect(row.oracle).toBe(label);
      map.set(row.name, row);
    }
    byOracle.set(label, map);

    for (const vec of MANIFEST_VECTORS) {
      const actual = map.get(vec.name);
      expect([label, vec.name, actual !== undefined]).toEqual([label, vec.name, true]);
      if (!actual) continue;
      expect([label, vec.name, "built", actual.built]).toEqual([label, vec.name, "built", vec.expected.built]);
      if (vec.expected.built) {
        expect([label, vec.name, "reason", actual.reason]).toEqual([label, vec.name, "reason", null]);
        expect([label, vec.name, "manifest_bytes", actual.manifest_bytes]).toEqual([
          label,
          vec.name,
          "manifest_bytes",
          vec.expected.manifest_bytes ?? null,
        ]);
        expect([label, vec.name, "evidence_set_1_hex", actual.evidence_set_1_hex]).toEqual([
          label,
          vec.name,
          "evidence_set_1_hex",
          vec.expected.evidence_set_1_hex ?? null,
        ]);
        expect(actual.lens_identity_disclosing).toBe("identified");
        expect(actual.lens_identity_withholding).toBe("withheld");
      } else {
        expect([label, vec.name, "reason", actual.reason]).toEqual([
          label,
          vec.name,
          "reason",
          vec.expected.reason ?? null,
        ]);
        expect(actual.manifest_bytes).toBeNull();
        expect(actual.evidence_set_1_hex).toBeNull();
        expect(actual.lens_identity_disclosing).toBe("unidentified");
        expect(actual.lens_identity_withholding).toBe("withheld");
      }
      if (vec.expected.receipt_identity) {
        expect([label, vec.name, "receipt_bytes_1", actual.receipt_bytes_1]).toEqual([
          label,
          vec.name,
          "receipt_bytes_1",
          vec.expected.receipt_identity.hex,
        ]);
      }
    }

    // Relational checks: differs_from and equals_digest_of.
    for (const vec of MANIFEST_VECTORS) {
      const lhs = map.get(vec.name);
      for (const otherName of vec.expected.differs_from ?? []) {
        const rhs = map.get(otherName);
        expect(lhs?.evidence_set_1_hex).not.toBeNull();
        expect(lhs?.evidence_set_1_hex).not.toBe(rhs?.evidence_set_1_hex);
      }
      if (vec.expected.equals_digest_of) {
        const rhs = map.get(vec.expected.equals_digest_of);
        expect(lhs?.evidence_set_1_hex).toBe(rhs?.evidence_set_1_hex);
        expect(lhs?.manifest_bytes).toBe(rhs?.manifest_bytes);
      }
    }
  }

  // Exact three-way agreement across bash, typescript, and python.
  const bashMap = byOracle.get("bash");
  const tsMap = byOracle.get("typescript");
  const pyMap = byOracle.get("python");
  for (const vec of MANIFEST_VECTORS) {
    const stripOracle = (r: OracleManifestResult | undefined): Omit<OracleManifestResult, "oracle"> | undefined => {
      if (!r) return undefined;
      const { oracle: _ignored, ...rest } = r;
      return rest;
    };
    expect(stripOracle(tsMap?.get(vec.name))).toEqual(stripOracle(bashMap?.get(vec.name)));
    expect(stripOracle(pyMap?.get(vec.name))).toEqual(stripOracle(bashMap?.get(vec.name)));
  }
}, 30_000);

// PR 657 review threads 10, 24 and 25: permitted-command guard, required OG
// expectations including nested outcomes, and sidecar defects that follow assessment.
const BASH_WORDS = new Set([
  ":", ".", "[", "]", "alias", "bg", "bind", "break", "builtin", "cd", "command", "continue",
  "declare", "dirs", "disown", "echo", "enable", "eval", "exec", "exit", "export", "false",
  "fc", "fg", "getopts", "hash", "help", "history", "jobs", "kill", "let", "local", "logout",
  "popd", "printf", "pushd", "pwd", "read", "readonly", "return", "set", "shift", "shopt",
  "source", "suspend", "test", "times", "trap", "true", "type", "typeset", "ulimit", "umask",
  "unalias", "unset", "wait", "shasum",
  "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac",
  "in", "function", "select", "time", "!", "{", "}", "[[", "]]",
]);

type CaseFrame = { phase: "word" | "in" | "pattern" | "body" };

function bashScriptUsesOnlyPermittedCommands(script: string): boolean {
  const functions = new Set<string>();
  for (const match of script.matchAll(/(?:^|\n)\s*(?:function\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*\(\)/g)) {
    const name = match[1];
    if (name !== undefined) functions.add(name);
  }
  const allowed = (word: string): boolean => BASH_WORDS.has(word) || functions.has(word);

  let i = 0;
  const n = script.length;
  let commandPos = true;
  const cases: CaseFrame[] = [];
  let pendingFor = false;
  let pendingFunc = false;
  let inBracket = false;

  const skipSpace = (): void => {
    while (i < n && (script[i] === " " || script[i] === "\t" || script[i] === "\r")) i++;
  };

  const readWord = (): string => {
    let word = "";
    while (i < n) {
      const c = script[i]!;
      if (
        c === " " || c === "\t" || c === "\r" || c === "\n" || c === ";" || c === "|" || c === "&" ||
        c === "(" || c === ")" || c === "<" || c === ">" || c === "`" || c === "'" || c === '"'
      ) {
        break;
      }
      word += c;
      i++;
    }
    return word;
  };

  const skipArithmetic = (): void => {
    let depth = 1;
    while (i < n && depth > 0) {
      if (script[i] === "(") depth++;
      else if (script[i] === ")") depth--;
      i++;
    }
  };

  const scanUntilClose = (): boolean => {
    if (script[i] === "(") {
      i++;
      skipArithmetic();
      commandPos = false;
      return true;
    }
    const saved = commandPos;
    commandPos = true;
    const startCases = cases.length;
    while (i < n) {
      if (script[i] === ")" && cases.length === startCases) {
        i++;
        commandPos = saved;
        return true;
      }
      if (!step()) return false;
    }
    return false;
  };

  const skipQuoted = (quote: string): boolean => {
    i++;
    while (i < n) {
      const c = script[i]!;
      if (quote === '"' && c === "\\") {
        i += 2;
        continue;
      }
      if (quote === '"' && c === "$" && script[i + 1] === "(") {
        i += 2;
        if (!scanUntilClose()) return false;
        continue;
      }
      if (c === quote) {
        i++;
        return true;
      }
      i++;
    }
    return false;
  };

  function step(): boolean {
    skipSpace();
    if (i >= n) return true;
    const c = script[i]!;
    if (c === ";") {
      if (script[i + 1] === ";") {
        i += 2;
        const frame = cases[cases.length - 1];
        if (frame) frame.phase = "pattern";
        commandPos = true;
        return true;
      }
      i++;
      commandPos = true;
      return true;
    }
    if (c === "\n") {
      const continued = i > 0 && script[i - 1] === "\\";
      i++;
      if (!continued) commandPos = true;
      return true;
    }
    if (c === "#" && (i === 0 || /\s/.test(script[i - 1] ?? "\n"))) {
      while (i < n && script[i] !== "\n") i++;
      return true;
    }
    if (c === "|") {
      i += script[i + 1] === "|" ? 2 : 1;
      if (!inBracket) commandPos = true;
      return true;
    }
    if (c === "&") {
      i += script[i + 1] === "&" ? 2 : 1;
      if (!inBracket) commandPos = true;
      return true;
    }
    if (c === "(") {
      if (script[i + 1] === "(") {
        i += 2;
        let depth = 1;
        while (i < n && depth > 0) {
          if (script[i] === "(" && script[i + 1] === "(") {
            depth++;
            i += 2;
            continue;
          }
          if (script[i] === ")" && script[i + 1] === ")") {
            depth--;
            i += 2;
            continue;
          }
          i++;
        }
        commandPos = false;
        return true;
      }
      i++;
      commandPos = true;
      return true;
    }
    if (c === ")") {
      const frame = cases[cases.length - 1];
      if (frame && frame.phase === "pattern") {
        frame.phase = "body";
        i++;
        commandPos = true;
        return true;
      }
      i++;
      commandPos = false;
      return true;
    }
    if (c === "<" || c === ">") {
      i++;
      if (script[i] === c || script[i] === "&") i++;
      skipSpace();
      const quote = script[i];
      if (quote === "'" || quote === '"') skipQuoted(quote);
      else readWord();
      return true;
    }
    if (c === "'" || c === '"') {
      if (!skipQuoted(c)) return false;
      commandPos = false;
      return true;
    }
    if (c === "$" && script[i + 1] === "(") {
      i += 2;
      return scanUntilClose();
    }
    if (c === "`") {
      i++;
      return true;
    }

    const frame = cases[cases.length - 1];
    if (frame?.phase === "pattern") {
      const word = readWord();
      if (word === "esac") {
        cases.pop();
        commandPos = true;
      }
      return true;
    }

    const word = readWord();
    if (word.length === 0) {
      i++;
      return true;
    }

    if (pendingFunc) {
      functions.add(word);
      pendingFunc = false;
      commandPos = false;
      return true;
    }
    if (pendingFor) {
      pendingFor = false;
      commandPos = false;
      return true;
    }

    if (frame?.phase === "word") {
      frame.phase = "in";
      return true;
    }
    if (frame?.phase === "in") {
      if (word !== "in") return false;
      frame.phase = "pattern";
      return true;
    }

    if (word === "[[") {
      inBracket = true;
      commandPos = false;
      return true;
    }
    if (word === "]]") {
      inBracket = false;
      commandPos = false;
      return true;
    }
    if (inBracket) return true;

    if (commandPos) {
      if (/^[A-Za-z_][A-Za-z0-9_]*\+?=/.test(word)) {
        if (script[i] === "(") {
          i++;
          let depth = 1;
          while (i < n && depth > 0) {
            if (script[i] === "(") depth++;
            else if (script[i] === ")") depth--;
            i++;
          }
        }
        commandPos = true;
        return true;
      }
      if (word === "function") {
        pendingFunc = true;
        commandPos = false;
        return true;
      }
      if (word === "for" || word === "select") {
        pendingFor = true;
        commandPos = false;
        return true;
      }
      if (word === "case") {
        cases.push({ phase: "word" });
        commandPos = false;
        return true;
      }
      if (word === "esac") {
        cases.pop();
        commandPos = true;
        return true;
      }
      if (!allowed(word)) return false;
      commandPos =
        word === "then" || word === "do" || word === "else" || word === "elif" || word === "if" ||
        word === "while" || word === "until" || word === "!" || word === "time" || word === "{" || word === "}";
      if (word === "in") commandPos = false;
      return true;
    }
    return true;
  }

  while (i < n) {
    if (!step()) return false;
  }
  return true;
}

function requireExpectation(value: unknown, ctx: string): JsonRecord {
  if (!isRecord(value)) throw new Error(`${ctx}: expectation is not an object`);
  if (typeof value.because !== "string" || value.because.trim() === "") {
    throw new Error(`${ctx}: expectation needs a because citation`);
  }
  return value;
}

function crossCheckOgFixtures(caseId: string, parsed: JsonRecord): void {
  const receiptByName = new Map(RECEIPT_VECTORS.map((v) => [v.name, v]));
  const manifestByName = new Map(MANIFEST_VECTORS.map((v) => [v.name, v]));
  if (Array.isArray(parsed.receipt_vectors)) {
    for (const entry of parsed.receipt_vectors) {
      if (!isRecord(entry)) throw new Error(`${caseId}: invalid receipt_vectors entry`);
      const name = expectString(entry, "name", caseId);
      const corpus = receiptByName.get(name);
      if (!corpus) throw new Error(`${caseId} ${name}: receipt vector is not in the identity corpus`);
      if (!isRecord(entry.expected)) throw new Error(`${caseId} ${name}: missing receipt expectation`);
      const receiptFields = new Set([
        "framing",
        "receipt_bytes_1",
        "artifact_bytes_1",
        "raw_sha256",
        "structural_validity",
        "reuse_eligible",
      ]);
      for (const key of Object.keys(entry.expected)) {
        if (!receiptFields.has(key)) throw new Error(`${caseId} ${name}: unexpected receipt field ${key}`);
      }
      if (entry.expected.framing !== undefined) {
        const framing = requireExpectation(entry.expected.framing, `${caseId} ${name} framing`);
        expect(framing.equals).toBe(corpus.framing);
        if (framing.failed_step !== undefined) expect(framing.failed_step).toBe(corpus.failed_step ?? null);
        if (framing.may_undecide !== undefined) expect(framing.may_undecide).toBe(corpus.may_undecide === true);
      }
      if (entry.expected.receipt_bytes_1 !== undefined) {
        const digest = requireExpectation(entry.expected.receipt_bytes_1, `${caseId} ${name} receipt_bytes_1`);
        expect(digest.equals).toBe(corpus.receipt_bytes_1);
        if (digest.differs_from !== undefined) {
          const otherName = corpus.differs_from?.[0];
          const other = otherName === undefined ? undefined : receiptByName.get(otherName);
          if (typeof digest.differs_from !== "string" || other === undefined || other.receipt_bytes_1 === null) {
            throw new Error(`${caseId} ${name}: receipt differs_from does not name a corpus digest`);
          }
          expect(digest.differs_from).toBe(other.receipt_bytes_1);
        }
      }
      if (entry.expected.artifact_bytes_1 !== undefined) {
        const digest = requireExpectation(entry.expected.artifact_bytes_1, `${caseId} ${name} artifact_bytes_1`);
        expect(digest.equals).toBe(corpus.artifact_bytes_1);
      }
      if (entry.expected.raw_sha256 !== undefined) {
        const digest = requireExpectation(entry.expected.raw_sha256, `${caseId} ${name} raw_sha256`);
        expect(digest.equals).toBe(corpus.raw_sha256);
      }
      if (entry.expected.structural_validity !== undefined) {
        const validity = requireExpectation(entry.expected.structural_validity, `${caseId} ${name} structural_validity`);
        expect(validity.equals).toBe(corpus.structural_validity);
        if (validity.with_catalog_9_9_9 !== undefined) {
          const catalogValidity = corpus.m2_catalogs?.catalog_with_9_9_9.structural_validity;
          if (catalogValidity === undefined) throw new Error(`${caseId} ${name}: missing catalog 9.9.9 validity`);
          expect(validity.with_catalog_9_9_9).toBe(catalogValidity);
        }
      }
      if (entry.expected.reuse_eligible !== undefined) {
        const reuse = requireExpectation(entry.expected.reuse_eligible, `${caseId} ${name} reuse_eligible`);
        expect(reuse.equals).toBe(corpus.reuse_eligible);
        if (reuse.with_catalog_9_9_9 !== undefined) {
          const catalogReuse = corpus.m2_catalogs?.catalog_with_9_9_9.reuse_eligible;
          if (catalogReuse === undefined) throw new Error(`${caseId} ${name}: missing catalog 9.9.9 reuse`);
          expect(reuse.with_catalog_9_9_9).toBe(catalogReuse);
        }
      }
    }
  }
  if (Array.isArray(parsed.manifest_vectors)) {
    for (const entry of parsed.manifest_vectors) {
      if (!isRecord(entry)) throw new Error(`${caseId}: invalid manifest_vectors entry`);
      const name = expectString(entry, "name", caseId);
      const corpus = manifestByName.get(name);
      if (!corpus) throw new Error(`${caseId} ${name}: manifest vector is not in the identity corpus`);
      if (!isRecord(entry.expected)) throw new Error(`${caseId} ${name}: missing manifest expectation`);
      const manifestFields = new Set(["built", "evidence_set_1_hex", "receipt_bytes_1"]);
      for (const key of Object.keys(entry.expected)) {
        if (!manifestFields.has(key)) throw new Error(`${caseId} ${name}: unexpected manifest field ${key}`);
      }
      if (entry.expected.built !== undefined) {
        const built = requireExpectation(entry.expected.built, `${caseId} ${name} built`);
        expect(built.equals).toBe(corpus.expected.built);
        if (built.reason !== undefined) expect(built.reason).toBe(corpus.expected.reason ?? null);
      }
      if (entry.expected.evidence_set_1_hex !== undefined) {
        const digest = requireExpectation(entry.expected.evidence_set_1_hex, `${caseId} ${name} evidence_set_1_hex`);
        expect(digest.equals).toBe(corpus.expected.evidence_set_1_hex ?? null);
        if (digest.differs_from !== undefined) {
          const otherName = corpus.expected.differs_from?.[0];
          const other = otherName === undefined ? undefined : manifestByName.get(otherName);
          const otherDigest = other?.expected.evidence_set_1_hex;
          if (typeof digest.differs_from !== "string" || otherDigest === undefined) {
            throw new Error(`${caseId} ${name}: manifest differs_from does not name a corpus digest`);
          }
          expect(digest.differs_from).toBe(otherDigest);
        }
      }
      if (entry.expected.receipt_bytes_1 !== undefined) {
        const digest = requireExpectation(entry.expected.receipt_bytes_1, `${caseId} ${name} receipt_bytes_1`);
        expect(digest.equals).toBe(corpus.expected.receipt_identity?.hex ?? null);
      }
    }
  }
}

test("the bash oracle command guard rejects an external command outside the blacklist", () => {
  // Oracle: flyingrobots/parley-vous#561 and PR 657 thread 10: the guard is a permitted-command check, not a blacklist.
  expect(bashScriptUsesOnlyPermittedCommands("date\n")).toBe(false);
  expect(bashScriptUsesOnlyPermittedCommands(readFileSync(BASH_ORACLE, "utf8"))).toBe(true);
});

test("the bash oracle runs receipts and manifests under Bash 3.2", () => {
  // Oracle: conformance/identity/README.md, Bash 3.2+ and only printf, shasum, and Bash builtins.
  // Ubuntu CI /bin/bash is newer than 3.2. The macOS job sets PARLEY_VOUS_REQUIRE_BASH32=1 so that host proves 3.2.
  const version = runCommand(["/bin/bash", "--version"]);
  expect(version.exitCode).toBe(0);
  if (process.env.PARLEY_VOUS_REQUIRE_BASH32 === "1") {
    expect(version.stdout.startsWith("GNU bash, version 3.2")).toBe(true);
  }
  const receipts = runCommand(["/bin/bash", BASH_ORACLE, "receipts"]);
  expect(receipts.exitCode).toBe(0);
  expect(parseOracleReceipts(receipts.stdout, "bash32:receipts").length).toBe(RECEIPT_VECTORS.length);
  const manifests = runCommand(["/bin/bash", BASH_ORACLE, "manifests"]);
  expect(manifests.exitCode).toBe(0);
  expect(parseOracleManifests(manifests.stdout, "bash32:manifests").length).toBe(MANIFEST_VECTORS.length);
}, 30_000);

test("OG fixtures refuse a missing expectation and compare nested outcomes", () => {
  // Oracle: conformance/og/OG-{14,24,25,45}/vectors.json and PR 657 thread 24.
  const og14 = JSON.parse(readFileSync(join(OG_DIR, "OG-14", "vectors.json"), "utf8")) as unknown;
  expect(isRecord(og14)).toBe(true);
  if (!isRecord(og14)) return;

  const missing = structuredClone(og14);
  const missingRows = missing.receipt_vectors;
  expect(Array.isArray(missingRows)).toBe(true);
  if (!Array.isArray(missingRows) || !isRecord(missingRows[0])) throw new Error("OG-14 receipt row missing");
  delete missingRows[0].expected;
  expect(() => crossCheckOgFixtures("OG-14", missing)).toThrow();

  const wrongDiff = structuredClone(og14);
  const diffRows = wrongDiff.receipt_vectors;
  if (!Array.isArray(diffRows) || !isRecord(diffRows[0]) || !isRecord(diffRows[0].expected)) {
    throw new Error("OG-14 receipt expectation missing");
  }
  const receiptBytes = diffRows[0].expected.receipt_bytes_1;
  if (!isRecord(receiptBytes)) throw new Error("OG-14 receipt_bytes_1 expectation missing");
  receiptBytes.differs_from = "0".repeat(64);
  expect(() => crossCheckOgFixtures("OG-14", wrongDiff)).toThrow();

  const og45 = JSON.parse(readFileSync(join(OG_DIR, "OG-45", "vectors.json"), "utf8")) as unknown;
  expect(isRecord(og45)).toBe(true);
  if (!isRecord(og45)) return;
  const wrongCatalog = structuredClone(og45);
  const catalogRows = wrongCatalog.receipt_vectors;
  if (!Array.isArray(catalogRows)) throw new Error("OG-45 receipt rows missing");
  const m2 = catalogRows.find((row) => isRecord(row) && row.name === "og45-unknown-version-m2");
  if (!isRecord(m2) || !isRecord(m2.expected) || !isRecord(m2.expected.structural_validity)) {
    throw new Error("OG-45 M2 expectation missing");
  }
  m2.expected.structural_validity.with_catalog_9_9_9 = "invalid";
  expect(() => crossCheckOgFixtures("OG-45", wrongCatalog)).toThrow();
});

test("OG-14 manifest defect follows the sidecar assessment, including a matching-sidecar control", () => {
  // Oracle: spec §2.5, contracts Table 3 sidecar rows, and PR 657 thread 25.
  const receiptPath = join(IDENTITY_DIR, "files", "sidecar-required-tampered.jsonl");
  const invocations: [string, string[]][] = [
    ["bash", [BASH_ORACLE, "assess-file", receiptPath]],
    ["typescript", ["bun", "run", TS_ORACLE, "assess-file", receiptPath]],
    ["python", ["python3", PY_ORACLE, "assess-file", receiptPath]],
  ];
  for (const [label, cmd] of invocations) {
    const assessed = runCommand(cmd);
    expect([label, assessed.exitCode]).toEqual([label, 0]);
    const row = parseOracleReceipts(assessed.stdout, `${label}:og14-tampered`)[0];
    expect([label, row?.reuse_eligible]).toEqual([label, false]);
  }

  const manifestInvocations: [string, string[]][] = [
    ["bash", [BASH_ORACLE, "manifests"]],
    ["typescript", ["bun", "run", TS_ORACLE, "manifests"]],
    ["python", ["python3", PY_ORACLE, "manifests"]],
  ];
  for (const [label, cmd] of manifestInvocations) {
    const res = runCommand(cmd);
    expect([label, res.exitCode]).toEqual([label, 0]);
    const row = parseOracleManifests(res.stdout, `${label}:og14-manifest`).find((item) => item.name === "og14-required-sidecar-tampered");
    expect(row?.manifest_bytes?.includes('"code":"invalid"')).toBe(true);
  }

  const tmpDir = mkdtempSync(join(tmpdir(), "parley-og14-sidecar-control-"));
  try {
    const corpus = join(tmpDir, "corpus");
    cpSync(IDENTITY_DIR, corpus, { recursive: true });
    const payload = Buffer.from(
      '{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"ok","because":"valid restored step","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n',
      "utf8",
    );
    writeFileSync(join(corpus, "files", "01M81NYC9E28S33150VJB8ZP7E", "2.json"), payload);
    const digest = createHash("sha256").update(payload).digest("hex");
    const copiedReceipt = join(corpus, "files", "sidecar-required-tampered.jsonl");
    const rewritten = readFileSync(copiedReceipt, "utf8")
      .replace('"bytes":16', `"bytes":${payload.length}`)
      .replace("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", digest);
    writeFileSync(copiedReceipt, rewritten);

    for (const [label, cmd] of [
      ["bash", [BASH_ORACLE, "assess-file", copiedReceipt]],
      ["typescript", ["bun", "run", TS_ORACLE, "assess-file", copiedReceipt]],
      ["python", ["python3", PY_ORACLE, "assess-file", copiedReceipt]],
    ] as const) {
      const assessed = runCommand([...cmd]);
      expect([label, assessed.exitCode]).toEqual([label, 0]);
      const row = parseOracleReceipts(assessed.stdout, `${label}:og14-control`)[0];
      expect([label, row?.reuse_eligible, row?.structural_validity]).toEqual([label, true, "valid"]);
    }

    for (const [label, cmd] of [
      ["bash", [BASH_ORACLE, "manifests", "--corpus", corpus]],
      ["typescript", ["bun", "run", TS_ORACLE, "manifests", "--corpus", corpus]],
      ["python", ["python3", PY_ORACLE, "manifests", "--corpus", corpus]],
    ] as const) {
      const res = runCommand([...cmd]);
      expect([label, res.exitCode]).toEqual([label, 0]);
      const row = parseOracleManifests(res.stdout, `${label}:og14-control-manifest`).find(
        (item) => item.name === "og14-required-sidecar-tampered",
      );
      expect([label, row?.built]).toEqual([label, true]);
      expect(row?.manifest_bytes?.includes('"code":"invalid"')).toBe(false);
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

const ORACLE_RUNS: [string, (args: string[]) => string[]][] = [
  ["bash", (args) => [BASH_ORACLE, ...args]],
  ["typescript", (args) => ["bun", "run", TS_ORACLE, ...args]],
  ["python", (args) => ["python3", PY_ORACLE, ...args]],
];

function assessArgs(label: string, file: string): string[] {
  return label === "bash" ? ["assess-file", file] : ["assess-file", file, "--max-depth", "127"];
}

test("an undecided interior line is reported undecided even when a later framing step fails", () => {
  // Oracle: spec §2.4 and PR 657 review: a reader that cannot decide a line never reports not framed.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-undecided-framing-"));
  try {
    let nest = "0";
    for (let i = 0; i < 200; i++) nest = `{"a":${nest}}`;
    const run = "01M81NYC9E28S33150VJB8ZP7E";
    const file = join(tmpDir, "undecided.jsonl");
    writeFileSync(
      file,
      [
        `{"event":"receipt.head","t":1,"seq":1,"run":"${run}","tool":"t","v":"0.0.1","argv":["t"],"resolved":{"command":"count"},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}`,
        `{"event":"receipt.step","t":1,"seq":2,"run":"${run}","deep":${nest},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}`,
        `{"event":"receipt.step","t":1,"seq":3,"run":"${run}","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}`,
        "",
      ].join("\n"),
    );
    for (const [label, cmd] of ORACLE_RUNS) {
      const assessed = runCommand(cmd(assessArgs(label, file)));
      expect([label, assessed.exitCode]).toEqual([label, 0]);
      const row = parseOracleReceipts(assessed.stdout, `${label}:undecided-framing`)[0];
      expect([label, row?.framing, row?.receipt_bytes_1]).toEqual([label, "undecided", null]);
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("a line that omits event is invalid even when its schema pair is unknown", () => {
  // Oracle: spec §1.3 and PR 657 review: event is required independently of the schema catalog.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-missing-event-"));
  try {
    const lines = readFileSync(join(IDENTITY_DIR, "files", "r1.jsonl"), "utf8").trimEnd().split("\n");
    const interior = JSON.parse(lines[1] ?? "") as unknown;
    if (!isRecord(interior)) throw new Error("r1 interior line missing");
    delete interior.event;
    interior._schema = { id: "example.unknown", version: "1.0.0" };
    lines[1] = JSON.stringify(interior);
    const file = join(tmpDir, "missing-event.jsonl");
    writeFileSync(file, `${lines.join("\n")}\n`);
    for (const [label, cmd] of ORACLE_RUNS) {
      const assessed = runCommand(cmd(["assess-file", file]));
      expect([label, assessed.exitCode]).toEqual([label, 0]);
      const row = parseOracleReceipts(assessed.stdout, `${label}:missing-event`)[0];
      expect([label, row?.framing, row?.structural_validity]).toEqual([label, "framed", "invalid"]);
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("an unknown sidecar version stays partial when its source was not validated", () => {
  // Oracle: spec §4.5 and PR 657 review: partial is not overridden by a coverage gap the reader did not check.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-partial-cover-"));
  try {
    const run = "01TESTPARTIALCOVER00000001";
    const file = join(tmpDir, "partial-cover.jsonl");
    writeFileSync(
      file,
      [
        `{"event":"receipt.head","t":1,"seq":1,"run":"${run}","tool":"t","v":"0.0.1","argv":["t"],"resolved":{"command":"count"},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}`,
        `{"event":"sidecar","t":1,"seq":3,"run":"${run}","source":2,"path":"x.json","bytes":1,"sha256":"${"0".repeat(64)}","_schema":{"id":"parley-vous.sidecar","version":"9.9.9"}}`,
        `{"event":"end","t":1,"seq":4,"run":"${run}","status":0,"receipt":"/work/r.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}`,
        "",
      ].join("\n"),
    );
    for (const [label, cmd] of ORACLE_RUNS) {
      const assessed = runCommand(cmd(["assess-file", file]));
      expect([label, assessed.exitCode]).toEqual([label, 0]);
      const row = parseOracleReceipts(assessed.stdout, `${label}:partial-cover`)[0];
      expect([label, row?.structural_validity]).toEqual([label, "partial"]);
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("the TypeScript oracle rejects malformed unit hex and code units", () => {
  // Oracle: PR 657 review: odd hex, a non-hex pair, and a code unit outside 0..65535 are not unit names.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-unit-encoding-"));
  try {
    const corpus = join(tmpDir, "corpus");
    mkdirSync(corpus);
    writeFileSync(join(corpus, "receipt-vectors.jsonl"), "");
    const cases: [string, Record<string, unknown>][] = [
      ["hex-odd", { unit_hex: "610" }],
      ["hex-partial", { unit_hex: "6g" }],
      ["cu-overflow", { unit_code_units: [65633] }],
      ["cu-fraction", { unit_code_units: [97.5] }],
    ];
    for (const [name, unit] of cases) {
      writeFileSync(
        join(corpus, "manifest-vectors.jsonl"),
        `${JSON.stringify({
          name,
          input: {
            sources: [{ key: "repository", kind: "receipts", location: "repository" }],
            inventory: "established",
            stable: "unknown",
            inventory_units: [{ source: "repository", ...unit }],
            entries: [
              {
                kind: "receipt",
                origin: "inventory",
                source: "repository",
                ...unit,
                id: {
                  over: "receipt-bytes/1",
                  alg: "sha256",
                  hex: "b982267c00ab606bb6f7aecf37a068351d2ae7ce2f0699f0fe1f669e8cc465c6",
                },
              },
            ],
          },
        })}\n`,
      );
      const res = runCommand(["bun", "run", TS_ORACLE, "manifests", "--corpus", corpus]);
      expect([name, res.exitCode]).toEqual([name, 0]);
      const row = parseOracleManifests(res.stdout, `typescript:${name}`)[0];
      expect([name, row?.built]).toEqual([name, false]);
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
});

test("the bash oracle reads receipt cases from the selected corpus", () => {
  // Oracle: PR 657 review: receipts mode follows receipt-vectors.jsonl rather than a hard-coded file list.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-bash-corpus-"));
  try {
    const corpus = join(tmpDir, "corpus");
    cpSync(IDENTITY_DIR, corpus, { recursive: true });
    const row = readFileSync(join(IDENTITY_DIR, "receipt-vectors.jsonl"), "utf8")
      .split("\n")
      .find((line) => line.includes('"name":"r2-valid"'));
    if (row === undefined) throw new Error("r2-valid vector missing");
    writeFileSync(join(corpus, "receipt-vectors.jsonl"), `${row}\n`);
    const res = runCommand([BASH_ORACLE, "receipts", "--corpus", corpus]);
    expect(res.exitCode).toBe(0);
    const rows = parseOracleReceipts(res.stdout, "bash:one-row");
    expect(rows.map((item) => item.name)).toEqual(["r2-valid"]);
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("a missing sidecar is unavailable and a file that does not frame is not given the stored commitment", () => {
  // Oracle: contracts Table 3 and PR 657 review.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-sidecar-missing-"));
  try {
    const corpus = join(tmpDir, "corpus");
    cpSync(IDENTITY_DIR, corpus, { recursive: true });
    rmSync(join(corpus, "files", "01M81NYC9E28S33150VJB8ZP7E", "2.json"));
    for (const [label, cmd] of ORACLE_RUNS) {
      const res = runCommand(cmd(["manifests", "--corpus", corpus]));
      expect([label, res.exitCode]).toEqual([label, 0]);
      const row = parseOracleManifests(res.stdout, `${label}:missing-sidecar`).find(
        (item) => item.name === "og14-required-sidecar-tampered",
      );
      expect([label, row?.manifest_bytes?.includes('"code":"unavailable"')]).toEqual([label, true]);
      expect(row?.manifest_bytes?.includes('"code":"invalid"')).toBe(false);
    }

    const receipt = join(corpus, "files", "sidecar-required-tampered.jsonl");
    const bytes = readFileSync(receipt);
    writeFileSync(receipt, bytes.subarray(0, bytes.length - 1));
    for (const [label, cmd] of ORACLE_RUNS) {
      const res = runCommand(cmd(["manifests", "--corpus", corpus]));
      expect([label, res.exitCode]).toEqual([label, 0]);
      const row = parseOracleManifests(res.stdout, `${label}:unframed-file`).find(
        (item) => item.name === "og14-required-sidecar-tampered",
      );
      expect([label, row?.built, row?.receipt_bytes_1 ?? null]).toEqual([label, false, null]);
      expect(row?.manifest_bytes?.includes("b982267c00ab606bb6f7aecf37a068351d2ae7ce2f0699f0fe1f669e8cc465c6") ?? false).toBe(
        false,
      );
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("each file-backed receipt entry keeps the digest of the file it names", () => {
  // Oracle: PR 657 review: one entry's live digest must not replace another entry's digest.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-two-receipts-"));
  try {
    const corpus = join(tmpDir, "corpus");
    cpSync(IDENTITY_DIR, corpus, { recursive: true });
    writeFileSync(
      join(corpus, "manifest-vectors.jsonl"),
      `${JSON.stringify({
        name: "two-file-receipts",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          stable: "unknown",
          inventory_units: [
            { source: "repository", unit: "r1.jsonl" },
            { source: "repository", unit: "r2.jsonl" },
          ],
          entries: [
            {
              kind: "receipt",
              origin: "inventory",
              source: "repository",
              unit: "r1.jsonl",
              file: "files/r1.jsonl",
              id: {
                over: "receipt-bytes/1",
                alg: "sha256",
                hex: "c013d5660c9b7a750a9bf2555cddc8f859add026cc51cedbada0bbc8b4362bfb",
              },
            },
            {
              kind: "receipt",
              origin: "inventory",
              source: "repository",
              unit: "r2.jsonl",
              file: "files/r2.jsonl",
              id: {
                over: "receipt-bytes/1",
                alg: "sha256",
                hex: "ca39edec3cfb205864b4904ae8999d1fb1e31f67d27ef815e13d18c2e7bb3ded",
              },
            },
          ],
        },
      })}\n`,
    );
    for (const [label, cmd] of ORACLE_RUNS) {
      const res = runCommand(cmd(["manifests", "--corpus", corpus]));
      expect([label, res.exitCode]).toEqual([label, 0]);
      const row = parseOracleManifests(res.stdout, `${label}:two-files`)[0];
      expect([label, row?.built]).toEqual([label, true]);
      expect(row?.manifest_bytes?.includes("c013d5660c9b7a750a9bf2555cddc8f859add026cc51cedbada0bbc8b4362bfb")).toBe(true);
      expect(row?.manifest_bytes?.includes("ca39edec3cfb205864b4904ae8999d1fb1e31f67d27ef815e13d18c2e7bb3ded")).toBe(true);
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("an intact sidecar stays out of the manifest when reuse is refused, and a missing path refuses the manifest", () => {
  // Oracle: spec §2.5 and PR 657 review: sidecar resolution is independent of reuse, and the named receipt's path governs.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-sidecar-scope-"));
  try {
    const corpus = join(tmpDir, "corpus");
    cpSync(IDENTITY_DIR, corpus, { recursive: true });
    const payload = Buffer.from(
      '{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"ok","because":"valid restored step","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n',
      "utf8",
    );
    writeFileSync(join(corpus, "files", "01M81NYC9E28S33150VJB8ZP7E", "2.json"), payload);
    const digest = createHash("sha256").update(payload).digest("hex");
    const receipt = join(corpus, "files", "sidecar-required-tampered.jsonl");
    const rewritten = readFileSync(receipt, "utf8")
      .replace('"bytes":16', `"bytes":${payload.length}`)
      .replace("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", digest)
      .replace('"status":0', '"status":1');
    writeFileSync(receipt, rewritten);
    for (const [label, cmd] of ORACLE_RUNS) {
      const res = runCommand(cmd(["manifests", "--corpus", corpus]));
      expect([label, res.exitCode]).toEqual([label, 0]);
      const row = parseOracleManifests(res.stdout, `${label}:intact-status-1`).find(
        (item) => item.name === "og14-required-sidecar-tampered",
      );
      expect([label, row?.built]).toEqual([label, true]);
      expect(row?.manifest_bytes?.includes('"receipt_unit"')).toBe(false);
    }

    const missingPath = readFileSync(receipt, "utf8").replace('"path":"01M81NYC9E28S33150VJB8ZP7E/2.json",', "");
    writeFileSync(receipt, missingPath);
    for (const [label, cmd] of ORACLE_RUNS) {
      const res = runCommand(cmd(["manifests", "--corpus", corpus]));
      expect([label, res.exitCode]).toEqual([label, 0]);
      const row = parseOracleManifests(res.stdout, `${label}:missing-path`).find(
        (item) => item.name === "og14-required-sidecar-tampered",
      );
      expect([label, row?.built]).toEqual([label, false]);
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("an unobserved sidecar defect stays when another receipt's sidecar resolved", () => {
  // Oracle: contracts Table 3 and PR 657 F-10: omit a sidecar defect only when that receipt's sidecar resolved.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-unobserved-sidecar-"));
  try {
    const corpus = join(tmpDir, "corpus");
    cpSync(IDENTITY_DIR, corpus, { recursive: true });
    const payload = Buffer.from(
      '{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"ok","because":"valid restored step","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n',
      "utf8",
    );
    writeFileSync(join(corpus, "files", "01M81NYC9E28S33150VJB8ZP7E", "2.json"), payload);
    const digest = createHash("sha256").update(payload).digest("hex");
    const receipt = join(corpus, "files", "sidecar-required-tampered.jsonl");
    const rewritten = readFileSync(receipt, "utf8")
      .replace('"bytes":16', `"bytes":${payload.length}`)
      .replace("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", digest);
    writeFileSync(receipt, rewritten);
    writeFileSync(
      join(corpus, "manifest-vectors.jsonl"),
      `${JSON.stringify({
        name: "unobserved-sidecar-coordinate",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          stable: "unknown",
          inventory_units: [
            { source: "repository", unit: "sidecar-required-tampered.jsonl" },
            { source: "repository", unit: "other-receipt.jsonl" },
          ],
          entries: [
            {
              kind: "receipt",
              origin: "inventory",
              source: "repository",
              unit: "sidecar-required-tampered.jsonl",
              file: "files/sidecar-required-tampered.jsonl",
              id: {
                over: "receipt-bytes/1",
                alg: "sha256",
                hex: "0".repeat(64),
              },
            },
            {
              kind: "receipt",
              origin: "inventory",
              source: "repository",
              unit: "other-receipt.jsonl",
              id: {
                over: "receipt-bytes/1",
                alg: "sha256",
                hex: "1".repeat(64),
              },
            },
            {
              kind: "defect",
              origin: "sidecar",
              source: "repository",
              receipt_unit: "other-receipt.jsonl",
              unit: "missing.json",
              code: "unavailable",
            },
          ],
        },
      })}\n`,
    );
    for (const [label, cmd] of ORACLE_RUNS) {
      const res = runCommand(cmd(["manifests", "--corpus", corpus]));
      expect([label, res.exitCode]).toEqual([label, 0]);
      const row = parseOracleManifests(res.stdout, `${label}:unobserved-sidecar`)[0];
      expect([label, row?.built]).toEqual([label, true]);
      expect([
        label,
        row?.manifest_bytes?.includes('"receipt_unit":"other-receipt.jsonl"') ?? false,
        row?.manifest_bytes?.includes('"code":"unavailable"') ?? false,
      ]).toEqual([label, true, true]);
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("an unobserved missing sidecar path refuses the manifest when another receipt's sidecar resolved", () => {
  // Oracle: spec §2.5 and PR 657 F-10: an unusable path on an unobserved receipt still refuses the manifest.
  const tmpDir = mkdtempSync(join(tmpdir(), "parley-unobserved-path-"));
  try {
    const corpus = join(tmpDir, "corpus");
    cpSync(IDENTITY_DIR, corpus, { recursive: true });
    const payload = Buffer.from(
      '{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"ok","because":"valid restored step","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}\n',
      "utf8",
    );
    writeFileSync(join(corpus, "files", "01M81NYC9E28S33150VJB8ZP7E", "2.json"), payload);
    const digest = createHash("sha256").update(payload).digest("hex");
    const receipt = join(corpus, "files", "sidecar-required-tampered.jsonl");
    const rewritten = readFileSync(receipt, "utf8")
      .replace('"bytes":16', `"bytes":${payload.length}`)
      .replace("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", digest);
    writeFileSync(receipt, rewritten);
    writeFileSync(
      join(corpus, "manifest-vectors.jsonl"),
      `${JSON.stringify({
        name: "unobserved-missing-path",
        input: {
          sources: [{ key: "repository", kind: "receipts", location: "repository" }],
          inventory: "established",
          stable: "unknown",
          inventory_units: [
            { source: "repository", unit: "r1.jsonl" },
            { source: "repository", unit: "sidecar-required-tampered.jsonl" },
          ],
          entries: [
            {
              kind: "receipt",
              origin: "inventory",
              source: "repository",
              unit: "r1.jsonl",
              id: {
                over: "receipt-bytes/1",
                alg: "sha256",
                hex: "c013d5660c9b7a750a9bf2555cddc8f859add026cc51cedbada0bbc8b4362bfb",
              },
            },
            {
              kind: "receipt",
              origin: "inventory",
              source: "repository",
              unit: "sidecar-required-tampered.jsonl",
              file: "files/sidecar-required-tampered.jsonl",
              id: {
                over: "receipt-bytes/1",
                alg: "sha256",
                hex: "0".repeat(64),
              },
            },
            {
              kind: "defect",
              origin: "sidecar",
              source: "repository",
              receipt_unit: "r1.jsonl",
              code: "invalid",
              unit_state: "missing",
            },
          ],
        },
      })}\n`,
    );
    for (const [label, cmd] of ORACLE_RUNS) {
      const res = runCommand(cmd(["manifests", "--corpus", corpus]));
      expect([label, res.exitCode]).toEqual([label, 0]);
      const row = parseOracleManifests(res.stdout, `${label}:unobserved-missing-path`)[0];
      expect([label, row?.built, row?.reason]).toEqual([label, false, "sidecar_path_missing"]);
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}, 30_000);

test("the identity README states restored-record checks for reuse", () => {
  // Oracle: PR 657 review: matching sidecar bytes are not the whole reuse condition.
  const readme = readFileSync(join(IDENTITY_DIR, "README.md"), "utf8");
  expect(readme.includes("restored record")).toBe(true);
  expect(readme.includes("source sequence")).toBe(true);
});

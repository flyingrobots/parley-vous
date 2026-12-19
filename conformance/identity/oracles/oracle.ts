#!/usr/bin/env bun
// Independent TypeScript test oracle for spec/parley-vous-v0.3.md §2.4 and §2.5.
// Test construction only (RFC 0001 task T15a, flyingrobots/parley-vous#561); not production code.
// Implements an iterative byte-level RFC 8259 JSON scanner, strict RFC 3629 UTF-8 validation,
// the five-step receipt-bytes/1 framing grammar, schema-catalog assessment, and the closed
// evidence-set/1 canonical manifest encoder.
import { createHash } from "node:crypto";
import { existsSync, readFileSync, realpathSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";

type FramingState = "framed" | "not_framed" | "undecided";
type StructuralValidity = "valid" | "invalid" | "partial" | "undecided";
type CatalogName = "default" | "with-9.9.9";

interface OracleOptions {
  mode: "receipts" | "manifests" | "all" | "assess-file";
  targetFile: string | null;
  corpusDir: string;
  catalog: CatalogName;
  maxDepth: number | null;
  allowUnboundedNumbers: boolean;
  allowLoneSurrogates: boolean;
}

interface ScannedLine {
  status: "ok" | "invalid_json" | "undecided";
  repeatedGrammarKey: boolean;
  anyRepeatedKey: boolean;
  maxDepth: number;
  hasUnrepresentableNumber: boolean;
  hasLoneSurrogate: boolean;
  runCodePoints: number[] | null;
  runIsString: boolean;
  schemaIsObject: boolean;
  schemaIdCodePoints: number[] | null;
  schemaIdIsString: boolean;
  schemaVersionIsString: boolean;
  schemaVersionCodePoints: number[] | null;
  topFields: Map<string, ParsedValue>;
}

type ParsedValue =
  | { kind: "string"; value: string; codePoints: number[] }
  | { kind: "number"; raw: string }
  | { kind: "boolean"; value: boolean }
  | { kind: "null" }
  | { kind: "object"; entries: Map<string, ParsedValue> }
  | { kind: "array"; items: ParsedValue[] };

function sha256Hex(chunks: Uint8Array[]): string {
  const hash = createHash("sha256");
  for (const chunk of chunks) hash.update(chunk);
  return hash.digest("hex");
}

function domainHashHex(over: string, bytes: Uint8Array): string {
  const prefix = Buffer.from(`parley-vous:${over}\0`, "ascii");
  return sha256Hex([prefix, bytes]);
}

function compareUnsignedBytes(a: Uint8Array, b: Uint8Array): number {
  const len = Math.min(a.length, b.length);
  for (let i = 0; i < len; i++) {
    const diff = (a[i] ?? 0) - (b[i] ?? 0);
    if (diff !== 0) return diff;
  }
  return a.length - b.length;
}

function equalCodePoints(a: number[] | null, b: number[] | null): boolean {
  if (a === null || b === null || a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

function asciiToCodePoints(text: string): number[] {
  const out: number[] = [];
  for (let i = 0; i < text.length; i++) out.push(text.charCodeAt(i));
  return out;
}

const CP_RUN = asciiToCodePoints("run");
const CP_SCHEMA = asciiToCodePoints("_schema");
const CP_ID = asciiToCodePoints("id");
const CP_VERSION = asciiToCodePoints("version");
const CP_HEAD_ID = asciiToCodePoints("parley-vous.receipt.head");
const CP_END_ID = asciiToCodePoints("parley-vous.end");

function codePointsKey(cps: number[]): string {
  return cps.join(",");
}

function codePointsToAsciiOrString(cps: number[]): string {
  let out = "";
  for (const cp of cps) {
    if (cp >= 0xd800 && cp <= 0xdfff) {
      out += String.fromCharCode(cp);
    } else {
      out += String.fromCodePoint(cp);
    }
  }
  return out;
}

/** Strict RFC 3629 UTF-8 byte validator (rejects overlongs, surrogates, > U+10FFFF, truncated sequences). */
function isValidUtf8(bytes: Uint8Array): boolean {
  let i = 0;
  const n = bytes.length;
  while (i < n) {
    const b0 = bytes[i] ?? 0;
    if (b0 <= 0x7f) {
      i += 1;
    } else if (b0 >= 0xc2 && b0 <= 0xdf) {
      if (i + 1 >= n) return false;
      const b1 = bytes[i + 1] ?? 0;
      if ((b1 & 0xc0) !== 0x80) return false;
      i += 2;
    } else if (b0 === 0xe0) {
      if (i + 2 >= n) return false;
      const b1 = bytes[i + 1] ?? 0;
      const b2 = bytes[i + 2] ?? 0;
      if (b1 < 0xa0 || b1 > 0xbf || (b2 & 0xc0) !== 0x80) return false;
      i += 3;
    } else if ((b0 >= 0xe1 && b0 <= 0xec) || (b0 >= 0xee && b0 <= 0xef)) {
      if (i + 2 >= n) return false;
      const b1 = bytes[i + 1] ?? 0;
      const b2 = bytes[i + 2] ?? 0;
      if ((b1 & 0xc0) !== 0x80 || (b2 & 0xc0) !== 0x80) return false;
      i += 3;
    } else if (b0 === 0xed) {
      if (i + 2 >= n) return false;
      const b1 = bytes[i + 1] ?? 0;
      const b2 = bytes[i + 2] ?? 0;
      if (b1 < 0x80 || b1 > 0x9f || (b2 & 0xc0) !== 0x80) return false;
      i += 3;
    } else if (b0 === 0xf0) {
      if (i + 3 >= n) return false;
      const b1 = bytes[i + 1] ?? 0;
      const b2 = bytes[i + 2] ?? 0;
      const b3 = bytes[i + 3] ?? 0;
      if (b1 < 0x90 || b1 > 0xbf || (b2 & 0xc0) !== 0x80 || (b3 & 0xc0) !== 0x80) return false;
      i += 4;
    } else if (b0 >= 0xf1 && b0 <= 0xf3) {
      if (i + 3 >= n) return false;
      const b1 = bytes[i + 1] ?? 0;
      const b2 = bytes[i + 2] ?? 0;
      const b3 = bytes[i + 3] ?? 0;
      if ((b1 & 0xc0) !== 0x80 || (b2 & 0xc0) !== 0x80 || (b3 & 0xc0) !== 0x80) return false;
      i += 4;
    } else if (b0 === 0xf4) {
      if (i + 3 >= n) return false;
      const b1 = bytes[i + 1] ?? 0;
      const b2 = bytes[i + 2] ?? 0;
      const b3 = bytes[i + 3] ?? 0;
      if (b1 < 0x80 || b1 > 0x8f || (b2 & 0xc0) !== 0x80 || (b3 & 0xc0) !== 0x80) return false;
      i += 4;
    } else {
      return false;
    }
  }
  return true;
}

function isWs(byte: number): boolean {
  return byte === 0x20 || byte === 0x09 || byte === 0x0a || byte === 0x0d;
}

function hexVal(byte: number): number {
  if (byte >= 0x30 && byte <= 0x39) return byte - 0x30;
  if (byte >= 0x41 && byte <= 0x46) return byte - 0x41 + 10;
  if (byte >= 0x61 && byte <= 0x66) return byte - 0x61 + 10;
  return -1;
}

interface StringScanResult {
  ok: boolean;
  undecided?: boolean;
  nextPos: number;
  codePoints: number[];
  hasLoneSurrogate: boolean;
}

function scanJsonString(bytes: Uint8Array, start: number, allowLoneSurrogates: boolean): StringScanResult {
  const n = bytes.length;
  if (start >= n || bytes[start] !== 0x22) {
    return { ok: false, nextPos: start, codePoints: [], hasLoneSurrogate: false };
  }
  let i = start + 1;
  const codePoints: number[] = [];
  let hasLoneSurrogate = false;

  const parseHex4 = (pos: number): number => {
    if (pos + 4 > n) return -1;
    const h0 = hexVal(bytes[pos] ?? -1);
    const h1 = hexVal(bytes[pos + 1] ?? -1);
    const h2 = hexVal(bytes[pos + 2] ?? -1);
    const h3 = hexVal(bytes[pos + 3] ?? -1);
    if (h0 < 0 || h1 < 0 || h2 < 0 || h3 < 0) return -1;
    return (h0 << 12) | (h1 << 8) | (h2 << 4) | h3;
  };

  while (i < n) {
    const b = bytes[i] ?? 0;
    if (b === 0x22) {
      return { ok: true, nextPos: i + 1, codePoints, hasLoneSurrogate };
    }
    if (b < 0x20) {
      return { ok: false, nextPos: i, codePoints: [], hasLoneSurrogate: false };
    }
    if (b === 0x5c) {
      i += 1;
      if (i >= n) return { ok: false, nextPos: i, codePoints: [], hasLoneSurrogate: false };
      const esc = bytes[i] ?? 0;
      if (esc === 0x22 || esc === 0x5c || esc === 0x2f) {
        codePoints.push(esc);
        i += 1;
      } else if (esc === 0x62) {
        codePoints.push(0x08);
        i += 1;
      } else if (esc === 0x66) {
        codePoints.push(0x0c);
        i += 1;
      } else if (esc === 0x6e) {
        codePoints.push(0x0a);
        i += 1;
      } else if (esc === 0x72) {
        codePoints.push(0x0d);
        i += 1;
      } else if (esc === 0x74) {
        codePoints.push(0x09);
        i += 1;
      } else if (esc === 0x75) {
        const u1 = parseHex4(i + 1);
        if (u1 < 0) return { ok: false, nextPos: i, codePoints: [], hasLoneSurrogate: false };
        i += 5;
        if (u1 >= 0xd800 && u1 <= 0xdbff) {
          if (i + 5 < n && bytes[i] === 0x5c && bytes[i + 1] === 0x75) {
            const u2 = parseHex4(i + 2);
            if (u2 >= 0xdc00 && u2 <= 0xdfff) {
              const scalar = 0x10000 + ((u1 - 0xd800) << 10) + (u2 - 0xdc00);
              codePoints.push(scalar);
              i += 6;
              continue;
            }
          }
          hasLoneSurrogate = true;
          if (!allowLoneSurrogates) {
            return { ok: false, undecided: true, nextPos: i, codePoints: [], hasLoneSurrogate: true };
          }
          codePoints.push(u1);
        } else if (u1 >= 0xdc00 && u1 <= 0xdfff) {
          hasLoneSurrogate = true;
          if (!allowLoneSurrogates) {
            return { ok: false, undecided: true, nextPos: i, codePoints: [], hasLoneSurrogate: true };
          }
          codePoints.push(u1);
        } else {
          codePoints.push(u1);
        }
      } else {
        return { ok: false, nextPos: i, codePoints: [], hasLoneSurrogate: false };
      }
      continue;
    }

    // Valid UTF-8 scalar value (input already verified strict UTF-8).
    if (b <= 0x7f) {
      codePoints.push(b);
      i += 1;
    } else if (b <= 0xdf) {
      const cp = ((b & 0x1f) << 6) | ((bytes[i + 1] ?? 0) & 0x3f);
      codePoints.push(cp);
      i += 2;
    } else if (b <= 0xef) {
      const cp = ((b & 0x0f) << 12) | (((bytes[i + 1] ?? 0) & 0x3f) << 6) | ((bytes[i + 2] ?? 0) & 0x3f);
      codePoints.push(cp);
      i += 3;
    } else {
      const cp =
        ((b & 0x07) << 18) |
        (((bytes[i + 1] ?? 0) & 0x3f) << 12) |
        (((bytes[i + 2] ?? 0) & 0x3f) << 6) |
        ((bytes[i + 3] ?? 0) & 0x3f);
      codePoints.push(cp);
      i += 4;
    }
  }
  return { ok: false, nextPos: i, codePoints: [], hasLoneSurrogate: false };
}

function scanJsonNumber(bytes: Uint8Array, start: number): { ok: boolean; nextPos: number; raw: string } {
  const n = bytes.length;
  let i = start;
  if (i < n && bytes[i] === 0x2d) i += 1;
  if (i >= n) return { ok: false, nextPos: start, raw: "" };
  const firstDigit = bytes[i] ?? 0;
  if (firstDigit === 0x30) {
    i += 1;
  } else if (firstDigit >= 0x31 && firstDigit <= 0x39) {
    i += 1;
    while (i < n && (bytes[i] ?? 0) >= 0x30 && (bytes[i] ?? 0) <= 0x39) i += 1;
  } else {
    return { ok: false, nextPos: start, raw: "" };
  }
  if (i < n && bytes[i] === 0x2e) {
    i += 1;
    const fracStart = i;
    while (i < n && (bytes[i] ?? 0) >= 0x30 && (bytes[i] ?? 0) <= 0x39) i += 1;
    if (i === fracStart) return { ok: false, nextPos: start, raw: "" };
  }
  if (i < n && (bytes[i] === 0x65 || bytes[i] === 0x45)) {
    i += 1;
    if (i < n && (bytes[i] === 0x2b || bytes[i] === 0x2d)) i += 1;
    const expStart = i;
    while (i < n && (bytes[i] ?? 0) >= 0x30 && (bytes[i] ?? 0) <= 0x39) i += 1;
    if (i === expStart) return { ok: false, nextPos: start, raw: "" };
  }
  const raw = Buffer.from(bytes.subarray(start, i)).toString("ascii");
  return { ok: true, nextPos: i, raw };
}

interface ContainerFrame {
  kind: "object" | "array";
  depth: number;
  expect: "key_or_end" | "key" | "colon" | "value" | "comma_or_end" | "value_or_end";
  isTopLevel: boolean;
  isTopSchema: boolean;
  seenKeys: Set<string>;
  currentKey: number[] | null;
  objValue: Map<string, ParsedValue> | null;
  arrValue: ParsedValue[] | null;
}

/** Iterative byte-level RFC 8259 JSON object scanner with exact grammar-read member tracking. */
function scanLine(bytes: Uint8Array, opts: OracleOptions): ScannedLine {
  const fail = (status: "invalid_json" | "undecided"): ScannedLine => ({
    status,
    repeatedGrammarKey: false,
    anyRepeatedKey: false,
    maxDepth: 0,
    hasUnrepresentableNumber: false,
    hasLoneSurrogate: false,
    runCodePoints: null,
    runIsString: false,
    schemaIsObject: false,
    schemaIdCodePoints: null,
    schemaIdIsString: false,
    schemaVersionIsString: false,
    schemaVersionCodePoints: null,
    topFields: new Map(),
  });

  if (!isValidUtf8(bytes)) return fail("invalid_json");

  const n = bytes.length;
  let pos = 0;
  const skipWs = (): void => {
    while (pos < n && isWs(bytes[pos] ?? 0)) pos += 1;
  };

  skipWs();
  if (pos >= n || bytes[pos] !== 0x7b) return fail("invalid_json");

  const stack: ContainerFrame[] = [];
  let maxDepth = 1;
  if (opts.maxDepth !== null && 1 > opts.maxDepth) return fail("undecided");

  let repeatedGrammarKey = false;
  let anyRepeatedKey = false;
  let hasUnrepresentableNumber = false;
  let hasLoneSurrogate = false;

  let runCount = 0;
  let runCodePoints: number[] | null = null;
  let runIsString = false;

  let schemaCount = 0;
  let schemaIsObject = false;
  let schemaIdCount = 0;
  let schemaIdCodePoints: number[] | null = null;
  let schemaIdIsString = false;
  let schemaVersionCount = 0;
  let schemaVersionIsString = false;
  let schemaVersionCodePoints: number[] | null = null;

  const topFields = new Map<string, ParsedValue>();
  pos += 1; // consume '{'
  stack.push({
    kind: "object",
    depth: 1,
    expect: "key_or_end",
    isTopLevel: true,
    isTopSchema: false,
    seenKeys: new Set(),
    currentKey: null,
    objValue: topFields,
    arrValue: null,
  });

  const attachValue = (parent: ContainerFrame, val: ParsedValue | null): void => {
    if (parent.kind === "object") {
      if (parent.objValue !== null && parent.currentKey !== null && val !== null) {
        parent.objValue.set(codePointsToAsciiOrString(parent.currentKey), val);
      }
      parent.currentKey = null;
      parent.expect = "comma_or_end";
    } else {
      if (parent.arrValue !== null && val !== null) {
        parent.arrValue.push(val);
      }
      parent.expect = "comma_or_end";
    }
  };

  while (stack.length > 0) {
    skipWs();
    if (pos >= n) return fail("invalid_json");
    const frame = stack[stack.length - 1];
    if (!frame) return fail("invalid_json");
    const b = bytes[pos] ?? 0;

    if (frame.kind === "object") {
      if (frame.expect === "key_or_end" && b === 0x7d) {
        pos += 1;
        stack.pop();
        const parent = stack[stack.length - 1];
        if (parent) {
          attachValue(parent, frame.objValue !== null ? { kind: "object", entries: frame.objValue } : null);
        }
        continue;
      }
      if (frame.expect === "key_or_end" || frame.expect === "key") {
        if (b !== 0x22) return fail("invalid_json");
        const str = scanJsonString(bytes, pos, opts.allowLoneSurrogates);
        if (!str.ok) return fail(str.undecided ? "undecided" : "invalid_json");
        if (str.hasLoneSurrogate) hasLoneSurrogate = true;
        pos = str.nextPos;
        const keySig = codePointsKey(str.codePoints);
        if (frame.seenKeys.has(keySig)) {
          anyRepeatedKey = true;
        } else {
          frame.seenKeys.add(keySig);
        }
        if (frame.isTopLevel) {
          if (equalCodePoints(str.codePoints, CP_RUN)) {
            runCount += 1;
            if (runCount > 1) repeatedGrammarKey = true;
          } else if (equalCodePoints(str.codePoints, CP_SCHEMA)) {
            schemaCount += 1;
            if (schemaCount > 1) repeatedGrammarKey = true;
          }
        } else if (frame.isTopSchema) {
          if (equalCodePoints(str.codePoints, CP_ID)) {
            schemaIdCount += 1;
            if (schemaIdCount > 1) repeatedGrammarKey = true;
          } else if (equalCodePoints(str.codePoints, CP_VERSION)) {
            schemaVersionCount += 1;
            if (schemaVersionCount > 1) repeatedGrammarKey = true;
          }
        }
        frame.currentKey = str.codePoints;
        frame.expect = "colon";
        continue;
      }
      if (frame.expect === "colon") {
        if (b !== 0x3a) return fail("invalid_json");
        pos += 1;
        frame.expect = "value";
        continue;
      }
      if (frame.expect === "comma_or_end") {
        if (b === 0x2c) {
          pos += 1;
          frame.expect = "key";
          continue;
        }
        if (b === 0x7d) {
          pos += 1;
          stack.pop();
          const parent = stack[stack.length - 1];
          if (parent) {
            attachValue(parent, frame.objValue !== null ? { kind: "object", entries: frame.objValue } : null);
          }
          continue;
        }
        return fail("invalid_json");
      }
    } else {
      if (frame.expect === "value_or_end" && b === 0x5d) {
        pos += 1;
        stack.pop();
        const parent = stack[stack.length - 1];
        if (parent) {
          attachValue(parent, frame.arrValue !== null ? { kind: "array", items: frame.arrValue } : null);
        }
        continue;
      }
      if (frame.expect === "comma_or_end") {
        if (b === 0x2c) {
          pos += 1;
          frame.expect = "value";
          continue;
        }
        if (b === 0x5d) {
          pos += 1;
          stack.pop();
          const parent = stack[stack.length - 1];
          if (parent) {
            attachValue(parent, frame.arrValue !== null ? { kind: "array", items: frame.arrValue } : null);
          }
          continue;
        }
        return fail("invalid_json");
      }
    }

    // Parse a JSON value (frame.expect is "value" or "value_or_end").
    const isTopRunValue = frame.kind === "object" && frame.isTopLevel && equalCodePoints(frame.currentKey, CP_RUN);
    const isTopSchemaValue = frame.kind === "object" && frame.isTopLevel && equalCodePoints(frame.currentKey, CP_SCHEMA);
    const isSchemaIdValue = frame.kind === "object" && frame.isTopSchema && equalCodePoints(frame.currentKey, CP_ID);
    const isSchemaVersionValue = frame.kind === "object" && frame.isTopSchema && equalCodePoints(frame.currentKey, CP_VERSION);
    const captureSubtree = frame.depth <= 4 && (frame.objValue !== null || frame.arrValue !== null);

    if (b === 0x7b) {
      const nextDepth = frame.depth + 1;
      if (nextDepth > maxDepth) maxDepth = nextDepth;
      if (opts.maxDepth !== null && nextDepth > opts.maxDepth) return fail("undecided");
      if (isTopSchemaValue) schemaIsObject = true;
      pos += 1;
      stack.push({
        kind: "object",
        depth: nextDepth,
        expect: "key_or_end",
        isTopLevel: false,
        isTopSchema: isTopSchemaValue,
        seenKeys: new Set(),
        currentKey: null,
        objValue: captureSubtree ? new Map() : null,
        arrValue: null,
      });
    } else if (b === 0x5b) {
      const nextDepth = frame.depth + 1;
      if (nextDepth > maxDepth) maxDepth = nextDepth;
      if (opts.maxDepth !== null && nextDepth > opts.maxDepth) return fail("undecided");
      pos += 1;
      stack.push({
        kind: "array",
        depth: nextDepth,
        expect: "value_or_end",
        isTopLevel: false,
        isTopSchema: false,
        seenKeys: new Set(),
        currentKey: null,
        objValue: null,
        arrValue: captureSubtree ? [] : null,
      });
    } else if (b === 0x22) {
      const str = scanJsonString(bytes, pos, opts.allowLoneSurrogates);
      if (!str.ok) return fail(str.undecided ? "undecided" : "invalid_json");
      if (str.hasLoneSurrogate) hasLoneSurrogate = true;
      pos = str.nextPos;
      if (isTopRunValue && runCount === 1) {
        runIsString = true;
        runCodePoints = str.codePoints;
      }
      if (isSchemaIdValue && schemaIdCount === 1) {
        schemaIdIsString = true;
        schemaIdCodePoints = str.codePoints;
      }
      if (isSchemaVersionValue && schemaVersionCount === 1) {
        schemaVersionIsString = true;
        schemaVersionCodePoints = str.codePoints;
      }
      attachValue(
        frame,
        captureSubtree ? { kind: "string", value: codePointsToAsciiOrString(str.codePoints), codePoints: str.codePoints } : null,
      );
    } else if (b === 0x74) {
      if (pos + 4 > n || bytes[pos + 1] !== 0x72 || bytes[pos + 2] !== 0x75 || bytes[pos + 3] !== 0x65) {
        return fail("invalid_json");
      }
      pos += 4;
      attachValue(frame, captureSubtree ? { kind: "boolean", value: true } : null);
    } else if (b === 0x66) {
      if (
        pos + 5 > n ||
        bytes[pos + 1] !== 0x61 ||
        bytes[pos + 2] !== 0x6c ||
        bytes[pos + 3] !== 0x73 ||
        bytes[pos + 4] !== 0x65
      ) {
        return fail("invalid_json");
      }
      pos += 5;
      attachValue(frame, captureSubtree ? { kind: "boolean", value: false } : null);
    } else if (b === 0x6e) {
      if (pos + 4 > n || bytes[pos + 1] !== 0x75 || bytes[pos + 2] !== 0x6c || bytes[pos + 3] !== 0x6c) {
        return fail("invalid_json");
      }
      pos += 4;
      attachValue(frame, captureSubtree ? { kind: "null" } : null);
    } else if (b === 0x2d || (b >= 0x30 && b <= 0x39)) {
      const num = scanJsonNumber(bytes, pos);
      if (!num.ok) return fail("invalid_json");
      pos = num.nextPos;
      if (!Number.isFinite(Number(num.raw))) {
        hasUnrepresentableNumber = true;
        if (!opts.allowUnboundedNumbers) return fail("undecided");
      }
      attachValue(frame, captureSubtree ? { kind: "number", raw: num.raw } : null);
    } else {
      return fail("invalid_json");
    }
  }

  skipWs();
  if (pos !== n) return fail("invalid_json");

  return {
    status: "ok",
    repeatedGrammarKey,
    anyRepeatedKey,
    maxDepth,
    hasUnrepresentableNumber,
    hasLoneSurrogate,
    runCodePoints,
    runIsString,
    schemaIsObject,
    schemaIdCodePoints,
    schemaIdIsString,
    schemaVersionIsString,
    schemaVersionCodePoints,
    topFields,
  };
}

function parseExactInteger(val: ParsedValue | undefined, min: number, max: number): number | null {
  if (!val || val.kind !== "number") return null;
  if (!/^(?:0|-?[1-9][0-9]*)$/.test(val.raw)) return null;
  const parsed = Number(val.raw);
  if (!Number.isSafeInteger(parsed) || parsed < min || parsed > max) return null;
  return parsed;
}

// spec §4.7 parley-vous-relative-path: non-empty, no leading '/', no control chars
// (U+0000..U+001F), no empty/'.'/'..' segments; '\' and non-ASCII are allowed.
function isValidRelativeSidecarPath(pathStr: string): boolean {
  if (pathStr.length === 0) return false;
  if (pathStr.startsWith("/")) return false;
  for (let i = 0; i < pathStr.length; i++) {
    if (pathStr.charCodeAt(i) < 0x20) return false;
  }
  const segments = pathStr.split("/");
  for (const seg of segments) {
    if (seg === "" || seg === "." || seg === "..") return false;
  }
  return true;
}

function isHex64Lower(str: string): boolean {
  if (str.length !== 64) return false;
  for (let i = 0; i < 64; i++) {
    const c = str.charCodeAt(i);
    if (!((c >= 0x30 && c <= 0x39) || (c >= 0x61 && c <= 0x66))) return false;
  }
  return true;
}

function isParleyVousCode(str: string): boolean {
  const segs = str.split(".");
  if (segs.length < 2) return false;
  return segs.every((seg) => /^[a-z0-9_]+$/.test(seg));
}

function isJsonPointer(str: string): boolean {
  if (str.length === 0) return true;
  if (!str.startsWith("/")) return false;
  for (let i = 1; i < str.length; i++) {
    if (str[i] === "~") {
      const next = str[i + 1];
      if (next !== "0" && next !== "1") return false;
      i += 1;
    }
  }
  return true;
}

function validateEffects(val: ParsedValue | undefined): boolean {
  if (!val || val.kind !== "object") return false;
  for (const key of ["reads", "writes"] as const) {
    const arr = val.entries.get(key);
    if (arr !== undefined) {
      if (arr.kind !== "array" || !arr.items.every((it) => it.kind === "string")) return false;
    }
  }
  for (const key of ["network", "idempotent"] as const) {
    const flag = val.entries.get(key);
    if (flag !== undefined && flag.kind !== "boolean") return false;
  }
  return true;
}

function validateHeadRedacted(val: ParsedValue | undefined): boolean {
  if (!val || val.kind !== "object" || val.entries.size < 1) return false;
  let hasNonemptyBranch = false;

  const argv = val.entries.get("argv");
  if (argv !== undefined) {
    if (argv.kind !== "array") return false;
    for (const it of argv.items) {
      if (parseExactInteger(it, 0, Number.MAX_SAFE_INTEGER) === null) return false;
    }
    if (argv.items.length >= 1) hasNonemptyBranch = true;
  }

  const resolved = val.entries.get("resolved");
  if (resolved !== undefined) {
    if (resolved.kind !== "array") return false;
    for (const it of resolved.items) {
      if (it.kind !== "string" || it.value.length === 0 || !isJsonPointer(it.value)) return false;
    }
    if (resolved.items.length >= 1) hasNonemptyBranch = true;
  }

  const env = val.entries.get("env");
  if (env !== undefined) {
    if (env.kind !== "array") return false;
    for (const it of env.items) {
      if (it.kind !== "string" || it.value.length === 0) return false;
    }
    if (env.items.length >= 1) hasNonemptyBranch = true;
  }

  const inputs = val.entries.get("inputs");
  if (inputs !== undefined) {
    if (inputs.kind !== "array") return false;
    for (const it of inputs.items) {
      if (parseExactInteger(it, 0, Number.MAX_SAFE_INTEGER) === null) return false;
    }
    if (inputs.items.length >= 1) hasNonemptyBranch = true;
  }

  const sources = val.entries.get("sources");
  if (sources !== undefined) {
    if (sources.kind !== "array") return false;
    for (const it of sources.items) {
      if (it.kind !== "string" || it.value.length === 0) return false;
    }
    if (sources.items.length >= 1) hasNonemptyBranch = true;
  }

  return hasNonemptyBranch;
}

function validateInputDescriptors(val: ParsedValue | undefined): boolean {
  if (!val || val.kind !== "array") return false;
  for (const item of val.items) {
    if (item.kind !== "object") return false;
    const p = item.entries.get("path");
    if (!p || p.kind !== "string" || p.value.length === 0) return false;
    const role = item.entries.get("role");
    if (role !== undefined && (role.kind !== "string" || role.value.length === 0)) return false;
    const sha = item.entries.get("sha256");
    const err = item.entries.get("error");
    if (sha !== undefined && (sha.kind !== "string" || !isHex64Lower(sha.value))) return false;
    if (err !== undefined && (err.kind !== "string" || !isParleyVousCode(err.value))) return false;
    if (sha !== undefined && err !== undefined) return false;
  }
  return true;
}

function isValidInventoryUnit(unit: string): boolean {
  if (unit.length === 0 || unit.startsWith("/")) return false;
  if (/^[A-Za-z]:[\\/]/.test(unit)) return false;
  for (const seg of unit.split("/")) {
    if (seg === "" || seg === "." || seg === "..") return false;
  }
  return true;
}

interface AssessedReceipt {
  bytes: number;
  raw_sha256: string;
  artifact_bytes_1: string;
  framing: FramingState;
  failed_step: number | null;
  receipt_bytes_1: string | null;
  structural_validity: StructuralValidity;
  reuse_eligible: boolean;
}

function assessReceiptFile(
  filePath: string,
  opts: OracleOptions,
  expectedCommitment: string | null,
): AssessedReceipt {
  const bytes = readFileSync(filePath);
  const raw_sha256 = sha256Hex([bytes]);
  const artifact_bytes_1 = domainHashHex("artifact-bytes/1", bytes);

  const notFramed = (step: number): AssessedReceipt => ({
    bytes: bytes.length,
    raw_sha256,
    artifact_bytes_1,
    framing: "not_framed",
    failed_step: step,
    receipt_bytes_1: null,
    structural_validity: "invalid",
    reuse_eligible: false,
  });

  // Step 1: non-empty, ends in LF, at least 2 lines.
  if (bytes.length === 0 || bytes[bytes.length - 1] !== 0x0a) return notFramed(1);
  const lines: Uint8Array[] = [];
  let lineStart = 0;
  for (let i = 0; i < bytes.length; i++) {
    if (bytes[i] === 0x0a) {
      lines.push(bytes.subarray(lineStart, i));
      lineStart = i + 1;
    }
  }
  if (lines.length < 2) return notFramed(1);

  // Step 2: every line is a byte-level JSON object with equal string `run` and no repeated grammar-read keys.
  const scanned: ScannedLine[] = [];
  let expectedRun: number[] | null = null;
  for (let i = 0; i < lines.length; i++) {
    const lineBytes = lines[i];
    if (!lineBytes) return notFramed(2);
    const res = scanLine(lineBytes, opts);
    if (res.status === "undecided") {
      return {
        bytes: bytes.length,
        raw_sha256,
        artifact_bytes_1,
        framing: "undecided",
        failed_step: null,
        receipt_bytes_1: null,
        structural_validity: "undecided",
        reuse_eligible: false,
      };
    }
    if (res.status !== "ok" || res.repeatedGrammarKey || !res.runIsString || res.runCodePoints === null) {
      return notFramed(2);
    }
    if (i === 0) {
      expectedRun = res.runCodePoints;
    } else if (!equalCodePoints(res.runCodePoints, expectedRun)) {
      return notFramed(2);
    }
    scanned.push(res);
  }

  // Step 3: first line has _schema object with id == "parley-vous.receipt.head" and string version.
  const first = scanned[0];
  if (
    !first ||
    !first.schemaIsObject ||
    !first.schemaIdIsString ||
    !equalCodePoints(first.schemaIdCodePoints, CP_HEAD_ID) ||
    !first.schemaVersionIsString
  ) {
    return notFramed(3);
  }

  // Step 4: last line has _schema object with id == "parley-vous.end" and string version.
  const last = scanned[scanned.length - 1];
  if (
    !last ||
    !last.schemaIsObject ||
    !last.schemaIdIsString ||
    !equalCodePoints(last.schemaIdCodePoints, CP_END_ID) ||
    !last.schemaVersionIsString
  ) {
    return notFramed(4);
  }

  // Step 5: no line before the last has _schema.id == "parley-vous.end".
  for (let i = 0; i < scanned.length - 1; i++) {
    const cur = scanned[i];
    if (cur && cur.schemaIsObject && cur.schemaIdIsString && equalCodePoints(cur.schemaIdCodePoints, CP_END_ID)) {
      return notFramed(5);
    }
  }

  const receipt_bytes_1 = domainHashHex("receipt-bytes/1", bytes);

  // Structural validity & reuse eligibility (separate from framing; depends on reader limits and schema catalog).
  const validationDepthLimit = opts.maxDepth ?? 127;
  let hasUndecided = false;
  let hasInvalid = false;
  let hasUnknownSchema = false;
  let seenRedaction = false;
  let endStatus: number | null = null;
  let endRedacted: boolean | null = null;
  const pendingSidecars: { source: number; path: string; bytes: number; sha256: string }[] = [];
  const receiptSeqs = new Set<number>();
  const sidecarSources = new Set<number>();
  let prevSeq: number | null = null;
  let lastSeq: number | null = null;

  const knownSchemas = new Set<string>([
    "parley-vous.receipt.head@1.0.0",
    "parley-vous.receipt.step@1.0.0",
    "parley-vous.end@1.0.0",
    "parley-vous.sidecar@1.0.0",
    "parley-vous.receipt.inputs@1.0.0",
    "parley-vous.error@1.0.0",
    "parley-vous.warning@1.0.0",
    "parley-vous.redaction@1.0.0",
  ]);
  if (opts.catalog === "with-9.9.9") {
    knownSchemas.add("parley-vous.end@9.9.9");
  }

  const validateNonStructuralKnownRecord = (
    idStr: string,
    fields: Map<string, ParsedValue>,
  ): boolean => {
    const ev = fields.get("event");
    if (idStr === "parley-vous.receipt.step") {
      const decision = fields.get("decision");
      const because = fields.get("because");
      const detail = fields.get("detail");
      return (
        ev?.kind === "string" &&
        ev.value === "receipt.step" &&
        decision?.kind === "string" &&
        decision.value.length > 0 &&
        because?.kind === "string" &&
        because.value.length > 0 &&
        (detail === undefined || detail.kind === "object")
      );
    }
    if (idStr === "parley-vous.receipt.inputs") {
      const inputs = fields.get("inputs");
      const inv = fields.get("inv");
      return (
        ev?.kind === "string" &&
        ev.value === "receipt.inputs" &&
        validateInputDescriptors(inputs) &&
        (inv === undefined || (inv.kind === "string" && inv.value.length > 0))
      );
    }
    if (idStr === "parley-vous.error") {
      const code = fields.get("code");
      const problem = fields.get("problem");
      const remedy = fields.get("remedy");
      const remedyTarget = fields.get("remedy_target");
      const retryable = fields.get("retryable");
      return (
        ev?.kind === "string" &&
        ev.value === "error" &&
        code?.kind === "string" &&
        isParleyVousCode(code.value) &&
        problem?.kind === "string" &&
        problem.value.length > 0 &&
        (remedy === undefined || remedy.kind === "string") &&
        (remedyTarget === undefined || remedyTarget.kind === "string") &&
        (retryable === undefined || retryable.kind === "boolean")
      );
    }
    if (idStr === "parley-vous.warning") {
      const code = fields.get("code");
      const problem = fields.get("problem");
      const remedy = fields.get("remedy");
      const remedyTarget = fields.get("remedy_target");
      return (
        ev?.kind === "string" &&
        ev.value === "warning" &&
        code?.kind === "string" &&
        isParleyVousCode(code.value) &&
        problem?.kind === "string" &&
        problem.value.length > 0 &&
        (remedy === undefined || remedy.kind === "string") &&
        (remedyTarget === undefined || remedyTarget.kind === "string")
      );
    }
    if (idStr === "parley-vous.redaction") {
      const inVal = parseExactInteger(fields.get("in"), 1, Number.MAX_SAFE_INTEGER);
      const atVal = fields.get("at");
      return (
        ev?.kind === "string" &&
        ev.value === "redaction" &&
        inVal !== null &&
        atVal?.kind === "string" &&
        atVal.value.length > 0 &&
        isJsonPointer(atVal.value)
      );
    }
    return false;
  };

  for (let i = 0; i < scanned.length; i++) {
    const cur = scanned[i];
    if (!cur) continue;
    // Spec §1.5: reader limits (depth > validationDepthLimit, unpaired surrogate) report undecided, never invalid.
    // Free-value numbers such as 1e400 are excluded from §1.5 rule 1 and valid under exact-number readers.
    if (cur.maxDepth > validationDepthLimit || cur.hasLoneSurrogate) {
      hasUndecided = true;
      continue;
    }
    if (cur.anyRepeatedKey || cur.runCodePoints === null || cur.runCodePoints.length === 0) {
      hasInvalid = true;
      continue;
    }

    const tVal = parseExactInteger(cur.topFields.get("t"), 0, Number.MAX_SAFE_INTEGER);
    const seqVal = parseExactInteger(cur.topFields.get("seq"), 1, Number.MAX_SAFE_INTEGER);
    if (tVal === null || seqVal === null) {
      hasInvalid = true;
      continue;
    }
    if (i === 0 && seqVal !== 1) {
      hasInvalid = true;
    }
    if (prevSeq !== null && seqVal <= prevSeq) {
      hasInvalid = true;
    }
    prevSeq = seqVal;
    lastSeq = seqVal;
    receiptSeqs.add(seqVal);

    if (!cur.schemaIsObject || !cur.schemaIdIsString || !cur.schemaVersionIsString) {
      hasInvalid = true;
      continue;
    }
    const idStr = codePointsToAsciiOrString(cur.schemaIdCodePoints ?? []);
    const verStr = codePointsToAsciiOrString(cur.schemaVersionCodePoints ?? []);
    const eventField = cur.topFields.get("event");
    if (eventField?.kind !== "string" || eventField.value.length === 0) {
      hasInvalid = true;
    }
    if (idStr === "parley-vous.receipt.head" && cur.topFields.has("redacted")) {
      seenRedaction = true;
    }
    if (idStr === "parley-vous.redaction") {
      seenRedaction = true;
    }
    const pairKey = `${idStr}@${verStr}`;
    if (!knownSchemas.has(pairKey)) {
      hasUnknownSchema = true;
      continue;
    }

    const schemaVal = cur.topFields.get("_schema");
    if (!schemaVal || schemaVal.kind !== "object" || schemaVal.entries.size !== 2) {
      hasInvalid = true;
      continue;
    }

    const ev = cur.topFields.get("event");
    if (idStr === "parley-vous.receipt.head") {
      const tool = cur.topFields.get("tool");
      const v = cur.topFields.get("v");
      const inv = cur.topFields.get("inv");
      const session = cur.topFields.get("session");
      const argv = cur.topFields.get("argv");
      const resolved = cur.topFields.get("resolved");
      const inputs = cur.topFields.get("inputs");
      const effects = cur.topFields.get("effects");
      const headRedacted = cur.topFields.get("redacted");
      const dryRun = cur.topFields.get("dry_run");
      if (
        ev?.kind !== "string" ||
        ev.value !== "receipt.head" ||
        tool?.kind !== "string" ||
        tool.value.length === 0 ||
        v?.kind !== "string" ||
        v.value.length === 0 ||
        (inv !== undefined && (inv.kind !== "string" || inv.value.length === 0)) ||
        (session !== undefined && (session.kind !== "string" || session.value.length === 0)) ||
        argv?.kind !== "array" ||
        !argv.items.every((item) => item.kind === "string") ||
        resolved?.kind !== "object" ||
        !validateInputDescriptors(inputs) ||
        (effects !== undefined && !validateEffects(effects)) ||
        (headRedacted !== undefined && !validateHeadRedacted(headRedacted)) ||
        (dryRun !== undefined && dryRun.kind !== "boolean")
      ) {
        hasInvalid = true;
      }
    } else if (idStr === "parley-vous.receipt.step") {
      if (!validateNonStructuralKnownRecord(idStr, cur.topFields)) {
        hasInvalid = true;
      }
    } else if (idStr === "parley-vous.end") {
      const status = parseExactInteger(cur.topFields.get("status"), 0, 255);
      const receipt = cur.topFields.get("receipt");
      const redacted = cur.topFields.get("redacted");
      if (
        ev?.kind !== "string" ||
        ev.value !== "end" ||
        status === null ||
        status === 3 ||
        receipt?.kind !== "string" ||
        receipt.value.length < 2 ||
        !receipt.value.startsWith("/") ||
        redacted?.kind !== "boolean"
      ) {
        hasInvalid = true;
      } else {
        endStatus = status;
        endRedacted = redacted.value;
      }
    } else if (idStr === "parley-vous.sidecar") {
      const scSource = parseExactInteger(cur.topFields.get("source"), 1, Number.MAX_SAFE_INTEGER);
      const scPath = cur.topFields.get("path");
      const scBytes = parseExactInteger(cur.topFields.get("bytes"), 0, Number.MAX_SAFE_INTEGER);
      const scSha = cur.topFields.get("sha256");
      if (
        ev?.kind !== "string" ||
        ev.value !== "sidecar" ||
        scSource === null ||
        scPath?.kind !== "string" ||
        !isValidRelativeSidecarPath(scPath.value) ||
        scBytes === null ||
        scSha?.kind !== "string" ||
        !isHex64Lower(scSha.value)
      ) {
        hasInvalid = true;
      } else {
        if (
          scSource <= 1 ||
          scSource >= seqVal ||
          receiptSeqs.has(scSource) ||
          sidecarSources.has(scSource)
        ) {
          hasInvalid = true;
        } else {
          sidecarSources.add(scSource);
          pendingSidecars.push({
            source: scSource,
            path: scPath.value,
            bytes: scBytes,
            sha256: scSha.value,
          });
        }
      }
    } else if (
      idStr === "parley-vous.receipt.inputs" ||
      idStr === "parley-vous.error" ||
      idStr === "parley-vous.warning" ||
      idStr === "parley-vous.redaction"
    ) {
      if (!validateNonStructuralKnownRecord(idStr, cur.topFields)) {
        hasInvalid = true;
      }
    }
  }

  // Spec §1.3 & §5: receipt line seqs plus sidecar source records must cover 1..=end.seq
  // without gaps or repeats.
  if (!hasUndecided && !hasInvalid && !hasUnknownSchema) {
    if (lastSeq === null || receiptSeqs.size + sidecarSources.size !== lastSeq) {
      hasInvalid = true;
    }
  }

  // Spec §5.3: redaction is sticky; if head carried redacted or any redaction event appeared,
  // end MUST carry redacted: true and reuse is refused.
  if (seenRedaction && endRedacted === false) {
    hasInvalid = true;
  }

  let structural_validity: StructuralValidity;
  if (hasInvalid) {
    structural_validity = "invalid";
  } else if (hasUndecided) {
    structural_validity = "undecided";
  } else if (hasUnknownSchema) {
    structural_validity = "partial";
  } else {
    structural_validity = "valid";
  }

  const commitmentOk = expectedCommitment === null || receipt_bytes_1 === expectedCommitment;
  let sidecarAllVerified = true;
  if (
    structural_validity === "valid" &&
    endStatus === 0 &&
    endRedacted === false &&
    !seenRedaction &&
    commitmentOk &&
    pendingSidecars.length > 0
  ) {
    const baseDir = dirname(resolve(filePath));
    let baseReal: string | null = null;
    try {
      baseReal = realpathSync(baseDir);
    } catch {
      sidecarAllVerified = false;
    }
    if (baseReal !== null) {
      for (const sc of pendingSidecars) {
        const resolvedSidecar = join(baseDir, sc.path);
        try {
          if (!existsSync(resolvedSidecar) || !statSync(resolvedSidecar).isFile()) {
            sidecarAllVerified = false;
            break;
          }
          const targetReal = realpathSync(resolvedSidecar);
          const rel = relative(baseReal, targetReal);
          if (rel === "" || rel === ".." || rel.startsWith(`..${sep}`) || isAbsolute(rel)) {
            sidecarAllVerified = false;
            break;
          }
          const scData = readFileSync(targetReal);
          if (scData.length !== sc.bytes || sha256Hex([scData]) !== sc.sha256) {
            sidecarAllVerified = false;
            break;
          }
          // Validate restored sidecar record (spec §5 & §5.3) before allowing reuse.
          const scScan = scanLine(scData, opts);
          if (
            scScan.status !== "ok" ||
            scScan.anyRepeatedKey ||
            scScan.hasLoneSurrogate ||
            scScan.maxDepth > validationDepthLimit ||
            !scScan.runIsString ||
            !equalCodePoints(scScan.runCodePoints, expectedRun)
          ) {
            sidecarAllVerified = false;
            break;
          }
          const scT = parseExactInteger(scScan.topFields.get("t"), 0, Number.MAX_SAFE_INTEGER);
          const scSeq = parseExactInteger(scScan.topFields.get("seq"), 1, Number.MAX_SAFE_INTEGER);
          const scEv = scScan.topFields.get("event");
          const scSchemaVal = scScan.topFields.get("_schema");
          if (
            scT === null ||
            scSeq !== sc.source ||
            scEv?.kind !== "string" ||
            scEv.value.length === 0 ||
            scEv.value === "redaction" ||
            !scScan.schemaIsObject ||
            !scScan.schemaIdIsString ||
            !scScan.schemaVersionIsString ||
            !scSchemaVal ||
            scSchemaVal.kind !== "object" ||
            scSchemaVal.entries.size !== 2
          ) {
            sidecarAllVerified = false;
            break;
          }
          const scId = codePointsToAsciiOrString(scScan.schemaIdCodePoints ?? []);
          const scVer = codePointsToAsciiOrString(scScan.schemaVersionCodePoints ?? []);
          if (
            scId === "parley-vous.sidecar" ||
            scId === "parley-vous.receipt.head" ||
            scId === "parley-vous.end" ||
            scId === "parley-vous.redaction" ||
            !knownSchemas.has(`${scId}@${scVer}`) ||
            !validateNonStructuralKnownRecord(scId, scScan.topFields)
          ) {
            sidecarAllVerified = false;
            break;
          }
        } catch {
          sidecarAllVerified = false;
          break;
        }
      }
    }
  }

  const reuse_eligible =
    structural_validity === "valid" &&
    endStatus === 0 &&
    endRedacted === false &&
    !seenRedaction &&
    commitmentOk &&
    sidecarAllVerified;

  return {
    bytes: bytes.length,
    raw_sha256,
    artifact_bytes_1,
    framing: "framed",
    failed_step: null,
    receipt_bytes_1,
    structural_validity,
    reuse_eligible,
  };
}

/** Rule 4 canonical JSON string encoder; returns null if any unpaired surrogate is present. */
function encodeCanonicalString(text: string): string | null {
  let out = '"';
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    if (code >= 0xd800 && code <= 0xdbff) {
      const next = i + 1 < text.length ? text.charCodeAt(i + 1) : 0;
      if (next >= 0xdc00 && next <= 0xdfff) {
        out += text.slice(i, i + 2);
        i += 1;
        continue;
      }
      return null;
    }
    if (code >= 0xdc00 && code <= 0xdfff) return null;
    if (code === 0x22) out += '\\"';
    else if (code === 0x5c) out += "\\\\";
    else if (code === 0x08) out += "\\b";
    else if (code === 0x09) out += "\\t";
    else if (code === 0x0a) out += "\\n";
    else if (code === 0x0c) out += "\\f";
    else if (code === 0x0d) out += "\\r";
    else if (code < 0x20) out += `\\u00${code.toString(16).padStart(2, "0")}`;
    else out += text[i] ?? "";
  }
  out += '"';
  return out;
}

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

function hexToBytes(hex: string): Uint8Array | null {
  if (hex.length % 2 !== 0 || !/^[0-9A-Fa-f]*$/.test(hex)) return null;
  const out = new Uint8Array(hex.length / 2);
  for (let i = 0; i < out.length; i++) {
    const pair = hex.slice(i * 2, i * 2 + 2);
    const value = Number.parseInt(pair, 16);
    if (!Number.isInteger(value)) return null;
    out[i] = value;
  }
  return out;
}

function checkCodeUnits(arr: unknown): { ok: true; text: string } | { ok: false; reason: string } {
  if (!Array.isArray(arr) || !arr.every((n): n is number => typeof n === "number")) {
    return { ok: false, reason: "invalid_code_units" };
  }
  let s = "";
  for (let i = 0; i < arr.length; i++) {
    const cu = arr[i] ?? 0;
    if (!Number.isInteger(cu) || cu < 0 || cu > 65535) {
      return { ok: false, reason: "invalid_code_units" };
    }
    if (cu >= 0xd800 && cu <= 0xdbff) {
      const next = i + 1 < arr.length ? (arr[i + 1] ?? 0) : 0;
      if (next >= 0xdc00 && next <= 0xdfff) {
        s += String.fromCharCode(cu, next);
        i += 1;
        continue;
      }
      return { ok: false, reason: "unpaired_surrogate" };
    }
    if (cu >= 0xdc00 && cu <= 0xdfff) return { ok: false, reason: "unpaired_surrogate" };
    s += String.fromCharCode(cu);
  }
  return { ok: true, text: s };
}

function observeNamedReceipt(
  filePath: string,
  opts: OracleOptions,
): { digest: string | null; sidecar: string } {
  const assessed = assessReceiptFile(filePath, opts, null);
  const digest = assessed.receipt_bytes_1;
  if (digest === null) return { digest: null, sidecar: "none" };
  const raw = readFileSync(filePath, "utf8");
  let sidecar = "none";
  const baseDir = dirname(resolve(filePath));
  for (const line of raw.trimEnd().split("\n")) {
    let parsed: unknown;
    try {
      parsed = JSON.parse(line) as unknown;
    } catch {
      continue;
    }
    if (!isRecord(parsed) || !isRecord(parsed._schema) || parsed._schema.id !== "parley-vous.sidecar") continue;
    if (!("path" in parsed)) return { digest, sidecar: "path_missing" };
    if (typeof parsed.path !== "string") return { digest, sidecar: "path_not_string" };
    if (parsed.path.length === 0) return { digest, sidecar: "path_empty" };
    if (!isValidRelativeSidecarPath(parsed.path)) return { digest, sidecar: "path_escapes" };
    const target = join(baseDir, parsed.path);
    if (!existsSync(target) || !statSync(target).isFile()) {
      sidecar = "unavailable";
      continue;
    }
    const data = readFileSync(target);
    if (typeof parsed.bytes !== "number" || typeof parsed.sha256 !== "string" || data.length !== parsed.bytes || sha256Hex([data]) !== parsed.sha256) {
      if (sidecar !== "unavailable") sidecar = "invalid";
      continue;
    }
    if (sidecar === "none") sidecar = "resolved";
  }
  return { digest, sidecar };
}

function evaluateManifestVector(
  input: Record<string, unknown>,
  opts: OracleOptions,
): Record<string, unknown> {
  const fail = (reason: string, receiptBytes1: string | null | undefined): Record<string, unknown> => {
    const out: Record<string, unknown> = {
      built: false,
      reason,
      manifest_bytes: null,
      evidence_set_1_hex: null,
      lens_identity_disclosing: "unidentified",
      lens_identity_withholding: "withheld",
    };
    if (receiptBytes1 !== undefined) out.receipt_bytes_1 = receiptBytes1;
    return out;
  };

  const sourcesRaw = Array.isArray(input.sources) ? input.sources : [];
  const inventory = typeof input.inventory === "string" ? input.inventory : "";
  const stable = typeof input.stable === "string" ? input.stable : "";
  const inventoryUnitsRaw = Array.isArray(input.inventory_units) ? input.inventory_units : [];
  const entriesRaw = Array.isArray(input.entries) ? input.entries : [];

  // Compute receipt_bytes_1 for any referenced receipt file (proving receipt identity stays intact).
  let referencedReceiptBytes1: string | null | undefined = undefined;
  let sidecarResolved = false;
  const fileDigests = new Map<string, string>();
  const sidecarOutcomes = new Map<string, string>();
  for (const rawEntry of entriesRaw) {
    if (isRecord(rawEntry) && typeof rawEntry.file === "string") {
      const observed = observeNamedReceipt(join(opts.corpusDir, rawEntry.file), opts);
      if (referencedReceiptBytes1 === undefined) referencedReceiptBytes1 = observed.digest;
      if (observed.digest !== null) fileDigests.set(rawEntry.file, observed.digest);
      if (typeof rawEntry.source === "string" && typeof rawEntry.unit === "string") {
        sidecarOutcomes.set(`${rawEntry.source}\0${rawEntry.unit}`, observed.sidecar);
      }
      if (observed.sidecar === "resolved") sidecarResolved = true;
    }
  }

  // Validate top-level enums and non-empty unique sources (Table 2.3 / Table 8).
  if (sourcesRaw.length === 0) return fail("empty_sources", referencedReceiptBytes1);
  if (inventory !== "established" && inventory !== "unknown") {
    return fail("invalid_inventory", referencedReceiptBytes1);
  }
  if (stable !== "stable" && stable !== "unstable" && stable !== "unknown") {
    return fail("invalid_stable", referencedReceiptBytes1);
  }

  // Validate and encode sources (Table 8).
  const seenSourceKeys = new Set<string>();
  const encodedSources: { text: string; bytes: Uint8Array }[] = [];
  for (const src of sourcesRaw) {
    if (
      !isRecord(src) ||
      typeof src.key !== "string" ||
      src.key.length === 0 ||
      typeof src.kind !== "string" ||
      src.kind.length === 0 ||
      typeof src.location !== "string" ||
      src.location.length === 0
    ) {
      return fail("invalid_source", referencedReceiptBytes1);
    }
    if (seenSourceKeys.has(src.key)) return fail("duplicate_source_key", referencedReceiptBytes1);
    seenSourceKeys.add(src.key);
    const ek = encodeCanonicalString(src.key);
    const ekind = encodeCanonicalString(src.kind);
    const eloc = encodeCanonicalString(src.location);
    if (ek === null || ekind === null || eloc === null) return fail("unpaired_surrogate", referencedReceiptBytes1);
    const text = `{"key":${ek},"kind":${ekind},"location":${eloc}}`;
    encodedSources.push({ text, bytes: Buffer.from(text, "utf8") });
  }
  encodedSources.sort((a, b) => compareUnsignedBytes(a.bytes, b.bytes));

  // Validate inventory_units names (UTF-8 / surrogates / relative coordinate / known source).
  const expectedInventoryPairs = new Set<string>();
  for (const item of inventoryUnitsRaw) {
    if (!isRecord(item) || typeof item.source !== "string" || !seenSourceKeys.has(item.source)) {
      return fail("invalid_inventory_unit", referencedReceiptBytes1);
    }
    let unitStr: string;
    if (typeof item.unit_hex === "string") {
      const rawBytes = hexToBytes(item.unit_hex);
      if (rawBytes === null || !isValidUtf8(rawBytes)) return fail("unit_not_utf8", referencedReceiptBytes1);
      unitStr = Buffer.from(rawBytes).toString("utf8");
    } else if (item.unit_code_units !== undefined) {
      const res = checkCodeUnits(item.unit_code_units);
      if (!res.ok) return fail(res.reason, referencedReceiptBytes1);
      unitStr = res.text;
    } else if (typeof item.unit === "string") {
      if (encodeCanonicalString(item.unit) === null) return fail("unpaired_surrogate", referencedReceiptBytes1);
      unitStr = item.unit;
    } else {
      return fail("invalid_inventory_unit", referencedReceiptBytes1);
    }
    if (!isValidInventoryUnit(unitStr)) {
      return fail("invalid_inventory_unit", referencedReceiptBytes1);
    }
    expectedInventoryPairs.add(JSON.stringify([item.source, unitStr]));
  }

  // Validate entries, check inventory completeness, deduplicate sidecars per (source, receipt_unit, unit, code).
  const coveredInventoryPairs = new Set<string>();
  const receiptPairs = new Set<string>();
  const sidecarReceiptRefs: string[] = [];
  const seenSidecars = new Set<string>();
  const encodedEntries: { text: string; bytes: Uint8Array }[] = [];

  for (const entry of entriesRaw) {
    if (!isRecord(entry)) return fail("invalid_entry", referencedReceiptBytes1);
    const kind = typeof entry.kind === "string" ? entry.kind : "";
    const origin = typeof entry.origin === "string" ? entry.origin : "";
    const source = typeof entry.source === "string" ? entry.source : "";
    if (!seenSourceKeys.has(source)) {
      return fail(origin === "sidecar" ? "invalid_sidecar_defect" : "invalid_defect", referencedReceiptBytes1);
    }

    if (origin === "inventory") {
      if (entry.receipt_unit !== undefined) {
        return fail("inventory_entry_forbids_receipt_unit", referencedReceiptBytes1);
      }
      let unitStr: string;
      if (typeof entry.unit_hex === "string") {
        const rawBytes = hexToBytes(entry.unit_hex);
        if (rawBytes === null || !isValidUtf8(rawBytes)) return fail("unit_not_utf8", referencedReceiptBytes1);
        unitStr = Buffer.from(rawBytes).toString("utf8");
      } else if (entry.unit_code_units !== undefined) {
        const res = checkCodeUnits(entry.unit_code_units);
        if (!res.ok) return fail(res.reason, referencedReceiptBytes1);
        unitStr = res.text;
      } else if (typeof entry.unit === "string") {
        if (encodeCanonicalString(entry.unit) === null) return fail("unpaired_surrogate", referencedReceiptBytes1);
        unitStr = entry.unit;
      } else {
        return fail("invalid_unit", referencedReceiptBytes1);
      }
      if (!isValidInventoryUnit(unitStr)) {
        return fail("invalid_inventory_unit", referencedReceiptBytes1);
      }
      const pairKey = JSON.stringify([source, unitStr]);
      if (!expectedInventoryPairs.has(pairKey)) {
        return fail("unlisted_inventory_unit", referencedReceiptBytes1);
      }
      coveredInventoryPairs.add(pairKey);

      const eSource = encodeCanonicalString(source);
      const eUnit = encodeCanonicalString(unitStr);
      if (eSource === null || eUnit === null) return fail("unpaired_surrogate", referencedReceiptBytes1);

      if (kind === "receipt") {
        if (
          !isRecord(entry.id) ||
          entry.id.over !== "receipt-bytes/1" ||
          entry.id.alg !== "sha256" ||
          typeof entry.id.hex !== "string" ||
          !isHex64Lower(entry.id.hex)
        ) {
          return fail("invalid_commitment", referencedReceiptBytes1);
        }
        receiptPairs.add(pairKey);
        let receiptHex = entry.id.hex;
        if (typeof entry.file === "string") {
          const live = fileDigests.get(entry.file);
          if (live === undefined) return fail("invalid_commitment", referencedReceiptBytes1);
          receiptHex = live;
        }
        const eOver = encodeCanonicalString(entry.id.over);
        const eAlg = encodeCanonicalString(entry.id.alg);
        const eHex = encodeCanonicalString(receiptHex);
        if (eOver === null || eAlg === null || eHex === null) return fail("unpaired_surrogate", referencedReceiptBytes1);
        const text = `{"kind":"receipt","source":${eSource},"unit":${eUnit},"id":{"over":${eOver},"alg":${eAlg},"hex":${eHex}}}`;
        encodedEntries.push({ text, bytes: Buffer.from(text, "utf8") });
      } else if (kind === "artifact") {
        if (
          typeof entry.copy !== "string" ||
          (entry.copy !== "incomplete" && entry.copy !== "segment" && entry.copy !== "projected") ||
          !isRecord(entry.id) ||
          entry.id.over !== "artifact-bytes/1" ||
          entry.id.alg !== "sha256" ||
          typeof entry.id.hex !== "string" ||
          !isHex64Lower(entry.id.hex)
        ) {
          return fail("invalid_artifact", referencedReceiptBytes1);
        }
        const eCopy = encodeCanonicalString(entry.copy);
        const eOver = encodeCanonicalString(entry.id.over);
        const eAlg = encodeCanonicalString(entry.id.alg);
        const eHex = encodeCanonicalString(entry.id.hex);
        if (eCopy === null || eOver === null || eAlg === null || eHex === null) return fail("unpaired_surrogate", referencedReceiptBytes1);
        const text = `{"kind":"artifact","source":${eSource},"unit":${eUnit},"copy":${eCopy},"id":{"over":${eOver},"alg":${eAlg},"hex":${eHex}}}`;
        encodedEntries.push({ text, bytes: Buffer.from(text, "utf8") });
      } else if (kind === "defect") {
        if (entry.code !== "unavailable" && entry.code !== "invalid") {
          return fail("invalid_defect", referencedReceiptBytes1);
        }
        const eCode = encodeCanonicalString(entry.code);
        if (eCode === null) return fail("unpaired_surrogate", referencedReceiptBytes1);
        const text = `{"kind":"defect","source":${eSource},"unit":${eUnit},"code":${eCode}}`;
        encodedEntries.push({ text, bytes: Buffer.from(text, "utf8") });
      } else {
        return fail("invalid_kind", referencedReceiptBytes1);
      }
    } else if (origin === "sidecar") {
      const observed =
        typeof source === "string" && typeof entry.receipt_unit === "string"
          ? sidecarOutcomes.get(`${source}\0${entry.receipt_unit}`)
          : undefined;
      // A resolved sidecar does not enter the manifest (contracts Table 3).
      if (observed === "resolved" || (observed === undefined && sidecarResolved)) continue;
      if (observed === "path_missing") return fail("sidecar_path_missing", referencedReceiptBytes1);
      if (observed === "path_empty") return fail("sidecar_path_empty", referencedReceiptBytes1);
      if (observed === "path_not_string") return fail("sidecar_path_not_string", referencedReceiptBytes1);
      if (observed === "path_escapes") return fail("sidecar_path_escapes", referencedReceiptBytes1);
      if (observed === "unavailable" || observed === "invalid") entry.code = observed;
      if (
        kind !== "defect" ||
        typeof entry.receipt_unit !== "string" ||
        entry.receipt_unit.length === 0 ||
        (entry.code !== "unavailable" && entry.code !== "invalid")
      ) {
        return fail("invalid_sidecar_defect", referencedReceiptBytes1);
      }
      if (entry.unit_state === "missing" || (entry.unit === undefined && entry.unit_state !== "not_string")) {
        return fail("sidecar_path_missing", referencedReceiptBytes1);
      }
      if (entry.unit_state === "not_string" || typeof entry.unit !== "string") {
        return fail("sidecar_path_not_string", referencedReceiptBytes1);
      }
      if (entry.unit_state === "empty" || entry.unit === "") {
        return fail("sidecar_path_empty", referencedReceiptBytes1);
      }
      if (!isValidRelativeSidecarPath(entry.unit)) {
        return fail("sidecar_path_escapes", referencedReceiptBytes1);
      }
      sidecarReceiptRefs.push(JSON.stringify([source, entry.receipt_unit]));
      const dedupKey = JSON.stringify([source, entry.receipt_unit, entry.unit, entry.code]);
      if (seenSidecars.has(dedupKey)) continue;
      seenSidecars.add(dedupKey);

      const eSource = encodeCanonicalString(source);
      const eReceiptUnit = encodeCanonicalString(entry.receipt_unit);
      const eUnit = encodeCanonicalString(entry.unit);
      const eCode = encodeCanonicalString(entry.code);
      if (eSource === null || eReceiptUnit === null || eUnit === null || eCode === null) {
        return fail("unpaired_surrogate", referencedReceiptBytes1);
      }
      const text = `{"kind":"defect","source":${eSource},"receipt_unit":${eReceiptUnit},"unit":${eUnit},"code":${eCode}}`;
      encodedEntries.push({ text, bytes: Buffer.from(text, "utf8") });
    } else {
      return fail("invalid_origin", referencedReceiptBytes1);
    }
  }

  for (const requiredPair of expectedInventoryPairs) {
    if (!coveredInventoryPairs.has(requiredPair)) {
      return fail("inventory_unit_unopened", referencedReceiptBytes1);
    }
  }
  for (const ref of sidecarReceiptRefs) {
    if (!receiptPairs.has(ref)) {
      return fail("unknown_sidecar_receipt", referencedReceiptBytes1);
    }
  }

  // Rule 5: sort ascending by unsigned UTF-8 bytes.
  encodedEntries.sort((a, b) => compareUnsignedBytes(a.bytes, b.bytes));

  // Rule 6: identical encoded entry bytes prevent building a manifest.
  for (let i = 1; i < encodedEntries.length; i++) {
    const prev = encodedEntries[i - 1];
    const curr = encodedEntries[i];
    if (prev && curr && compareUnsignedBytes(prev.bytes, curr.bytes) === 0) {
      return fail("duplicate_entry_bytes", referencedReceiptBytes1);
    }
  }

  const eInv = encodeCanonicalString(inventory);
  const eStab = encodeCanonicalString(stable);
  if (eInv === null || eStab === null) return fail("unpaired_surrogate", referencedReceiptBytes1);

  const manifestText =
    `{"manifest":"evidence-set/1","sources":[${encodedSources.map((s) => s.text).join(",")}],` +
    `"inventory":${eInv},"stable":${eStab},"entries":[${encodedEntries.map((e) => e.text).join(",")}]}`;
  const manifestBytes = Buffer.from(manifestText, "utf8");
  const digest = domainHashHex("evidence-set/1", manifestBytes);

  const out: Record<string, unknown> = {
    built: true,
    reason: null,
    manifest_bytes: manifestText,
    evidence_set_1_hex: digest,
    lens_identity_disclosing: "identified",
    lens_identity_withholding: "withheld",
  };
  if (referencedReceiptBytes1 !== undefined) out.receipt_bytes_1 = referencedReceiptBytes1;
  return out;
}

function parseArgs(argv: string[]): OracleOptions {
  const defaultCorpus = resolve(dirname(import.meta.path), "..");
  let mode: OracleOptions["mode"] = "all";
  let targetFile: string | null = null;
  let corpusDir = defaultCorpus;
  let catalog: CatalogName = "default";
  let maxDepth: number | null = null;
  let allowUnboundedNumbers = true;
  let allowLoneSurrogates = true;

  let i = 0;
  if (argv[0] === "receipts" || argv[0] === "manifests" || argv[0] === "all") {
    mode = argv[0];
    i = 1;
  } else if (argv[0] === "assess-file") {
    const fileArg = argv[1];
    if (!fileArg) throw new Error("assess-file requires a file path");
    mode = "assess-file";
    targetFile = resolve(fileArg);
    i = 2;
  }
  while (i < argv.length) {
    const arg = argv[i];
    if (arg === "--corpus") {
      const val = argv[i + 1];
      if (!val) throw new Error("--corpus requires a path");
      corpusDir = resolve(val);
      i += 2;
    } else if (arg === "--catalog") {
      const val = argv[i + 1];
      if (val !== "default" && val !== "with-9.9.9") throw new Error(`unknown --catalog ${val ?? ""}`);
      catalog = val;
      i += 2;
    } else if (arg === "--max-depth") {
      const val = argv[i + 1];
      if (!val || !/^[1-9][0-9]*$/.test(val)) throw new Error("--max-depth requires a positive integer");
      maxDepth = Number(val);
      i += 2;
    } else if (arg === "--no-unbounded-numbers") {
      allowUnboundedNumbers = false;
      i += 1;
    } else if (arg === "--no-lone-surrogates") {
      allowLoneSurrogates = false;
      i += 1;
    } else {
      throw new Error(`unknown argument: ${arg ?? ""}`);
    }
  }
  return { mode, targetFile, corpusDir, catalog, maxDepth, allowUnboundedNumbers, allowLoneSurrogates };
}

function main(): void {
  const opts = parseArgs(process.argv.slice(2));

  if (opts.mode === "assess-file" && opts.targetFile !== null) {
    const result = assessReceiptFile(opts.targetFile, opts, null);
    process.stdout.write(`${JSON.stringify({ oracle: "typescript", name: "file", ...result })}\n`);
    return;
  }

  if (opts.mode === "receipts" || opts.mode === "all") {
    const lines = readFileSync(join(opts.corpusDir, "receipt-vectors.jsonl"), "utf8").trim().split("\n");
    for (const line of lines) {
      const parsed: unknown = JSON.parse(line);
      if (!isRecord(parsed) || typeof parsed.name !== "string" || typeof parsed.file !== "string") {
        throw new Error("malformed receipt vector row");
      }
      const expectedCommitment = typeof parsed.expected_commitment === "string" ? parsed.expected_commitment : null;
      const result = assessReceiptFile(join(opts.corpusDir, parsed.file), opts, expectedCommitment);
      process.stdout.write(`${JSON.stringify({ oracle: "typescript", name: parsed.name, ...result })}\n`);
    }
  }

  if (opts.mode === "manifests" || opts.mode === "all") {
    const lines = readFileSync(join(opts.corpusDir, "manifest-vectors.jsonl"), "utf8").trim().split("\n");
    for (const line of lines) {
      const parsed: unknown = JSON.parse(line);
      if (!isRecord(parsed) || typeof parsed.name !== "string" || !isRecord(parsed.input)) {
        throw new Error("malformed manifest vector row");
      }
      const result = evaluateManifestVector(parsed.input, opts);
      process.stdout.write(`${JSON.stringify({ oracle: "typescript", name: parsed.name, ...result })}\n`);
    }
  }
}

main();

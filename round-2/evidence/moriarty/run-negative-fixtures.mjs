// Re-validate every shipped negative fixture; flag any that pass Ajv.
import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../tree");

function isSha256(text) {
  if (text.length !== 64) return false;
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    if (!((c >= 0x30 && c <= 0x39) || (c >= 0x61 && c <= 0x66))) return false;
  }
  return true;
}
function isAbsolutePath(text) {
  return text.startsWith("/");
}
function isRelativePath(text) {
  if (text.length === 0 || text.startsWith("/")) return false;
  for (const ch of text) {
    const cp = ch.codePointAt(0);
    if (cp !== undefined && cp < 0x20) return false;
  }
  for (const seg of text.split("/")) {
    if (seg === "" || seg === "." || seg === "..") return false;
  }
  return true;
}
function isCode(text) {
  const segments = text.split(".");
  if (segments.length < 2) return false;
  for (const seg of segments) {
    if (seg.length === 0) return false;
    for (let i = 0; i < seg.length; i++) {
      const c = seg.charCodeAt(i);
      if (!((c >= 0x61 && c <= 0x7a) || (c >= 0x30 && c <= 0x39) || c === 0x5f)) return false;
    }
  }
  return true;
}
function isStartupCode(text) {
  return isCode(text) && text.split(".")[0] === "startup";
}
function isSemver(text) {
  const segments = text.split(".");
  if (segments.length !== 3) return false;
  for (const seg of segments) {
    if (seg.length === 0) return false;
    if (seg.length > 1 && seg[0] === "0") return false;
    for (let i = 0; i < seg.length; i++) {
      const c = seg.charCodeAt(i);
      if (c < 0x30 || c > 0x39) return false;
    }
  }
  return true;
}
function isJsonPointer(text) {
  if (text.length === 0) return true;
  if (!text.startsWith("/")) return false;
  for (let i = 0; i < text.length; i++) {
    if (text[i] === "~") {
      const next = text[i + 1];
      if (next !== "0" && next !== "1") return false;
      i++;
    }
  }
  return true;
}

const formats = {
  "parley-vous-sha256": isSha256,
  "parley-vous-code": isCode,
  "parley-vous-startup-code": isStartupCode,
  "parley-vous-semver": isSemver,
  "parley-vous-absolute-path": isAbsolutePath,
  "parley-vous-relative-path": isRelativePath,
  "json-pointer": isJsonPointer,
};

const specs = [
  ["parley_runner.started", "runner/fixtures/started.negative.jsonl"],
  ["parley_runner.artifact", "runner/fixtures/artifact.negative.jsonl"],
  ["parley_runner.completed", "runner/fixtures/completed.negative.jsonl"],
];

function loadJsonl(path) {
  return readFileSync(resolve(ROOT, path), "utf8")
    .split("\n")
    .filter((l) => l.trim())
    .map((l) => JSON.parse(l));
}

const ajv = new Ajv2020({ strict: true, allErrors: true });
for (const [n, fn] of Object.entries(formats)) ajv.addFormat(n, fn);

const leaks = [];
for (const [schemaName, fixturePath] of specs) {
  const doc = JSON.parse(
    readFileSync(resolve(ROOT, `runner/schemas/${schemaName}.schema.json`), "utf8"),
  );
  const validate = ajv.compile(doc);
  for (const fx of loadJsonl(fixturePath)) {
    if (validate(fx.record)) {
      leaks.push({ schema: schemaName, name: fx.name, oracle: fx.oracle });
    }
  }
}

console.log(JSON.stringify({ negative_leaks: leaks, count: leaks.length }, null, 2));
process.exit(leaks.length > 0 ? 1 : 0);
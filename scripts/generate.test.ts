// The generated schemas are fresh (flyingrobots/parley-vous#119). The SDL, spec/parley-vous.graphql,
// is the source (spec §4.4); `bun run generate` turns it into schemas/*.schema.json and the bundle
// under generated/ inside a hermetic Docker image, and records what it generated in
// generated/manifest.json. This file holds two things to account.
//
// 1. The cheap freshness check, which needs no Docker and is what `bun test` runs: the SDL, the
//    Dockerfile, the generator versions in package.json, every generated file and the bundle must
//    be the ones the manifest recorded. Editing the SDL without regenerating fails here.
// 2. The comparison that CI runs after a real generation (`bun run generate:check`): the files the
//    image produced must equal the committed ones byte for byte. Its logic is exercised here on
//    directories, with no Docker.
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import { schemaFiles } from "./check-examples.ts";
import { BRIDGE_MODULES, BRIDGE_SCHEMAS, BRIDGE_SDL, BUNDLE, CORE_DATA, DOCKERFILE, IMAGE_BRIDGE_SCHEMAS, IMAGE_MESSAGES, IMAGE_MESSAGES_PY, IMAGE_MESSAGES_TS, MANIFEST, MESSAGES, MESSAGES_PY, MESSAGES_TS, OUTPUT_SCHEMA, WESLEY_TARGET_CARGO, WESLEY_TARGET_VOCAB, checkFresh, compareOutput, extractDockerfileDigests, readConfig, readContracts, run, stamp, type Problem } from "./generate.ts";
import { readSchemaText, sameJsonValue } from "./json-value.ts";

const tmps: string[] = [];

/** A copy of the files the check reads, to break one at a time. */
function fixture(): string {
  const root = mkdtempSync(join(tmpdir(), "parley-generate-"));
  tmps.push(root);
  for (const p of ["package.json", "spec/parley-vous.graphql", BRIDGE_SDL, DOCKERFILE, WESLEY_TARGET_CARGO, WESLEY_TARGET_VOCAB, "schemas", "generated", CORE_DATA, MESSAGES, MESSAGES_TS, MESSAGES_PY, ...BRIDGE_MODULES.map((m) => m.path)]) {
    mkdirSync(join(root, p, ".."), { recursive: true });
    cpSync(p, join(root, p), { recursive: true });
  }
  return root;
}
/** What the image would write: the committed files, in the image's layout. */
function imageOut(): string {
  const out = mkdtempSync(join(tmpdir(), "parley-generate-out-"));
  tmps.push(out);
  mkdirSync(join(out, "schemas"));
  mkdirSync(join(out, "generated"));
  for (const f of readdirSync("schemas")) if (f.endsWith(".schema.json")) cpSync(join("schemas", f), join(out, "schemas", f));
  cpSync(BUNDLE, join(out, "generated/parley-vous.schema.json"));
  cpSync(MESSAGES, join(out, IMAGE_MESSAGES));
  cpSync(MESSAGES_TS, join(out, IMAGE_MESSAGES_TS));
  cpSync(MESSAGES_PY, join(out, IMAGE_MESSAGES_PY));
  bridgeImage(out);
  return out;
}
/** The bridge's outputs, copied from the committed files into an image's layout under `out`. */
function bridgeImage(out: string): void {
  mkdirSync(join(out, IMAGE_BRIDGE_SCHEMAS), { recursive: true });
  for (const f of readdirSync(BRIDGE_SCHEMAS)) cpSync(join(BRIDGE_SCHEMAS, f), join(out, IMAGE_BRIDGE_SCHEMAS, f));
  for (const m of BRIDGE_MODULES) cpSync(m.path, join(out, m.image));
}
const codes = (ps: Problem[]) => ps.map((p) => p.code).sort();
const sdlPath = (root: string) => join(root, "spec/parley-vous.graphql");

describe("the committed generated files are fresh (what bun test runs)", () => {
  test("the repository's own generated files match the manifest", () => {
    expect(checkFresh(".")).toEqual([]);
  });

  test("calibration: editing the SDL without regenerating fails, naming the SDL", () => {
    const root = fixture();
    const sdl = readFileSync(sdlPath(root), "utf8");
    expect(checkFresh(root)).toEqual([]);
    writeFileSync(sdlPath(root), sdl + "\n# an edit that changes no schema\n", "utf8");
    const problems = checkFresh(root);
    expect(codes(problems)).toEqual(["sdl.stale"]);
    expect(problems[0]!.problem).toContain("bun run generate");
  });

  // The TypeScript and Python modules the packages consume (flyingrobots/parley-vous#310, #120, #121).
  for (const [key, path, image] of [["typescript", MESSAGES_TS, IMAGE_MESSAGES_TS], ["python", MESSAGES_PY, IMAGE_MESSAGES_PY]] as const) {
    test(`the generated ${key} module edited by hand, or gone, fails the cheap check, naming the file`, () => {
      const root = fixture();
      const f = join(root, path);
      writeFileSync(f, readFileSync(f, "utf8") + "\n# edited by hand\n", "utf8");
      const ps = checkFresh(root);
      expect(codes(ps)).toEqual([`${key}.stale`]);
      expect(ps[0]!.path).toBe(path);
      const gone = fixture();
      require("node:fs").unlinkSync(join(gone, path));
      const missing = checkFresh(gone);
      expect(codes(missing)).toEqual([`${key}.missing`]);
      expect(missing[0]!.path).toBe(path);
      const emptied = fixture();
      writeFileSync(join(emptied, path), "");
      expect(codes(checkFresh(emptied))).toEqual([`${key}.stale`]);
      const noManifestEntry = fixture();
      const m = JSON.parse(readFileSync(join(noManifestEntry, MANIFEST), "utf8"));
      delete m[key];
      writeFileSync(join(noManifestEntry, MANIFEST), JSON.stringify(m));
      expect(codes(checkFresh(noManifestEntry))).toEqual(["manifest.unreadable"]);
    });
    test(`the image's ${key} module that differs, is not committed, or is not written is reported by the Docker comparison`, () => {
      const out = imageOut();
      writeFileSync(join(out, image), readFileSync(join(out, image), "utf8") + "\n# changed\n");
      expect(compareOutput(".", out).map((p) => `${p.code} ${p.path}`)).toEqual([`output.differs ${path}`]);
      const none = imageOut();
      require("node:fs").unlinkSync(join(none, image));
      expect(compareOutput(".", none).map((p) => `${p.code} ${p.path}`)).toEqual([`output.missing ${path}`]);
      const r = fixture();
      require("node:fs").unlinkSync(join(r, path));
      expect(compareOutput(r, imageOut()).map((p) => `${p.code} ${p.path}`)).toEqual([`output.unrecorded ${path}`]);
    });
  }

  test("a generated schema edited by hand fails, naming the file", () => {
    const root = fixture();
    const f = join(root, "schemas/parley-vous.end.schema.json");
    writeFileSync(f, readFileSync(f, "utf8").replace("POSIX time", "Unix time"), "utf8");
    const ps = checkFresh(root);
    expect(codes(ps)).toEqual(["schema.stale"]);
    expect(ps[0]!.path).toBe("schemas/parley-vous.end.schema.json");
  });

  test("a schema file the manifest does not record, and one it records that is gone, both fail", () => {
    const root = fixture();
    writeFileSync(join(root, "schemas/parley-vous.extra.schema.json"), "{}\n", "utf8");
    expect(codes(checkFresh(root))).toEqual(["schema.unrecorded"]);
    const root2 = fixture();
    unlinkSync(join(root2, "schemas/parley-vous.page.schema.json"));
    const ps = checkFresh(root2);
    expect(ps.map((p) => `${p.code} ${p.path}`)).toEqual(["schema.missing schemas/parley-vous.page.schema.json"]);
  });

  test("the bundle edited by hand fails, and a bundle carrying a root $id is refused", () => {
    const root = fixture();
    const b = join(root, BUNDLE);
    const text = readFileSync(b, "utf8");
    writeFileSync(b, text.replace("{", `{"$id": "https://flyingrobots.dev/parley-vous/schemas/bundle",`), "utf8");
    expect(codes(checkFresh(root))).toEqual(["bundle.root_id", "bundle.stale"]);
  });

  test("the generated Rust module edited by hand fails, naming the file", () => {
    const root = fixture();
    const f = join(root, MESSAGES);
    writeFileSync(f, readFileSync(f, "utf8").replace("pub struct End ", "pub struct Ended "), "utf8");
    const ps = checkFresh(root);
    expect(ps.map((p) => `${p.code} ${p.path}`)).toEqual([`messages.stale ${MESSAGES}`]);
    expect(ps[0]!.problem).toContain("bun run generate");
  });

  test("the generated Rust module gone fails", () => {
    const root = fixture();
    unlinkSync(join(root, MESSAGES));
    expect(checkFresh(root).map((p) => `${p.code} ${p.path}`)).toEqual([`messages.missing ${MESSAGES}`]);
  });

  test("a different generator version in package.json fails until the files are regenerated", () => {
    const root = fixture();
    const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
    pkg.config.wesleyParleyVous = "0.1.0-alpha.99";
    writeFileSync(join(root, "package.json"), JSON.stringify(pkg, null, 2));
    expect(codes(checkFresh(root))).toEqual(["generator.stale"]);
  });

  test("a changed Dockerfile fails: the pipeline that made the files is not the one committed", () => {
    const root = fixture();
    const d = join(root, "spec/generate/Dockerfile");
    writeFileSync(d, readFileSync(d, "utf8") + "\n# changed\n", "utf8");
    expect(codes(checkFresh(root))).toEqual(["dockerfile.stale"]);
  });

  test("the manifest records pinned Dockerfile digests and Wesley contract versions", () => {
    const m = JSON.parse(readFileSync(MANIFEST, "utf8"));
    const dfDigests = extractDockerfileDigests(readFileSync(DOCKERFILE));
    const contracts = readContracts(".");
    expect(m.dockerfile.baseImageDigest).toBe(dfDigests.baseImageDigest);
    expect(m.dockerfile.buildkitFrontendDigest).toBe(dfDigests.buildkitFrontendDigest);
    expect(m.dockerfile.baseImageDigest).toMatch(/^sha256:[0-9a-f]{64}$/);
    expect(m.dockerfile.buildkitFrontendDigest).toMatch(/^sha256:[0-9a-f]{64}$/);
    expect(m.contracts).toEqual(contracts);
    expect(m.contracts.irVersion).toMatch(/^\d+\.\d+\.\d+/);
    expect(m.contracts.wesleyCore).toMatch(/^\d+\.\d+\.\d+/);
    expect(m.contracts.targetVersion).toMatch(/^\d+\.\d+\.\d+/);
  });

  test("extractDockerfileDigests refuses unpinned or mismatched digests", () => {
    const df = readFileSync(DOCKERFILE, "utf8");
    expect(() => extractDockerfileDigests(Buffer.from(df.replace(/^# syntax=.*\n/, "# syntax=docker/dockerfile:1.7\n")))).toThrow(/frontend digest/);
    expect(() => extractDockerfileDigests(Buffer.from(df.replace(/rust@sha256:[0-9a-f]{64}/g, "rust:1")))).toThrow(/not pinned by digest/);
    const other = "sha256:" + "0".repeat(64);
    expect(() => extractDockerfileDigests(Buffer.from(df.replace(/FROM rust@sha256:[0-9a-f]{64} AS generate/, `FROM rust@${other} AS generate`)))).toThrow(/exactly one pinned base image digest/);
  });

  test("tampering with pinned Dockerfile digests or contract versions in the manifest fails", () => {
    const root1 = fixture();
    const m1 = JSON.parse(readFileSync(join(root1, MANIFEST), "utf8"));
    m1.dockerfile.baseImageDigest = "sha256:" + "0".repeat(64);
    writeFileSync(join(root1, MANIFEST), JSON.stringify(m1));
    expect(codes(checkFresh(root1))).toEqual(["dockerfile.digest.stale"]);

    const root2 = fixture();
    const m2 = JSON.parse(readFileSync(join(root2, MANIFEST), "utf8"));
    m2.contracts.irVersion = "9.9.9";
    writeFileSync(join(root2, MANIFEST), JSON.stringify(m2));
    expect(codes(checkFresh(root2))).toEqual(["contracts.stale"]);
  });

  test("negative control: same-length single-byte flip fails generate:check and leaves the tree untouched", () => {
    const snapshot = (dir: string): Record<string, string> => {
      const out: Record<string, string> = {};
      const walk = (rel: string) => {
        for (const e of readdirSync(join(dir, rel), { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
          const p = rel ? `${rel}/${e.name}` : e.name;
          if (e.isDirectory()) walk(p);
          else out[p] = readFileSync(join(dir, p)).toString("hex");
        }
      };
      walk("");
      return out;
    };
    for (const [target, expectedCode] of [
      ["schemas/parley-vous.end.schema.json", "schema.stale"],
      [MESSAGES_TS, "typescript.stale"],
    ] as const) {
      const root = fixture();
      const file = join(root, target);
      const original = readFileSync(file);
      const mutated = Buffer.from(original);
      const flipIdx = mutated.indexOf(Buffer.from("e"));
      expect(flipIdx).toBeGreaterThanOrEqual(0);
      mutated[flipIdx] = mutated[flipIdx]! ^ 0x01;
      expect(mutated.byteLength).toBe(original.byteLength);
      expect(mutated.equals(original)).toBe(false);
      writeFileSync(file, mutated);
      const before = snapshot(root);
      const lines: (ReturnType<typeof stamp> & { ok?: boolean; problems?: Problem[] })[] = [];
      const exit = run(["--check", "--offline"], {
        root,
        image: () => { throw new Error("the image must not run"); },
        out: (l) => lines.push(l),
      });
      expect(exit).toBe(1);
      expect(lines).toHaveLength(1);
      expect(lines[0]!.ok).toBe(false);
      expect(codes(lines[0]!.problems ?? [])).toEqual([expectedCode]);
      expect(snapshot(root)).toEqual(before);
    }
  });

  test("no manifest fails", () => {
    const root = fixture();
    writeFileSync(join(root, MANIFEST), "", "utf8");
    expect(codes(checkFresh(root))).toEqual(["manifest.unreadable"]);
  });
});

describe("the bridge's generated files are fresh (flyingrobots/parley-vous#330)", () => {
  const SCHEMA = `${BRIDGE_SCHEMAS}/EmitRequest.schema.json`;
  test("calibration: editing the bridge SDL without regenerating fails, naming it", () => {
    const root = fixture();
    writeFileSync(join(root, BRIDGE_SDL), readFileSync(join(root, BRIDGE_SDL), "utf8") + "\n# an edit that changes no payload\n");
    const ps = checkFresh(root);
    expect(ps.map((p) => `${p.code} ${p.path}`)).toEqual([`bridge.sdl.stale ${BRIDGE_SDL}`]);
    expect(ps[0]!.problem).toContain("bun run generate");
  });
  test("the bridge SDL gone fails, naming it", () => {
    const root = fixture();
    unlinkSync(join(root, BRIDGE_SDL));
    expect(checkFresh(root).map((p) => `${p.code} ${p.path}`)).toEqual([`bridge.sdl.stale ${BRIDGE_SDL}`]);
  });
  for (const mod of BRIDGE_MODULES) {
    test(`the ${mod.label} edited by hand, or gone, fails the cheap check, naming the file`, () => {
      const edited = fixture();
      writeFileSync(join(edited, mod.path), readFileSync(join(edited, mod.path), "utf8") + "\n// edited by hand\n");
      expect(checkFresh(edited).map((p) => `${p.code} ${p.path}`)).toEqual([`bridge.${mod.key}.stale ${mod.path}`]);
      const gone = fixture();
      unlinkSync(join(gone, mod.path));
      expect(checkFresh(gone).map((p) => `${p.code} ${p.path}`)).toEqual([`bridge.${mod.key}.missing ${mod.path}`]);
    });
    test(`the image's ${mod.label} that differs, is not committed, or is not written is reported by the Docker comparison`, () => {
      const out = imageOut();
      writeFileSync(join(out, mod.image), readFileSync(join(out, mod.image), "utf8") + "\n// changed\n");
      expect(compareOutput(".", out).map((p) => `${p.code} ${p.path}`)).toEqual([`output.differs ${mod.path}`]);
      const none = imageOut();
      unlinkSync(join(none, mod.image));
      expect(compareOutput(".", none).map((p) => `${p.code} ${p.path}`)).toEqual([`output.missing ${mod.path}`]);
      const r = fixture();
      unlinkSync(join(r, mod.path));
      expect(compareOutput(r, imageOut()).map((p) => `${p.code} ${p.path}`)).toEqual([`output.unrecorded ${mod.path}`]);
    });
  }
  test("a payload schema edited by hand fails, naming the file", () => {
    const root = fixture();
    writeFileSync(join(root, SCHEMA), readFileSync(join(root, SCHEMA), "utf8").replace("record", "recorded"));
    expect(checkFresh(root).map((p) => `${p.code} ${p.path}`)).toEqual([`bridge.schema.stale ${SCHEMA}`]);
  });
  test("a payload schema the manifest does not record, and one it records that is gone, both fail", () => {
    const extra = fixture();
    writeFileSync(join(extra, BRIDGE_SCHEMAS, "Extra.schema.json"), "{}\n");
    expect(checkFresh(extra).map((p) => `${p.code} ${p.path}`)).toEqual([`bridge.schema.unrecorded ${BRIDGE_SCHEMAS}/Extra.schema.json`]);
    const gone = fixture();
    unlinkSync(join(gone, SCHEMA));
    expect(checkFresh(gone).map((p) => `${p.code} ${p.path}`)).toEqual([`bridge.schema.missing ${SCHEMA}`]);
  });
  test("a payload schema carrying an $id is refused: a payload has no identity", () => {
    const root = fixture();
    const text = readFileSync(join(root, SCHEMA), "utf8").replace("{", '{"$id": "https://flyingrobots.dev/parley-vous/bridge/EmitRequest",');
    writeFileSync(join(root, SCHEMA), text);
    expect(codes(checkFresh(root))).toEqual(["bridge.schema.id", "bridge.schema.stale"]);
  });
  test("a bridgeSetDigest that is not the digest of the payload schemas the manifest records fails", () => {
    const root = fixture();
    const m = JSON.parse(readFileSync(join(root, MANIFEST), "utf8"));
    m.bridge.bridgeSetDigest = "0".repeat(64);
    writeFileSync(join(root, MANIFEST), JSON.stringify(m));
    expect(codes(checkFresh(root))).toEqual(["bridge.set_digest"]);
  });
  test("a manifest with no bridge section is unreadable", () => {
    const root = fixture();
    const m = JSON.parse(readFileSync(join(root, MANIFEST), "utf8"));
    delete m.bridge;
    writeFileSync(join(root, MANIFEST), JSON.stringify(m));
    expect(codes(checkFresh(root))).toEqual(["manifest.unreadable"]);
  });
  test("a payload schema the image writes differently, writes and is not committed, or no longer writes, fails the Docker comparison", () => {
    const out = imageOut();
    const made = join(out, IMAGE_BRIDGE_SCHEMAS, "EmitRequest.schema.json");
    writeFileSync(made, readFileSync(made, "utf8").replace("record", "recorded"));
    expect(compareOutput(".", out).map((p) => `${p.code} ${p.path}`)).toEqual([`output.differs ${SCHEMA}`]);
    const more = imageOut();
    writeFileSync(join(more, IMAGE_BRIDGE_SCHEMAS, "Extra.schema.json"), "{}\n");
    expect(compareOutput(".", more).map((p) => `${p.code} ${p.path}`)).toEqual([`output.unrecorded ${BRIDGE_SCHEMAS}/Extra.schema.json`]);
    const fewer = imageOut();
    unlinkSync(join(fewer, IMAGE_BRIDGE_SCHEMAS, "EmitRequest.schema.json"));
    expect(compareOutput(".", fewer).map((p) => `${p.code} ${p.path}`)).toEqual([`output.missing ${SCHEMA}`]);
  });
});

describe("the offline check reads a payload schema only inside the checkout (Codex round 1, finding 1)", () => {
  const SCHEMA = `${BRIDGE_SCHEMAS}/EmitRequest.schema.json`;
  /** A fixture whose manifest records `entry` in place of EmitRequest's schema, with the same digest. */
  const recording = (entry: string): string => {
    const root = fixture();
    const m = JSON.parse(readFileSync(join(root, MANIFEST), "utf8"));
    const digest = m.bridge.schemas[SCHEMA];
    delete m.bridge.schemas[SCHEMA];
    m.bridge.schemas[entry] = digest;
    writeFileSync(join(root, MANIFEST), JSON.stringify(m));
    return root;
  };
  const named = (ps: Problem[], code: string) => ps.filter((p) => p.code === code).map((p) => p.path);
  for (const entry of [
    `${BRIDGE_SCHEMAS}/../../package.json`,
    `${BRIDGE_SCHEMAS}/../bridge/EmitRequest.schema.json`,
    "/etc/hosts",
    `${BRIDGE_SCHEMAS}/sub/EmitRequest.schema.json`,
    `${BRIDGE_SCHEMAS}/EmitRequest.json`,
    `${BRIDGE_SCHEMAS}/.schema.json`,
    `${BRIDGE_SCHEMAS}/Emit-Request.schema.json`,
    "schemas/parley-vous.end.schema.json",
  ]) {
    test(`a manifest entry ${JSON.stringify(entry)} is refused by name, not read`, () => {
      const ps = checkFresh(recording(entry));
      expect(named(ps, "bridge.schema.path")).toEqual([entry]);
      expect(ps.filter((p) => p.path === entry).map((p) => p.code)).toEqual(["bridge.schema.path"]);
    });
  }
  test("a payload schema that is a symbolic link is refused, even to the same bytes", () => {
    const root = fixture();
    const outside = join(mkdtempSync(join(tmpdir(), "parley-bridge-link-")), "EmitRequest.schema.json");
    tmps.push(dirname(outside));
    cpSync(join(root, SCHEMA), outside);
    unlinkSync(join(root, SCHEMA));
    symlinkSync(outside, join(root, SCHEMA));
    expect(checkFresh(root).map((p) => `${p.code} ${p.path}`)).toEqual([`bridge.schema.not_regular ${SCHEMA}`]);
  });
  test("a payload schema reached through a linked generated/bridge is refused, even to the same bytes", () => {
    const root = fixture();
    const outside = mkdtempSync(join(tmpdir(), "parley-bridge-dir-"));
    tmps.push(outside);
    cpSync(join(root, BRIDGE_SCHEMAS), outside, { recursive: true });
    renameSync(join(root, BRIDGE_SCHEMAS), join(root, "generated/bridge-moved"));
    symlinkSync(outside, join(root, BRIDGE_SCHEMAS));
    const ps = checkFresh(root);
    expect(ps.length).toBeGreaterThan(0);
    expect(new Set(ps.map((p) => p.code))).toEqual(new Set(["bridge.schema.dir", "bridge.schema.not_regular"]));
  });
  test("a payload schema that is a directory is refused as not a regular file", () => {
    const root = fixture();
    unlinkSync(join(root, SCHEMA));
    mkdirSync(join(root, SCHEMA));
    expect(checkFresh(root).map((p) => `${p.code} ${p.path}`)).toEqual([`bridge.schema.not_regular ${SCHEMA}`]);
  });
  test("a payload schema that is a FIFO is refused without blocking the check", () => {
    const root = fixture();
    unlinkSync(join(root, SCHEMA));
    const made = spawnSync("mkfifo", [join(root, SCHEMA)]);
    expect(made.status, String(made.stderr)).toBe(0);
    // In a child with a deadline: a check that opened the FIFO would block forever, and a timeout is its failure.
    const child = spawnSync("bun", ["-e", `import { checkFresh } from ${JSON.stringify(join(process.cwd(), "scripts/generate.ts"))}; console.log(JSON.stringify(checkFresh(process.argv[1])))`, root], { encoding: "utf8", timeout: 10_000 });
    expect(child.signal, "the check blocked on the FIFO").toBeNull();
    expect(JSON.parse(child.stdout).map((p: Problem) => `${p.code} ${p.path}`)).toEqual([`bridge.schema.not_regular ${SCHEMA}`]);
   }, 30_000);
});

describe("the offline check reads a protocol schema only inside the checkout (flyingrobots/parley-vous#338)", () => {
  const SCHEMA = "schemas/parley-vous.end.schema.json";
  /** A fixture whose manifest records `entry` in place of the end schema, with the same digest. */
  const recording = (entry: string): string => {
    const root = fixture();
    const m = JSON.parse(readFileSync(join(root, MANIFEST), "utf8"));
    const digest = m.schemas[SCHEMA];
    delete m.schemas[SCHEMA];
    m.schemas[entry] = digest;
    writeFileSync(join(root, MANIFEST), JSON.stringify(m));
    return root;
  };
  const named = (ps: Problem[], code: string) => ps.filter((p) => p.code === code).map((p) => p.path);
  for (const entry of [
    "schemas/../package.json",
    "schemas/../schemas/parley-vous.end.schema.json",
    "/etc/hosts",
    "schemas/released/parley-vous.end/1.0.0.schema.json",
    "schemas/parley-vous.end.json",
    "schemas/.schema.json",
    "schemas/parley-vous..end.schema.json",
    "schemas/parley vous.end.schema.json",
    `${BRIDGE_SCHEMAS}/EmitRequest.schema.json`,
  ]) {
    test(`a manifest entry ${JSON.stringify(entry)} is refused by name, not read`, () => {
      const ps = checkFresh(recording(entry));
      expect(named(ps, "schema.path")).toEqual([entry]);
      expect(ps.filter((p) => p.path === entry).map((p) => p.code)).toEqual(["schema.path"]);
    });
  }
  test("a protocol schema that is a symbolic link is refused, even to the same bytes", () => {
    const root = fixture();
    const outside = join(mkdtempSync(join(tmpdir(), "parley-schema-link-")), "parley-vous.end.schema.json");
    tmps.push(dirname(outside));
    cpSync(join(root, SCHEMA), outside);
    unlinkSync(join(root, SCHEMA));
    symlinkSync(outside, join(root, SCHEMA));
    expect(checkFresh(root).map((p) => `${p.code} ${p.path}`)).toEqual([`schema.not_regular ${SCHEMA}`]);
  });
  test("a protocol schema reached through a linked schemas directory is refused, even to the same bytes", () => {
    const root = fixture();
    const outside = mkdtempSync(join(tmpdir(), "parley-schema-dir-"));
    tmps.push(outside);
    cpSync(join(root, "schemas"), outside, { recursive: true });
    renameSync(join(root, "schemas"), join(root, "schemas-moved"));
    symlinkSync(outside, join(root, "schemas"));
    const recorded = Object.keys(JSON.parse(readFileSync(join(root, MANIFEST), "utf8")).schemas).sort();
    const ps = checkFresh(root);
    // The directory and every recorded schema are refused by name, and nothing else is reported.
    expect(recorded.length).toBeGreaterThan(0);
    expect(ps.map((p) => `${p.code} ${p.path}`).sort()).toEqual(["schema.dir schemas", ...recorded.map((p) => `schema.not_regular ${p}`)].sort());
  });
  test("a protocol schema that is a directory is refused as not a regular file", () => {
    const root = fixture();
    unlinkSync(join(root, SCHEMA));
    mkdirSync(join(root, SCHEMA));
    expect(checkFresh(root).map((p) => `${p.code} ${p.path}`)).toEqual([`schema.not_regular ${SCHEMA}`]);
  });
  test("a protocol schema that is a FIFO is refused without blocking the check", () => {
    const root = fixture();
    unlinkSync(join(root, SCHEMA));
    const made = spawnSync("mkfifo", [join(root, SCHEMA)]);
    expect(made.status, String(made.stderr)).toBe(0);
    // In a child with a deadline: a check that opened the FIFO would block forever, and a timeout is its failure.
    const child = spawnSync("bun", ["-e", `import { checkFresh } from ${JSON.stringify(join(process.cwd(), "scripts/generate.ts"))}; console.log(JSON.stringify(checkFresh(process.argv[1])))`, root], { encoding: "utf8", timeout: 10_000 });
    expect(child.signal, "the check blocked on the FIFO").toBeNull();
    expect(JSON.parse(child.stdout).map((p: Problem) => `${p.code} ${p.path}`)).toEqual([`schema.not_regular ${SCHEMA}`]);
  }, 30_000);
});

describe("the offline check lists a schema directory only when it is a real directory inside the checkout (PR #343, Codex round 1)", () => {
  for (const { dir, code } of [{ dir: "schemas", code: "schema" }, { dir: BRIDGE_SCHEMAS, code: "bridge.schema" }]) {
    test(`${dir} linked to an outside directory is refused by name, and nothing in it is listed`, () => {
      const root = fixture();
      const outside = mkdtempSync(join(tmpdir(), "parley-schema-outside-"));
      tmps.push(outside);
      cpSync(join(root, dir), outside, { recursive: true });
      writeFileSync(join(outside, "secret-name.schema.json"), "{}\n");
      renameSync(join(root, dir), join(root, `${dir}-moved`));
      symlinkSync(outside, join(root, dir));
      const ps = checkFresh(root);
      expect(JSON.stringify(ps)).not.toContain("secret-name");
      expect(ps.filter((p) => p.code === `${code}.dir`).map((p) => p.path)).toEqual([dir]);
    });
    test(`${dir} linked to a regular file is refused by name, and the check does not throw`, () => {
      const root = fixture();
      const outside = join(mkdtempSync(join(tmpdir(), "parley-schema-file-")), "file");
      tmps.push(dirname(outside));
      writeFileSync(outside, "{}\n");
      renameSync(join(root, dir), join(root, `${dir}-moved`));
      symlinkSync(outside, join(root, dir));
      expect(checkFresh(root).filter((p) => p.code === `${code}.dir`).map((p) => p.path)).toEqual([dir]);
    });
    test(`${dir} that is a regular file is refused by name, and the check does not throw`, () => {
      const root = fixture();
      renameSync(join(root, dir), join(root, `${dir}-moved`));
      writeFileSync(join(root, dir), "{}\n");
      expect(checkFresh(root).filter((p) => p.code === `${code}.dir`).map((p) => p.path)).toEqual([dir]);
    });
  }
});

describe("the Docker comparison lists a schema directory only when it is a real directory inside the checkout (flyingrobots/parley-vous#347)", () => {
  for (const { dir, image, code } of [{ dir: "schemas", image: "schemas", code: "schema" }, { dir: BRIDGE_SCHEMAS, image: IMAGE_BRIDGE_SCHEMAS, code: "bridge.schema" }]) {
    /** The committed paths of the schemas the image wrote into this directory. */
    const generated = (out: string) => readdirSync(join(out, image)).filter((f) => f.endsWith(".schema.json")).map((f) => `${dir}/${f}`).sort();
    test(`${dir} linked to an outside directory is refused by name, and nothing in it is listed`, () => {
      const root = fixture();
      const out = imageOut();
      const outside = mkdtempSync(join(tmpdir(), "parley-compare-outside-"));
      tmps.push(outside);
      cpSync(join(root, dir), outside, { recursive: true });
      writeFileSync(join(outside, "secret-name.schema.json"), "{}\n");
      renameSync(join(root, dir), join(root, `${dir}-moved`));
      symlinkSync(outside, join(root, dir));
      const ps = compareOutput(root, out);
      expect(JSON.stringify(ps)).not.toContain("secret-name");
      // Spec of the refusal (issue #347): the directory is refused by name, and each schema the image wrote there is not read through the link.
      expect(generated(out).length).toBeGreaterThan(0);
      expect(ps.map((p) => `${p.code} ${p.path}`).sort()).toEqual([`${code}.dir ${dir}`, ...generated(out).map((p) => `${code}.not_regular ${p}`)].sort());
    });
    test(`${dir} linked to a regular file is refused by name, and the comparison does not throw`, () => {
      const root = fixture();
      const outside = join(mkdtempSync(join(tmpdir(), "parley-compare-file-")), "file");
      tmps.push(dirname(outside));
      writeFileSync(outside, "{}\n");
      renameSync(join(root, dir), join(root, `${dir}-moved`));
      symlinkSync(outside, join(root, dir));
      expect(compareOutput(root, imageOut()).filter((p) => p.code === `${code}.dir`).map((p) => p.path)).toEqual([dir]);
    });
    test(`${dir} that is a regular file is refused by name, and the comparison does not throw`, () => {
      const root = fixture();
      renameSync(join(root, dir), join(root, `${dir}-moved`));
      writeFileSync(join(root, dir), "{}\n");
      expect(compareOutput(root, imageOut()).filter((p) => p.code === `${code}.dir`).map((p) => p.path)).toEqual([dir]);
    });
    test(`a committed schema in ${dir} that is a symbolic link is refused, even to the same bytes`, () => {
      const root = fixture();
      const out = imageOut();
      const entry = generated(out)[0]!;
      const outside = join(mkdtempSync(join(tmpdir(), "parley-compare-link-")), "linked.schema.json");
      tmps.push(dirname(outside));
      cpSync(join(root, entry), outside);
      unlinkSync(join(root, entry));
      symlinkSync(outside, join(root, entry));
      expect(compareOutput(root, out).map((p) => `${p.code} ${p.path}`)).toEqual([`${code}.not_regular ${entry}`]);
    });
  }
});

describe("the bundle is packaging, not a schema identity", () => {
  const bundle = JSON.parse(readFileSync(BUNDLE, "utf8"));
  // Non-message payload schemas (`@parley_vous_payload`, e.g. EvidenceManifest.schema.json)
  // live under schemas/ without `$id` and are not message schemas embedded in the bundle.
  const messageSchemaFiles = (dir = "schemas") =>
    schemaFiles(dir).filter(
      (p) =>
        dirname(relative(dir, p)) === "." &&
        typeof (JSON.parse(readFileSync(p, "utf8")) as { $id?: unknown }).$id === "string",
    );
  test("it has no $id of its own, and no version", () => {
    expect(bundle.$id).toBeUndefined();
    expect(bundle.version).toBeUndefined();
  });
  test("no check counts it as a message schema: it is not among the schema files", () => {
    expect(schemaFiles("schemas").some((p) => p.includes("bundle") || p === BUNDLE)).toBe(false);
    expect(messageSchemaFiles().filter((p) => !p.startsWith("schemas/released/"))).toHaveLength(21);
  });
  test("adding an unrelated released snapshot does not change the top-level message inventory", () => {
    const root = fixture();
    const schemasDir = join(root, "schemas");
    const releasedDir = join(schemasDir, "released", "parley-vous.unrelated");
    mkdirSync(releasedDir, { recursive: true });
    writeFileSync(
      join(releasedDir, "1.0.0.schema.json"),
      JSON.stringify({ $id: "https://flyingrobots.dev/parley-vous/schemas/parley-vous.unrelated/1.0.0" }),
      "utf8",
    );
    expect(messageSchemaFiles(schemasDir)).toHaveLength(21);
    expect(messageSchemaFiles(schemasDir).map((p) => relative(schemasDir, p))).toEqual(
      messageSchemaFiles("schemas").map((p) => relative("schemas", p)),
    );
  });
  test("it embeds each message schema, unchanged, under its id", () => {
    const files = messageSchemaFiles();
    expect(Object.keys(bundle.$defs).sort()).toEqual(files.map((p) => p.replace(/^schemas\//, "").replace(/\.schema\.json$/, "")).sort());
    for (const p of files) {
      const id = p.replace(/^schemas\//, "").replace(/\.schema\.json$/, "");
      const a = readSchemaText(readFileSync(p, "utf8")), b = readSchemaText(JSON.stringify(bundle.$defs[id]));
      expect(a.ok && b.ok && sameJsonValue(a.ok && a.value, b.ok && b.value)).toBe(true);
    }
  });
  test("the manifest pins it to the set of schemas it was generated from, and gives it no version", () => {
    const m = JSON.parse(readFileSync(MANIFEST, "utf8"));
    expect(m.bundle.schemaSetDigest).toMatch(/^[0-9a-f]{64}$/);
    expect(m.bundle.version).toBeUndefined();
    expect(m.bundle.sha256).toMatch(/^[0-9a-f]{64}$/);
  });
});

describe("the generated schemas are the hand-written ones as JSON values (rule (A))", () => {
  // The values the hand-written files stated when generation replaced them, as the JSON text of a
  // digest of each: the check that the swap changed no value was made once, against the commit
  // before, and is recorded in the pull request. Here, only that each file is a single exact value.
  test("every top-level schema states one exact value", () => {
    for (const p of schemaFiles("schemas")) expect(readSchemaText(readFileSync(p, "utf8")).ok).toBe(true);
  });
});

describe("the comparison CI runs after a real generation", () => {
  /** What the image would write: the committed files, in the image's layout. */
  function image(): string {
    const out = mkdtempSync(join(tmpdir(), "parley-generate-out-"));
    tmps.push(out);
    mkdirSync(join(out, "schemas"));
    mkdirSync(join(out, "generated"));
    for (const f of readdirSync("schemas")) if (f.endsWith(".schema.json")) cpSync(join("schemas", f), join(out, "schemas", f));
    cpSync(BUNDLE, join(out, "generated/parley-vous.schema.json"));
    cpSync(MESSAGES, join(out, IMAGE_MESSAGES));
    cpSync(MESSAGES_TS, join(out, IMAGE_MESSAGES_TS));
    cpSync(MESSAGES_PY, join(out, IMAGE_MESSAGES_PY));
    bridgeImage(out);
    return out;
  }

  test("what the image writes equals the committed files", () => {
    expect(compareOutput(".", image())).toEqual([]);
  });

  test("calibration: a file the image would write differently fails, naming it", () => {
    const out = image();
    const f = join(out, "schemas/parley-vous.error.schema.json");
    writeFileSync(f, readFileSync(f, "utf8").replace("minLength", "maxLength"), "utf8");
    const ps = compareOutput(".", out);
    expect(ps.map((p) => `${p.code} ${p.path}`)).toEqual(["output.differs schemas/parley-vous.error.schema.json"]);
  });

  test("a message the image writes that is not committed, and one committed that it no longer writes, fail", () => {
    const out = image();
    writeFileSync(join(out, "schemas/parley-vous.new.schema.json"), "{}\n", "utf8");
    expect(compareOutput(".", out).map((p) => `${p.code} ${p.path}`)).toEqual(["output.unrecorded schemas/parley-vous.new.schema.json"]);
    const out2 = image();
    expect(existsSync(join(out2, "schemas/parley-vous.page.schema.json"))).toBe(true);
    const gone = mkdtempSync(join(tmpdir(), "parley-generate-out-"));
    tmps.push(gone);
    mkdirSync(join(gone, "schemas")); mkdirSync(join(gone, "generated"));
    for (const f of readdirSync(join(out2, "schemas"))) if (f !== "parley-vous.page.schema.json") cpSync(join(out2, "schemas", f), join(gone, "schemas", f));
    cpSync(join(out2, "generated/parley-vous.schema.json"), join(gone, "generated/parley-vous.schema.json"));
    cpSync(join(out2, IMAGE_MESSAGES), join(gone, IMAGE_MESSAGES));
    cpSync(join(out2, IMAGE_MESSAGES_TS), join(gone, IMAGE_MESSAGES_TS));
    cpSync(join(out2, IMAGE_MESSAGES_PY), join(gone, IMAGE_MESSAGES_PY));
    bridgeImage(gone);
    expect(compareOutput(".", gone).map((p) => `${p.code} ${p.path}`)).toContain("output.missing schemas/parley-vous.page.schema.json");
  });
});

describe("the script's own output", () => {
  test("its result line validates against its schema", () => {
    const schema = JSON.parse(readFileSync("scripts/generate.schema.json", "utf8"));
    const validate = new Ajv2020({ strict: false, allErrors: true }).compile(schema);
    for (const line of [
      stamp({ event: "generate.result", mode: "check", docker: false, ok: true, problems: [] }),
      stamp({ event: "generate.result", mode: "check", docker: true, ok: false, problems: [{ code: "sdl.stale", path: "spec/parley-vous.graphql", problem: "x" }] }),
      stamp({ event: "generate.result", mode: "generate", docker: true, ok: true, problems: [], schemas: 19 }),
      stamp({ event: "error", code: "generate.docker_failed", problem: "x" }),
    ]) expect(validate(line), JSON.stringify(validate.errors)).toBe(true);
    expect(OUTPUT_SCHEMA.id).toBe("parley-vous.tooling.generate");
  });

  test("the generator versions come from package.json config, exact", () => {
    const c = readConfig(".");
    expect(c.wesley).toMatch(/^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$/);
    expect(c.wesleyParleyVous).toMatch(/^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$/);
  });
});

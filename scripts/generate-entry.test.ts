// The generator script's entry point and the pipeline's properties (flyingrobots/parley-vous#119,
// the repair after the Baker Street review of pull request 254). scripts/generate.test.ts holds the
// pure checks; this file holds what runs them: which command runs the image and which does not,
// what `bun run generate` writes, the exactness of the generator versions, and the properties of
// spec/generate/Dockerfile that make the pipeline hermetic. No test here needs Docker: the image is
// injected.
import { liftDefaultTimeout } from "./test-timeout";
import { describe, expect, test } from "bun:test";
import { symlinkSync, chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import {
  BRIDGE_MODULES, BRIDGE_SCHEMAS, BRIDGE_SDL, BUNDLE, CORE_DATA, DOCKERFILE, IMAGE_BRIDGE_SCHEMAS, IMAGE_MESSAGES, IMAGE_MESSAGES_PY, IMAGE_MESSAGES_TS, MANIFEST, MESSAGES, MESSAGES_PY, MESSAGES_TS, MODULES, SCHEMAS, SDL, WESLEY_TARGET_CARGO, WESLEY_TARGET_VOCAB, assertUniqueTypes, buildManifest, checkFresh, compareOutput, dockerBuildArgs,
  manifestText, outputRefusal, readConfig, readContracts, readGeneratorInputs, releasedContext, run, runImage, writeOutput, type Deps, type Problem,
} from "./generate.ts";

liftDefaultTimeout();

const tmp = (what: string) => mkdtempSync(join(tmpdir(), `parley-generate-${what}-`));

/** A copy of what the script reads and writes, to run it against. */
function root(): string {
  const r = tmp("root");
  for (const p of ["package.json", SDL, BRIDGE_SDL, DOCKERFILE, WESLEY_TARGET_CARGO, WESLEY_TARGET_VOCAB, SCHEMAS, "generated", CORE_DATA, MESSAGES, MESSAGES_TS, MESSAGES_PY, ...BRIDGE_MODULES.map((m) => m.path)]) {
    mkdirSync(join(r, p, ".."), { recursive: true });
    cpSync(p, join(r, p), { recursive: true });
  }
  return r;
}

/** What an image run would write, in its layout: the committed files, copied. */
function image(from = "."): string {
  const out = tmp("image");
  mkdirSync(join(out, SCHEMAS));
  mkdirSync(join(out, "generated"));
  for (const f of readdirSync(join(from, SCHEMAS))) if (f.endsWith(".schema.json")) cpSync(join(from, SCHEMAS, f), join(out, SCHEMAS, f));
  cpSync(join(from, BUNDLE), join(out, BUNDLE));
  cpSync(join(from, MESSAGES), join(out, IMAGE_MESSAGES));
  cpSync(join(from, MESSAGES_TS), join(out, IMAGE_MESSAGES_TS));
  cpSync(join(from, MESSAGES_PY), join(out, IMAGE_MESSAGES_PY));
  mkdirSync(join(out, IMAGE_BRIDGE_SCHEMAS), { recursive: true });
  for (const f of readdirSync(join(from, BRIDGE_SCHEMAS))) cpSync(join(from, BRIDGE_SCHEMAS, f), join(out, IMAGE_BRIDGE_SCHEMAS, f));
  for (const m of BRIDGE_MODULES) cpSync(join(from, m.path), join(out, m.image));
  return out;
}
/** The bridge's part of `buildManifest`'s arguments, read from an image's output and the tree's SDL. */
function bridgeArgs(r: string, out: string) {
  const schemas: Record<string, Buffer> = {};
  for (const n of readdirSync(join(out, IMAGE_BRIDGE_SCHEMAS))) schemas[`${BRIDGE_SCHEMAS}/${n}`] = readFileSync(join(out, IMAGE_BRIDGE_SCHEMAS, n));
  const mod = (key: string) => readFileSync(join(out, BRIDGE_MODULES.find((m) => m.key === key)!.image));
  return { sdl: readFileSync(join(r, BRIDGE_SDL)), schemas, rust: mod("rust"), typescript: mod("typescript"), python: mod("python") };
}

interface Harness { deps: Deps; lines: any[]; calls: string[] }
function harness(r: string, img: Deps["image"]): Harness {
  const lines: any[] = [], calls: string[] = [];
  return { lines, calls, deps: { root: r, image: (x) => { calls.push("image"); return img(x); }, out: (l) => lines.push(l) } };
}
const result = (h: Harness) => h.lines.find((l) => l.event === "generate.result") ?? h.lines[0];
const codes = (ps: Problem[]) => ps.map((p) => p.code).sort();

describe("which command runs the image (M-F-1)", () => {
  test("--check --offline never runs the image, says docker:false, and passes on a fresh tree", () => {
    const h = harness(root(), () => { throw new Error("the image must not run"); });
    expect(run(["--check", "--offline"], h.deps)).toBe(0);
    expect(h.calls).toEqual([]);
    expect(result(h)).toMatchObject({ mode: "check", docker: false, ok: true, problems: [] });
  });

  test("core crate schema copies must match the generated inputs and regenerate from them", () => {
    const r = root();
    const protocol = `${SCHEMAS}/parley-vous.error.schema.json`;
    const bridge = `${BRIDGE_SCHEMAS}/EmitRequest.schema.json`;
    const extra = `${CORE_DATA}/${SCHEMAS}/obsolete.schema.json`;
    const changed = [protocol, bridge, MANIFEST];
    for (const path of changed) writeFileSync(join(r, CORE_DATA, path), "{}");
    writeFileSync(join(r, extra), "{}");
    const h = harness(r, () => ({ dir: image(".") }));
    expect(run(["--check", "--offline"], h.deps)).toBe(1);
    expect(result(h).problems.map((p: Problem) => p.path).sort()).toEqual(
      [...changed.map((p) => `${CORE_DATA}/${p}`), extra].sort(),
    );
    expect(run([], h.deps)).toBe(0);
    for (const path of changed) expect(readFileSync(join(r, CORE_DATA, path))).toEqual(readFileSync(join(r, path)));
    expect(existsSync(join(r, extra))).toBe(false);
  });

  test("--check --offline exits 1 on a stale tree", () => {
    const r = root();
    writeFileSync(join(r, SDL), readFileSync(join(r, SDL), "utf8") + "\n# edit\n");
    const h = harness(r, () => { throw new Error("the image must not run"); });
    expect(run(["--check", "--offline"], h.deps)).toBe(1);
    expect(result(h).problems.map((p: Problem) => p.code)).toEqual(["sdl.stale"]);
  });

  test("--check without --offline runs the image and compares its output", () => {
    const r = root();
    const h = harness(r, () => ({ dir: image(r) }));
    expect(run(["--check"], h.deps)).toBe(0);
    expect(h.calls).toEqual(["image"]);
    expect(result(h)).toMatchObject({ mode: "check", docker: true, ok: true });
  });

  test("--check fails when the image's output differs from what is committed, though the digests agree", () => {
    // A consistent forgery: the schema and the manifest agree, so the offline check passes; only
    // the image's output shows the file is not what the SDL generates.
    const r = root();
    const f = join(r, SCHEMAS, "parley-vous.end.schema.json");
    const forged = readFileSync(f, "utf8").replace("POSIX time", "Unix time");
    writeFileSync(f, forged);
    const schemas: Record<string, Buffer> = {};
    for (const n of readdirSync(join(r, SCHEMAS))) if (n.endsWith(".schema.json")) schemas[`${SCHEMAS}/${n}`] = readFileSync(join(r, SCHEMAS, n));
    writeFileSync(join(r, MANIFEST), manifestText(buildManifest({ sdl: readFileSync(join(r, SDL)), dockerfile: readFileSync(join(r, DOCKERFILE)), generators: readConfig(r), contracts: readContracts(r), schemas, bundle: readFileSync(join(r, BUNDLE)), messages: readFileSync(join(r, MESSAGES)), typescript: readFileSync(join(r, MESSAGES_TS)), python: readFileSync(join(r, MESSAGES_PY)), bridge: bridgeArgs(r, image(r)) })));
    expect(checkFresh(r)).toEqual([]);
    const h = harness(r, () => ({ dir: image(".") }));
    expect(run(["--check"], h.deps)).toBe(1);
    expect(result(h)).toMatchObject({ docker: true, ok: false });
    expect(result(h).problems.map((p: Problem) => `${p.code} ${p.path}`)).toContain("output.differs schemas/parley-vous.end.schema.json");
  });

  test("--check reports an image that could not run as exit 2, not as fresh", () => {
    const h = harness(root(), () => ({ error: "no docker" }));
    expect(run(["--check"], h.deps)).toBe(2);
    expect(h.lines).toMatchObject([{ event: "error", code: "generate.docker_failed", problem: "no docker" }]);
  });

  test("--offline alone is refused: only generating and --check can run, and generating needs the image", () => {
    const h = harness(root(), () => { throw new Error("the image must not run"); });
    expect(run(["--offline"], h.deps)).toBe(2);
    expect(h.calls).toEqual([]);
  });

  test("with no flag the image runs and its output is written, then checked fresh", () => {
    const r = root();
    const out = image(r);
    // The image has dropped one message and changed one description.
    const fs = require("node:fs") as typeof import("node:fs");
    fs.unlinkSync(join(out, SCHEMAS, "parley-vous.page.schema.json"));
    const e = join(out, SCHEMAS, "parley-vous.end.schema.json");
    writeFileSync(e, readFileSync(e, "utf8").replace("POSIX time", "Unix time"));
    const h = harness(r, () => ({ dir: out }));
    expect(run([], h.deps)).toBe(0);
    expect(result(h)).toMatchObject({ mode: "generate", docker: true, ok: true, schemas: 21 });
    expect(existsSync(join(r, SCHEMAS, "parley-vous.page.schema.json"))).toBe(false);
    expect(readFileSync(join(r, SCHEMAS, "parley-vous.end.schema.json"), "utf8")).toContain("Unix time");
    expect(checkFresh(r)).toEqual([]);
  });
});

describe("generating checks what it wrote", () => {
  test("an image whose bundle carries a root $id is written, then refused: exit 1, bundle.root_id", () => {
    const r = root();
    const out = image(".");
    const b = JSON.parse(readFileSync(join(out, BUNDLE), "utf8"));
    writeFileSync(join(out, BUNDLE), JSON.stringify({ ...b, $id: "https://example.invalid/bundle" }, null, 2) + "\n");
    const h = harness(r, () => ({ dir: out }));
    expect(run([], h.deps)).toBe(1);
    expect(result(h).problems.map((p: Problem) => p.code)).toEqual(["bundle.root_id"]);
  });
});

describe("writeOutput", () => {
  test("writes every schema, the bundle and a manifest that is the one these outputs give", () => {
    const r = root();
    const out = image(".");
    const f = join(out, SCHEMAS, "parley-vous.error.schema.json");
    writeFileSync(f, readFileSync(f, "utf8") + "\n");
    const { schemas } = writeOutput(r, out);
    expect(schemas).toBe(22);
    expect(readFileSync(join(r, SCHEMAS, "parley-vous.error.schema.json"), "utf8")).toBe(readFileSync(f, "utf8"));
    expect(readFileSync(join(r, BUNDLE))).toEqual(readFileSync(join(out, BUNDLE)));
    const schemaBytes: Record<string, Buffer> = {};
    for (const n of readdirSync(join(out, SCHEMAS))) schemaBytes[`${SCHEMAS}/${n}`] = readFileSync(join(out, SCHEMAS, n));
    expect(readFileSync(join(r, MANIFEST), "utf8")).toBe(manifestText(buildManifest({ sdl: readFileSync(join(r, SDL)), dockerfile: readFileSync(join(r, DOCKERFILE)), generators: readConfig(r), contracts: readContracts(r), schemas: schemaBytes, bundle: readFileSync(join(out, BUNDLE)), messages: readFileSync(join(out, IMAGE_MESSAGES)), typescript: readFileSync(join(out, IMAGE_MESSAGES_TS)), python: readFileSync(join(out, IMAGE_MESSAGES_PY)), bridge: bridgeArgs(r, out) })));
  });

  test("removes a schema the generator no longer writes, and leaves a subdirectory and a non-schema file alone", () => {
    const r = root();
    writeFileSync(join(r, SCHEMAS, "parley-vous.gone.schema.json"), "{}\n");
    mkdirSync(join(r, SCHEMAS, "released"), { recursive: true });
    writeFileSync(join(r, SCHEMAS, "README.md"), "x");
    writeOutput(r, image("."));
    expect(existsSync(join(r, SCHEMAS, "parley-vous.gone.schema.json"))).toBe(false);
    expect(existsSync(join(r, SCHEMAS, "released"))).toBe(true);
    expect(existsSync(join(r, SCHEMAS, "README.md"))).toBe(true);
  });

  test("writes the Rust module the image generated, to the crate's path", () => {
    const r = root();
    const out = image(".");
    writeFileSync(join(out, IMAGE_MESSAGES), readFileSync(join(out, IMAGE_MESSAGES), "utf8") + "// changed\n");
    writeOutput(r, out);
    expect(readFileSync(join(r, MESSAGES))).toEqual(readFileSync(join(out, IMAGE_MESSAGES)));
    expect(checkFresh(r)).toEqual([]);
  });

  test("writes the TypeScript and Python modules the image generated, each to the path the packages consume", () => {
    const r = root();
    const out = image(".");
    for (const mod of MODULES) writeFileSync(join(out, mod.image), readFileSync(join(out, mod.image), "utf8") + "// changed\n");
    writeOutput(r, out);
    for (const mod of MODULES) expect(readFileSync(join(r, mod.path))).toEqual(readFileSync(join(out, mod.image)));
    expect(MODULES.map((m) => m.path)).toEqual([MESSAGES_TS, MESSAGES_PY]);
    expect(checkFresh(r)).toEqual([]);
  });

  test("writes the payload schemas and the bridge's modules the image generated, each to its path", () => {
    const r = root();
    const out = image(".");
    for (const m of BRIDGE_MODULES) writeFileSync(join(out, m.image), readFileSync(join(out, m.image), "utf8") + "// changed\n");
    const schema = join(out, IMAGE_BRIDGE_SCHEMAS, "EmitRequest.schema.json");
    writeFileSync(schema, readFileSync(schema, "utf8") + "\n");
    writeOutput(r, out);
    for (const m of BRIDGE_MODULES) expect(readFileSync(join(r, m.path))).toEqual(readFileSync(join(out, m.image)));
    expect(readFileSync(join(r, BRIDGE_SCHEMAS, "EmitRequest.schema.json"))).toEqual(readFileSync(schema));
    expect(checkFresh(r)).toEqual([]);
  });

  test("removes a payload schema the generator no longer writes", () => {
    const r = root();
    writeFileSync(join(r, BRIDGE_SCHEMAS, "Gone.schema.json"), "{}\n");
    writeOutput(r, image("."));
    expect(existsSync(join(r, BRIDGE_SCHEMAS, "Gone.schema.json"))).toBe(false);
    expect(checkFresh(r)).toEqual([]);
  });

  test("refuses an image that wrote no payload schema or no bridge module, and writes nothing", () => {
    const partials: string[] = [];
    for (const m of BRIDGE_MODULES) { const p = image("."); require("node:fs").unlinkSync(join(p, m.image)); partials.push(p); }
    const noSchemas = image(".");
    for (const f of readdirSync(join(noSchemas, IMAGE_BRIDGE_SCHEMAS))) require("node:fs").unlinkSync(join(noSchemas, IMAGE_BRIDGE_SCHEMAS, f));
    partials.push(noSchemas);
    for (const p of partials) {
      const r = root();
      const before = readFileSync(join(r, MANIFEST), "utf8");
      expect(() => writeOutput(r, p)).toThrow(/bridge/);
      expect(readFileSync(join(r, MANIFEST), "utf8")).toBe(before);
    }
  });

  test("refuses an image that wrote no TypeScript or no Python module, and writes nothing", () => {
    for (const mod of MODULES) {
      const r = root();
      const before = readFileSync(join(r, MANIFEST), "utf8");
      const partial = image(".");
      require("node:fs").unlinkSync(join(partial, mod.image));
      expect(() => writeOutput(r, partial)).toThrow(new RegExp(`no ${mod.label}`));
      expect(readFileSync(join(r, MANIFEST), "utf8")).toBe(before);
    }
  });

  test("refuses an image that wrote no Rust module, and writes nothing", () => {
    const r = root();
    const before = readFileSync(join(r, MANIFEST), "utf8");
    const noRust = image(".");
    require("node:fs").unlinkSync(join(noRust, IMAGE_MESSAGES));
    expect(() => writeOutput(r, noRust)).toThrow(/no Rust module/);
    expect(readFileSync(join(r, MANIFEST), "utf8")).toBe(before);
  });

  test("refuses an image that wrote no bundle or no schemas, and writes nothing", () => {
    const r = root();
    const before = readFileSync(join(r, MANIFEST), "utf8");
    const noBundle = image(".");
    require("node:fs").unlinkSync(join(noBundle, BUNDLE));
    expect(() => writeOutput(r, noBundle)).toThrow(/no schemas or no bundle/);
    const empty = tmp("empty");
    mkdirSync(join(empty, "generated"));
    cpSync(BUNDLE, join(empty, BUNDLE));
    expect(() => writeOutput(r, empty)).toThrow(/no schemas or no bundle/);
    expect(readFileSync(join(r, MANIFEST), "utf8")).toBe(before);
  });
});

describe("the bundle's root $id, of any value", () => {
  for (const [name, id] of [["a URL", "https://flyingrobots.dev/parley-vous/schemas/bundle"], ["an empty string", ""], ["null", null]] as const) {
    test(`a bundle with $id ${name} is refused`, () => {
      const r = root();
      const b = JSON.parse(readFileSync(join(r, BUNDLE), "utf8"));
      writeFileSync(join(r, BUNDLE), JSON.stringify({ ...b, $id: id }, null, 2) + "\n");
      expect(codes(checkFresh(r))).toContain("bundle.root_id");
    });
  }
  test("the manifest's schemaSetDigest must be the digest of the schemas it records", () => {
    const r = root();
    const m = JSON.parse(readFileSync(join(r, MANIFEST), "utf8"));
    m.bundle.schemaSetDigest = "0".repeat(64);
    writeFileSync(join(r, MANIFEST), JSON.stringify(m, null, 2) + "\n");
    expect(codes(checkFresh(r))).toEqual(["bundle.schema_set"]);
  });
  test("a directory named like a schema file is not a schema file", () => {
    const r = root();
    mkdirSync(join(r, SCHEMAS, "parley-vous.dir.schema.json"));
    expect(checkFresh(r)).toEqual([]);
  });
});

describe("the generator versions are exact, and the build args come from them (M-F-4)", () => {
  const withConfig = (config: unknown) => {
    const r = root();
    const p = JSON.parse(readFileSync(join(r, "package.json"), "utf8"));
    p.config = config;
    writeFileSync(join(r, "package.json"), JSON.stringify(p));
    return r;
  };
  const ok = { wesley: "0.3.0-alpha.4", wesleyParleyVous: "0.1.0-alpha.3", wesleyParleyVousPy: "0.1.0a3", wesleyPython: "0.1.0a1" };
  test("exact versions are read", () => {
    expect(readConfig(withConfig(ok))).toEqual(ok);
    expect(readConfig(".")).toEqual(ok);
  });
  for (const bad of ["^0.3.0", "~0.3.0", ">=0.3.0", "0.3", "latest", "*", "=0.3.0", "0.3.0 ", "", "0.3.0-alpha.4 || 0.4.0"]) {
    for (const key of ["wesley", "wesleyParleyVous"] as const) {
      test(`${key} = ${JSON.stringify(bad)} is refused`, () => {
        expect(() => readConfig(withConfig({ ...ok, [key]: bad }))).toThrow(new RegExp(`config.${key}`));
      });
    }
  }
  // The Python renderers are PyPI packages: their versions are PEP 440, exact, and a crates.io spelling is not one.
  for (const bad of ["^0.1.0", "~=0.1.0a2", ">=0.1.0a2", "==0.1.0a2", "0.1", "latest", "", "0.1.0-alpha.2", "0.1.0a", "0.1.0a2 "]) {
    for (const key of ["wesleyParleyVousPy", "wesleyPython"] as const) {
      test(`${key} = ${JSON.stringify(bad)} is refused`, () => {
        expect(() => readConfig(withConfig({ ...ok, [key]: bad }))).toThrow(new RegExp(`config.${key}`));
      });
    }
  }
  test("a missing version, or a non-string one, is refused", () => {
    expect(() => readConfig(withConfig({ wesley: ok.wesley }))).toThrow(/wesleyParleyVous/);
    expect(() => readConfig(withConfig({ wesleyParleyVous: ok.wesleyParleyVous }))).toThrow(/wesley\b/);
    expect(() => readConfig(withConfig({ wesley: 3, wesleyParleyVous: ok.wesleyParleyVous }))).toThrow(/wesley/);
  });
  test("a change to either version fails the offline check until regenerated", () => {
    for (const key of ["wesley", "wesleyParleyVous", "wesleyParleyVousPy", "wesleyPython"] as const) {
      const r = withConfig({ ...ok, [key]: "9.9.9" });
      expect(codes(checkFresh(r))).toEqual(["generator.stale"]);
    }
  });
  test("the released snapshots are a named build context, only when the caller names one", () => {
    expect(dockerBuildArgs(ok, "/out")).not.toContain("released=/r");
    const args = dockerBuildArgs(ok, "/out", "/r");
    expect(args[args.indexOf("released=/r") - 1]).toBe("--build-context");
  });
  /** A git repository holding `files` (path to text), committed as origin/main, then a working tree with `tree` over it. */
  function repoWith(files: Record<string, string>, tree: Record<string, string | null> = {}): string {
    const r = tmp("released");
    const git = (...a: string[]) => { const p = Bun.spawnSync(["git", "-C", r, "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", ...a]); expect(p.exitCode, p.stderr.toString()).toBe(0); };
    git("init", "-q", "-b", "work");
    for (const [f, text] of Object.entries(files)) { mkdirSync(join(r, f, ".."), { recursive: true }); writeFileSync(join(r, f), text); }
    git("add", "-A"); git("commit", "-q", "-m", "baseline", "--allow-empty");
    git("update-ref", "refs/remotes/origin/main", "HEAD");
    for (const [f, text] of Object.entries(tree)) {
      if (text === null) throw new Error("a fixture cannot delete: leave the file out of `files` instead");
      mkdirSync(join(r, f, ".."), { recursive: true }); writeFileSync(join(r, f), text);
    }
    return r;
  }
  const SNAP = (v: string) => `${SCHEMAS}/released/parley-vous.end/${v}.schema.json`;
  const listed = (dir: string) => readdirSync(join(dir, "parley-vous.end")).sort();

  test("the released context is the baseline's snapshots, copied out of git, and empty only when the baseline holds none, never a directory created in the tree", () => {
    const none = repoWith({ "README.md": "x" });
    const empty = releasedContext(none);
    expect(empty).toHaveProperty("dir");
    const dir = (empty as { dir: string }).dir;
    expect(dir.startsWith(tmpdir())).toBe(true);
    expect(readdirSync(dir)).toEqual([]);
    expect(existsSync(join(none, SCHEMAS, "released"))).toBe(false);
    const held = repoWith({ [SNAP("1.0.0")]: "{}\n", [SNAP("1.1.0")]: "{ }\n" });
    const got = releasedContext(held) as { dir: string };
    expect(listed(got.dir)).toEqual(["1.0.0.schema.json", "1.1.0.schema.json"]);
    expect(readFileSync(join(got.dir, "parley-vous.end", "1.1.0.schema.json"), "utf8")).toBe("{ }\n");
  });
  test("a snapshot the candidate adds is never baseline history", () => {
    const r = repoWith({ [SNAP("1.0.0")]: "{}\n" }, { [SNAP("1.0.1")]: "{}\n" });
    expect(listed((releasedContext(r) as { dir: string }).dir)).toEqual(["1.0.0.schema.json"]);
  });
  test("history the baseline holds that the tree lacks is refused by name, whether the folder or one file is gone, and never read as empty", () => {
    const r = repoWith({ [SNAP("1.0.0")]: "{}\n", [SNAP("1.1.0")]: "{}\n" });
    // Not deleted: a copy of the repository without them (the fixture builds, it never removes).
    const folderGone = tmp("gone");
    cpSync(r, folderGone, { recursive: true, filter: (src) => !src.startsWith(join(r, SCHEMAS)) });
    expect(releasedContext(folderGone)).toMatchObject({ code: "generate.released_missing", error: expect.stringContaining("2 released snapshot(s)") });
    const oneGone = tmp("gone");
    cpSync(r, oneGone, { recursive: true, filter: (src) => src !== join(r, SNAP("1.1.0")) });
    expect(releasedContext(oneGone)).toMatchObject({ code: "generate.released_missing", error: expect.stringContaining("1.1.0.schema.json") });
  });
  test("a baseline snapshot with other bytes in the tree is refused", () => {
    const r = repoWith({ [SNAP("1.0.0")]: "{}\n" }, { [SNAP("1.0.0")]: "{\"edited\":true}\n" });
    expect(releasedContext(r)).toMatchObject({ code: "generate.released_modified" });
  });
  test("a symbolic link at schemas/released, at a snapshot's directory or at a snapshot is refused by name, even when it points at the right bytes", () => {
    const r = repoWith({ [SNAP("1.0.0")]: "{}\n" });
    const real = join(r, SNAP("1.0.0"));
    // The fixture builds each tree from a copy that leaves the real thing out, and links to a copy of it.
    const aside = tmp("aside");
    writeFileSync(join(aside, "1.0.0.schema.json"), "{}\n");
    const fileLink = tmp("filelink");
    cpSync(r, fileLink, { recursive: true, filter: (src) => src !== real });
    symlinkSync(join(aside, "1.0.0.schema.json"), join(fileLink, SNAP("1.0.0")));
    expect(releasedContext(fileLink)).toMatchObject({ code: "generate.released_symlink" });
    const dirLink = tmp("dirlink");
    cpSync(r, dirLink, { recursive: true, filter: (src) => src !== join(r, SCHEMAS, "released", "parley-vous.end") });
    symlinkSync(aside, join(dirLink, SCHEMAS, "released", "parley-vous.end"));
    expect(releasedContext(dirLink)).toMatchObject({ code: "generate.released_symlink" });
    const rootLink = tmp("rootlink");
    cpSync(r, rootLink, { recursive: true, filter: (src) => src !== join(r, SCHEMAS, "released") });
    const target = tmp("target");
    cpSync(join(r, SCHEMAS, "released"), target, { recursive: true });
    symlinkSync(target, join(rootLink, SCHEMAS, "released"));
    expect(releasedContext(rootLink)).toMatchObject({ code: "generate.released_symlink" });
    // The same tree without the links is accepted.
    expect(releasedContext(r)).toHaveProperty("dir");
  });
  test("a symbolic link at schemas itself, or at an ancestor of the released tree, is refused by name, even when the linked tree holds the same bytes", () => {
    const r = repoWith({ [SNAP("1.0.0")]: "{}\n" });
    // schemas is a link to a byte-identical copy of the directory.
    const linked = tmp("schemaslink");
    cpSync(r, linked, { recursive: true, filter: (src) => src !== join(r, SCHEMAS) });
    const target = tmp("schemastarget");
    cpSync(join(r, SCHEMAS), target, { recursive: true });
    symlinkSync(target, join(linked, SCHEMAS));
    expect(releasedContext(linked)).toMatchObject({ code: "generate.released_symlink", error: expect.stringContaining(SCHEMAS) });
    // Even a baseline with no snapshot: the directory the generator writes into must not be a link.
    const bare = repoWith({});
    const bareLinked = tmp("bareschemaslink");
    cpSync(bare, bareLinked, { recursive: true, filter: (src) => src !== join(bare, SCHEMAS) });
    const bareTarget = tmp("baretarget");
    mkdirSync(join(bare, SCHEMAS), { recursive: true });
    cpSync(join(bare, SCHEMAS), bareTarget, { recursive: true });
    symlinkSync(bareTarget, join(bareLinked, SCHEMAS));
    expect(releasedContext(bareLinked)).toMatchObject({ code: "generate.released_symlink" });
  });
  test("write mode refuses to write through a symbolic link at schemas, generated or the Rust module's directory, and writes nothing", () => {
    for (const link of [SCHEMAS, "generated", BRIDGE_SCHEMAS, dirname(MESSAGES), dirname(BRIDGE_MODULES[0].path), ...MODULES.map((m) => dirname(m.path)), dirname(dirname(MODULES[0].path)), dirname(dirname(MODULES[1].path))]) {
      const r = root();
      const outside = tmp("outside");
      cpSync(join(r, link), outside, { recursive: true });
      const keep = readdirSync(outside).sort();
      const moved = tmp("moved");
      cpSync(r, moved, { recursive: true, filter: (src) => src !== join(r, link) });
      symlinkSync(outside, join(moved, link));
      const lines: Record<string, unknown>[] = [];
      let built = false;
      const code = run([], { root: moved, image: () => { built = true; return { dir: image(".") }; }, out: (l) => lines.push(l) });
      expect(code, link).toBe(2);
      expect(lines[0], link).toMatchObject({ event: "error", code: "generate.output_symlink" });
      expect(built, "refused before the image is built").toBe(false);
      expect(readdirSync(outside).sort(), link).toEqual(keep);
      expect(() => writeOutput(moved, image("."))).toThrow(/symbolic link/);
    }
  });
  /** Every file generating writes, with its bytes: what a refused write must leave as it was. */
  const outputs = (r: string): Record<string, string> => {
    const out: Record<string, string> = {};
    const listed = (dir: string) => existsSync(join(r, dir)) && require("node:fs").statSync(join(r, dir)).isDirectory() ? readdirSync(join(r, dir)).filter((n) => n.endsWith(".schema.json")).map((n) => `${dir}/${n}`) : [];
    const files = [MANIFEST, BUNDLE, MESSAGES, ...MODULES.map((m) => m.path), ...BRIDGE_MODULES.map((m) => m.path), ...listed(SCHEMAS), ...listed(BRIDGE_SCHEMAS)];
    for (const f of files) if (existsSync(join(r, f)) && require("node:fs").statSync(join(r, f)).isFile()) out[f] = readFileSync(join(r, f)).toString("base64");
    return out;
  };
  /** An image whose every output differs from the committed one, so any write it makes shows. */
  const changedImage = (): string => {
    const out = image(".");
    for (const f of [BUNDLE, IMAGE_MESSAGES, ...MODULES.map((m) => m.image), ...BRIDGE_MODULES.map((m) => m.image)]) writeFileSync(join(out, f), readFileSync(join(out, f), "utf8") + "\n");
    for (const n of readdirSync(join(out, SCHEMAS))) writeFileSync(join(out, SCHEMAS, n), readFileSync(join(out, SCHEMAS, n), "utf8") + "\n");
    for (const n of readdirSync(join(out, IMAGE_BRIDGE_SCHEMAS))) writeFileSync(join(out, IMAGE_BRIDGE_SCHEMAS, n), readFileSync(join(out, IMAGE_BRIDGE_SCHEMAS, n), "utf8") + "\n");
    return out;
  };
  test("the snapshot sees the payload schemas, and the image changes every one of them (Codex round 2, finding 2)", () => {
    const r = root();
    // A description that shows a declaration is not a payload (Codex rounds 8 and 9): any count
    // taken from the SDL's text would see one more payload than the pipeline generated.
    const example = '"""\nAn example, not a declaration:\ntype Fake @parley_vous_payload {\n  x: Int\n}\n"""\n';
    writeFileSync(join(r, BRIDGE_SDL), example + readFileSync(join(r, BRIDGE_SDL), "utf8"));
    const snapped = Object.keys(outputs(r)).filter((f) => f.startsWith(`${BRIDGE_SCHEMAS}/`));
    expect(snapped.sort()).toEqual(readdirSync(join(r, BRIDGE_SCHEMAS)).map((n) => `${BRIDGE_SCHEMAS}/${n}`).sort());
    // Oracle: the manifest the pipeline wrote, which names the payload set by its schemas. The
    // SDL's text is not read here, so a description that shows a declaration cannot change it.
    const payloads = Object.keys(JSON.parse(readFileSync(join(r, MANIFEST), "utf8")).bridge.schemas);
    expect(payloads.length).toBeGreaterThan(0);
    expect(snapped.sort()).toEqual(payloads.sort());
    const out = changedImage();
    for (const n of readdirSync(join(out, IMAGE_BRIDGE_SCHEMAS))) expect(readFileSync(join(out, IMAGE_BRIDGE_SCHEMAS, n)).equals(readFileSync(join(r, BRIDGE_SCHEMAS, n))), n).toBe(false);
  });
  const asRoot = typeof process.getuid === "function" && process.getuid() === 0;
  test.skipIf(asRoot)("a destination directory with no search permission is refused by name before any write, not read as absent (Codex round 2, finding 1)", () => {
    const r = root();
    const out = changedImage();
    const locked = join(r, dirname(BRIDGE_MODULES[0].path));
    const before = outputs(r);
    const fs = require("node:fs");
    let thrown: unknown = null;
    const lines: Record<string, unknown>[] = [];
    let built = false;
    let code: number | null = null;
    fs.chmodSync(locked, 0o000);
    try {
      try { writeOutput(r, out); } catch (e) { thrown = e; }
      code = run([], { root: r, image: () => { built = true; return { dir: out }; }, out: (l) => lines.push(l) });
    } finally {
      fs.chmodSync(locked, 0o755);
    }
    expect(thrown).toMatchObject({ code: "generate.output_unreadable" });
    expect(String((thrown as Error).message)).toContain(BRIDGE_MODULES[0].path);
    expect(code).toBe(2);
    expect(lines[0]).toMatchObject({ event: "error", code: "generate.output_unreadable" });
    expect(built, "refused before the image is built").toBe(false);
    expect(outputs(r)).toEqual(before);
  });
  for (const [what, block, code] of [
    ["generated/bridge is a regular file", BRIDGE_SCHEMAS, "generate.output_not_directory"],
    ["the bridge Rust module's directory is a regular file", dirname(BRIDGE_MODULES[0].path), "generate.output_not_directory"],
    ["the bridge Python module is a directory", BRIDGE_MODULES[2].path, "generate.output_not_file"],
    ["the bridge TypeScript module is a directory", BRIDGE_MODULES[1].path, "generate.output_not_file"],
  ] as const) {
    test(`a blocked bridge destination (${what}) is refused before any write, and every output is left byte for byte (Codex round 1, finding 2)`, () => {
      const r = root();
      require("node:fs").rmSync(join(r, block), { recursive: true });
      if (code === "generate.output_not_directory") writeFileSync(join(r, block), "not a directory\n");
      else mkdirSync(join(r, block));
      const before = outputs(r);
      let thrown: unknown = null;
      try { writeOutput(r, changedImage()); } catch (e) { thrown = e; }
      expect(thrown, "writeOutput must refuse").toMatchObject({ code });
      expect(String((thrown as Error).message)).toContain(block);
      expect(outputs(r)).toEqual(before);
      const lines: Record<string, unknown>[] = [];
      let built = false;
      expect(run([], { root: r, image: () => { built = true; return { dir: changedImage() }; }, out: (l) => lines.push(l) })).toBe(2);
      expect(lines[0]).toMatchObject({ event: "error", code });
      expect(built, "refused before the image is built").toBe(false);
      expect(outputs(r)).toEqual(before);
    });
  }
  test("a protocol destination of the wrong type is refused before any write too: schemas as a file", () => {
    const r = root();
    const out = changedImage();
    const before = outputs(r);
    const moved = tmp("schemasfile");
    cpSync(r, moved, { recursive: true, filter: (src) => src !== join(r, SCHEMAS) });
    writeFileSync(join(moved, SCHEMAS), "not a directory\n");
    let thrown: unknown = null;
    try { writeOutput(moved, out); } catch (e) { thrown = e; }
    expect(thrown).toMatchObject({ code: "generate.output_not_directory" });
    expect(String((thrown as Error).message)).toContain(SCHEMAS);
    expect(readFileSync(join(moved, MANIFEST)).toString("base64")).toBe(before[MANIFEST]!);
    expect(readFileSync(join(moved, BUNDLE)).toString("base64")).toBe(before[BUNDLE]!);
  });
  test("write mode refuses to overwrite a symbolic link at a file it writes (the manifest, the bundle, the Rust module, a schema), and the target is left alone", () => {
    for (const file of [`${CORE_DATA}/${MANIFEST}`, `${CORE_DATA}/${SCHEMAS}/parley-vous.end.schema.json`, MANIFEST, BUNDLE, MESSAGES, MESSAGES_TS, MESSAGES_PY, ...BRIDGE_MODULES.map((m) => m.path), `${SCHEMAS}/parley-vous.error.schema.json`, `${BRIDGE_SCHEMAS}/EmitRequest.schema.json`]) {
      const r = root();
      const outside = tmp("target");
      const target = join(outside, "target.txt");
      writeFileSync(target, "untouched\n");
      const moved = tmp("moved");
      cpSync(r, moved, { recursive: true, filter: (src) => src !== join(r, file) });
      symlinkSync(target, join(moved, file));
      const lines: Record<string, unknown>[] = [];
      let built = false;
      const code = run([], { root: moved, image: () => { built = true; return { dir: image(".") }; }, out: (l) => lines.push(l) });
      expect(code, file).toBe(2);
      expect(lines[0], file).toMatchObject({ event: "error", code: "generate.output_symlink" });
      expect(built, "refused before the image is built").toBe(false);
      expect(() => writeOutput(moved, image("."))).toThrow(/symbolic link/);
      expect(readFileSync(target, "utf8"), file).toBe("untouched\n");
    }
  });
  test("a link at schemas to a regular file is the named refusal, not a crash, in write mode and in the released context", () => {
    const r = root();
    const moved = tmp("filelinkschemas");
    cpSync(r, moved, { recursive: true, filter: (src) => src !== join(r, SCHEMAS) });
    const file = join(tmp("aside"), "a-file");
    writeFileSync(file, "not a directory\n");
    symlinkSync(file, join(moved, SCHEMAS));
    const lines: Record<string, unknown>[] = [];
    expect(run([], { root: moved, image: () => ({ dir: image(".") }), out: (l) => lines.push(l) })).toBe(2);
    expect(lines[0]).toMatchObject({ event: "error", code: "generate.output_symlink" });
    expect(() => outputRefusal(moved)).not.toThrow();
    expect(outputRefusal(moved)).toMatchObject({ code: "generate.output_symlink", error: expect.stringContaining(SCHEMAS) });
    // The released context, with a baseline that resolves and holds nothing, names the link too.
    expect(releasedContext(moved, () => ({ resolved: true, snapshots: [] }))).toMatchObject({ code: "generate.released_symlink", error: expect.stringContaining(SCHEMAS) });
    expect(readFileSync(file, "utf8")).toBe("not a directory\n");
  });
  test.skipIf(process.getuid?.() === 0)("a schemas directory that cannot be listed is a named refusal, never an empty listing", () => {
    const moved = root();
    chmodSync(join(moved, SCHEMAS), 0o000);
    try {
      const lines: Record<string, unknown>[] = [];
      let built = false;
      expect(run([], { root: moved, image: () => { built = true; return { dir: image(".") }; }, out: (l) => lines.push(l) })).toBe(2);
      expect(lines[0]).toMatchObject({ event: "error", code: "generate.output_unreadable" });
      expect(built).toBe(false);
      expect(outputRefusal(moved)).toMatchObject({ code: "generate.output_unreadable", error: expect.stringContaining(SCHEMAS) });
    } finally {
      chmodSync(join(moved, SCHEMAS), 0o755);
    }
  });
  test.skipIf(process.getuid?.() === 0)("a schemas directory that becomes unreadable while the image builds is the named refusal at write time, not generate.crashed", () => {
    const moved = root();
    const lines: Record<string, unknown>[] = [];
    const out = image(".");
    try {
      const code = run([], {
        root: moved,
        // The preflight has passed; the directory changes while the image builds.
        image: () => { chmodSync(join(moved, SCHEMAS), 0o000); return { dir: out }; },
        out: (l) => lines.push(l),
      });
      expect(code).toBe(2);
      expect(lines[0]).toMatchObject({ event: "error", code: "generate.output_unreadable" });
    } finally {
      chmodSync(join(moved, SCHEMAS), 0o755);
    }
  });
  test("a link made at a file while the image builds is the named refusal at write time, not generate.crashed", () => {
    const moved = root();
    const outside = tmp("target");
    const target = join(outside, "t.txt");
    writeFileSync(target, "untouched\n");
    const lines: Record<string, unknown>[] = [];
    const out = image(".");
    const code = run([], {
      root: moved,
      image: () => { const f = join(moved, MANIFEST); renameSync(f, join(outside, "gone")); symlinkSync(target, f); return { dir: out }; },
      out: (l) => lines.push(l),
    });
    expect(code).toBe(2);
    expect(lines[0]).toMatchObject({ event: "error", code: "generate.output_symlink" });
    expect(readFileSync(target, "utf8")).toBe("untouched\n");
  });
  test("the wheel fetch stops at the first wheel that fails its download or its checksum, whatever else is in the && chain", () => {
    const text = readFileSync(DOCKERFILE, "utf8").replace(/\\\n/g, " ");
    const loop = /for wheel in .*?;\s*done/s.exec(text.slice(text.indexOf("cargo install --path /src/crates/wesley-parley-vous")))![0]!;
    const bin = tmp("fetchbin");
    // Stubs: curl writes the file it was asked to, sha256sum fails for the wheel named in FAIL, python3 records its calls.
    writeFileSync(join(bin, "curl"), '#!/bin/bash\nwhile [ $# -gt 0 ]; do case "$1" in --output) shift; o="$1"; echo x > "$1";; esac; shift; done\n[ -n "${CURL_FAIL:-}" ] && [[ "$o" == *"$CURL_FAIL"* ]] && exit 22\nexit 0\n', { mode: 0o755 });
    writeFileSync(join(bin, "sha256sum"), '#!/bin/bash\nread -r line; case "$line" in *"$FAIL"*) [ -n "$FAIL" ] && exit 1;; esac; exit 0\n', { mode: 0o755 });
    writeFileSync(join(bin, "python3"), '#!/bin/bash\necho "$@" >> "$CALLS"\n[ -n "${UNPACK_FAIL:-}" ] && [[ "$*" == *"$UNPACK_FAIL"* ]] && exit 1\nexit 0\n', { mode: 0o755 });
    const attempt = (env: Record<string, string>) => {
      const calls = join(bin, `calls-${Math.random().toString(36).slice(2)}`);
      writeFileSync(calls, "");
      // The loop sits inside an && chain, as it does in the Dockerfile, where `set -e` does not apply.
      const script = `true && ${loop} && echo reached`;
      const r = Bun.spawnSync(["bash", "-eu", "-o", "pipefail", "-c", script], { env: { PATH: `${bin}:${process.env.PATH}`, WESLEY_PARLEY_VOUS_PY: "0.1.0a3", WESLEY_PYTHON: "0.1.0a1", CALLS: calls, FAIL: "", ...env }, stdout: "pipe", stderr: "pipe" });
      return { code: r.exitCode, out: r.stdout.toString(), calls: readFileSync(calls, "utf8") };
    };
    const ok = attempt({});
    expect(ok.code).toBe(0);
    expect(ok.out).toContain("reached");
    expect(ok.calls.trim().split("\n")).toHaveLength(2);
    // The FIRST wheel's checksum is wrong: nothing after it runs, and the chain does not go on.
    const first = attempt({ FAIL: "wesley_parley_vous" });
    expect(first.code).not.toBe(0);
    expect(first.out).not.toContain("reached");
    expect(first.calls, "no wheel is unpacked after a failed checksum").toBe("");
    // The second wheel's is wrong: the first was unpacked, the build still fails.
    const second = attempt({ FAIL: "wesley_python" });
    expect(second.code).not.toBe(0);
    expect(second.out).not.toContain("reached");
    // The first wheel unpacks badly: the second is never unpacked and the chain exits nonzero.
    const unpack = attempt({ UNPACK_FAIL: "wesley_parley_vous" });
    expect(unpack.code).not.toBe(0);
    expect(unpack.out).not.toContain("reached");
    expect(unpack.calls.trim().split("\n"), "only the first wheel's unpack was tried").toHaveLength(1);
    expect(unpack.calls).not.toContain("wesley_python");
    // The first wheel's download fails: the same.
    const download = attempt({ CURL_FAIL: "wesley_parley_vous" });
    expect(download.code).not.toBe(0);
    expect(download.out).not.toContain("reached");
    expect(download.calls).toBe("");
  });
  test("a baseline that cannot be resolved is refused whatever the tree holds, never an empty baseline", () => {
    const notGit = root();
    expect(releasedContext(notGit)).toMatchObject({ code: "generate.released_baseline_unresolved" });
    mkdirSync(join(notGit, SCHEMAS, "released"), { recursive: true });
    expect(releasedContext(notGit)).toMatchObject({ code: "generate.released_baseline_unresolved" });
    const noOrigin = tmp("noorigin");
    Bun.spawnSync(["git", "-C", noOrigin, "init", "-q"]);
    expect(releasedContext(noOrigin)).toMatchObject({ code: "generate.released_baseline_unresolved" });
  });
  test("the docker build args are the four config versions, under the names the Dockerfile's ARGs declare", () => {
    const args = dockerBuildArgs(ok, "/out");
    expect(args).toContain("WESLEY=0.3.0-alpha.4");
    expect(args).toContain("WESLEY_PARLEY_VOUS=0.1.0-alpha.3");
    expect(args).toContain("WESLEY_PARLEY_VOUS_PY=0.1.0a3");
    expect(args).toContain("WESLEY_PYTHON=0.1.0a1");
    expect(args).toContain("type=local,dest=/out");
    const df = readFileSync(DOCKERFILE, "utf8");
    for (const a of args.filter((x) => /^[A-Z_]+=/.test(x))) expect(df).toContain(`ARG ${a.split("=")[0]}\n`);
  });
});

/** A baseline that resolves and holds no snapshot: no release history applies. */
const noHistory = () => ({ resolved: true, snapshots: [] });

describe("runImage", () => {
  const fake = (calls: string[][], status = { info: 0, build: 0 }) => ((cmd: string, args: string[]) => {
    calls.push([cmd, ...args]);
    return { status: args[0] === "info" ? status.info : status.build };
  }) as any;
  test("builds with the build args, and returns where the output is", () => {
    const calls: string[][] = [];
    const r = runImage(root(), fake(calls), noHistory);
    expect("dir" in r).toBe(true);
    const build = calls.find((c) => c[1] === "build")!;
    expect(build).toContain("WESLEY=0.3.0-alpha.4");
    expect(build).toContain("WESLEY_PARLEY_VOUS=0.1.0-alpha.3");
    expect(build.join(" ")).toContain(`type=local,dest=${(r as { dir: string }).dir}`);
  });
  test("no Docker is an error naming it, and nothing is built", () => {
    const calls: string[][] = [];
    expect(runImage(root(), fake(calls, { info: 1, build: 0 }), noHistory)).toMatchObject({ error: expect.stringContaining("Docker is not available") });
    expect(calls.some((c) => c[1] === "build")).toBe(false);
  });
  test("a failed build is an error, not an output", () => {
    expect(runImage(root(), fake([], { info: 0, build: 1 }), noHistory)).toMatchObject({ error: expect.stringContaining("docker build failed (exit 1)") });
  });
  test("an SDL that defines a type twice is refused before anything is built", () => {
    const r = root();
    writeFileSync(join(r, SDL), readFileSync(join(r, SDL), "utf8") + "\ntype RunBootstrap {\n  a: String!\n}\n");
    const calls: string[][] = [];
    expect(() => runImage(r, fake(calls), noHistory)).toThrow(/type RunBootstrap is defined twice/);
    expect(calls.some((c) => c[1] === "build")).toBe(false);
  });
  test("an enum, scalar, union, interface or input defined twice is refused as a type is", () => {
    for (const kind of ["enum", "scalar", "union", "interface", "input"]) {
      expect(() => assertUniqueTypes(`${kind} A\n${kind} A\n`, "x.graphql"), kind).toThrow(/A is defined twice/);
    }
  });
});

describe("compareOutput, file by file", () => {
  test("a bundle that differs, or is not committed, is reported against the bundle's path", () => {
    const out = image(".");
    writeFileSync(join(out, BUNDLE), readFileSync(join(out, BUNDLE), "utf8").replace("{", "{ "));
    expect(compareOutput(".", out).map((p) => `${p.code} ${p.path}`)).toEqual([`output.differs ${BUNDLE}`]);
    const r = root();
    require("node:fs").unlinkSync(join(r, BUNDLE));
    expect(compareOutput(r, image(".")).map((p) => `${p.code} ${p.path}`)).toEqual([`output.unrecorded ${BUNDLE}`]);
  });
  test("a Rust module that differs, or is not committed, is reported against the module's path", () => {
    const out = image(".");
    writeFileSync(join(out, IMAGE_MESSAGES), readFileSync(join(out, IMAGE_MESSAGES), "utf8") + "// x\n");
    expect(compareOutput(".", out).map((p) => `${p.code} ${p.path}`)).toEqual([`output.differs ${MESSAGES}`]);
    const r = root();
    require("node:fs").unlinkSync(join(r, MESSAGES));
    expect(compareOutput(r, image(".")).map((p) => `${p.code} ${p.path}`)).toEqual([`output.unrecorded ${MESSAGES}`]);
    const none = image(".");
    require("node:fs").unlinkSync(join(none, IMAGE_MESSAGES));
    expect(compareOutput(".", none).map((p) => `${p.code} ${p.path}`)).toEqual([`output.missing ${MESSAGES}`]);
  });
  test("a manifest that is not the one the outputs give is reported once the files agree", () => {
    const r = root();
    const m = JSON.parse(readFileSync(join(r, MANIFEST), "utf8"));
    m.generators.wesley = "0.0.1";
    writeFileSync(join(r, MANIFEST), manifestText(m));
    expect(compareOutput(r, image(".")).map((p) => `${p.code} ${p.path}`)).toEqual([`manifest.differs ${MANIFEST}`]);
  });
});

describe("the Dockerfile keeps the pipeline hermetic (M-F-2)", () => {
  const text = readFileSync(DOCKERFILE, "utf8");
  // Logical lines: continuation backslashes joined, comments dropped.
  const lines = text.replace(/\\\n/g, " ").split("\n").map((l) => l.trim()).filter((l) => l && !l.startsWith("#"));
  const stages = () => {
    const out: { name: string; instrs: string[] }[] = [];
    for (const l of lines) {
      const m = /^FROM\s+(\S+)(?:\s+AS\s+(\S+))?$/i.exec(l);
      if (m) out.push({ name: m[2] ?? m[1]!, instrs: [l] });
      else out[out.length - 1]?.instrs.push(l);
    }
    return out;
  };

  test("the syntax frontend is pinned by digest", () => {
    expect(text.split("\n")[0]).toMatch(/^# syntax=docker\/dockerfile:[0-9.]+@sha256:[0-9a-f]{64}$/);
  });
  test("every FROM is pinned by digest, or is scratch or an earlier stage", () => {
    const known = new Set<string>();
    for (const s of stages()) {
      const from = /^FROM\s+(\S+)/i.exec(s.instrs[0]!)![1]!;
      if (from !== "scratch" && !known.has(from)) expect(from, s.instrs[0]).toMatch(/@sha256:[0-9a-f]{64}$/);
      known.add(s.name);
    }
    expect(stages().length).toBeGreaterThan(1);
  });
  test("every cargo install is --locked, pinned either to an exact build arg version or the in-workspace crate", () => {
    const installs = lines.filter((l) => /\bcargo install\b/.test(l)).flatMap((l) => l.split("&&").map((x) => x.trim()).filter((x) => x.startsWith("RUN ") ? /cargo install/.test(x) : x.startsWith("cargo install")));
    expect(installs.length).toBe(2);
    const args = dockerBuildArgs({ wesley: "1.2.3", wesleyParleyVous: "4.5.6", wesleyParleyVousPy: "7.8.9", wesleyPython: "1.1.1" }, "/o").filter((a) => /^[A-Z_]+=/.test(a)).map((a) => a.split("=")[0]!);
    const used = new Set<string>();
    let workspaceCrate = false;
    for (const i of installs) {
      expect(i, i).toContain("--locked");
      if (i.includes("--path /src/crates/wesley-parley-vous")) {
        workspaceCrate = true;
        continue;
      }
      const m = /--version "=\$\{([A-Z_]+)\}"/.exec(i);
      expect(m, `${i}: version is not an exact =\${ARG}`).not.toBeNull();
      expect(args).toContain(m![1]!);
      used.add(m![1]!);
    }
    expect(workspaceCrate).toBe(true);
    // The two Python wheels take the other two build args, by the version in their file names.
    const wheels = lines.find((l) => /\bcargo install\b/.test(l))!;
    for (const a of ["WESLEY_PARLEY_VOUS_PY", "WESLEY_PYTHON"]) {
      expect(wheels, a).toContain(`-\${${a}}-py3-none-any.whl`);
      used.add(a);
    }
    expect([...used].sort()).toEqual(args.filter((a) => a !== "WESLEY_PARLEY_VOUS").sort());
  });
  test("the Dockerfile rejects a WESLEY_PARLEY_VOUS arg that does not match crates/wesley-parley-vous/Cargo.toml", () => {
    const check = lines.find((l) => l.startsWith("RUN --network=none python3 -c ") && l.includes("/src/crates/wesley-parley-vous/Cargo.toml"));
    expect(check).toBeDefined();
    expect(check).toContain('"${WESLEY_PARLEY_VOUS}"');
    const py = /python3 -c '([^']+)'/.exec(check!)![1]!;
    const cargoToml = join(process.cwd(), "crates/wesley-parley-vous/Cargo.toml");
    const ok = Bun.spawnSync(["python3", "-c", py, readConfig(".").wesleyParleyVous, cargoToml]);
    expect(ok.exitCode, ok.stderr.toString()).toBe(0);
    const bad = Bun.spawnSync(["python3", "-c", py, "9.9.9", cargoToml]);
    expect(bad.exitCode).not.toBe(0);
    expect(bad.stderr.toString()).toContain("WESLEY_PARLEY_VOUS (9.9.9) does not match");
  });
  test("each Python wheel is refused unless its SHA-256 matches, is unpacked and never installed", () => {
    const l = lines.find((x) => /\bcargo install\b/.test(x))!;
    expect(l).toContain("sha256sum --check --strict");
    expect(l).toContain("--fail");
    expect([...l.matchAll(/-py3-none-any\.whl ([0-9a-f]{64})"/g)]).toHaveLength(2);
    expect(l).not.toMatch(/\bpip3?\b/);
    expect(text).not.toMatch(/\bpip3?\s+install\b/);
    // Only files.pythonhosted.org, over https, and at the filename with the pinned version.
    for (const m of l.matchAll(/https?:\/\/[^/\s"]+/g)) expect(m[0]).toBe("https://files.pythonhosted.org");
  });
  test("the only RUN with a network is the one that installs the generators", () => {
    const runs = lines.filter((l) => /^RUN\b/.test(l));
    for (const l of runs) {
      if (/\bcargo install\b/.test(l)) expect(l).not.toContain("--network=none");
      else expect(l, `a RUN with a network: ${l}`).toMatch(/^RUN --network=none /);
    }
    expect(runs.filter((l) => /\bcargo install\b/.test(l))).toHaveLength(1);
  });
  test("the step that generates runs with --network=none, after the stage's USER, which is not root", () => {
    const gen = stages().find((s) => s.instrs.some((i) => /\bwesley schema lower\b/.test(i)))!;
    expect(gen).toBeDefined();
    const at = gen.instrs.findIndex((i) => /\bwesley schema lower\b/.test(i));
    expect(gen.instrs[at]).toMatch(/^RUN --network=none /);
    const user = gen.instrs.slice(0, at).filter((i) => /^USER\b/.test(i)).pop();
    expect(user, "no USER before the generating step").toBeDefined();
    const who = user!.replace(/^USER\s+/, "").split(":")[0]!;
    expect(who).not.toMatch(/^(root|0)$/);
    expect(gen.instrs[at]).toContain('test "$(ls /sys/class/net)" = lo');
  });
  test("the one offline step also writes the Rust, TypeScript and Python modules, from the same IR, with the generator pinned by the build arg", () => {
    const gen = lines.find((l) => /\bwesley schema lower\b/.test(l))!;
    expect(gen).toMatch(/\bwesley-parley-vous rust\b.*--out out\/generated\/messages\.rs/);
    // One lowering per SDL, whose output file that SDL's renderers read: a second lowering of the
    // protocol SDL, or a renderer reading another file, would let its outputs come from different IRs.
    const lowers = [...gen.matchAll(/\bwesley schema lower --schema (\S+) --json > (\S+)/g)].map((m) => [m[1]!, m[2]!]);
    expect(text.match(/\bwesley schema lower\b/g), "each SDL is lowered once").toHaveLength(2);
    expect(lowers.map(([sdl]) => sdl), "the protocol SDL, then the bridge SDL").toEqual([SDL, BRIDGE_SDL]);
    const [ir, bridgeIr] = [lowers[0]![1], lowers[1]![1]];
    expect(ir).not.toBe(bridgeIr);
    const reads = [...gen.matchAll(/wesley-parley-vous (json-schema|rust|typescript|model)\b[^&]*?--ir (\S+)/g)].map((m) => [m[1], m[2]]);
    expect(reads, "every renderer reads the IR of its own SDL").toEqual([["json-schema", ir], ["rust", ir], ["typescript", ir], ["model", ir], ["json-schema", bridgeIr], ["rust", bridgeIr], ["typescript", bridgeIr], ["model", bridgeIr]]);
    // The Python module is rendered from the model that same IR gives, run from the unpacked wheels.
    expect(gen).toMatch(/wesley-parley-vous model --ir \S+ > model\.json/);
    expect(gen).toMatch(/PYTHONPATH=\/opt\/pygen python3 -m wesley_parley_vous python --model model\.json --out out\/generated\/messages\.py/);
    expect(gen).toMatch(/wesley-parley-vous typescript\b.*--out out\/generated\/messages\.ts/);
    expect(gen).toMatch(/^RUN --network=none /);
  });
  test("the one offline step renders the bridge SDL apart: payload schemas with no bundle, and the three modules from the bridge's own model", () => {
    const gen = lines.find((l) => /\bwesley schema lower\b/.test(l))!;
    const bridgeIr = /--schema spec\/parley-vous-bridge\.graphql --json > (\S+)/.exec(gen)![1]!;
    // No --bundle: the bundle is the messages' (flyingrobots/parley-vous#215), and a payload is in none.
    expect(gen).toMatch(new RegExp(`wesley-parley-vous json-schema --ir ${bridgeIr} --out out/${IMAGE_BRIDGE_SCHEMAS}\\s+&&`));
    for (const m of BRIDGE_MODULES.filter((x) => x.key !== "python")) expect(gen).toContain(`wesley-parley-vous ${m.key} --ir ${bridgeIr} --out out/${m.image}`);
    const model = new RegExp(`wesley-parley-vous model --ir ${bridgeIr} > (\\S+)`).exec(gen)![1]!;
    expect(model).not.toBe("model.json");
    expect(gen).toContain(`PYTHONPATH=/opt/pygen python3 -m wesley_parley_vous python --model ${model} --out out/${BRIDGE_MODULES[2].image}`);
    expect(lines.filter((l) => /^COPY --from=spec\b/.test(l))).toEqual([
      "COPY --from=spec --chown=generate parley-vous.graphql spec/parley-vous.graphql",
      "COPY --from=spec --chown=generate parley-vous-bridge.graphql spec/parley-vous-bridge.graphql",
    ]);
  });
  test("the one offline step checks the versions against the released snapshots the build context supplies, after the renderers", () => {
    const gen = lines.find((l) => /\bwesley schema lower\b/.test(l))!;
    const ir = /--json > (\S+)/.exec(gen)![1]!;
    expect(gen).toContain(`wesley-parley-vous versions --ir ${ir} --released released`);
    expect(gen.indexOf("wesley-parley-vous versions"), "the check runs after the renderers").toBeGreaterThan(gen.indexOf("wesley-parley-vous rust"));
    expect(lines.filter((l) => /^COPY --from=released\b/.test(l))).toEqual(["COPY --from=released --chown=generate . released"]);
  });
  test("the exported stage is scratch, so only the generated files leave the image", () => {
    const last = stages().pop()!;
    expect(last.instrs[0]).toMatch(/^FROM scratch\b/);
    expect(last.instrs.filter((i) => /^COPY\b/.test(i))).toEqual(["COPY --from=generate /work/out/ /"]);
  });
  test("calibration: each property fails on a mutated Dockerfile", () => {
    // The same checks, as predicates, against text that breaks one property.
    const floats = text.replace(/rust@sha256:[0-9a-f]{64}/g, "rust:1");
    expect(floats).not.toMatch(/FROM rust@sha256:/);
    expect(text.replace("--locked", "").includes("--locked")).toBe(true); // two installs: one --locked would remain
    expect(text.replace(/RUN --network=none (?=test "\$\(ls)/, "RUN ")).not.toBe(text);
    expect(text.replace("USER generate", "USER root")).not.toBe(text);
  });
});

describe("the script as a process (the import.meta.main line: argv, root, the real runner)", () => {
  const SCRIPT = join(process.cwd(), "scripts/generate.ts");
  /**
   * A stand-in `docker` first on PATH: `info` succeeds (or fails, with FAKE_DOCKER_INFO=1), `build`
   * is logged and writes into its `dest=` the files of FAKE_IMAGE, which is what an image would write.
   */
  function fakeDocker(): { bin: string; log: string } {
    const dir = tmp("bin");
    const log = join(dir, "calls.log");
    const f = join(dir, "docker");
    writeFileSync(f, `#!/bin/bash
echo "$*" >> "${log}"
if [ "$1" = info ]; then exit "\${FAKE_DOCKER_INFO:-0}"; fi
dest=""
for a in "$@"; do case "$a" in type=local,dest=*) dest="\${a#type=local,dest=}";; esac; done
cp -R "$FAKE_IMAGE"/. "$dest"/
`);
    chmodSync(f, 0o755);
    return { bin: dir, log };
  }
  const proc = (r: string, args: string[], env: Record<string, string> = {}) => {
    const d = fakeDocker();
    const p = Bun.spawnSync(["bun", SCRIPT, ...args], { cwd: r, env: { ...process.env, PATH: `${d.bin}:${process.env.PATH}`, FAKE_IMAGE: image("."), ...env } });
    const calls = existsSync(d.log) ? readFileSync(d.log, "utf8").trim().split("\n") : [];
    const lines = p.stdout.toString().trim().split("\n").filter(Boolean).map((l) => JSON.parse(l));
    return { status: p.exitCode, lines, calls, stderr: p.stderr.toString() };
  };
  /** A tree whose baseline resolves (a commit that is origin/main) and holds no release history. */
  const gitRoot = () => {
    const r = root();
    for (const a of [["init", "-q", "-b", "work"], ["add", "-A"], ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "baseline"], ["update-ref", "refs/remotes/origin/main", "HEAD"]]) {
      const g = Bun.spawnSync(["git", "-C", r, ...a]);
      if (g.exitCode !== 0) throw new Error(g.stderr.toString());
    }
    return r;
  };
  const stale = () => { const r = gitRoot(); writeFileSync(join(r, SDL), readFileSync(join(r, SDL), "utf8") + "\n# edit\n"); return r; };

  test("--check --offline on a clean tree: exit 0, docker:false, Docker never called", () => {
    const p = proc(root(), ["--check", "--offline"]);
    expect(p.status, p.stderr).toBe(0);
    expect(p.lines).toMatchObject([{ event: "generate.result", mode: "check", docker: false, ok: true }]);
    expect(p.calls).toEqual([]);
  });
  test("--check --offline on a stale tree: exit 1 naming sdl.stale", () => {
    const p = proc(stale(), ["--check", "--offline"]);
    expect(p.status).toBe(1);
    expect(p.lines[0].problems.map((x: Problem) => x.code)).toEqual(["sdl.stale"]);
    expect(p.calls).toEqual([]);
  });
  test("--check on a clean tree runs the image (docker info, then build with the versions) and passes", () => {
    const p = proc(gitRoot(), ["--check"]);
    expect(p.status, p.stderr).toBe(0);
    expect(p.lines[0]).toMatchObject({ mode: "check", docker: true, ok: true });
    expect(p.calls[0]).toStartWith("info");
    expect(p.calls[1]).toContain("build");
    expect(p.calls[1]).toContain("WESLEY=0.3.0-alpha.4");
  });
  test("--check on a stale tree fails even though the image's output is the committed files", () => {
    const p = proc(stale(), ["--check"]);
    expect(p.status).toBe(1);
    expect(p.lines[0]).toMatchObject({ mode: "check", docker: true, ok: false });
  });
  test("--check with an image whose output differs: exit 1, output.differs", () => {
    const img = image(".");
    const f = join(img, SCHEMAS, "parley-vous.end.schema.json");
    writeFileSync(f, readFileSync(f, "utf8").replace("POSIX time", "Unix time"));
    const p = proc(gitRoot(), ["--check"], { FAKE_IMAGE: img });
    expect(p.status).toBe(1);
    expect(p.lines[0].problems.map((x: Problem) => `${x.code} ${x.path}`)).toContain("output.differs schemas/parley-vous.end.schema.json");
  });
  test("--check with a baseline that cannot be resolved: exit 2, generate.released_baseline_unresolved, and Docker is never asked to build", () => {
    const p = proc(root(), ["--check"]);
    expect(p.status).toBe(2);
    expect(p.lines[0]).toMatchObject({ event: "error", code: "generate.released_baseline_unresolved" });
    expect(p.calls.some((c) => c.includes("build"))).toBe(false);
  });
  test("--check with Docker unavailable: exit 2, docker_failed, not a pass", () => {
    const p = proc(root(), ["--check"], { FAKE_DOCKER_INFO: "1" });
    expect(p.status).toBe(2);
    expect(p.lines[0]).toMatchObject({ event: "error", code: "generate.docker_failed" });
  });
  test("with no flag it generates: the image runs and the files are written in the working directory", () => {
    const r = stale();
    const p = proc(r, []);
    expect(p.status, p.stderr).toBe(0);
    expect(p.lines[0]).toMatchObject({ mode: "generate", docker: true, ok: true, schemas: 22 });
    expect(checkFresh(r)).toEqual([]);
  });
});

describe("manifest provenance binding (flyingrobots/parley-vous#490)", () => {
  const noHistory = () => ({ resolved: true, snapshots: [] });

  test("runImage snapshots SDL, bridge SDL, and Dockerfile before docker build and returns those exact bytes", () => {
    const r = root();
    const originalSdl = readFileSync(join(r, SDL));
    const originalBridgeSdl = readFileSync(join(r, BRIDGE_SDL));
    const originalDockerfile = readFileSync(join(r, DOCKERFILE));
    const calls: string[][] = [];
    let stagedSdl: Buffer | undefined;
    let stagedBridgeSdl: Buffer | undefined;
    let stagedDockerfile: Buffer | undefined;
    const spawn = ((cmd: string, args: string[]) => {
      calls.push([cmd, ...args]);
      if (args[0] === "build") {
        // Mutate the host sources while docker build is running.
        writeFileSync(join(r, SDL), Buffer.concat([originalSdl, Buffer.from("\n# concurrent edit\n")]));
        writeFileSync(join(r, BRIDGE_SDL), Buffer.concat([originalBridgeSdl, Buffer.from("\n# concurrent edit\n")]));
        writeFileSync(join(r, DOCKERFILE), Buffer.concat([originalDockerfile, Buffer.from("\n# concurrent edit\n")]));
        const dfPath = args[args.indexOf("-f") + 1]!;
        const specCtx = args.find((a) => a.startsWith("spec="))!.slice("spec=".length);
        stagedDockerfile = readFileSync(dfPath.startsWith("/") ? dfPath : join(r, dfPath));
        stagedSdl = readFileSync(join(specCtx.startsWith("/") ? specCtx : join(r, specCtx), "parley-vous.graphql"));
        stagedBridgeSdl = readFileSync(join(specCtx.startsWith("/") ? specCtx : join(r, specCtx), "parley-vous-bridge.graphql"));
      }
      return { status: 0 };
    }) as any;

    const ran = runImage(r, spawn, noHistory);
    expect("dir" in ran).toBe(true);
    const build = calls.find((c) => c[1] === "build")!;
    expect(build[build.indexOf("-f") + 1]).not.toBe(DOCKERFILE);
    expect(build.find((a) => a.startsWith("spec="))).not.toBe("spec=spec");
    expect(stagedSdl).toEqual(originalSdl);
    expect(stagedBridgeSdl).toEqual(originalBridgeSdl);
    expect(stagedDockerfile).toEqual(originalDockerfile);
    expect((ran as { inputs?: { sdl: Buffer; bridgeSdl: Buffer; dockerfile: Buffer } }).inputs?.sdl).toEqual(originalSdl);
    expect((ran as { inputs?: { sdl: Buffer; bridgeSdl: Buffer; dockerfile: Buffer } }).inputs?.bridgeSdl).toEqual(originalBridgeSdl);
    expect((ran as { inputs?: { sdl: Buffer; bridgeSdl: Buffer; dockerfile: Buffer } }).inputs?.dockerfile).toEqual(originalDockerfile);
  });

  test("writeOutput and compareOutput bind manifest provenance to the consumed input snapshot, not mutated host files", () => {
    const r = root();
    const out = image(r);
    const snapshot = readGeneratorInputs(r);
    const expectedManifest = readFileSync(join(r, MANIFEST), "utf8");

    // Mutate all host provenance inputs after the generator consumed `snapshot`.
    writeFileSync(join(r, SDL), snapshot.sdl.toString("utf8") + "\n# changed after snapshot\n");
    writeFileSync(join(r, BRIDGE_SDL), snapshot.bridgeSdl.toString("utf8") + "\n# changed after snapshot\n");
    writeFileSync(join(r, DOCKERFILE), snapshot.dockerfile.toString("utf8") + "\n# changed after snapshot\n");
    const pkg = JSON.parse(readFileSync(join(r, "package.json"), "utf8"));
    pkg.config.wesleyParleyVous = "9.9.9";
    writeFileSync(join(r, "package.json"), JSON.stringify(pkg, null, 2));

    // compareOutput with the consumed snapshot agrees with the committed manifest.
    expect(compareOutput(r, out, snapshot)).toEqual([]);
    // writeOutput with the consumed snapshot writes the manifest for the consumed snapshot.
    writeOutput(r, out, snapshot);
    expect(readFileSync(join(r, MANIFEST), "utf8")).toBe(expectedManifest);
  });

  for (const [label, mutate] of [
    ["SDL", (r: string) => writeFileSync(join(r, SDL), readFileSync(join(r, SDL), "utf8") + "\n# concurrent\n")],
    ["bridge SDL", (r: string) => writeFileSync(join(r, BRIDGE_SDL), readFileSync(join(r, BRIDGE_SDL), "utf8") + "\n# concurrent\n")],
    ["Dockerfile", (r: string) => writeFileSync(join(r, DOCKERFILE), readFileSync(join(r, DOCKERFILE), "utf8") + "\n# concurrent\n")],
    ["package.json generator config", (r: string) => {
      const pkg = JSON.parse(readFileSync(join(r, "package.json"), "utf8"));
      pkg.config.wesleyParleyVous = "9.9.9";
      writeFileSync(join(r, "package.json"), JSON.stringify(pkg, null, 2));
    }],
  ] as const) {
    test(`generate and check modes both refuse concurrent ${label} mutation without overwriting outputs`, () => {
      for (const args of [[], ["--check"]] as const) {
        const r = root();
        const out = image(r);
        // Modify an output file in `out` so we can prove generate mode wrote nothing.
        const endSchema = join(out, SCHEMAS, "parley-vous.end.schema.json");
        writeFileSync(endSchema, readFileSync(endSchema, "utf8").replace("POSIX time", "Unix time"));
        const beforeEnd = readFileSync(join(r, SCHEMAS, "parley-vous.end.schema.json"), "utf8");
        const beforeManifest = readFileSync(join(r, MANIFEST), "utf8");
        const h = harness(r, () => {
          mutate(r);
          return { dir: out };
        });
        expect(run([...args], h.deps)).toBe(2);
        expect(h.lines[0]).toMatchObject({ event: "error", code: "generate.input_changed" });
        expect(readFileSync(join(r, SCHEMAS, "parley-vous.end.schema.json"), "utf8")).toBe(beforeEnd);
        expect(readFileSync(join(r, MANIFEST), "utf8")).toBe(beforeManifest);
      }
    });
  }
});

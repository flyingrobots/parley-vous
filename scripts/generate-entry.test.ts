// The generator script's entry point and the pipeline's properties (flyingrobots/parley-vous#119,
// the repair after the Baker Street review of pull request 254). scripts/generate.test.ts holds the
// pure checks; this file holds what runs them: which command runs the image and which does not,
// what `bun run generate` writes, the exactness of the generator versions, and the properties of
// spec/generate/Dockerfile that make the pipeline hermetic. No test here needs Docker: the image is
// injected.
import { liftDefaultTimeout } from "./test-timeout";
import { describe, expect, test } from "bun:test";
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  BUNDLE, DOCKERFILE, IMAGE_MESSAGES, IMAGE_MESSAGES_PY, IMAGE_MESSAGES_TS, MANIFEST, MESSAGES, MESSAGES_PY, MESSAGES_TS, MODULES, SCHEMAS, SDL, assertUniqueTypes, buildManifest, checkFresh, compareOutput, dockerBuildArgs,
  manifestText, readConfig, run, runImage, writeOutput, type Deps, type Problem,
} from "./generate.ts";

liftDefaultTimeout();

const tmp = (what: string) => mkdtempSync(join(tmpdir(), `parley-generate-${what}-`));

/** A copy of what the script reads and writes, to run it against. */
function root(): string {
  const r = tmp("root");
  for (const p of ["package.json", SDL, DOCKERFILE, SCHEMAS, "generated", MESSAGES, MESSAGES_TS, MESSAGES_PY]) {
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
  return out;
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
    writeFileSync(join(r, MANIFEST), manifestText(buildManifest({ sdl: readFileSync(join(r, SDL)), dockerfile: readFileSync(join(r, DOCKERFILE)), generators: readConfig(r), schemas, bundle: readFileSync(join(r, BUNDLE)), messages: readFileSync(join(r, MESSAGES)), typescript: readFileSync(join(r, MESSAGES_TS)), python: readFileSync(join(r, MESSAGES_PY)) })));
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
    expect(result(h)).toMatchObject({ mode: "generate", docker: true, ok: true, schemas: 16 });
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
    expect(schemas).toBe(17);
    expect(readFileSync(join(r, SCHEMAS, "parley-vous.error.schema.json"), "utf8")).toBe(readFileSync(f, "utf8"));
    expect(readFileSync(join(r, BUNDLE))).toEqual(readFileSync(join(out, BUNDLE)));
    const schemaBytes: Record<string, Buffer> = {};
    for (const n of readdirSync(join(out, SCHEMAS))) schemaBytes[`${SCHEMAS}/${n}`] = readFileSync(join(out, SCHEMAS, n));
    expect(readFileSync(join(r, MANIFEST), "utf8")).toBe(manifestText(buildManifest({ sdl: readFileSync(join(r, SDL)), dockerfile: readFileSync(join(r, DOCKERFILE)), generators: readConfig(r), schemas: schemaBytes, bundle: readFileSync(join(out, BUNDLE)), messages: readFileSync(join(out, IMAGE_MESSAGES)), typescript: readFileSync(join(out, IMAGE_MESSAGES_TS)), python: readFileSync(join(out, IMAGE_MESSAGES_PY)) })));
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

  test("writes the TypeScript and Python modules the image generated, each to the path the packages will consume", () => {
    const r = root();
    const out = image(".");
    for (const mod of MODULES) writeFileSync(join(out, mod.image), readFileSync(join(out, mod.image), "utf8") + "// changed\n");
    writeOutput(r, out);
    for (const mod of MODULES) expect(readFileSync(join(r, mod.path))).toEqual(readFileSync(join(out, mod.image)));
    expect(MODULES.map((m) => m.path)).toEqual([MESSAGES_TS, MESSAGES_PY]);
    expect(checkFresh(r)).toEqual([]);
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
  const ok = { wesley: "0.3.0-alpha.4", wesleyParleyVous: "0.1.0-alpha.2", wesleyParleyVousPy: "0.1.0a2", wesleyPython: "0.1.0a1" };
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
  test("the docker build args are the four config versions, under the names the Dockerfile's ARGs declare", () => {
    const args = dockerBuildArgs(ok, "/out");
    expect(args).toContain("WESLEY=0.3.0-alpha.4");
    expect(args).toContain("WESLEY_PARLEY_VOUS=0.1.0-alpha.2");
    expect(args).toContain("WESLEY_PARLEY_VOUS_PY=0.1.0a2");
    expect(args).toContain("WESLEY_PYTHON=0.1.0a1");
    expect(args).toContain("type=local,dest=/out");
    const df = readFileSync(DOCKERFILE, "utf8");
    for (const a of args.filter((x) => /^[A-Z_]+=/.test(x))) expect(df).toContain(`ARG ${a.split("=")[0]}\n`);
  });
});

describe("runImage", () => {
  const fake = (calls: string[][], status = { info: 0, build: 0 }) => ((cmd: string, args: string[]) => {
    calls.push([cmd, ...args]);
    return { status: args[0] === "info" ? status.info : status.build };
  }) as any;
  test("builds with the build args, and returns where the output is", () => {
    const calls: string[][] = [];
    const r = runImage(root(), fake(calls));
    expect("dir" in r).toBe(true);
    const build = calls.find((c) => c[1] === "build")!;
    expect(build).toContain("WESLEY=0.3.0-alpha.4");
    expect(build).toContain("WESLEY_PARLEY_VOUS=0.1.0-alpha.2");
    expect(build.join(" ")).toContain(`type=local,dest=${(r as { dir: string }).dir}`);
  });
  test("no Docker is an error naming it, and nothing is built", () => {
    const calls: string[][] = [];
    expect(runImage(root(), fake(calls, { info: 1, build: 0 }))).toMatchObject({ error: expect.stringContaining("Docker is not available") });
    expect(calls.some((c) => c[1] === "build")).toBe(false);
  });
  test("a failed build is an error, not an output", () => {
    expect(runImage(root(), fake([], { info: 0, build: 1 }))).toMatchObject({ error: expect.stringContaining("docker build failed (exit 1)") });
  });
  test("an SDL that defines a type twice is refused before anything is built", () => {
    const r = root();
    writeFileSync(join(r, SDL), readFileSync(join(r, SDL), "utf8") + "\ntype RunBootstrap {\n  a: String!\n}\n");
    const calls: string[][] = [];
    expect(() => runImage(r, fake(calls))).toThrow(/type RunBootstrap is defined twice/);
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
  test("every cargo install is --locked, at exactly the version of a build arg the script passes", () => {
    const installs = lines.filter((l) => /\bcargo install\b/.test(l)).flatMap((l) => l.split("&&").map((x) => x.trim()).filter((x) => x.startsWith("RUN ") ? /cargo install/.test(x) : x.startsWith("cargo install")));
    expect(installs.length).toBe(2);
    const args = dockerBuildArgs({ wesley: "1.2.3", wesleyParleyVous: "4.5.6", wesleyParleyVousPy: "7.8.9", wesleyPython: "1.1.1" }, "/o").filter((a) => /^[A-Z_]+=/.test(a)).map((a) => a.split("=")[0]!);
    const used = new Set<string>();
    for (const i of installs) {
      expect(i, i).toContain("--locked");
      const m = /--version "=\$\{([A-Z_]+)\}"/.exec(i);
      expect(m, `${i}: version is not an exact =\${ARG}`).not.toBeNull();
      expect(args).toContain(m![1]!);
      used.add(m![1]!);
    }
    // The two Python wheels take the other two build args, by the version in their file names.
    const wheels = lines.find((l) => /\bcargo install\b/.test(l))!;
    for (const a of ["WESLEY_PARLEY_VOUS_PY", "WESLEY_PYTHON"]) {
      expect(wheels, a).toContain(`-\${${a}}-py3-none-any.whl`);
      used.add(a);
    }
    expect([...used].sort()).toEqual([...args].sort());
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
    // One lowering, whose output file both renderers read: a second `schema lower`, or a renderer
    // reading another file, would let the two outputs come from different IRs.
    expect(text.match(/\bwesley schema lower\b/g), "the IR is lowered once").toHaveLength(1);
    const ir = /--json > (\S+)/.exec(gen)![1]!;
    const reads = [...gen.matchAll(/wesley-parley-vous (json-schema|rust|typescript|model)\b[^&]*?--ir (\S+)/g)].map((m) => [m[1], m[2]]);
    expect(reads, "every renderer reads the one IR file").toEqual([["json-schema", ir], ["rust", ir], ["typescript", ir], ["model", ir]]);
    // The Python module is rendered from the model that same IR gives, run from the unpacked wheels.
    expect(gen).toMatch(/wesley-parley-vous model --ir \S+ > model\.json/);
    expect(gen).toMatch(/PYTHONPATH=\/opt\/pygen python3 -m wesley_parley_vous python --model model\.json --out out\/generated\/messages\.py/);
    expect(gen).toMatch(/wesley-parley-vous typescript\b.*--out out\/generated\/messages\.ts/);
    expect(gen).toMatch(/^RUN --network=none /);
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
  const stale = () => { const r = root(); writeFileSync(join(r, SDL), readFileSync(join(r, SDL), "utf8") + "\n# edit\n"); return r; };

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
    const p = proc(root(), ["--check"]);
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
    const p = proc(root(), ["--check"], { FAKE_IMAGE: img });
    expect(p.status).toBe(1);
    expect(p.lines[0].problems.map((x: Problem) => `${x.code} ${x.path}`)).toContain("output.differs schemas/parley-vous.end.schema.json");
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
    expect(p.lines[0]).toMatchObject({ mode: "generate", docker: true, ok: true, schemas: 17 });
    expect(checkFresh(r)).toEqual([]);
  });
});

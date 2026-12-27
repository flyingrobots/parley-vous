// What the SDL's interim directives must keep (SDL-5 in docs/topics/message-sdl/test-plan.md).
// The derivation that once checked this, scripts/sdl-to-json-schema.ts, was deleted when
// `bun run generate` took over (flyingrobots/parley-vous#119): the generator now refuses a
// directive it does not know, so what stays here is the documentation's side. Each directive the
// SDL declares names, in the comment above it, the one Wesley issue that will replace it, and the
// table in docs/topics/message-sdl/README.md lists the same directives with the same issues.
import { describe, expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { assertUniqueTypes } from "./generate.ts";

describe("interim directives are declared and documented (SDL-5)", () => {
  test("SDL-5a: the SDLs' declarations and the docs table list the same directives and issues", () => {
    // Both SDLs, the protocol's and the bridge's (flyingrobots/parley-vous#330): a directive declared in
    // both names the same issue, and `@parley_vous_payload` is the generator's own, so its issue is
    // the generator's.
    const ISSUE = /flyingrobots\/wesley(?:-parley-vous)?#\d+/g;
    const declared = new Map<string, string[]>();
    for (const file of ["spec/parley-vous.graphql", "spec/parley-vous-bridge.graphql"]) {
      const lines = readFileSync(file, "utf8").split("\n");
      lines.forEach((line, i) => {
        const m = /^directive @(parley_vous_\w+)/.exec(line);
        if (!m) return;
        const issues: string[] = [];
        for (let j = i - 1; j >= 0 && lines[j]!.startsWith("#"); j--) issues.push(...(lines[j]!.match(ISSUE) ?? []));
        expect({ file, name: m[1], count: issues.length }).toEqual({ file, name: m[1], count: 1 });
        if (declared.has(m[1]!)) expect({ file, name: m[1], issues }).toEqual({ file, name: m[1], issues: declared.get(m[1]!)! });
        declared.set(m[1]!, issues);
      });
    }
    expect(declared.size).toBeGreaterThan(0);
    expect(declared.has("parley_vous_payload")).toBe(true);

    const doc = readFileSync("docs/topics/message-sdl/README.md", "utf8");
    const rows = new Map<string, string>();
    for (const m of doc.matchAll(/^\| `@(parley_vous_\w+)[^`]*` \|.*\| (flyingrobots\/wesley(?:-parley-vous)?#\d+) \|$/gm)) rows.set(m[1]!, m[2]!);
    expect(Object.fromEntries([...rows].sort())).toEqual(Object.fromEntries([...declared].map(([k, v]) => [k, v[0]!]).sort()));
  });

  test("a directive both SDLs declare is declared alike in each", () => {
    const decls = (file: string) => new Map([...readFileSync(file, "utf8").matchAll(/^directive @(parley_vous_\w+)(.*)$/gm)].map((m) => [m[1]!, m[2]!]));
    const protocol = decls("spec/parley-vous.graphql"), bridge = decls("spec/parley-vous-bridge.graphql");
    let shared = 0;
    for (const [name, rest] of bridge) if (protocol.has(name)) { expect({ name, rest }).toEqual({ name, rest: protocol.get(name)! }); shared++; }
    expect(shared).toBeGreaterThan(0);
  });

  test("SDL-1a: the SDL declares exactly the messages the manifest records, one schema each", () => {
    const sdl = readFileSync("spec/parley-vous.graphql", "utf8");
    const ids = [...sdl.matchAll(/@parley_vous_message\(\s*id:\s*"([^"]+)"/g)].map((m) => m[1]!).sort();
    const payloadNames = [...sdl.matchAll(/^type\s+(\w+)\s+[^{]*@parley_vous_payload\b/gm)].map((m) => m[1]!).sort();
    const manifest = JSON.parse(readFileSync("generated/manifest.json", "utf8"));
    const recordedPaths = Object.keys(manifest.schemas);
    const messagePaths = recordedPaths.filter((p) => /\/schemas\/([^/]+)\/([^/]+)$/.test(String(JSON.parse(readFileSync(p, "utf8")).$id ?? "")));
    const stem = (p: string) => p.replace(/^schemas\//, "").replace(/\.schema\.json$/, "");
    const recorded = messagePaths.map(stem).sort();
    const payloadRecorded = recordedPaths.filter((p) => !messagePaths.includes(p)).map(stem).sort();
    expect(ids).toEqual(recorded);
    expect(payloadRecorded).toEqual(payloadNames);
    expect(ids).toHaveLength(20);
  });

  test("SDL-6g: a type defined twice is refused before Wesley merges the two", () => {
    const sdl = "type A @parley_vous_open {\n  a: String!\n}\n\ntype A {\n  a: String!\n}\n";
    expect(() => assertUniqueTypes(sdl, "x.graphql")).toThrow(/type A is defined twice/);
    expect(() => assertUniqueTypes("type A {\n  a: String!\n}\nextend type A {\n  b: String\n}\n", "x.graphql")).not.toThrow();
    expect(() => assertUniqueTypes(readFileSync("spec/parley-vous.graphql", "utf8"), "spec/parley-vous.graphql")).not.toThrow();
    expect(() => assertUniqueTypes(readFileSync("spec/parley-vous-bridge.graphql", "utf8"), "spec/parley-vous-bridge.graphql")).not.toThrow();
  });
});

describe("integers are bounded (spec 4.4, flyingrobots/parley-vous#256)", () => {
  test("every integer in every message schema has a maximum, and none is above 2^53-1", () => {
    const missing: string[] = [];
    const walk = (node: unknown, where: string): void => {
      if (Array.isArray(node)) return node.forEach((n, i) => walk(n, `${where}/${i}`));
      if (node === null || typeof node !== "object") return;
      const o = node as Record<string, unknown>;
      if ("const" in o) {
        // a constant is bounded by itself
      } else if (o.type === "integer" || (Array.isArray(o.type) && o.type.includes("integer"))) {
        if (typeof o.maximum !== "number" && typeof o.maximum !== "bigint") missing.push(where);
        else expect(o.maximum).toBeLessThanOrEqual(2 ** 53 - 1);
      }
      for (const [k, v] of Object.entries(o)) walk(v, `${where}/${k}`);
    };
    const files = readdirSync("schemas").filter((f) => {
      if (!f.endsWith(".schema.json")) return false;
      const doc = JSON.parse(readFileSync(`schemas/${f}`, "utf8"));
      return /\/schemas\/([^/]+)\/([^/]+)$/.test(String(doc.$id ?? ""));
    });
    expect(files).toHaveLength(20);
    for (const f of files) {
      // the digits are read from the text as well, so a bound a parser rounded would show
      for (const m of readFileSync(`schemas/${f}`, "utf8").matchAll(/"maximum": (\d+)/g)) expect(BigInt(m[1]!)).toBeLessThanOrEqual(9007199254740991n);
    }
    for (const f of files) walk(JSON.parse(readFileSync(`schemas/${f}`, "utf8")), f);
    expect(missing).toEqual([]);
  });

  test("the maximum directive takes an Int64, not a GraphQL Int, so a GraphQL validator accepts 2^53-1", () => {
    const sdl = readFileSync("spec/parley-vous.graphql", "utf8");
    // GraphQL's Int is 32-bit: graphql-js refuses the literal 9007199254740991 for `Int!`, and
    // accepts it for a custom scalar. The generator reads the value as a 64-bit integer either way.
    expect(sdl).toContain("directive @parley_vous_maximum(value: Int64!) on FIELD_DEFINITION");
    expect(sdl).toContain("scalar Int64");
  });
});

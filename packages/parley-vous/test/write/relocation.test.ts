// Every fallback from the repository receipt directory to the state directory says why (spec §5,
// "Say why", draft; the owner's ruling of 2026-12-02): a `receipt.relocated` warning with the
// problem, the remedy and the path the remedy applies to. The causes and their words are the
// core's (crates/parley-vous-core/src/write/place.rs); each is planted here and read from
// `chooseLocation`, with a fixed run id so a file can be put at the receipt's own name.
import { afterAll, describe, expect, test } from "bun:test";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { chooseLocation, isLocationFailure } from "../../../../scripts/lib/location.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const root = mkdtempSync(join(tmpdir(), "parley-reloc-"));
const asRoot = typeof process.getuid === "function" && process.getuid() === 0;
const restore: string[] = [];
afterAll(() => { for (const p of restore) { try { chmodSync(p, 0o755); } catch { /* gone */ } } });

let n = 0;
function world() {
  const base = mkdtempSync(join(root, `w${n++}-`));
  const cwd = join(base, "work"), state = join(base, "state");
  mkdirSync(cwd); mkdirSync(state);
  return { base, cwd, state, env: { XDG_STATE_HOME: state }, pv: join(cwd, ".parley-vous"), file: join(cwd, ".parley-vous", ".gitignore"), dir: join(cwd, ".parley-vous", "receipts") };
}
function placed(w: ReturnType<typeof world>, secrets: string[] = []) {
  const l = chooseLocation({ cwd: w.cwd, run: RUN, env: w.env, secrets: new Set(secrets) });
  if (isLocationFailure(l)) throw new Error(JSON.stringify(l));
  expect(l.where).toBe("state");
  const warning = l.warning as { code: string; problem: string; remedy: string; remedy_target?: string };
  expect(warning.code).toBe("receipt.relocated");
  expect(warning.problem.endsWith("so the receipt went to the state directory")).toBe(true);
  expect(warning.remedy.endsWith(", or leave the receipt where it went")).toBe(true);
  return warning;
}

describe("every fallback to the state directory is explained", () => {
  test("a declared secret in a name the writer would create", () => {
    const w = world();
    const secret = "gitignore";
    const warning = placed(w, [secret]);
    expect(warning.problem).toContain("carrying a declared secret value");
    expect(warning.remedy_target).toBeUndefined();
    expect(existsSync(w.pv)).toBe(false);
  });

  for (const [name, content, words] of [
    ["no line *", "*.log\n", "exists without a line consisting of *"],
    ["a negation", "*\n!rec*\n", "its negation !rec*"],
    ["a NUL", "*\nx\u0000y\n", "NUL byte"],
  ] as const) {
    test(`the ignore-file rule: ${name}`, () => {
      const w = world();
      mkdirSync(w.pv); writeFileSync(w.file, content);
      const warning = placed(w);
      expect(warning.problem).toContain(words);
      expect(warning.problem).toContain("a user's file and was left alone");
      expect(warning.remedy_target).toBe(w.file);
    });
  }

  test("a .gitignore that is a symbolic link", () => {
    const w = world();
    mkdirSync(w.pv); writeFileSync(join(w.cwd, "shared"), "*\n"); symlinkSync(join(w.cwd, "shared"), w.file);
    const warning = placed(w);
    expect(warning.problem).toContain("is a symbolic link, which git does not read as a .gitignore");
    expect(warning.remedy_target).toBe(w.file);
  });

  test("a .gitignore that cannot be read: a directory, and a link that does not resolve", () => {
    for (const plant of [(w: ReturnType<typeof world>) => { mkdirSync(w.pv); mkdirSync(w.file); }, (w: ReturnType<typeof world>) => { mkdirSync(w.pv); symlinkSync(join(w.base, "elsewhere"), w.file); }]) {
      const w = world();
      plant(w);
      const warning = placed(w);
      expect(warning.problem).toContain("could not be read");
      expect(warning.remedy_target).toBe(w.file);
      expect(existsSync(join(w.base, "elsewhere"))).toBe(false);
    }
  });

  test("a .gitignore that cannot be created: the temporary file is taken, or the directory is not writable", () => {
    const w = world();
    mkdirSync(w.pv); writeFileSync(join(w.pv, `.gitignore.${RUN}.tmp`), "theirs\n");
    const warning = placed(w);
    expect(warning.problem).toContain("could not be created");
    expect(warning.problem).toContain("already there and is not this run's");
    expect(warning.remedy_target).toBe(w.file);
    expect(existsSync(join(w.pv, `.gitignore.${RUN}.tmp`))).toBe(true);
    if (asRoot) return;
    const r = world();
    mkdirSync(r.pv); chmodSync(r.pv, 0o555); restore.push(r.pv);
    const w2 = placed(r);
    expect(w2.problem).toContain("could not be created");
    expect(w2.remedy_target).toBe(r.file);
  });

  test(".parley-vous is a file, or cannot be used as a directory", () => {
    const f = world();
    writeFileSync(f.pv, "x");
    const warning = placed(f);
    expect(warning.problem).toContain("is not a directory");
    expect(warning.remedy_target).toBe(f.pv);
    const l = world();
    symlinkSync(join(l.base, "elsewhere"), l.pv);
    const w2 = placed(l);
    expect(w2.problem).toContain("could not be used as a directory");
    expect(w2.remedy_target).toBe(l.pv);
    expect(existsSync(join(l.base, "elsewhere"))).toBe(false);
    if (asRoot) return;
    const r = world();
    chmodSync(r.cwd, 0o555); restore.push(r.cwd);
    expect(placed(r).remedy_target).toBe(r.pv);
  });

  test("receipts cannot be used as a directory, or the receipt cannot be created in it", () => {
    const d = world();
    mkdirSync(d.pv); writeFileSync(d.file, "*\n"); symlinkSync(join(d.base, "elsewhere"), d.dir);
    const w1 = placed(d);
    expect(w1.problem).toContain("could not be used as a directory");
    expect(w1.remedy_target).toBe(d.dir);
    expect(existsSync(join(d.base, "elsewhere"))).toBe(false);
    const r = world();
    mkdirSync(r.dir, { recursive: true }); writeFileSync(r.file, "*\n");
    symlinkSync(join(r.base, "elsewhere"), join(r.dir, `${RUN}.jsonl`));
    const w2 = placed(r);
    expect(w2.problem).toContain("could not be created (the name is taken");
    expect(w2.remedy_target).toBe(join(r.dir, `${RUN}.jsonl`));
    expect(existsSync(join(r.base, "elsewhere"))).toBe(false);
  });

  test("a placement in the repository says nothing", () => {
    const w = world();
    const l = chooseLocation({ cwd: w.cwd, run: RUN, env: w.env });
    if (isLocationFailure(l)) throw new Error("placed");
    expect(l.where).toBe("repo");
    expect(l.warning).toBeUndefined();
  });
});

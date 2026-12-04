#!/usr/bin/env bun
// The version gate's failure cases (flyingrobots/parley-vous#122), run through the real pipeline.
//
// The hermetic image (spec/generate/Dockerfile) runs `wesley-parley-vous versions --released
// schemas/released` after it renders the schemas: spec §4.5 says a released version never changes
// and an unreleased one is bumped as far as its change needs. The rules are the generator's and are
// not written a second time here. This script plants a released tree in a temporary copy of the
// pipeline's inputs and runs the image on it, so each failure is the real command's, and it needs
// Docker: it is not a `bun test`. CI's `generate` job runs it after `bun run generate:check`.
//
//   bun run generate:versions-cases           every case
//   bun run generate:versions-cases -- NAME   one case
//
// Each case names the message it plants, and a failing case must name that message in the log.
// Exit: 0 every case behaved, 1 a case did not, 2 could not run.

import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DOCKERFILE, SCHEMAS, SDL, runImageCaptured } from "./generate.ts";

/** The message every case plants. */
export const ID = "parley-vous.end";

export interface Case { name: string; fails: boolean; plant: (root: string) => void }

const schemaFile = (root: string) => join(root, SCHEMAS, `${ID}.schema.json`);
const snapshotPath = (root: string, version: string) => join(root, SCHEMAS, "released", ID, `${version}.schema.json`);

function snapshot(root: string, version: string, change: (doc: Record<string, any>) => void = () => {}): void {
  const doc = JSON.parse(readFileSync(schemaFile(root), "utf8"));
  doc.$id = String(doc.$id).replace(/[^/]+$/, version);
  doc.properties._schema.properties.version.const = version;
  change(doc);
  mkdirSync(join(root, SCHEMAS, "released", ID), { recursive: true });
  writeFileSync(snapshotPath(root, version), JSON.stringify(doc, null, 2) + "\n");
}

/** The SDL with the planted message's version moved. */
function setVersion(root: string, version: string): void {
  const sdl = readFileSync(join(root, SDL), "utf8");
  const from = `@parley_vous_message(id: "${ID}", version: "1.0.0"`;
  if (!sdl.includes(from)) throw new Error(`${SDL}: no ${ID} at 1.0.0 to move`);
  writeFileSync(join(root, SDL), sdl.replace(from, `@parley_vous_message(id: "${ID}", version: "${version}"`));
}

export const CASES: Case[] = [
  // The released tree holds exactly what the SDL renders at its version: nothing has changed.
  { name: "clean", fails: false, plant: (r) => snapshot(r, "1.0.0") },
  // A released version whose schema is not its snapshot's.
  { name: "changed-released-version", fails: true, plant: (r) => snapshot(r, "1.0.0", (d) => { d.title = "a released title that was edited"; }) },
  // An unreleased version bumped less than its change needs: a patch over a release, for a new required field.
  {
    name: "too-small-bump",
    fails: true,
    plant: (r) => {
      setVersion(r, "1.0.1");
      snapshot(r, "1.0.0", (d) => {
        const gone = (d.required as string[]).find((k) => !["event", "t", "seq", "run", "_schema"].includes(k));
        if (!gone) throw new Error(`${ID} has no required field of its own to plant a major change with`);
        d.required = (d.required as string[]).filter((k) => k !== gone);
        delete d.properties[gone];
      });
    },
  },
  // An unreleased version below the latest release: the SDL says 1.0.0 and 2.0.0 is released.
  { name: "below-the-latest", fails: true, plant: (r) => snapshot(r, "2.0.0") },
];

/** A copy of the pipeline's inputs in a new temporary directory, with the case planted in it. */
function tree(c: Case): string {
  const root = mkdtempSync(join(tmpdir(), `parley-versions-${c.name}-`));
  for (const p of ["package.json", SDL, DOCKERFILE, SCHEMAS]) {
    mkdirSync(join(root, p, ".."), { recursive: true });
    cpSync(p, join(root, p), { recursive: true });
  }
  c.plant(root);
  return root;
}

export function main(argv: string[]): number {
  const want = argv.filter((a) => !a.startsWith("--"));
  const cases = CASES.filter((c) => want.length === 0 || want.includes(c.name));
  if (cases.length === 0) { console.error(`no such case: ${want.join(", ")}`); return 2; }
  let bad = 0;
  for (const c of cases) {
    const ran = runImageCaptured(tree(c));
    if ("error" in ran) { console.error(`${c.name}: ${ran.error}`); return 2; }
    const named = ran.log.includes(ID);
    const ok = c.fails ? ran.status !== 0 && named : ran.status === 0;
    console.log(JSON.stringify({ case: c.name, expected: c.fails ? "fail naming the message" : "pass", status: ran.status, named, ok }));
    if (!ok) { bad++; if (ran.log) console.error(ran.log.split("\n").slice(-15).join("\n")); }
  }
  return bad === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(main(process.argv.slice(2)));

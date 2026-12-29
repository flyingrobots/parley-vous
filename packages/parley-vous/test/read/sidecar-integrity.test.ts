// A sidecar's stored record must be the record its event expects, and the file must lie inside the
// receipt's directory once every symbolic link is resolved (spec §5; review of PR 261).
import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { readReceiptFile } from "../helpers/authority.ts";

const RUN = "01M81NYC9E28S33150VJB00001";
const OTHER = "01M81NYC9E28S33150VJB00002";
const sha = (b: string) => createHash("sha256").update(b).digest("hex");
const stored = (over: Record<string, unknown> = {}) => JSON.stringify({ event: "x", t: 2, seq: 2, run: RUN, big: "payload", ...over });

function receipt(path: string, text: string, put: (dir: string) => void = () => {}) {
  const dir = mkdtempSync(join(tmpdir(), "parley-sidecar-"));
  mkdirSync(join(dir, "r"));
  put(dir);
  const event = JSON.stringify({ event: "sidecar", t: 1, seq: 3, run: RUN, source: 2, path, bytes: Buffer.byteLength(text), sha256: sha(text), _schema: { id: "parley-vous.sidecar", version: "1.0.0" } });
  const file = join(dir, `${RUN}.jsonl`);
  writeFileSync(file, event + "\n");
  return readReceiptFile(file).bundles[0]!;
}

test("a stored record that is not the event's record is not restored", () => {
  for (const [what, text] of [
    ["another run", stored({ run: OTHER })],
    ["another seq", stored({ seq: 6 })],
    ["a sidecar event", stored({ event: "sidecar", _schema: { id: "parley-vous.sidecar", version: "1.0.0" } })],
  ] as const) {
    const bundle = receipt("r/2.json", text, (dir) => writeFileSync(join(dir, "r", "2.json"), text));
    expect({ what, state: bundle.sidecars[0]!.state, seqs: bundle.records.map((r) => r.seq) }).toEqual({ what, state: "wrong_record", seqs: [3] });
    expect(bundle.defects.map((d) => d.code)).toContain("sidecar.wrong_record");
  }
});

test("a symbolic link out of the receipt's directory is never read", () => {
  const text = stored();
  const bundle = receipt("r/2.json", text, (dir) => {
    const outside = mkdtempSync(join(tmpdir(), "parley-outside-"));
    writeFileSync(join(outside, "secret.json"), text);
    symlinkSync(join(outside, "secret.json"), join(dir, "r", "2.json"));
  });
  expect({ state: bundle.sidecars[0]!.state, actual: bundle.sidecars[0]!.actual, seqs: bundle.records.map((r) => r.seq) }).toEqual({ state: "escapes_bundle", actual: undefined, seqs: [3] });
});

test("an intact sidecar is still restored", () => {
  const text = stored();
  const bundle = receipt("r/2.json", text, (dir) => writeFileSync(join(dir, "r", "2.json"), text));
  expect({ state: bundle.sidecars[0]!.state, seqs: bundle.records.map((r) => r.seq) }).toEqual({ state: "intact", seqs: [2, 3] });
});

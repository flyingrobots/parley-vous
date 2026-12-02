// Two copies of one event agree when they state one value: the members of an object in any order
// (spec §1.3, §4.5 rule (A)). `fold` compared the text of a nested object, which depends on its order.
import { expect, test } from "bun:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readReceiptFile } from "../../src/read/index.ts";

const RUN = "01M81NYC9E28S33150VJB00001";

test("nested members in another order are one value, not a disagreement", () => {
  const line = (o: string) => `{"event":"x","t":1,"seq":1,"run":"${RUN}","o":${o},"_schema":{"id":"t.x","version":"1.0.0"}}`;
  const file = join(mkdtempSync(join(tmpdir(), "parley-order-")), `${RUN}.jsonl`);
  writeFileSync(file, [line('{"a":1,"b":{"c":2,"d":3}}'), line('{"b":{"d":3,"c":2},"a":1}')].join("\n") + "\n");
  const bundle = readReceiptFile(file).bundles[0]!;
  expect(bundle.defects.map((d) => d.code)).toEqual([]);
  expect(bundle.records[0]!.copies).toBe(2);
});

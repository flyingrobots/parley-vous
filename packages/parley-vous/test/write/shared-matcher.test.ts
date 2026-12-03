import { expect, test } from "bun:test";
import { isHistoryRefusal, refuseSuspectedSecrets, type SecretPattern } from "../../src/write/index.ts";

test("a refusal retains its configured patterns after the caller empties the list", () => {
  const patterns: SecretPattern[] = [{ name: "fixture", regex: "synthetic-marker", why: "test input" }];
  const transform = refuseSuspectedSecrets(patterns);
  const record = { seq: 1, detail: "synthetic-marker" };
  expect(isHistoryRefusal(transform(record))).toBe(true);
  patterns.pop();
  expect(isHistoryRefusal(transform(record))).toBe(true);
});

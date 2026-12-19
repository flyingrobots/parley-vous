import { expect, test } from "bun:test";

test("toMatchObject array subset behavior", () => {
  const received = { runs: ["depth", "number"], runs_total: 2 };
  let subsetPasses = false;
  try {
    expect(received).toMatchObject({ runs: ["depth"] });
    subsetPasses = true;
  } catch {
    subsetPasses = false;
  }
  let exactPasses = false;
  try {
    expect(received).toMatchObject({ runs: ["depth"], runs_total: 1 });
    exactPasses = true;
  } catch {
    exactPasses = false;
  }
  console.log(JSON.stringify({ subsetPasses, exactPasses, received }));
});

import { defineTool, main, type MainOptions } from "parley-vous/write";
import { loadReceipts, queryReceipts, type LoadOptions } from "parley-vous/read";
import type { Messages } from "parley-vous";

const tool = defineTool({
  name: "consumer-strict-fixture",
  version: "0.0.0",
  retention: { count: 1 },
  commands: {
    ping: {
      intent: "Strict consumer check",
      effects: { reads: [], writes: [], network: false, idempotent: true },
      emits: [{ id: "example.ok", version: "1.0.0" }],
    },
  },
});

export const runFixture = async (opts: MainOptions): Promise<number> =>
  main(tool, ["ping"], (run) => {
    const _msg: Messages.Line | null = null;
    void _msg;
    run.result({ event: "ok" }, { id: "example.ok", version: "1.0.0" });
  }, opts);

export const readFixture = (opts: LoadOptions) => {
  void loadReceipts(opts);
  return queryReceipts;
};

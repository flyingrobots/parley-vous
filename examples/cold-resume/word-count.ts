import { readFileSync } from "node:fs";
import { defineTool, main, type Messages } from "../../packages/parley-vous/src/write/index.ts";

export const WORD_COUNT_SCHEMA: Messages.EmittedType = {
  id: "example.word_count",
  version: "1.0.0",
};

const wordCountJsonSchema: Record<string, unknown> = {
  $schema: "https://json-schema.org/draft/2020-12/schema",
  title: "example.word_count",
  type: "object",
  additionalProperties: true,
  required: ["event", "t", "seq", "run", "file", "words", "_schema"],
  properties: {
    event: { const: "result" },
    t: { type: "integer", minimum: 0, maximum: 9007199254740991 },
    seq: { type: "integer", minimum: 1, maximum: 9007199254740991 },
    run: { type: "string", minLength: 1 },
    file: { type: "string" },
    words: { type: "integer", minimum: 0 },
    _schema: {
      type: "object",
      additionalProperties: false,
      required: ["id", "version"],
      properties: {
        id: { const: "example.word_count" },
        version: { const: "1.0.0" },
      },
    },
  },
};

export const wordCountTool = defineTool({
  name: "word-count",
  version: "0.1.0",
  retention: { count: 100 },
  commands: {
    count: {
      intent: "Count words in a text file",
      effects: {
        reads: ["text file passed as positional argument"],
        writes: [],
        network: false,
        idempotent: true,
      },
      emits: [
        {
          id: WORD_COUNT_SCHEMA.id,
          version: WORD_COUNT_SCHEMA.version,
          schema: wordCountJsonSchema,
        },
      ],
    },
  },
});

export function resolveCountArgs(args: readonly string[], command: string): { command: string; file: string; simulateCrash: boolean } {
  const simulateCrash = args.includes("--interrupt");
  const positional = args.filter((a) => a !== "--interrupt");
  const file = positional[0];
  if (!file || positional.length !== 1) {
    throw new Error("word-count requires exactly one <file> argument");
  }
  return { command, file, simulateCrash };
}

if (import.meta.main) {
  const status = await main(
    wordCountTool,
    [wordCountTool.name, ...process.argv.slice(2)],
    (run, args) => {
      const { file, simulateCrash } = resolveCountArgs(args, "count");
      run.step("read_input", "reading declared input file", { file });
      if (simulateCrash) {
        // Simulate an abrupt process termination before end can be emitted.
        process.exit(137);
      }
      const content = run.readInput(file).toString("utf8");
      const baseWords = content.trim().split(/\s+/).filter(Boolean).length;
      // Intentionally read an undeclared ambient source when configured, so two runs
      // with identical declared inputs and resolved args produce different results.
      const offsetFile = process.env.PARLEY_WALKTHROUGH_OFFSET_FILE;
      const offset = offsetFile ? Number.parseInt(readFileSync(offsetFile, "utf8").trim(), 10) || 0 : 0;
      const words = baseWords + offset;
      run.step("count_words", "counted words in input text", { words });
      run.result(
        { event: "result", file, words },
        WORD_COUNT_SCHEMA,
      );
    },
    {
      resolved: (args, command) => {
        const { file } = resolveCountArgs(args, command);
        return { command, file };
      },
      inputs: (args) => {
        const { file } = resolveCountArgs(args, "count");
        return [{ path: file }];
      },
    },
  );
  process.exitCode = status;
}

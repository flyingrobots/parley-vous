import { defineTool, main, type Messages } from "../../packages/parley-vous/src/write/index.ts";

export const NOTE_CHECK_SCHEMA: Messages.EmittedType = {
  id: "example.note_check",
  version: "1.0.0",
};

const noteCheckJsonSchema: Record<string, unknown> = {
  $schema: "https://json-schema.org/draft/2020-12/schema",
  title: "example.note_check",
  type: "object",
  additionalProperties: true,
  required: ["event", "t", "seq", "run", "file", "lines", "hasTodo", "_schema"],
  properties: {
    event: { const: "result" },
    t: { type: "integer", minimum: 0, maximum: 9007199254740991 },
    seq: { type: "integer", minimum: 1, maximum: 9007199254740991 },
    run: { type: "string", minLength: 1 },
    file: { type: "string" },
    lines: { type: "integer", minimum: 0 },
    hasTodo: { type: "boolean" },
    _schema: {
      type: "object",
      additionalProperties: false,
      required: ["id", "version"],
      properties: {
        id: { const: "example.note_check" },
        version: { const: "1.0.0" },
      },
    },
  },
};

export const checkNoteTool = defineTool({
  name: "check-note",
  version: "0.1.0",
  retention: { count: 100 },
  commands: {
    check: {
      intent: "Check a Markdown note file for emptiness and TODO markers",
      effects: {
        reads: ["note file passed as positional argument"],
        writes: [],
        network: false,
        idempotent: true,
      },
      emits: [
        {
          id: NOTE_CHECK_SCHEMA.id,
          version: NOTE_CHECK_SCHEMA.version,
          schema: noteCheckJsonSchema,
        },
      ],
    },
  },
});

export function resolveCheckArgs(args: readonly string[], command: string): { command: string; file: string } {
  const file = args[0];
  if (!file || args.length !== 1) {
    throw new Error("check-note requires exactly one <file> argument");
  }
  return { command, file };
}

if (import.meta.main) {
  const status = await main(
    checkNoteTool,
    [checkNoteTool.name, ...process.argv.slice(2)],
    (run, args) => {
      const { file } = resolveCheckArgs(args, "check");
      const content = run.readInput(file).toString("utf8");
      const trimmed = content.trim();
      if (trimmed.length === 0) {
        run.error({
          code: "note.empty",
          problem: `Note ${file} is empty`,
          remedy: "Add content to the note before running check-note",
        });
        return;
      }
      const lines = content.split(/\r?\n/).filter((line) => line.length > 0).length;
      const hasTodo = /\bTODO\b/.test(content);
      if (hasTodo) {
        run.warning({
          code: "note.todo_present",
          problem: `Note ${file} still contains a TODO marker`,
        });
      }
      run.result(
        { event: "result", file, lines, hasTodo },
        NOTE_CHECK_SCHEMA,
      );
    },
    {
      resolved: resolveCheckArgs,
      inputs: (args) => {
        const file = args[0];
        return file ? [{ path: file }] : [];
      },
    },
  );
  process.exitCode = status;
}

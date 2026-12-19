// Minimal hello-world tool built on the migrated `parley-vous` npm package (#217).
// Emits one tool-owned result message (`hello.greeting@1.0.0`) declared in `schema/hello.graphql`
// and uses the generated `Messages` types exported by `parley-vous/write` (#120).
import { defineTool, main, type Messages } from "parley-vous/write";
import greetingSchema from "./greeting.schema.json" with { type: "json" };

export const GREETING_SCHEMA: Messages.EmittedType = {
  id: "hello.greeting",
  version: "1.0.0",
};

export interface GreetingPayload {
  readonly event: "result";
  readonly greeting: string;
  readonly target: string;
}

const DEFAULT_TARGET = "world";

export function parseTarget(args: readonly string[]): { ok: true; target: string } | { ok: false; problem: string } {
  let target = DEFAULT_TARGET;
  for (let i = 0; i < args.length; i += 1) {
    const arg = args[i]!;
    if (arg === "--name") {
      const next = args[i + 1];
      if (!next || next.length === 0) {
        return { ok: false, problem: "--name requires a non-empty target" };
      }
      target = next;
      i += 1;
    } else if (arg.startsWith("--name=")) {
      const value = arg.slice("--name=".length);
      if (value.length === 0) {
        return { ok: false, problem: "--name requires a non-empty target" };
      }
      target = value;
    } else {
      return { ok: false, problem: `unrecognised argument ${JSON.stringify(arg)}` };
    }
  }
  return { ok: true, target };
}

export const tool = defineTool({
  name: "hello-typescript",
  version: "0.1.0",
  retention: { count: 10 },
  commands: {
    greet: {
      intent: "Emit one hello.greeting result for the requested target",
      effects: {
        reads: [],
        writes: [],
        network: false,
        idempotent: true,
      },
      emits: [
        {
          id: GREETING_SCHEMA.id,
          version: GREETING_SCHEMA.version,
          schema: greetingSchema as Record<string, unknown>,
        },
      ],
    },
  },
});

if (import.meta.main) {
  const status = await main(
    tool,
    [tool.name, ...process.argv.slice(2)],
    (run, args) => {
      const parsed = parseTarget(args);
      if (!parsed.ok) {
        run.error({
          code: "hello.arguments_invalid",
          problem: parsed.problem,
          remedy: "pass --name <target> with a non-empty target, or omit it to greet world",
        });
        return;
      }
      const payload: GreetingPayload = {
        event: "result",
        greeting: `hello, ${parsed.target}`,
        target: parsed.target,
      };
      run.result(payload as unknown as Record<string, unknown>, GREETING_SCHEMA);
    },
    {
      resolved: (args, command) => {
        const parsed = parseTarget(args);
        return { command, target: parsed.ok ? parsed.target : DEFAULT_TARGET };
      },
    },
  );
  process.exitCode = status;
}

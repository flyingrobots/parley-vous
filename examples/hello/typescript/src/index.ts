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

// Checked before the bootstrap line, so a usage error is a startup failure: exit 3,
// one startup.failed line, and no receipt (spec §3.2). The resolved target is the
// interpretation after the default is applied, and it enters inv (spec §2.2, §5).
export function interpretGreet(args: readonly string[], command: string): { command: string; target: string } {
  const parsed = parseTarget(args);
  if (!parsed.ok) throw new Error(parsed.problem);
  return { command, target: parsed.target };
}

if (import.meta.main) {
  const status = await main(
    tool,
    [tool.name, ...process.argv.slice(2)],
    (run, args) => {
      const { target } = interpretGreet(args, "greet");
      const payload: GreetingPayload = {
        event: "result",
        greeting: `hello, ${target}`,
        target,
      };
      run.result(payload as unknown as Record<string, unknown>, GREETING_SCHEMA);
    },
    { resolved: interpretGreet },
  );
  process.exitCode = status;
}

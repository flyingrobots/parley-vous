// The package boundary for one CLI invocation, including any terminal-owned streams.
import { hostname } from "node:os";
import { resolve } from "node:path";
import type { InteractiveStartupFailure } from "../bridge.generated.ts";
import { fdSink } from "../core/fd-sink.ts";
import type { Run } from "../core/opened-run.ts";
import { conductCoreWriter } from "../core/writer-session.ts";
import { captureConsole } from "./console-capture.ts";
import { hostSecretValues } from "../core/host-helpers.ts";
import type { MainOptions, OutputRouting, ToolSpec } from "./tool.ts";

const failures: Record<string, InteractiveStartupFailure> = {
  "startup.interactive_sink": "capture_directory",
  "startup.interactive_terminal": "terminal",
  "startup.interactive_capture_callback": "notification",
};

function safeHostname(): string {
  try {
    return hostname() || "unknown";
  } catch {
    return "unknown";
  }
}

export async function mainWithCoreRouting(
  spec: ToolSpec, argv: readonly string[], handler: (run: Run, args: string[]) => void | Promise<void>,
  options: MainOptions, route?: (cwd: string, secrets: ReadonlySet<string>) => OutputRouting,
): Promise<number> {
  const capture = captureConsole();
  return capture.run(async () => {
    try {
      const cwd = resolve(options.cwd ?? process.cwd());
      const env = options.env ?? process.env;
      const session = options.session ?? env["PARLEY_VOUS_SESSION"];
      let stdout = options.stdout ?? fdSink(1), stderr = options.stderr ?? fdSink(2);
      const host = {
        cwd, env,
        ...(options.now === undefined ? {} : { now: options.now }),
        ...(options.home === undefined ? {} : { home: options.home }),
        get resolved() { return options.resolved; },
        get inputs() { return options.inputs; },
        get history() { return options.history; },
        stdout: { write(line: string) { stdout.write(line); } },
        stderr: { write(line: string) { stderr.write(line); } },
      };
      const initialize = route && (() => {
        // The terminal host uses declared secret values to refuse unsafe capture paths.
        const declared = Object.values(spec.commands).flatMap(command => command.secrets ?? []);
        const routing = route(cwd, hostSecretValues(declared, argv, env));
        stdout = routing.stdout ?? fdSink(1);
        stderr = routing.stderr ?? fdSink(2);
        if (routing.failure) {
          const interactiveFailure = failures[routing.failure.code];
          if (!interactiveFailure) throw new TypeError("unknown interactive startup failure");
          return { interactiveFailure };
        }
        return { captureDirectories: (routing.bookkeeping ?? []).map(entry => entry.scope) };
      });
      return await conductCoreWriter(spec, { argv: argv.slice(1), ...(session ? { session } : {}), hostname: safeHostname(), pid: process.pid },
        host, handler, undefined, initialize, capture);
    } finally {
      capture.release();
    }
  });
}

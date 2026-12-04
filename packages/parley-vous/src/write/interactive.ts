import type { ReadStream, WriteStream } from "node:tty";
import type { Run } from "./run.ts";
import type { MainOptions, ToolSpec } from "./tool.ts";

export interface InteractiveTerminal {
  readonly input: ReadStream;
  readonly output: WriteStream;
  /** A null path means that the corresponding inherited destination was retained. */
  readonly paths: Readonly<{ stdout: string | null; stderr: string | null }>;
}

export interface InteractiveOptions extends Omit<MainOptions, "stdout" | "stderr"> {
  /** Directory in which to create private capture files for terminal-bound streams. */
  logDirectory: string;
}

export async function mainInteractive(
  _spec: ToolSpec,
  _argv: readonly string[],
  _handler: (run: Run, args: string[], terminal: InteractiveTerminal) => void | Promise<void>,
  _options: InteractiveOptions,
): Promise<number> {
  throw new Error("mainInteractive: interactive routing is not implemented");
}

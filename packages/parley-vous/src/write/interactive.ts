import { randomUUID } from "node:crypto";
import { closeSync, constants, fchmodSync, fstatSync, lstatSync, mkdirSync, openSync, readSync, unlinkSync } from "node:fs";
import { join, parse, resolve, sep } from "node:path";
import { finished } from "node:stream/promises";
import { isatty, ReadStream, WriteStream } from "node:tty";
import { carriesSecret } from "./redact.ts";
import type { Run, Sink } from "./run.ts";
import { fdSink, mainWithRouting, type MainOptions, type ToolSpec } from "./tool.ts";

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

type Capture = Sink & { path: string; close(retain?: boolean): void };

function captureDirectory(path: string): void {
  const root = parse(path).root;
  const uid = process.geteuid!();
  let current = root;
  for (const component of path.slice(root.length).split(sep).filter(Boolean)) {
    current = join(current, component);
    let entry;
    try {
      entry = lstatSync(current);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      try {
        mkdirSync(current, { mode: 0o700 });
      } catch (creationError) {
        if ((creationError as NodeJS.ErrnoException).code !== "EEXIST") throw creationError;
      }
      entry = lstatSync(current);
    }
    // Only root and the effective user may replace a verified component. Sticky shared
    // ancestors such as /tmp are safe for children owned by those users.
    if (!entry.isDirectory() || (entry.uid !== uid && entry.uid !== 0) ||
        ((entry.mode & 0o022) !== 0 && (entry.mode & 0o1000) === 0)) {
      throw new Error("unsafe capture directory");
    }
  }
}

function openCapture(directory: string, name: string, secrets: ReadonlySet<string>): Capture {
  const path = join(directory, `${randomUUID()}.${name}.jsonl`);
  if (carriesSecret(path, secrets)) throw new Error("capture path carries a declared secret");
  const fd = openSync(path, constants.O_WRONLY | constants.O_CREAT | constants.O_EXCL | constants.O_NOFOLLOW, 0o600);
  const sink = fdSink(fd);
  const close = (retain = false) => {
    try {
      if (!retain) {
        const opened = fstatSync(fd);
        const entry = lstatSync(path);
        if (opened.dev === entry.dev && opened.ino === entry.ino) unlinkSync(path);
      }
    } catch { /* the path may already be gone */ }
    finally { closeSync(fd); }
  };
  try {
    fchmodSync(fd, 0o600);
  } catch (error) {
    close();
    throw error;
  }
  return { path, close, write: sink.write };
}

// Bun's tty reader is an fs.ReadStream. Its blocking read can outlive destroy()
// when a handler finishes without a key, so read its nonblocking descriptor on demand.
function pollInput(stream: ReadStream, fd: number): () => void {
  let pending: ReturnType<typeof setTimeout> | undefined;
  stream._read = (size) => {
    const read = () => {
      pending = undefined;
      if (stream.destroyed) return;
      const bytes = Buffer.allocUnsafe(size);
      try {
        const count = readSync(fd, bytes, 0, size, null);
        stream.push(count ? bytes.subarray(0, count) : null);
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "EAGAIN") pending = setTimeout(read, 10);
        else stream.destroy(error as Error);
      }
    };
    read();
  };
  return () => clearTimeout(pending);
}

function destroy(stream: ReadStream | WriteStream): Promise<void> {
  return new Promise((done) => {
    if (stream.closed) { done(); return; }
    stream.once("close", done);
    stream.destroy();
  });
}

export async function mainInteractive(
  spec: ToolSpec,
  argv: readonly string[],
  handler: (run: Run, args: string[], terminal: InteractiveTerminal) => void | Promise<void>,
  options: InteractiveOptions,
): Promise<number> {
  let stdout: Capture | undefined;
  let stderr: Capture | undefined;
  let inputFd: number | undefined;
  let outputFd: number | undefined;
  let input: ReadStream | undefined;
  let output: WriteStream | undefined;
  let stopPolling: (() => void) | undefined;
  let ready = false;
  let terminalClosing = false;
  const bun = process.versions.bun !== undefined;
  // Node refreshes its process streams internally. A separately opened tty needs its own listener.
  const resize = () => (output as (WriteStream & { _refreshSize(): void }) | undefined)?._refreshSize();

  const closeTerminal = async () => {
    terminalClosing = true;
    process.off("SIGWINCH", resize);
    stopPolling?.();
    try {
      if (input?.isRaw && !input.destroyed) input.setRawMode(false);
      // Flush a final frame queued by the application before closing the owned stream.
      if (output && !output.destroyed) {
        const drained = finished(output, { readable: false, cleanup: true });
        output.end();
        await drained;
      }
    } finally {
      await Promise.all([input && destroy(input), output && destroy(output)]);
    }
  };

  try {
    return await mainWithRouting(spec, argv, async (run, args) => {
      try {
        await handler(run, args, {
          input: input!, output: output!,
          paths: Object.freeze({ stdout: stdout?.path ?? null, stderr: stderr?.path ?? null }),
        });
      } catch (error) {
        try { await closeTerminal(); } catch { /* preserve the application's failure */ }
        throw error;
      }
      await closeTerminal();
    }, options, (cwd, secrets) => {
      try {
        const redirectOut = isatty(1);
        const redirectErr = isatty(2);
        if (redirectOut || redirectErr) {
          const directory = resolve(cwd, options.logDirectory);
          if (carriesSecret(directory, secrets)) throw new Error("capture directory carries a declared secret");
          captureDirectory(directory);
          if (redirectErr) stderr = openCapture(directory, "stderr", secrets);
          if (redirectOut) stdout = openCapture(directory, "stdout", secrets);
        }
      } catch {
        return { failure: {
          code: "startup.interactive_sink",
          problem: "private interactive captures could not be opened",
          remedy: "choose a writable log directory with trusted parent directories",
        } };
      }

      try {
        const flags = constants.O_NOCTTY | constants.O_NOFOLLOW;
        inputFd = openSync("/dev/tty", constants.O_RDONLY | flags | (bun ? constants.O_NONBLOCK : 0));
        outputFd = openSync("/dev/tty", constants.O_WRONLY | flags);
        input = new ReadStream(inputFd);
        if (bun) stopPolling = pollInput(input, inputFd);
        inputFd = undefined;
        output = new WriteStream(outputFd);
        // Bun's tty writer uses fs.WriteStream with autoClose disabled by default.
        if (bun) Object.assign(output, { autoClose: true });
        outputFd = undefined;
        process.on("SIGWINCH", resize);
        ready = true;
        return { stdout, stderr };
      } catch {
        return { failure: {
          code: "startup.interactive_terminal",
          problem: "a controlling terminal could not be opened",
          remedy: "start the application from a terminal session",
        } };
      }
    });
  } finally {
    try {
      if (!terminalClosing) await closeTerminal();
    } finally {
      if (inputFd !== undefined) closeSync(inputFd);
      if (outputFd !== undefined) closeSync(outputFd);
      stdout?.close(ready);
      stderr?.close(ready);
    }
  }
}

import { spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { EventEmitter } from "node:events";
import { closeSync, constants, fchmodSync, fstatSync, lstatSync, mkdirSync, openSync, readSync, unlinkSync, writeSync } from "node:fs";
import { join, parse, resolve, sep } from "node:path";
import { Readable } from "node:stream";
import { isatty } from "node:tty";
import { hasSecretValue as carriesSecret } from "../core/host-helpers.ts";
import type { Run } from "../core/opened-run.ts";
import type { Sink } from "./run.ts";
import { mainWithCoreRouting } from "./core-main.ts";
import { fdSink, type MainOptions, type ToolSpec } from "./tool.ts";

export type InteractiveCapturePaths = Readonly<{ stdout: string | null; stderr: string | null }>;

export interface InteractiveInput extends Readable {
  readonly isRaw: boolean;
  setRawMode(enabled: boolean): this;
}

export interface InteractiveDisplay {
  readonly columns: number | undefined;
  readonly rows: number | undefined;
  write(data: string | Uint8Array): void;
  on(event: "resize", listener: () => void): this;
  once(event: "resize", listener: () => void): this;
  off(event: "resize", listener: () => void): this;
}

export interface InteractiveTerminal {
  readonly input: InteractiveInput;
  readonly output: InteractiveDisplay;
  /** A null path means that the corresponding inherited destination was retained. */
  readonly paths: InteractiveCapturePaths;
}

export interface InteractiveOptions extends Omit<MainOptions, "stdout" | "stderr"> {
  /** Directory in which to create private capture files for terminal-bound streams. */
  logDirectory: string;
  /** Called synchronously after routing is ready and before the writer starts the run. */
  onCapturePaths?: (paths: InteractiveCapturePaths) => void;
}

type Capture = Sink & { path: string; close(retain?: boolean): void };

function captureDirectory(path: string): string[] {
  const created: string[] = [];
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
        created.push(current);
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
  return created;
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

function stty(...args: string[]): string {
  // Some runtimes set inherited child stdio to blocking. Keep the reader's
  // nonblocking file description private so a pending read cannot stall the UI.
  const control = openSync("/dev/tty", constants.O_RDONLY | constants.O_NOCTTY | constants.O_NOFOLLOW);
  try {
    const result = spawnSync("/bin/stty", args, {
      stdio: [control, "pipe", "ignore"],
      encoding: "utf8",
      timeout: 1000,
      killSignal: "SIGKILL",
      maxBuffer: 4096,
    });
    if (result.error || result.status !== 0) throw new Error("could not configure the controlling terminal");
    return result.stdout.trim();
  } finally {
    closeSync(control);
  }
}

class TerminalInput extends Readable implements InteractiveInput {
  #fd: number;
  #original: string | undefined;
  #raw = false;
  #pending: ReturnType<typeof setTimeout> | undefined;

  constructor(fd: number) {
    super();
    this.#fd = fd;
  }

  get isRaw() { return this.#raw; }

  setRawMode(enabled: boolean): this {
    if (this.destroyed) throw new Error("terminal input is closed");
    if (enabled && !this.#raw) {
      const original = this.#original ?? stty("-g");
      if (!original) throw new Error("could not save terminal settings");
      this.#original = original;
      stty("raw", "-echo");
      this.#raw = true;
    } else if (!enabled) {
      this.restore();
    }
    return this;
  }

  restore(): void {
    if (this.#original === undefined) return;
    stty(this.#original);
    this.#original = undefined;
    this.#raw = false;
  }

  override _read(size: number): void {
    // Only one read can be pending. No runtime owns or can outlive this descriptor.
    const bytes = Buffer.allocUnsafe(Math.min(size, 4096));
    const read = () => {
      this.#pending = undefined;
      if (this.destroyed) return;
      let count: number;
      try {
        count = readSync(this.#fd, bytes, 0, bytes.length, null);
      } catch (error) {
        const { code } = error as NodeJS.ErrnoException;
        if (code === "EAGAIN" || code === "EWOULDBLOCK" || code === "EINTR") {
          this.#pending = setTimeout(read, 10);
        } else {
          this.destroy(error as Error);
        }
        return;
      }
      this.push(count ? bytes.subarray(0, count) : null);
    };
    read();
  }

  override _destroy(error: Error | null, done: (error: Error | null) => void): void {
    clearTimeout(this.#pending);
    done(error);
  }
}

class TerminalDisplay extends EventEmitter implements InteractiveDisplay {
  #fd: number | undefined;
  #columns: number | undefined;
  #rows: number | undefined;

  constructor(fd: number) {
    super();
    this.#fd = fd;
  }

  get columns() { return this.#columns; }
  get rows() { return this.#rows; }

  resize(): void {
    let size: string;
    try { size = stty("size"); } catch { return; }
    const [rows, columns] = size.split(/\s+/).map((dimension) => Number(dimension) || undefined);
    if (this.#rows === rows && this.#columns === columns) return;
    this.#rows = rows;
    this.#columns = columns;
    this.emit("resize");
  }

  write(data: string | Uint8Array): void {
    const fd = this.#fd;
    if (fd === undefined) throw new Error("terminal display is closed");
    const bytes = typeof data === "string" ? Buffer.from(data, "utf8") : data;
    let offset = 0;
    while (offset < bytes.byteLength) {
      const written = writeSync(fd, bytes, offset, bytes.byteLength - offset);
      if (written === 0) throw new Error("terminal display write made no progress");
      offset += written;
    }
  }

  dispose(): void {
    this.#fd = undefined;
  }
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
  let input: TerminalInput | undefined;
  let output: TerminalDisplay | undefined;
  let paths: InteractiveCapturePaths | undefined;

  const resize = () => {
    if (inputFd === undefined) return;
    output?.resize();
  };

  const closeTerminal = () => {
    process.off("SIGWINCH", resize);
    const readFd = inputFd;
    const writeFd = outputFd;
    inputFd = outputFd = undefined;
    try {
      if (readFd !== undefined) input?.restore();
    } finally {
      input?.destroy();
      output?.dispose();
      try {
        if (readFd !== undefined) closeSync(readFd);
      } finally {
        if (writeFd !== undefined) closeSync(writeFd);
      }
    }
  };

  try {
    return await mainWithCoreRouting(spec, argv, async (run, args) => {
      try {
        await handler(run, args, {
          input: input!, output: output!,
          paths: paths!,
        });
      } catch (error) {
        try { closeTerminal(); } catch { /* preserve the application's failure */ }
        throw error;
      }
      closeTerminal();
    }, options, (cwd, secrets) => {
      const captureScopes = new Set<string>();
      try {
        const redirectOut = isatty(1);
        const redirectErr = isatty(2);
        if (redirectOut || redirectErr) {
          const directory = resolve(cwd, options.logDirectory);
          if (carriesSecret(directory, secrets)) throw new Error("capture directory carries a declared secret");
          for (const created of captureDirectory(directory)) captureScopes.add(created);
          captureScopes.add(directory);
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
        inputFd = openSync("/dev/tty", constants.O_RDONLY | flags | constants.O_NONBLOCK);
        outputFd = openSync("/dev/tty", constants.O_WRONLY | flags);
        input = new TerminalInput(inputFd);
        output = new TerminalDisplay(outputFd);
        resize();
        process.on("SIGWINCH", resize);
      } catch {
        return { failure: {
          code: "startup.interactive_terminal",
          problem: "a controlling terminal could not be opened",
          remedy: "start the application from a terminal session",
        } };
      }
      paths = Object.freeze({ stdout: stdout?.path ?? null, stderr: stderr?.path ?? null });
      try {
        options.onCapturePaths?.(paths);
      } catch {
        return {
          ...(stdout === undefined ? {} : { stdout }),
          ...(stderr === undefined ? {} : { stderr }),
          failure: {
            code: "startup.interactive_capture_callback",
            problem: "the interactive capture path callback failed",
            remedy: "fix the application's capture path callback",
          },
        };
      }
      return {
        ...(stdout === undefined ? {} : { stdout }),
        ...(stderr === undefined ? {} : { stderr }),
        bookkeeping: Array.from(captureScopes, (dir) => ({ op: "create", scope: dir.endsWith(sep) ? dir : dir + sep })),
      };
    });
  } finally {
    try {
      closeTerminal();
    } finally {
      try { stdout?.close(paths !== undefined); }
      finally { stderr?.close(paths !== undefined); }
    }
  }
}

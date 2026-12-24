// Pure host/OS/buffer utilities shared by the core bridge host adapters.
// None of these decide protocol rules.
import { writeSync } from "node:fs";

export interface LineChunk {
  readonly n: number;
  readonly raw: string;
}

const NEWLINE = 0x0a;

/** Byte-preserving LF line accumulator for chunked file reads. */
export class ChunkLineAccumulator {
  private held: Buffer = Buffer.alloc(0);
  private n = 0;

  push(chunk: Uint8Array | string): LineChunk[] {
    const bytes = typeof chunk === "string" ? Buffer.from(chunk, "utf8") : Buffer.from(chunk);
    this.held = this.held.length === 0 ? bytes : Buffer.concat([this.held, bytes]);
    const out: LineChunk[] = [];
    let start = 0;
    for (;;) {
      const at = this.held.indexOf(NEWLINE, start);
      if (at < 0) break;
      this.n += 1;
      out.push({ n: this.n, raw: this.held.subarray(start, at).toString("utf8") });
      start = at + 1;
    }
    if (start > 0) this.held = this.held.subarray(start);
    return out;
  }

  rest(): LineChunk | null {
    return this.held.length === 0 ? null : { n: this.n + 1, raw: this.held.toString("utf8") };
  }

  get count(): number {
    return this.n;
  }
}

/** Write every byte of a line to a file descriptor, retrying short writes. */
export function writeWholeLine(fd: number, line: string): void {
  const bytes = Buffer.from(line, "utf8");
  let offset = 0;
  while (offset < bytes.length) {
    offset += writeSync(fd, bytes, offset, bytes.length - offset);
  }
}

/** True when a value implements the HistorySink interface. */
export function isHistorySink(value: unknown): value is { write(line: string): void; readonly path: string } {
  return (
    value !== null &&
    typeof value === "object" &&
    typeof (value as { write?: unknown }).write === "function" &&
    typeof (value as { path?: unknown }).path === "string"
  );
}

/** True when any declared secret value occurs inside `text`. */
export function hasSecretValue(text: string, values: ReadonlySet<string>): boolean {
  for (const v of values) {
    if (v.length > 0 && text.includes(v)) return true;
  }
  return false;
}

/** Read declared flag/env secret values so the terminal host can guard capture paths. */
export function hostSecretValues(
  declared: readonly string[],
  argv: readonly string[],
  env: Record<string, string | undefined>,
): Set<string> {
  const flags: string[] = [];
  const envNames: string[] = [];
  for (const s of new Set(declared)) {
    if (s.startsWith("-")) flags.push(s);
    else if (/^[A-Z_][A-Z0-9_]*$/.test(s)) envNames.push(s);
  }
  const values = new Set<string>();
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]!;
    for (const flag of flags) {
      if (a === flag && i + 1 < argv.length) values.add(argv[i + 1]!);
      else if (a.startsWith(flag + "=")) values.add(a.slice(flag.length + 1));
    }
  }
  for (const name of envNames) {
    const v = env[name];
    if (v !== undefined) values.add(v);
  }
  values.delete("");
  for (const v of [...values]) {
    const escaped = JSON.stringify(v).slice(1, -1);
    if (escaped !== v) values.add(escaped);
  }
  return values;
}

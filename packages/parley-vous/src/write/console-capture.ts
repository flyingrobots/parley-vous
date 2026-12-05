import { exactJson } from "./exact.ts";

type ConsoleFn = (...a: unknown[]) => unknown;
interface Target { readonly ended: boolean; write(method: string, text: string): void }
interface Capture { run: Target | null; pending: { method: string; text: string }[]; released: boolean }
const active: Capture[] = [];
let saved: Map<string, ConsoleFn> | null = null;

function record(c: Capture, method: string, text: string): void {
  if (c.run === null) { c.pending.push({ method, text }); return; }
  if (c.run.ended) return;
  try { c.run.write(method, text); } catch { /* the run ended between the check and the write */ }
}

export function captureConsole(): { drain: () => { method: string; text: string }[]; attach: (run: Target) => void; release: () => void } {
  const c: Capture = { run: null, pending: [], released: false };
  active.push(c);
  if (saved === null) {
    saved = new Map();
    const con = console as unknown as Record<string, unknown>;
    for (const key of Object.getOwnPropertyNames(console)) {
      const fn = con[key];
      if (typeof fn !== "function") continue;
      saved.set(key, fn as ConsoleFn);
      con[key] = (...a: unknown[]) => {
        const target = [...active].reverse().find((x) => !x.released && (x.run === null || !x.run.ended));
        if (!target) return;
        record(target, key, a.map((x) => (typeof x === "string" ? x : safeJson(x))).join(" "));
      };
    }
  }
  return {
    drain() { return c.pending.splice(0); },
    attach(run) { c.run = run; for (const p of c.pending) record(c, p.method, p.text); c.pending = []; },
    release() {
      if (c.released) return; c.released = true;
      const i = active.indexOf(c); if (i >= 0) active.splice(i, 1);
      if (active.length === 0 && saved !== null) {
        const con = console as unknown as Record<string, unknown>;
        for (const [key, fn] of saved) con[key] = fn;
        saved = null;
      }
    },
  };
}

/** A console argument as text: its JSON where it has one, a `bigint` inside it as exact digits, and never a throw. */
function safeJson(x: unknown): string {
  // A number or a bigint is its own text, as the console prints it: `NaN`, not `null`.
  if (x === undefined || typeof x === "function" || typeof x === "symbol" || typeof x === "number" || typeof x === "bigint") return String(x);
  try { return exactJson(x); } catch { return String(x); }
}

// What spec 1.5 asks of the text of a line, which a parsed value cannot show: a repeated member
// name (rule 2) and the spelling of each number (rule 1). `inspect` walks a text that is already
// known to be JSON and reports both, without building a value, so no repeated name is ever
// resolved to one of its values and no number is ever read back from a double. It does not
// recurse, so a line of any depth is walked the same way, and says how deep it was.
// Paths and duplicate pointers are kept only while they are within `MAX_DEPTH`: a deeper
// one is never read, and keeping every one of them allocates with the square of the depth.
// The walk still finishes, and still reports how deep the line was.

/** A path to a value: member names and array indexes, outermost first. */
export type Path = ReadonlyArray<string | number>;

export interface Inspection {
  /** One entry for each repeated member name within `MAX_DEPTH`, as a path to it (names decoded, so `"a"` and `"a"` are one). A repeat past that limit is not listed: its pointer is not kept. */
  readonly duplicates: string[];
  /** Each number within `MAX_DEPTH` that is not written as plain digits (a fraction, an exponent, `-0`), with where it stands. A deeper one is not kept. */
  readonly loose: Array<{ readonly path: Path; readonly token: string }>;
  /** How many levels the text nests: the outermost object is 1, and an empty object or array counts. */
  readonly depth: number;
}

/** The deepest a line nests that this reader reads (spec 1.5): the same 127 levels the core's `serde_json` allows. */
export const MAX_DEPTH = 127;

/** An integer as 1.5 writes it: `0`, or digits with no leading zero and an optional `-`; and not `-0`. */
export const PLAIN_INTEGER = /^(0|-?[1-9][0-9]*)$/;

const pointer = (path: Path, key: string | number): string => "/" + [...path, key].map((p) => String(p).replace(/~/g, "~0").replace(/\//g, "~1")).join("/");

interface Frame { readonly array: boolean; readonly keys: Set<string> | null; index: number }

export function inspect(text: string): Inspection {
  const duplicates: string[] = [];
  const loose: Array<{ path: Path; token: string }> = [];
  const frames: Frame[] = [];
  const path: Array<string | number> = [];
  const n = text.length;
  let i = 0;
  let depth = 0;
  const ws = (): void => { while (i < n && text.charCodeAt(i) <= 32) i++; };
  const string = (): string => {
    const start = i;
    i++;
    for (;;) {
      const c = text.charCodeAt(i);
      if (c === 92) i += 2;
      else if (c === 34) { i++; break; } else i++;
    }
    const literal = text.slice(start, i);
    return literal.indexOf("\\") < 0 ? literal.slice(1, -1) : (JSON.parse(literal) as string);
  };
  const member = (frame: Frame): void => {
    ws();
    const key = string();
    ws();
    i++; // :
    // The member stands one level past the container path. A pointer past the
    // reader's limit is not kept: the line is not read, and each deeper pointer
    // grows with the depth. The walk itself continues, so the depth is still known.
    if (frame.keys!.has(key) && path.length < MAX_DEPTH) duplicates.push(pointer(path, key));
    frame.keys!.add(key);
    path.push(key);
  };
  for (;;) {
    ws();
    const c = text.charCodeAt(i);
    let complete = true;
    if (c === 123) { // {
      depth = Math.max(depth, frames.length + 1);
      i++; ws();
      if (text.charCodeAt(i) === 125) i++;
      else { const f: Frame = { array: false, keys: new Set(), index: 0 }; frames.push(f); member(f); complete = false; }
    } else if (c === 91) { // [
      depth = Math.max(depth, frames.length + 1);
      i++; ws();
      if (text.charCodeAt(i) === 93) i++;
      else { frames.push({ array: true, keys: null, index: 0 }); path.push(0); complete = false; }
    } else if (c === 34) string();
    else if (c === 116) i += 4;
    else if (c === 102) i += 5;
    else if (c === 110) i += 4;
    else {
      let end = i;
      while (end < n) {
        const d = text.charCodeAt(end);
        if ((d >= 48 && d <= 57) || d === 45 || d === 43 || d === 46 || d === 101 || d === 69) end++; else break;
      }
      const token = text.slice(i, end);
      i = end;
      // A path past the reader's limit is never consulted: the line is held back or
      // quarantined whole. Copying it would retain an entry for every deeper level,
      // and the copies grow with the square of the depth, before any depth check.
      if (!PLAIN_INTEGER.test(token) && path.length <= MAX_DEPTH) loose.push({ path: [...path], token });
    }
    if (!complete) continue;
    // A value is complete: step out of every container it closes, or on to the next member.
    for (;;) {
      const top = frames[frames.length - 1];
      if (top === undefined) return { duplicates, loose, depth };
      ws();
      const d = text.charCodeAt(i++);
      if (top.array) {
        if (d === 44) { top.index++; path[path.length - 1] = top.index; break; }
        frames.pop(); path.pop();
      } else {
        path.pop();
        if (d === 44) { member(top); break; }
        frames.pop();
      }
    }
  }
}

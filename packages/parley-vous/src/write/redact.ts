// Redaction (spec §5.3). Declared secrets are named in the command description: an argument by
// its flag, a variable by its name, a credential source by a logical name. Their values are
// replaced with the literal `[redacted]` in a record's payload before any copy leaves the
// process, and the head records where. The envelope and the writer's own identifiers are never
// scrubbed: the writer refuses, at startup, to choose a run id or receipt path that carries a
// secret (location.ts, tool.ts), so there is nothing in them to replace.
import type { RedactSecretsOutcome, RedactSecretsRequest, ScrubOutcome, ScrubRequest } from "../bridge.generated.ts";
import { response } from "../core/opened-run.ts";
import { callStandaloneBridge } from "../core/writer-plan.ts";
import { exactNoHooks, exactText, parseExact, plain } from "./exact.ts";

const utf8 = new TextEncoder();

export const REDACTED = "[redacted]";

export interface SecretNames { readonly flags: string[]; readonly env: string[]; readonly sources: string[] }

function callRedactSecrets(request: RedactSecretsRequest, expectedCode: string): RedactSecretsOutcome {
  const reply = response<RedactSecretsOutcome>(
    callStandaloneBridge((bridge) => bridge.redactSecrets(utf8.encode(exactNoHooks(request)))),
  );
  if (reply.outcome.code !== expectedCode) {
    throw Object.assign(new TypeError(reply.outcome.code), { outcome: reply.outcome });
  }
  return reply;
}

/** A name starting with `-` is a flag; an upper-case identifier is an environment variable; anything else is a logical source. */
export function classifySecrets(secrets: readonly string[]): SecretNames {
  const reply = callRedactSecrets({ operation: "classify", secrets: [...secrets] }, "secrets.classified");
  if (!Array.isArray(reply.flags) || !Array.isArray(reply.env) || !Array.isArray(reply.sources)) {
    throw Object.assign(new TypeError(reply.outcome.code), { outcome: reply.outcome });
  }
  return { flags: reply.flags, env: reply.env, sources: reply.sources };
}

/** The secret values an invocation carries: declared flag values from argv and declared variables from the environment. Empty values are supplied but carry nothing to replace. */
export function collectSecretValues(argv: readonly string[], names: SecretNames, env: Record<string, string | undefined>): Set<string> {
  const envMap: Record<string, string> = Object.create(null);
  for (const name of [...names.env, ...names.sources]) {
    if (!Object.hasOwn(env, name)) continue;
    const value = env[name];
    if (typeof value === "string") envMap[name] = value;
  }
  const reply = callRedactSecrets(
    {
      operation: "collect",
      argv: [...argv],
      flags: [...names.flags],
      envNames: [...names.env],
      sources: [...names.sources],
      envJson: exactNoHooks(envMap),
    },
    "secrets.collected",
  );
  if (!Array.isArray(reply.values)) {
    throw Object.assign(new TypeError(reply.outcome.code), { outcome: reply.outcome });
  }
  return new Set(reply.values);
}

/** Longest value first, so a secret that contains another is replaced whole rather than leaving its tail behind. */
function ordered(values: ReadonlySet<string>): string[] { return [...values].sort((a, b) => b.length - a.length); }

export function replaceSecrets(s: string, values: ReadonlySet<string>): string {
  let out = s;
  for (const v of ordered(values)) if (out.includes(v)) out = out.split(v).join(REDACTED);
  return out;
}

/** True when any secret value occurs inside `s`, which disqualifies `s` as a writer-chosen identifier. */
export function carriesSecret(s: string, values: ReadonlySet<string>): boolean {
  for (const v of values) if (s.includes(v)) return true;
  return false;
}

/**
 * The raw argv after §5.3: the element after a declared flag becomes `[redacted]` even when
 * empty (it was supplied), `--name=value` keeps its flag, and a secret inside any other element
 * is replaced within it.
 */
export function redactArgv(argv: readonly string[], values: ReadonlySet<string>, flags: readonly string[] = []): { argv: string[]; indexes: number[] } {
  const reply = callRedactSecrets(
    {
      operation: "redact-argv",
      argv: [...argv],
      secretValues: [...values],
      flags: [...flags],
    },
    "argv.redacted",
  );
  if (!Array.isArray(reply.argv) || !Array.isArray(reply.indexes)) {
    throw Object.assign(new TypeError(reply.outcome.code), { outcome: reply.outcome });
  }
  const indexes = reply.indexes.map((index) => {
    const n = Number(index);
    if (!Number.isSafeInteger(n) || n < 0) {
      throw new TypeError("invalid argv index in core redact-secrets response");
    }
    return n;
  });
  return { argv: reply.argv, indexes };
}

function escapePointer(key: string): string { return key.replace(/~/g, "~0").replace(/\//g, "~1"); }
function unescapePointer(token: string): string { return token.replace(/~1/g, "/").replace(/~0/g, "~"); }

/**
 * A JSON Pointer (RFC 6901) with every secret replaced inside each reference token, read as the
 * key it stands for: a pointer escapes `/` and `~`, so a key that is a secret holding either
 * would otherwise pass a search of the pointer's text. A pointer a validator reports can name a
 * key the record no longer has (the one a scrub renamed), and that key can be the secret.
 */
export function scrubPointer(pointer: string, values: ReadonlySet<string>): string {
  if (values.size === 0 || !pointer.startsWith("/")) return replaceSecrets(pointer, values);
  return pointer.split("/").map((t, i) => (i === 0 ? t : escapePointer(replaceSecrets(unescapePointer(t), values)))).join("/");
}

export interface ScrubOptions {
  /** Keys whose string values are never scrubbed: writer digests, which a secret cannot occur in except by coincidence of hex. */
  readonly skipKeys?: ReadonlySet<string>;
  /** Scrub numbers, booleans and bigints whose decimal form is a secret (default true). A writer-built record passes false: its scalars (`status`, `dry_run`, `network`, `in`) are the writer's own and never a secret. */
  readonly scalars?: boolean;
  /**
   * Rename an object key that carries a secret (default true). A writer-built record passes
   * false: its field names (`paths`, `status`, `op`) are the protocol's, named by the released
   * schema, and renaming one would publish a line that schema rejects. A tool's object that
   * reaches a writer-built record (`resolved`) was scrubbed in full, keys included, before the
   * record was built.
   */
  readonly keys?: boolean;
  /**
   * Include diagnostic RFC 6901 pointers in `found` and enforce pointer-publication checks
   * (default true). Callers that discard `found` pass false so a declared value occurring across
   * a generated pointer does not fail the scrub.
   */
  readonly includePointers?: boolean;
}

/**
 * A deep copy of `value` with every secret replaced, and the RFC 6901 pointer of each place that
 * changed. Strings are replaced within; a number, boolean or bigint whose decimal form is a
 * secret becomes the string `[redacted]` (a PIN parsed to a number is still the PIN); an object
 * key that carries a secret is renamed, and the pointer recorded is the renamed key's. `opts`
 * narrows this for a writer-built record.
 *
 * **What is scrubbed is what is written** (flyingrobots/parley#178). The serialiser writes a
 * value with a `toJSON` hook as what the hook returns and a boxed primitive as its primitive, so
 * that is what is scrubbed, and the copy holds the plain result: a `Date` is its string, a `URL`
 * its href, and a secret only a hook returns is replaced like any other. The hook is applied
 * once per value, as `JSON.stringify` applies it, to an object or a function alike. A function
 * with no hook, or one a hook returned, has no JSON form and is absent from the copy, so nothing
 * callable is left for the serialiser to call afterwards.
 * Before this, the copy was built from own keys alone: a `Date` became `{}`, and an object's own
 * `toJSON` was copied across and called by the serialiser after the scrub, unscrubbed.
 */
export function scrub(value: unknown, values: ReadonlySet<string>, pointer = "", found: string[] = [], opts: ScrubOptions = {}): unknown {
  if (values.size === 0) return value;
  return scrubPlain(plain(value), values, pointer, found, opts);
}

/**
 * `scrub` for a value that is plain data already (`plain`'s result): no hook is called and no
 * box is opened, because none is left. The writer scrubs the one snapshot it took of a payload
 * with this, so the scrub and the serialiser cannot read the payload differently.
 */
export function scrubPlain(value: unknown, values: ReadonlySet<string>, pointer = "", found: string[] = [], opts: ScrubOptions = {}): unknown {
  if (values.size === 0) return value;
  const mode = opts.scalars === false && opts.keys === false ? "writer" : "tool";
  const request: ScrubRequest = {
    valueJson: exactNoHooks(value),
    secretValues: [...values],
    mode,
    ...(opts.skipKeys && opts.skipKeys.size > 0 ? { skipKeys: [...opts.skipKeys] } : {}),
    ...(opts.includePointers === false ? { includePointers: false } : {}),
  };
  const reply = response<ScrubOutcome>(
    callStandaloneBridge((bridge) => bridge.scrub(utf8.encode(exactNoHooks(request)))),
  );
  if (reply.outcome.code !== "value.scrubbed" || typeof reply.valueJson !== "string" || !Array.isArray(reply.found)) {
    throw Object.assign(new TypeError(reply.outcome.code), { outcome: reply.outcome });
  }
  const parsed = parseExact(reply.valueJson);
  if (!parsed.ok) throw new TypeError("unrepresentable number in the core scrub response");
  if (opts.includePointers !== false) {
    for (const p of reply.found) {
      found.push(pointer ? `${pointer}${p === "/" ? "" : p}` : p);
    }
  }
  return parsed.value;
}


// Taken when this module loads, so a transform that replaces `Object.hasOwn` or `Object.keys`
// during its own call cannot change how its result is walked. The transform runs in this process
// and can replace other built-ins (`String.prototype.indexOf`); that is outside what the writer
// can guard against code it runs.
const hasOwn: (o: object, k: PropertyKey) => boolean = Object.hasOwn;
const keysOf: (o: object) => string[] = Object.keys;
const isLeaf = (v: unknown): boolean => v === null || typeof v !== "object";

/** The base search, over material that is wholly the transform's: every value and key as the scrub looks. */
function scrubFinds(value: unknown, values: ReadonlySet<string>): boolean {
  const found: string[] = [];
  scrubPlain(value, values, "", found);
  return found.length > 0;
}

/**
 * Whether `body`, a history transform's line as it would be written, carries a declared value
 * anywhere but where `line`, the receipt line it was handed, read before the transform ran, held
 * it (spec §5.3, §8; flyingrobots/parley#186, flyingrobots/parley#164, and the Baker Street
 * reviews of flyingrobots/parley#199). Both are plain data, envelope included: the envelope is
 * the receipt line's, so its leaves and names are unchanged and the text beside it is searched.
 *
 * The two are walked together by real path: object members by name, array elements by index.
 * A leaf (a string, number, boolean or null) is **unchanged** when the line has a leaf at the
 * same path with the same JSON text; a member name is unchanged when the line's object at that
 * path has a member of that name. Unchanged material is the line's own, which the stream gets
 * verbatim when no transform is configured.
 *
 * Two searches, each for every declared value in every spelling `collectSecretValues`
 * recognises (JSON-escaped included):
 *
 * - **The body's whole JSON text**, as `exactText` writes it, structure included. An occurrence
 *   is the line's own only when it lies wholly inside the text of one unchanged leaf or one
 *   unchanged member name (quotes included). Any other occurrence withholds the line: inside a
 *   changed or added leaf, member or element; across several of them and the structure between
 *   them; across a changed piece and unchanged text beside it; or at a joint between unchanged
 *   members that a member dropped or a new order brought together. So a place that held a
 *   declared value may hold only that value afterwards, no occurrence elsewhere in the line
 *   covers a new one, and no declared value spanning structure passes unless the line held it
 *   inside one leaf or name at that place.
 * - **Each changed leaf and added member as the scrub looks**: the raw text of a changed string
 *   or added name, and every value and key of an added subtree.
 *
 * If the text written here ever differs from `exactText(body)`, the whole body text is searched
 * with no exemption, as the guard did before flyingrobots/parley#186.
 */
export function changedCarriesSecret(body: unknown, line: unknown, values: ReadonlySet<string>): boolean {
  if (values.size === 0) return false;
  if (changed(body, line, values)) return true;
  const marked: Marked = { text: "", own: [] };
  mark(body, line, true, marked);
  const text = exactText(body);
  if (marked.text !== text) return carriesSecret(text, values);
  for (const v of values) {
    for (let at = text.indexOf(v); at !== -1; at = text.indexOf(v, at + 1)) if (!within(marked.own, at, at + v.length)) return true;
  }
  return false;
}

/** The scrub's own matching, over changed leaves and added members only. */
function changed(value: unknown, was: unknown, values: ReadonlySet<string>): boolean {
  if (isLeaf(value)) {
    if (isLeaf(was) && exactText(value) === exactText(was)) return false;
    return typeof value === "string" && carriesSecret(value, values);
  }
  if (isLeaf(was) || Array.isArray(value) !== Array.isArray(was)) return scrubFinds(value, values);
  if (Array.isArray(value)) {
    const prior = was as unknown[];
    for (let i = 0; i < value.length; i++) {
      if (i >= prior.length ? scrubFinds(value[i], values) : changed(value[i], prior[i], values)) return true;
    }
    return false;
  }
  const prior = was as Record<string, unknown>;
  for (const k of keysOf(value as object)) {
    const v = (value as Record<string, unknown>)[k];
    if (hasOwn(prior, k) ? changed(v, prior[k], values) : carriesSecret(k, values) || scrubFinds(v, values)) return true;
  }
  return false;
}

/** JSON text written as `exactText` writes it, with the ranges of the unchanged leaves and member names in it, in ascending order. */
interface Marked { text: string; own: [number, number][] }

function mark(value: unknown, was: unknown, present: boolean, m: Marked): void {
  if (isLeaf(value)) {
    const start = m.text.length;
    m.text += exactText(value);
    if (present && isLeaf(was) && m.text.slice(start) === exactText(was)) m.own.push([start, m.text.length]);
    return;
  }
  const same = present && !isLeaf(was) && Array.isArray(value) === Array.isArray(was);
  if (Array.isArray(value)) {
    const prior = same ? (was as unknown[]) : [];
    m.text += "[";
    for (let i = 0; i < value.length; i++) {
      if (i > 0) m.text += ",";
      mark(value[i], prior[i], i < prior.length, m);
    }
    m.text += "]";
    return;
  }
  m.text += "{";
  let first = true;
  for (const k of keysOf(value as object)) {
    const v = (value as Record<string, unknown>)[k];
    if (v === undefined || typeof v === "function" || typeof v === "symbol") continue;
    if (!first) m.text += ",";
    first = false;
    const kept = same && hasOwn(was as object, k);
    const start = m.text.length;
    m.text += exactText(k);
    if (kept) m.own.push([start, m.text.length]);
    m.text += ":";
    mark(v, kept ? (was as Record<string, unknown>)[k] : undefined, kept, m);
  }
  m.text += "}";
}

/** Whether `[from, to)` lies wholly inside one of `ranges`, which are ascending and do not overlap. */
function within(ranges: readonly [number, number][], from: number, to: number): boolean {
  let lo = 0, hi = ranges.length - 1, hit = -1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (ranges[mid]![0] <= from) { hit = mid; lo = mid + 1; } else hi = mid - 1;
  }
  return hit !== -1 && to <= ranges[hit]![1];
}

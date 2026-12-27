// A ULID: 10 characters of millisecond time and 16 of randomness, Crockford base32, so run ids
// sort lexicographically by creation time (spec §2.1).
const ENC = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/** The latest time a ULID's 48 bits of time hold: 2^48-1 ms, in the year 10889. */
export const MAX_ULID_TIME = 2 ** 48 - 1;

function isUlidTime(time: unknown): time is number {
  return typeof time === "number" && Number.isSafeInteger(time) && time >= 0 && time <= MAX_ULID_TIME;
}

export function ulid(time: number = Date.now()): string {
  if (!isUlidTime(time)) {
    throw new TypeError(`ULID time must be a safe integer between 0 and ${MAX_ULID_TIME} (spec §2.1)`);
  }
  let t = time;
  let head = "";
  for (let i = 0; i < 10; i++) { head = ENC[t % 32] + head; t = Math.floor(t / 32); }
  const rnd = crypto.getRandomValues(new Uint8Array(16));
  let tail = "";
  for (let i = 0; i < 16; i++) tail += ENC[rnd[i]! & 31];
  return head + tail;
}

/**
 * The clock's reading when it is a time a run id can hold: an integer number of milliseconds from
 * 0 to `MAX_ULID_TIME`. Anything else it returns, and a throw, is not believed, and the system's
 * reading is used instead. Each reading is judged on its own and replaced without notice. This is
 * the one rule for every reading `main` and `Run` take: the run id, every `t`, the history
 * stream's day file and both retentions.
 */
export function readClock(clock: () => number): number {
  let t: unknown;
  try { t = clock(); } catch { return Date.now(); }
  return isUlidTime(t) ? t : Date.now();
}

/**
 * The run id of the one `startup.failed` line of a run for which no run id free of a declared secret
 * could be chosen (spec §3.2): twenty-six zeros, a valid ULID of time 0. It is public, so it is named
 * even when a declared secret (`0`) occurs in it: the envelope is never redacted (§5.3).
 */
export const PLACEHOLDER_RUN_ID = "00000000000000000000000000";

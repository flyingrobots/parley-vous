import { ulid } from "../../src/write/index.ts";

/** A fixed reading near the date these tests were written, the start of the search below. */
const BASE = 1_795_326_412_346;

/** What a run derives from one clock reading and puts in a path or an identifier: the run id's time part and the day. */
function derived(t: number): string[] {
  return [ulid(t).slice(0, 10), new Date(t).toISOString().slice(0, 10)];
}

/**
 * A clock reading whose run id time part and day carry none of the given secrets, for `main`'s
 * `now` option. The run id is made from the clock, so a short declared secret such as `42` is in
 * it for every run started within the same few milliseconds, and the writer then ends at startup
 * with `startup.secret_in_path` (spec §5.3). A reading pinned here makes that impossible instead
 * of unlikely. The random part of the id is not pinned: the writer chooses another when it
 * carries a secret.
 */
export function clockFree(...secrets: string[]): number {
  for (let t = BASE; t < BASE + 1_000_000; t++) {
    if (!derived(t).some((d) => secrets.some((s) => d.includes(s)))) return t;
  }
  throw new Error(`no clock reading free of ${secrets.join(", ")} was found`);
}

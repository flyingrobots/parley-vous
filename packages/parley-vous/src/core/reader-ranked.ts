// Materialise ranked references into the same loaded objects a caller can open by (run, seq).
import type { AcceptedQuery, QueryAnswer, QueryDeclined, QueryOptions } from "../read/query.ts";
import type { Ranked, Ranking } from "../read/rank.ts";
import type { Load } from "../read/load.ts";
import { recordRead } from "./reader-session.ts";

type WireRanking = Omit<Ranking, "ranked" | "records"> & {
  ranked: readonly (Omit<Ranked, "record"> & { run: string; seq: number })[];
};
export function rankedWithCore(
  question: AcceptedQuery,
  cwd: string,
  started: number,
  opts: QueryOptions,
): QueryAnswer | QueryDeclined {
  const { asker, view, window, budget, note, fold, budgetDefaulted } = question;
  const { result, lines, restore } = recordRead(
    { asker, view, window, budget: budgetDefaulted ? undefined : budget, note, fold },
    cwd,
    started,
    opts,
  );
  const detail = result.ranked;
  if (!detail || typeof result.status !== "number") {
    if (result.status !== undefined)
      throw new Error(`the read did not complete: status ${result.status}; see the receipt it recorded`);
    throw Object.assign(new Error(`the read did not complete: ${result.outcome.code}`), { outcome: result.outcome });
  }
  const load = detail.load as unknown as Load;
  restore(load);
  const shared = {
    refused: false as const,
    run: detail.run,
    receipt: detail.receipt,
    query: detail.query,
    ...(detail.question as unknown as Pick<
      QueryAnswer,
      "asker" | "view" | "window" | "budget" | "budgetDefaulted" | "note"
    >),
    load,
    lines,
    status: result.status,
  };
  if (detail.decline)
    return { ...shared, declined: true, decline: detail.decline as unknown as QueryDeclined["decline"] };
  if (!result.answer || !detail.ranking || !detail.counts || detail.digestBytes === undefined)
    throw new TypeError("Core returned an incomplete ranked answer");
  const { t, seq, run, session, _schema, ...digest } = result.answer;
  const wire = detail.ranking as unknown as WireRanking;
  const byRun = new Map(load.bundles.map((b) => [b.run, new Map(b.records.map((r) => [r.seq, r]))]));
  const ranked = wire.ranked.map(({ run, seq, ...entry }) => {
    const record = byRun.get(run)?.get(seq);
    if (!record) throw new TypeError("Core returned a ranked record absent from its load");
    return { ...entry, record };
  });
  const records = ranked.map((e) => e.record);
  return {
    ...shared,
    declined: false,
    records,
    ranking: { ...wire, ranked, records },
    digest: digest as unknown as QueryAnswer["digest"],
    digestBytes: Number(detail.digestBytes),
    counts: detail.counts as unknown as QueryAnswer["counts"],
  };
}

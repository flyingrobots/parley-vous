# Watson first deposition

Role: Watson, first deposition. Phase: first deposition.

## Exposure

This is a labeled sequential pass by the same agent that opened the case. Fresh contexts were not available. Before this deposition the front office had already retrieved pull request 662 metadata, issue 565, CI check names, the changed-file list, and directory listings. No sibling testimony existed. This is a simulated reader assessment, not a usability study. No probes were run. Blindness is not claimed for the front office; this deposition is the first inquiry pass.

Packet: `$TMPDIR/…`. Header `plain: true`.

## Audience

Four readers matter here.

1. The code owner deciding whether pull request 662 may merge and close issue 565.
2. The T8a1 implementer (`flyingrobots/parley-vous#582`) who must make both readers give the values written in OG-58.
3. The T17 owner who later holds the corpus whole and must list every OG-58 fixture.
4. A later reviewer checking that expected values were written by hand from the contracts, not from a reader.

An operator has no runtime job in this change: the pull request adds corpus files and a test. The question for each audience is whether they must change anything, and whether they can tell from the artifact.

## Material available

Read from `$TMPDIR/…` at `cb36468ccec584afaaba03ff41de2217839464f4`:

- `conformance/og/OG-58/README.md`, `record.md`, `tables/*.json`, four runnable `fixture.json` files and their receipt JSONL
- `conformance/og/README.md` (fixture layout, runner discovery of `fixture.json`, two-run rule)
- `conformance/og/OG-06/unreadable-receipt/fixture.json` and `record.md` as the existing corpus pattern
- `docs/rfc/0001-contracts.md` Tables 2, 3, 3a-i to 3a-v, the drill-down paragraph, and "Fixtures (round 3, R1)"
- RFC case OG-58 in `docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md`
- T4b lines in `docs/rfc/0001-task-plan.md`
- `scripts/og-58.test.ts`
- Issue 565 and pull request 662 body, as already retrieved

I did not run `bun test` or `bun run conformance` in this pass.

## Per-perspective answers

### Code owner

I can follow the pull request. It adds a hand-written OG-58 corpus, four runnable `read.lens` fixtures, a baseline record against `origin/main` `5fb06102`, and `scripts/og-58.test.ts`. The body says readers are not changed, `CHANGELOG.md` is omitted, and OG-58 is expected to fail both readers.

I cannot tell from the pull request alone whether issue 565 is done. The issue outcome is "one hand-written fixture for every combination and row that contracts Tables 3a-i to 3a-v define." The issue test plan is "the runner lists every fixture of OG-58 and reports each against both readers." The corpus README says the runner currently executes only the four `read.lens` fixtures, and that the remaining combinations "live in `tables/*.json` ready for T8a1 and T17 when the runner gains decision-table and consumer adapters."

That sentence tells me the current runner does not list the table cases. I cannot tell whether T4b was allowed to stop at four runnable fixtures, or whether every table case was supposed to be a `fixture.json` the runner already lists. `conformance/og/README.md` defines a fixture as `OG-NN/<fixture>/fixture.json`. The OG-58 README maps table files as the place the other combinations live. A merge decision that treats those two descriptions as the same thing would be a guess.

The Definition of Done of issue 565 is narrower: "The pull request holds the corpus and the runner's result for OG-58 on the named `origin/main` commit." That bar looks met by `record.md` if the recorded run is real. The Acceptance list is wider.

### T8a1 implementer

I need to change the readers so they emit the expected lens members. The four runnable fixtures are clear enough to start: they name members, expected values, and `because` citations, in the same shape as OG-06.

I cannot tell what I must implement for the other 26 producer combinations, the six policy rows, the five drill-down outcomes, and the six consumer fallbacks. Those cases are not `read.lens` fixtures. They have no store, no query, no artifacts, and no per-member `because`. Some of them cannot be produced by a first-release window read at all: unknown inventory, unclassified kinds, inexact quantities, policy rows, drill-down, and consumer fallbacks. The README defers them to a future adapter. I cannot tell whether T8a1 is supposed to consume `tables/*.json` as the oracle, invent stores that realize each row, or wait for T17 to teach the runner a new kind.

POL04 is the noninterference pair. The table states two store descriptions and `must_produce_identical_ledger_and_posture: true`, but it does not give two stores, two reads, or two expected lenses. RFC case OG-58 says "the two stores give identical lenses." I cannot implement that pair from this corpus without inventing the stores.

RFC case OG-58 also lists "a `not_permitted` entry with a count" as rejected. `tables/edges.json` records only `count: 0`. The producer test forbids a count on `not_permitted` inside the combination table, but there is no edge fixture for a counted `not_permitted` entry. I cannot tell whether that rejection belongs to T4b, T4c, or later.

### T17 owner

The runner, as `conformance/og/README.md` describes it, finds every `fixture.json`. Four such files exist under OG-58. The table JSON files would not be listed unless T17 or T8a1 changes the runner. Issue 565's test plan says the runner lists every fixture. I cannot tell from this change whether T17 is expected to add a decision-table adapter, or whether T4b was supposed to express the table as runnable fixtures where the contracts allow it.

### Later reviewer of hand-authored expected values

The table files and runnable fixtures cite tables and rows. The runnable fixtures carry `because` on each expected member, matching OG-06. The table files carry one `because` per case, not per expected field. The repository fixture rule I was given is that every expected field carries a `because` citation. I cannot tell whether table JSON counts as a fixture under that rule.

`record.md` records a run on `origin/main` `5fb06102`. `conformance/og/README.md` item 3 says each fixture is run against a named `origin/main` commit as well as at the fixture's own commit. I do not see a recorded run at `26c1442e` or `cb36468c`. The pull request comment reports `bun test` and other gates. That is not the same record as the two-run rule.

### Operator

Nothing in this change is an operator surface. I would not change a running reader because OG-58 currently fails. The README says that failure is expected before T8a1.

## Cited observations

W-C-1. Issue 565 acceptance requires the Fixtures list: producer combinations, Table 3a-iv rows, drill-down outcomes under `records`, and Table 3a-v rows with consumer values. SOURCE: issue 565; `docs/rfc/0001-contracts.md` line 290.

W-C-2. The corpus README states that only four runnable fixtures are executed by the current runner, and that the rest wait for a later adapter. SOURCE: `conformance/og/OG-58/README.md` lines 21-23.

W-C-3. The corpus layout README defines a fixture as `fixture.json` with `expected.lens` members and per-field `because`. SOURCE: `conformance/og/README.md` lines 40-51.

W-C-4. Issue 565 test plan: "the runner lists every fixture of OG-58 and reports each against both readers." SOURCE: issue 565.

W-C-5. RFC case OG-58 includes a counted `not_permitted` rejection and a two-store identical-lens obligation. SOURCE: RFC §8 OG-58 row.

W-C-6. `record.md` names one run, on `5fb06102`. SOURCE: `conformance/og/OG-58/record.md`.

W-F-1. A T8a1 or T17 reader cannot tell, from this corpus, which artifacts are the fixtures the runner and later readers must honour. Impact: a later task could bind readers to the four runnable fixtures and leave the table cases unenforced, or invent stores that the tables never specified. Status: HYPOTHESIS pending Holmes/Moriarty on the actual runner and issue wording. Severity: UNKNOWN until the acceptance obligation is settled. Disposition: INVESTIGATE.

W-F-2. POL04 does not give two stores or two lenses, so the noninterference obligation named by RFC OG-58 is not executable from the corpus as written. Status: HYPOTHESIS as a reader gap; Holmes should check whether issue 565 required executable stores or a table row. Severity: UNKNOWN.

W-F-3. The two-run rule in the corpus README is not visibly satisfied by `record.md`. Status: HYPOTHESIS. Severity: LOW to MODERATE depending on whether a run at the fixture commit exists only in CI logs.

## Limits

This pass did not execute the runner, did not recompute every expected value, and did not inspect `scripts/conformance.ts` beyond the README's discovery rule. Historical claims in `record.md` and the pull request comment remain REPORTED until a later pass reruns them. I do not issue a merge decision.

## Next checks

Holmes should recompute the table values against Tables 3a-i to 3a-v, check whether issue 565 required runnable fixtures or any hand-written expected-value files, and check the two-run record. Moriarty should try to break completeness, runner discovery, and the POL04 pair.

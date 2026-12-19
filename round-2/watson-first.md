# Watson first deposition

Role: Watson. Phase: first deposition.

## Exposure

Labeled sequential pass. Fresh context was not available. Prior exposure: the review request named Round 1 heads and finding IDs F-1, F-3, F-2, F-5, F-6 and F-8; this pass then read the sealed worktree, issue 565, the pull request body, the OG-58 corpus, and the contracts tables. I did not author the change. Blindness is not claimed.

## Audience and material

Audiences: the submitter, the code owner, T8a1 implementers, and later conformance reviewers.

Available: PR 662 body, issue 565, `conformance/og/OG-58/`, `scripts/og-58.test.ts`, `docs/rfc/0001-contracts.md` Tables 2, 3, 3a-i to 3a-v and the drill-down paragraph, RFC case OG-58.

## Questions

Do I need to change anything? Can I tell from this?

## Per-perspective answers

Submitter: the corpus is inspectable. The README maps each table file to a contracts table. `record.md` names `origin/main` `5fb06102` and now also claims a fixture-commit run.

Code owner: T4b asks for a hand-written corpus before reader changes. Readers are unchanged. The four runnable fixtures are expected to fail until T8a1.

T8a1 implementer: producer combinations, policy rows, drill-down outcomes, consumer fallbacks, edges, four `read.lens` fixtures, and two POL04 stores are present. Table records are not `fixture.json` files, so the current runner will not execute them. POL04 stores are not runnable under first-release `local-user`; the README says so.

Later reviewer: expected values carry `because` citations. I cannot tell from the corpus alone that every table record will be listed by `bun run conformance`.

## Observations

W-C-1. CON02 now states producer `loss.bound` `unknown` for quantity `at_least`. A T8a1 reader of `expected_producer` would follow Table 3a-iii.

W-C-2. POL04 now names two store paths and two identical `expected_lens` objects. A later implementer no longer has to invent the stores from a boolean.

W-C-3. The README discloses that table records wait for a later adapter and that POL04 stores wait for a policy-capable reader. That is enough for a maintainer to know those records are corpus data, not current runner fixtures.

W-C-4. CON01 `because` now names a future producer that knows `sampled` in the examined-coarser group. A first-release producer is distinguished from that later producer.

## Limits

This deposition did not run probes. Round 1 finding text was not used as evidence.
# Watson — first deposition

Case `bs-pr668-572-2026-12-19`. Role: Watson, first deposition. Sequential labeled pass. Not claimed blind: the front office had already inspected the sealed worktree, and this deposition follows that exposure. No probes were run for this deposition.

> I sat with the papers a schema consumer would actually hold. The members were named plainly enough. What I could not tell was whether a forbidden pair would be refused, or only described.

## Audience and material

Audiences: maintainer, schema consumer, writer or reader implementer, pull request author.

Available material: issue 572 acceptance, definition of done and test plan; the pull request description at head `7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2`; `spec/parley-vous.graphql`; generated schemas; `CHANGELOG.md` Unreleased; `docs/topics/parley-emit/README.md`; OG-01, OG-02 and OG-17 fixtures and READMEs; `scripts/provenance-members.test.ts`; contracts in `docs/rfc/0001-contracts.md`; spec §4.4.

## Per-perspective answers

**Maintainer.** I can see the SDL, generated schemas, package pins, changelog entry and fixtures. I cannot tell from the green suite whether `from` beside `origin` is refused. The test titled “mutually exclusive” inspects the `sha256`/`error` `not`. The fixture `because` says a contract check refuses the pair. I would not know, from this pull request, what to change if a later reader admitted the pair.

**Schema consumer.** Spec §4.4 says the committed JSON Schema is what a reader validates against. The descriptor descriptions say `from` and `origin` are mutually exclusive. A consumer who validates the pair against the schema would have no keyword that rejects it. The changelog says the pair is a contract check. The living README says they are mutually exclusive and that the schema and fixtures pin the vocabulary. I cannot tell whether validation is supposed to fail.

**Writer or reader implementer.** The pull request and changelog say no writer emits the members and no reader resolves them. That is a usable intermediate-state statement. The README does not say the schema admits `from` beside `origin`. An implementer who trusted the exclusive wording might omit a later check.

## Cited observations

- W-C-1. Issue 572 acceptance asks that optional members exist with the exclusions stated, and the test plan says `from` beside `origin` is invalid. The pull request says the schema still admits the pair and the fixtures pin the refusal.
- W-F-1. The fixture and pull-request wording would lead a reader to believe a refusal already happens. The suite I was shown, as a reader, does not show that refusal.
- W-C-2. The living README states mutual exclusion without saying the generated schema admits the pair.
- W-C-3. Safe intermediate state is stated: members optional; no writer emits; no reader resolves.

## Limits

This is a simulated reader assessment after prior exposure, not a usability study. I did not execute validators. I did not assess author honesty.

> I could follow the change. I could not tell, from the papers, whether anyone was already refusing the pair the contracts forbid.

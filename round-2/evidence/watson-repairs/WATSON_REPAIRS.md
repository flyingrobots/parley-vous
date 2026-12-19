# Watson recall

Role: Watson. Phase: recall. Manner: plain.
Prior exposure: I wrote the frozen first deposition, then read Holmes and Moriarty testimony and the underlying evidence. I am the same reviewer, not a fresh context.

The first deposition stands unchanged.

## Reader conclusion after testimony

A maintainer can merge this head against issue 570 if the gates and generated files hold. They did, in this case.

A writer implementer still has nothing to emit. A reader implementer still owns later Table 5a checks and OG-47 resolution. Those later jobs are named as out of scope.

A package consumer who reads only the stale seventeen-schema sentences can under-count the shipped set. The actual `SCHEMAS` export and schema files contain eighteen. That is a documentation follow-up, not a missing schema.

## Repair menu

### W-R-1
Finding: H-F-1. Type: DOC. Scope: FOLLOW_UP.
Edit: change living sentences that say seventeen shipped schemas or seventeen messages to eighteen, including `docs/topics/parley-emit/README.md`, package READMEs, reader topic page, and message-sdl bundle sentence.
Audience: package consumer and maintainer.
Rationale: the shipped set is eighteen. The sentences can cause a wrong count.
Effort: small, documentation only.
Disposition: FOLLOW_UP. Validation: PROPOSED.

### W-R-2
Finding: M-F-1 / H-F-2. Type: CODE. Scope: FOLLOW_UP.
Edit: later writer and reader checks for Table 5a combinations the schema cannot state, using the OG-47 negative fixtures as the oracle.
Audience: T10b and T12 implementers.
Rationale: contracts still call those combinations invalid.
Disposition: FOLLOW_UP. Not required to merge T10a. Validation: PROPOSED.

No THIS_CHANGE required repair is proposed.

## Probe triage

### W-P-1 schema-probe
Disposition: ARCHIVE. The maintained suite `scripts/receipt-outputs.test.ts` already covers the legal rows, `complete` optional/no-null, and reserved-open `op`. The extra constructed records duplicate that contract.

### W-P-2 checkRecord Table 5a admissions
Disposition: ARCHIVE for this case. A maintained reader/writer test belongs with the later enforcement task, not as a new T10a gate.

### W-P-3 generate:check, named gates, cargo subset
Disposition: ARCHIVE as case evidence. They are repository gates, already maintained.

### W-P-4 conformance OG-47 absent
Disposition: ARCHIVE. Development-phase absence is the corpus runner's current behavior. A `fixture.json` for RFC OG-47 resolution belongs to T12.

Nothing to do in this change beyond the recorded follow-ups.

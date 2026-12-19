# Watson recall

Role: Watson, recall. Plain voice. New-context recall is not claimed: this is the same sequential reviewer. The first deposition remains frozen at `evidence/watson/WATSON_FIRST.md`.

## Received

Frozen first deposition; Holmes testimony; Moriarty testimony; underlying evidence including schema, fixtures, reader probes, conformance run, and bun test rerun.

## Reader questions after evidence

Maintainer: I can now tell that the schema, fixtures, generate:check, package sync order, and local `bun test` after the native addon support T10a. I can also tell that `bun run conformance` passing does not mean OG-47 ran.

Schema maintainer: the generator limit is disclosed in the SDL and OG-47 README. CHANGELOG still reads as if mutual exclusion were a property a schema consumer can rely on.

Package consumer: bundles ship 18 schemas. Several READMEs still say seventeen.

T10b/T12: fixtures name Table 5a expectations. Shipped readers still validate schema-only. RFC OG-47 resolution is still T12.

## Repair menu

W-R-1. Finding W-F-2 / F-2. Type DOC. CHANGELOG Unreleased and `docs/topics/parley-emit/README.md`: say the draft schema does not yet encode Table 5a exclusivity; the OG-47 fixtures pin those combinations. Audience: package consumer and schema maintainer. Wrong action avoided: treating schema validity as Table 5a validity. Scope FOLLOW_UP. Disposition FOLLOW_UP. Validation PROPOSED. Acceptance: a consumer can tell schema validity from Table 5a validity.

W-R-2. Finding W-F-3 / F-3. Type DOC. Update remaining public "seventeen schemas" counts to eighteen, or say the count is historical. Audience: package consumer. Scope FOLLOW_UP. Validation PROPOSED.

W-R-3. Finding W-F-1 / F-4. Type DOC. In OG-47 README or the corpus index note, say the corpus runner still reports OG-47 `absent` until a `fixture.json` exists or T17/T12 extends the case. Audience: maintainer. Scope FOLLOW_UP. Validation PROPOSED.

W-R-4. Finding F-1. Type CODE. Later reader work: Table 5a reader check with the existing negative fixtures, as contracts require where schema cannot state the rule. Audience: T12 or a named reader task. Scope FOLLOW_UP. Not T10a writer emission. Validation PROPOSED.

W-R-5. Finding F-5. Type DOC. When the spec next names draft messages, add `receipt.outputs` or keep the RFC pointer explicit. Scope FOLLOW_UP. Validation PROPOSED.

No THIS_CHANGE required repair is proposed. First-deposition worries that blocked merge on the PR body alone are answered by executed checks, with remaining items batched as follow-ups.

## Probe triage

W-P-1. `probe-validate.ts`. Intended contract: schema vs Table 5a vs shipped reader. Disposition: ARCHIVE. The dedicated suite already pins schema and Table 5a oracles. The reader-validated observation is characterization of current §4.5 behavior, not a failing maintained test of T10a.

W-P-2. Rust core-validate probe. Disposition: ARCHIVE. Same characterization on three records.

W-P-3. Faulty `exclusive_keywords_present` heuristic. Disposition: ARCHIVE. Retracted.

W-P-4. Native-addon diagnosis. Disposition: ARCHIVE. Environment, not a product regression.

## Affected audiences

Maintainer: merge does not require a further T10a code change on this evidence. Follow-ups remain.
Package consumer: can inspect `SCHEMA_SOURCE` and see 18 files; some prose still says seventeen.
Later implementers: must not treat shipped `validated` as Table 5a validity.

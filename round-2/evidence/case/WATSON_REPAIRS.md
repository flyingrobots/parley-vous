# Watson recall

Role: Watson. Phase: recall. Case: bs-pr669-4fd72e9-r1-20261219.

The first deposition remains frozen at `testimony/WATSON_FIRST.md` (SHA-256 `bcbb2944a62e473dea2a566a5ee4bef759790349ec6462af68225e404f3f7b12`). This recall is a new sequential pass by the same agent, not a claim of a continued fresh context.

Received: frozen first deposition, Holmes testimony, Moriarty testimony, and the underlying table comparison, check output, and sealed sources. Provisional front-office findings at recall: the three documentation gaps below, none yet adjudicated as required repairs.

## Audiences

Maintainer: the issue acceptance is visible in the diff. Nothing further is required for that scoped decision.

Specification reader: can follow the five rows and the two capability sentences. Cannot finish row 2 from the specification alone.

Implementer of T18: still has the contracts file, which the issue named.

No audience of this pull request is told that readers already conform.

## Repair menu

W-R-1. Finding W-F-1 / H-F-1 / M-F-1. Type: DOC. Scope: FOLLOW_UP. Disposition: FOLLOW_UP. Audience: specification-only readers. Edit: define reserved-open and point each reserved-open member’s fallback from the specification, or state that those definitions remain in the contracts file. Rationale: the table is now specification text. Effort: small to medium, depending on whether field lists move. Acceptance: a reader can apply row 2 without leaving the specification, or the specification names the governing contracts tables. Validation: PROPOSED. Not required for issue 585 acceptance, which asked the specification to hold the contracts table.

W-R-2. Finding W-F-2 / H-F-2 / M-F-2. Type: DOC. Scope: FOLLOW_UP. Disposition: FOLLOW_UP. Audience: implementers applying the specification’s keyword rule. Edit: mark the new reader and capability rules with bold **MUST** / **MUST NOT** where they bind. Acceptance: the new obligations use the specification’s stated keyword convention. Validation: PROPOSED.

W-R-3. Finding W-F-3 / H-F-3 / M-F-3. Type: DOC. Scope: FOLLOW_UP. Disposition: FOLLOW_UP. Audience: later implementers. Edit: replace “as today” with the folding rule the specification intends, and define reader folding apart from Unicode case folding. Acceptance: the tool-owned row can be applied without a date. Validation: PROPOSED.

No THIS_CHANGE required repair is proposed. The recorded acceptance is holding the table and stating the two sentences. The last-column cells were not strengthened. Dropping `(Codex 16)` removed a review citation, not a rule.

## Probe triage

W-P-1. Table cell comparison (`evidence/front/table-compare.json`). Disposition: ARCHIVE. It is investigative evidence for this case. A maintained test that the specification holds Table 1a would be useful later; it is not required by issue 585, whose evidence is the diff. Validation: the comparison ran; no maintained test was added.

W-P-2. `bun run check`. Disposition: ARCHIVE as case evidence. It is already the repository’s example checker. It does not oracle the new table. No graduation.

W-P-3. `scripts/spec-rfc0001.test.ts`. Disposition: ARCHIVE. It pins T3a, not T13. No graduation.

Nothing to do on this pull request for the scoped merge decision, after checking maintainer, specification reader, and T18 implementer. The follow-ups remain visible.

# Moriarty testimony

Role: Moriarty. Case: bs-pr669-4fd72e9-r1-20261219. Head: `4fd72e9b83c6aa71165293650f31c25a1d1483a9`.

Execution basis: source falsification in the sealed clone; one cell-by-cell comparison executed and saved; `bun run check` executed as the requested oracle, not as a table oracle. Isolation: writes stayed in the case directory and the fresh clone’s `node_modules`. The original checkout and `$TMPDIR/…` were not used for execution. Network: `bun install --frozen-lockfile` and GitHub reads. No sandbox claim.

I did not treat sibling papers as evidence.

## Attempts

M-A-1. Hypothesis: a contracts row is missing or a last-column cell was strengthened. Attacked contract: issue acceptance that the specification holds the contracts extension table. Method: extract both tables and compare cells. Oracle: contracts Table 1a at the same head. Outcome: NOT_REPRODUCED for a missing row or a strengthened rule. The unknown-member last cell drops `(Codex 16)` and keeps the rule. Artifacts: `evidence/front/table-compare.json`. Limits: textual comparison only.

M-A-2. Hypothesis: the two required capability sentences are absent or inverted. Attacked contract: issue acceptance. Method: search the sealed specification. Outcome: NOT_REPRODUCED. Both sentences are present in §4.8. Limits: presence, not implementation.

M-A-3. Hypothesis: a schema, generated file, or package changed, contrary to the safe intermediate state. Method: `git diff --name-only origin/main...HEAD`. Outcome: NOT_REPRODUCED. Only the two documentation paths changed.

M-A-4. Hypothesis: `bun run check` fails, or the author’s counts are wrong. Method: run `bun run check` in the sealed clone after `bun install --frozen-lockfile`. Outcome: NOT_REPRODUCED. Exit 0; 65 files, 185 examples, 63 ok, 122 skipped, 0 invalid. The command does not read the new table. A pass does not prove the table’s prose.

M-A-5. Hypothesis: Table 4.5 contradicts existing §4.5 validation rules. Method: compare each row’s validation status with §4.5 and §4.6. Outcome: NOT_REPRODUCED as a contradiction on validation status. The last-column operations are additional. Limits: source reading; readers not run.

M-A-6. Hypothesis: §4.8 lets a component treat parsing as offering. Method: read §4.8 against the required sentences. Outcome: NOT_REPRODUCED. The text says parsing is not offering, and that a component does not advertise a capability because it parses the fields.

M-A-7. Hypothesis: a specification-only implementer can apply the reserved-open row from the specification alone. Method: search the specification for reserved-open definitions and fallbacks. Outcome: CONFIRMED_FINDING that the specification does not define the class or list fallbacks. Related M-F-1. Limits: contracts still hold the definitions; the issue pointed T13 at the contracts table.

M-A-8. Hypothesis: the new obligations bind under the specification’s own RFC 2119 rule. Method: read lines 14–16 and the new text. Outcome: CONFIRMED_FINDING that the new sentences and table cells contain no bold MUST/MUST NOT. Related M-F-2. The surrounding “requires” sentence is not a bold keyword.

M-A-9. Hypothesis: “as today” names a rule a new reader can apply. Method: search the specification for a definition of reader folding. Outcome: CONFIRMED_FINDING that the phrase is inherited from Table 1a and is not defined in the specification. Related M-F-3.

M-A-10. Reader conformance and OG-28 fixtures. Outcome: NOT_ATTEMPTED. Out of scope.

## Findings

M-F-1. Reserved-open and stated fallback are used in Table 4.5 and not defined in the specification. Conditional impact: an implementer who refuses to leave the specification cannot apply row 2. Basis: SOURCE. Severity: LOW for this issue, because the contracts file remains the field-semantics home and the issue required holding that table.

M-F-2. New rules omit the specification’s bold normative keywords. Conditional impact: a reader applying the specification’s own keyword rule could treat the table as unbound. The Law in §1.2a still binds every component with bold MUST NOT. Severity: LOW.

M-F-3. “Compared for folding as today” is temporally anchored. Conditional impact: a future implementer cannot date “today” from the specification. Severity: INFORMATIONAL for T13, which required holding Table 1a.

## Limits

No mutant of a reader was run. No claim is made about current reader behaviour. A surviving source comparison is evidence against the textual accusations named above, not a general certificate.

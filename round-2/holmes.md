# Holmes testimony

Role: Holmes. Case: bs-pr669-4fd72e9-r1-20261219. Head: `4fd72e9b83c6aa71165293650f31c25a1d1483a9`.

Reading basis: SOURCE inspection of the sealed clone and GitHub snapshots; EXECUTED `bun run check` and `bun test scripts/spec-rfc0001.test.ts` in that clone; REPORTED CI check-runs at the sealed head. I did not see sibling conclusions as authority. Sequential labeling applies: the same agent wrote Watson’s first deposition earlier.

Packet omissions: none material. Fresh contexts were unavailable.

## Claims

H-C-1. The pull request changes only `CHANGELOG.md` and `spec/parley-vous-v0.3.md`. Assessment: SUPPORTED. Basis: SOURCE. Evidence: `git diff --name-only origin/main...HEAD` in the sealed clone; GitHub file list. Limits: names only.

H-C-2. The specification holds five extension-table data rows. Four match contracts Table 1a exactly. The unknown-member row matches after dropping the review citation `(Codex 16)`. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED comparison. Evidence: `evidence/front/table-compare.json`; `repo:spec/parley-vous-v0.3.md#L730-L736@4fd72e9b83c6aa71165293650f31c25a1d1483a9`; `repo:docs/rfc/0001-contracts.md#L71-L77@4fd72e9b83c6aa71165293650f31c25a1d1483a9`. Limits: cell text, not reader behaviour.

H-C-3. The specification says “The first release advertises no capability.” Assessment: SUPPORTED. Basis: SOURCE. Evidence: `repo:spec/parley-vous-v0.3.md#L822@4fd72e9b83c6aa71165293650f31c25a1d1483a9`.

H-C-4. The specification says “Parsing a capability's members is not offering it.” Assessment: SUPPORTED. Basis: SOURCE. Evidence: `repo:spec/parley-vous-v0.3.md#L823@4fd72e9b83c6aa71165293650f31c25a1d1483a9`.

H-C-5. `CHANGELOG.md` records the change under Unreleased. Assessment: SUPPORTED. Basis: SOURCE. Evidence: `repo:CHANGELOG.md#L20@4fd72e9b83c6aa71165293650f31c25a1d1483a9`.

H-C-6. No schema, generated file, or package path changed. Assessment: SUPPORTED. Basis: SOURCE. Evidence: the two-file name list.

H-C-7. `bun run check` at the sealed head exited 0 with summary files 65, examples 185, ok 63, skipped 122, invalid 0, passed true. Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `evidence/front/bun-run-check.stdout.txt`, `evidence/front/bun-run-check.meta.txt`. Limits: this is the example checker, not a prose-table checker.

H-C-8. Issue 585’s recorded acceptance is the table, the two sentences, and the diff; OG-28 fixtures are T18. Assessment: SUPPORTED. Basis: SOURCE of the issue snapshot. Evidence: `sealed/issue-585.json`.

H-C-9. The table’s validation-status column agrees with existing §4.5 and §4.6 on the rows those sections already govern: open unknown members do not by themselves prevent validation; a missing exact schema is partial, never full validation; a tool-owned id is not validated against another schema. Assessment: SUPPORTED for that scoped reading. Basis: SOURCE, INFERENCE. Evidence: §4.5 lines 682–692; §4.6 lines 753–756; Table 4.5. Limits: the last-column operations are new specification text; reader conformance is out of scope.

H-C-10. The earlier §4.5 sentence that a reader lacking the exact schema for a newer minor “can still rely on the fields it knows” is not, on the table’s own last-column scope, a contradiction of row 4’s “No”. Assessment: SUPPORTED as a scoped reading. Basis: SOURCE, INFERENCE. Limits: “rely” is not defined as fold, `from` resolution, or reuse.

H-C-11. CI check-runs at the sealed head show the named `checks` workflow jobs success; CodeRabbit neutral. Assessment: SUPPORTED as REPORTED. Evidence: `sealed/ci-check-runs.json`. Limits: not re-executed here.

H-C-12. `bun test scripts/spec-rfc0001.test.ts` reported 20 pass, 0 fail. Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `evidence/front/spec-rfc0001.stderr.txt`. Limits: that suite pins T3a sentences, not T13.

## Findings and omissions

H-F-1. Table 4.5 uses “reserved-open”, “stated fallback”, and “fold” without defining those terms in the specification. The only specification occurrence of reserved-open is this table. Basis: SOURCE. Severity candidate: LOW. The issue asked the specification to hold the contracts table, which uses the same terms. Decision relevance: not an acceptance miss; a specification-only reader still needs the contracts file for row 2.

H-F-2. The new rules are not marked with bold RFC 2119 keywords, while the specification says those keywords bind only when bold. Basis: SOURCE, specification lines 14–16. The surrounding sentence says the last column is what the Law requires. Severity candidate: LOW.

H-F-3. The tool-owned last cell retains “as today”. Basis: SOURCE. That is faithful to Table 1a. Severity candidate: INFORMATIONAL for this specification task.

Omission: reader behaviour under the table was not examined. The issue excluded it.

Omission: RFC 0001 section 5’s fuller negotiation and declaration rules were not treated as this pull request’s acceptance. The issue narrowed T13 to the table and the two sentences.

The count of matching rows is correct. The dropped citation is not a dropped rule.

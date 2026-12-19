# Holmes testimony

Phase: verification. Plain voice. Sequential labeled pass after Watson. This pass saw Watson's first deposition because fresh contexts were unavailable. Holmes does not issue the Agency decision.

Reading basis: SOURCE inspection of the sealed worktree at `4fd72e9b83c6aa71165293650f31c25a1d1483a9`, the saved diff against `0507d440ae680ef42aba9169544f0288f15a2a97`, contracts Table 1a, issue 585 acceptance as recorded in the case header, RFC 0001 §5, and repository gates run in a scratch copy. CI results on the pull request are REPORTED, not re-executed here as CI.

## Claims

### H-C-1. The specification holds the extension table of the contracts file

Proposition: `spec/parley-vous-v0.3.md` at the sealed head contains the five data rows of `docs/rfc/0001-contracts.md` Table 1a, with the same line descriptions, the same validation statuses, and last columns that keep the contracts rules.

Assessment: SUPPORTED
Basis: SOURCE, EXECUTED
Evidence: `repo:spec/parley-vous-v0.3.md#L727-L738@4fd72e9b83c6aa71165293650f31c25a1d1483a9`; `repo:docs/rfc/0001-contracts.md#L69-L79@4fd72e9b83c6aa71165293650f31c25a1d1483a9`; `$TMPDIR/baker-street-pr-669/evidence/source/table-compare.txt`
Reasoning: Both tables have a header, a delimiter, and five data rows. Data rows 2 to 5 match byte for byte. Data row 1 matches after the contracts citation `(Codex 16)` is set aside; the rule text is the same. The status column header drops `(§4.5)` because the table now sits in §4.5. The caption is renumbered Table 4.5 and adds a sentence that a reader acts only as the last column allows.
Limits: "Holds" is judged as transcription of Table 1a, which is the table issue 585 names through the task plan and contracts file. Surrounding contracts prose, including Table 1 and Table 1d, was not required by the recorded acceptance.

### H-C-2. No row's last column is strengthened in transcription

Proposition: For each data row, the specification last column is not stronger than the contracts last column.

Assessment: SUPPORTED
Basis: SOURCE, EXECUTED
Evidence: table-compare.txt last-column comparison; spec lines 732–736; contracts lines 73–77
Reasoning: Rows 2 to 5 last columns are identical. Row 1 last column drops only `(Codex 16)`. Dropping a review citation is not a stronger permission. No "Yes" was widened, no "No" was relaxed, and no fallback limit was removed.
Limits: Strength is judged against the contracts wording, not against later reader behaviour.

### H-C-3. The specification says the first release advertises no capability

Proposition: The specification contains the sentence that the first release advertises no capability.

Assessment: SUPPORTED
Basis: SOURCE
Evidence: `repo:spec/parley-vous-v0.3.md#L822@4fd72e9b83c6aa71165293650f31c25a1d1483a9`
Reasoning: §4.8 contains exactly "The first release advertises no capability."
Limits: This claim is about the specification sentence. Whether a shipped artifact advertises a capability is outside this task.

### H-C-4. The specification says parsing a capability's members is not offering it

Proposition: The specification contains that sentence, and nearby text does not read parsing as offering.

Assessment: SUPPORTED
Basis: SOURCE
Evidence: `repo:spec/parley-vous-v0.3.md#L822-L827@4fd72e9b83c6aa71165293650f31c25a1d1483a9`
Reasoning: The sentence is present. The next sentence says a component does not advertise a capability because it parses the fields. Nothing in the added §4.8 text treats parsing as advertisement or offer.
Limits: Offering and advertising are both negated. RFC 0001 §5 uses both ideas: advertising is voluntary, and no capability may be advertised simply because a component parses the fields.

### H-C-5. The change is confined to the specification and changelog, with no schema move

Proposition: The pull request changes only `CHANGELOG.md` and `spec/parley-vous-v0.3.md`, and does not move a schema, generated file, or package.

Assessment: SUPPORTED
Basis: SOURCE
Evidence: `git diff --name-only 0507d440ae680ef42aba9169544f0288f15a2a97...4fd72e9b83c6aa71165293650f31c25a1d1483a9`
Reasoning: The name-only diff lists those two paths only.
Limits: Working-tree cleanliness was observed at seal time.

### H-C-6. The example checker passes on the sealed head

Proposition: `bun run check` reports 65 files, 185 examples, 63 ok, 122 skipped, 0 invalid.

Assessment: SUPPORTED
Basis: EXECUTED
Evidence: `$TMPDIR/baker-street-pr-669/evidence/gates/check.stdout.txt` summary line; exit recorded in `evidence/gates/meta.txt`
Reasoning: The checker summary matches the author's stated counts and reports `passed: true`.
Limits: The checker validates JSON examples. It does not compare the extension table with the contracts file.

### H-C-7. The reserved-open class is not defined in the specification

Proposition: The new table uses `reserved-open` and `stated fallback`, and the specification does not define those terms or list the fallbacks.

Assessment: SUPPORTED
Basis: SOURCE
Evidence: spec line 733 is the only specification occurrence of `reserved-open`; contracts Table 1 defines the class
Reasoning: A specification-only reader cannot enumerate reserved-open members from this change.
Limits: Issue 585 acceptance, as recorded, asks the spec to hold the table, not to import Table 1 or Table 1d. Reader behaviour is excluded.

## Findings

### H-F-1. Reserved-open and fallback are used and not defined in the specification

Status: CONFIRMED as an omission of definition, not as a failed transcription.
Basis: SOURCE
Evidence: H-C-7
Impact: A reader implementer using only the specification → cannot identify reserved-open members or their fallbacks → cannot apply row 2 without the contracts file or later schema descriptions.
Severity: LOW. The recorded acceptance is that the spec holds the table. The table is present. The missing definitions live in the contracts file that the table was taken from. Reader behaviour is T18.
Prevalence: Any specification-only reader of Table 4.5.
Origin: INTRODUCED with the table.
Intentionality: UNKNOWN
Disclosure: UNDISCLOSED in the specification; the contracts file still holds the definitions.
Disposition: FOLLOW_UP for this scoped decision, because the recorded acceptance does not require those definitions and the last column was not strengthened.
Decision relevance: Does not prevent the issue-585 decision.
Next check: whether a later spec task imports Table 1 classes and fallbacks.

## Coverage limits

Reader code, OG-28 fixtures, capability declaration format, and schema generation were not examined. `bun test` was still running when this testimony was drafted; its result belongs to the case record, not to this source comparison. Fresh-context isolation was unavailable.

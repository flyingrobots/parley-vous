# Moriarty testimony

Phase: falsification. Plain voice. Sequential labeled pass. This pass saw earlier front-office reading of the target; it did not receive Holmes conclusions as an input packet, but isolation was incomplete because one agent performed the passes. No sibling files were required for the probes.

Execution basis: SOURCE comparison and a local Python probe against the read-only worktree. No target edits. Network unused for the probes. Scratch space is not a sandbox.

## Attempts

### M-A-1. Last column strengthened in transcription

Hypothesis: a row's last column is stronger than contracts Table 1a, or a "No" was relaxed.
Attacked contract: issue 585 known failure mode; contracts Table 1a.
Method: extract both tables; compare last columns; treat `(Codex 16)` as a citation, not a permission.
Oracle: last columns equal after dropping that citation; a contracts "No" remains "No".
Outcome: NOT_REPRODUCED
Evidence: `moriarty/probes/falsify_acceptance.json`
Limits: compares wording, not reader behaviour.

### M-A-2. Text that reads parsing as offering

Hypothesis: §4.8 omits the required sentences or treats parsing as offering or advertising.
Attacked contract: issue 585 known failure mode.
Method: extract §4.8; collapse wrapping; search for the required sentences and for phrases that equate parsing with offering.
Oracle: both required sentences present; "does not advertise a capability because it parses the fields" present; no equating phrase.
Outcome: NOT_REPRODUCED after probe correction.
Faulty probe: the first run searched the uncollapsed section for a one-line sentence. The sentence "A component does not advertise a capability because it parses the fields" is wrapped across lines 823–824, so the first oracle reported a missing sentence. That accusation is withdrawn. The faulty output is retained as `falsify_acceptance.faulty.json`.
Evidence: corrected `falsify_acceptance.json`; spec lines 822–827.
Limits: source scan of §4.8 only.

### M-A-3. Missing or extra data row

Hypothesis: a contracts row is absent or an extra row was added.
Outcome: NOT_REPRODUCED. Five line descriptions match in order.
Evidence: falsify_acceptance.json

### M-A-4. Validation status changed

Hypothesis: a validation-status cell differs from Table 1a.
Outcome: NOT_REPRODUCED
Evidence: falsify_acceptance.json

### M-A-5. Schema or package path changed

Hypothesis: the change moved a schema, generated file, package, or crate.
Outcome: NOT_REPRODUCED. Changed paths are `CHANGELOG.md` and `spec/parley-vous-v0.3.md`.
Evidence: falsify_acceptance.json

### M-A-6. Changelog omits the draft

Hypothesis: Unreleased does not record the extension table and the first-release sentence.
Outcome: NOT_REPRODUCED
Evidence: CHANGELOG.md Unreleased first Changed-in-the-spec entry.

### M-A-7. reserved-open used without a specification definition

Hypothesis: the specification uses `reserved-open` without defining it.
Outcome: CONFIRMED_FINDING as an observation. The specification contains the term once, in Table 4.5, and does not define the class.
Linked finding: M-F-1
Limits: this does not by itself show that Table 1a was not transcribed.

## Findings

### M-F-1. Table 4.5 uses reserved-open without defining it in the specification

Status: CONFIRMED
Basis: SOURCE, EXECUTED
Evidence: spec line 733; contracts Table 1
Impact: specification-only reader → cannot name reserved-open members or fallbacks → cannot apply row 2 from the specification alone.
Severity: LOW for this scoped decision. The recorded acceptance is transcription of the table and two capability sentences. The contracts file still defines the class. Reader behaviour is excluded.
Prevalence: every reader who does not open the contracts file.
Origin: INTRODUCED
Intentionality: UNKNOWN
Disclosure: the contracts file discloses the class; the specification does not.
Disposition: FOLLOW_UP
Decision relevance: does not fail the recorded acceptance that the spec holds the table.

## Untried vectors

Reader implementation, OG-28 fixtures, and whether a shipped binary advertises a capability were not attacked. Those are outside the requested decision.

## Limits

The first bun test run in scratch failed because Homebrew `rustc` could not compile for `wasm32-unknown-unknown`. That run is setup failure, not a product result. A rerun with the rustup toolchain was started separately. CI success on the pull request remains REPORTED.

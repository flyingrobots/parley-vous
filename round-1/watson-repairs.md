# Watson recall

Role: Watson. Phase: recall.
Reviewer basis: same context as the first deposition. Not a fresh context. The first deposition is unchanged in `WATSON_FIRST.md`.
Received: frozen first deposition, Holmes testimony, Moriarty testimony, and the underlying probe outputs.
Plain voice: yes.

## Repair menu

No REQUIRED_REPAIR is proposed. The mixed-defect acceptance held on the candidate under Moriarty's executions. The two documentation findings below do not meet a required-repair bar for this merge decision: the quarantine paragraph and both changelogs already tell a caller and a maintainer the corrected warning contract.

### W-R-1
Finding: H-F-1 / W-F-1.
Type: DOC.
Edit: In `docs/topics/parley-read/README.md` and `packages/parley-vous/README.md`, change the surface-table cell so `heldBackRuns` is described as the fold's held-back runs, and `UNREPRESENTABLE_WARNING` is described as the number warning that names only the runs of `line.number_unrepresentable` lines.
Audience: maintainer.
Rationale: After this change, the fold set and the number warning's run list are no longer the same.
Effort: small, docs only.
Disposition: FOLLOW_UP.
Scope: FOLLOW_UP.
Dependencies: none.
Acceptance: the table no longer says the number warning is reported for every held-back run.
Validation: PROPOSED.

### W-R-2
Finding: H-F-2 / W-F-2.
Type: DOC.
Edit: In the TypeScript README depth section, state that `read.beyond_reader_limit` names the runs of the lines beyond the reader limit.
Audience: caller and maintainer.
Rationale: The changelog and `core-digest.md` already say this; the TypeScript README depth section does not.
Effort: small, docs only.
Disposition: FOLLOW_UP.
Scope: FOLLOW_UP.
Dependencies: none.
Acceptance: the depth section names which runs the warning lists.
Validation: PROPOSED.

## Probe triage

### W-P-1
Origin: M-A-1 and the maintained fixture.
Intended contract: mixed number and depth defects name only the runs of each warning.
Disposition: PROMOTE.
Rationale: The test already exists as `the number warning names only the runs whose lines hold such a number` and passed on the candidate.
Validation: the maintained test passed locally and in CI. Mutation against the previous core was shown by M-A-4, not by reverting the maintained test in place.

### W-P-2
Origin: M-A-3 through M-A-7.
Intended contract: warning run lists under nearby mixed shapes.
Disposition: ARCHIVE.
Rationale: Useful investigative evidence. The maintained mixed fixture plus the depth assertion already catch the reported defect. Extra maintained cases would be optional.

### W-P-3
Origin: M-A-4.
Intended contract: the previous core named unrelated held-back runs.
Disposition: ARCHIVE.
Rationale: Historical reproduction of the base, not a new maintained test.

### W-P-4
Origin: M-A-8.
Intended contract: `toMatchObject` on `runs` rejects extra ids.
Disposition: ARCHIVE.
Rationale: Oracle check for the maintained test, not a product test.

### W-P-5
Origin: M-A-setup-1.
Disposition: ARCHIVE.
Rationale: Failed import; not a product probe.

## Audiences

Caller: no change required to read the corrected warning; `detail.runs` now matches the defect named by the warning.
Maintainer: no code change required for issue 466. Optional table wording remains.
Owner: merge remains a separate authorization. This recall does not grant it.

Nothing required remains for the recorded acceptance. Optional documentation follow-ups stay optional.

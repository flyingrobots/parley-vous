# Watson — recall

Case `2026-12-19-pr-667-round-2`. Same sequential agent. Frozen first deposition: `WATSON_FIRST.md`. Holmes and Moriarty testimony were read. Blindness is not claimed.

## Repair menu

### W-R-1
Finding: F-1.
Type: DOC.
Edit: update `docs/topics/parley-emit/README.md` so it names the core writer, keeps package emission as later work, and keeps the 2026-12-10 completeness rule.
Audience: a reader of the parley-emit topic page.
Rationale: the sentence “No writer emits it yet” remains false.
Effort: under an hour.
Disposition: FOLLOW_UP.
Scope: FOLLOW_UP.
Dependencies: none.
Acceptance: the page no longer says no writer emits the record.
Validation: PROPOSED.
Wrong action: a reader could treat T10b as unimplemented. CHANGELOG, rustdoc, and ARCHITECTURE already tell a maintainer what shipped. Not REQUIRED_REPAIR.

### W-R-2
Finding: F-2.
Type: PR_BODY.
Edit: name head `5c5d9b10c9a85e0046e33c4b07905bc0155989da` and the merge of `main` `b2ec5a11`, and point fixture-run evidence at the current head or say which earlier SHA the quoted runs used.
Audience: a maintainer reading the pull-request body.
Rationale: the body still says “this head” is `4e052da4`.
Effort: minutes.
Disposition: FOLLOW_UP.
Scope: FOLLOW_UP.
Dependencies: none.
Acceptance: the body no longer presents `4e052da4` as the current head.
Validation: PROPOSED.
Wrong action: re-running quoted commands against a SHA that is no longer head. GitHub’s head field and later comments already name `5c5d9b10`. Not REQUIRED_REPAIR.

No REQUIRED_REPAIR is proposed.

## Probe triage

### W-P-1
Origin: M-A-4 `write_outputs` at `5c5d9b10`.
Disposition: PROMOTE.
Rationale: already a maintained test. This round re-ran it; it was not a new probe.

### W-P-2
Origin: M-A-5 `wrapper_recorder` at `5c5d9b10`.
Disposition: PROMOTE.
Rationale: already a maintained suite brought in by `main`. This round used it as a merge-compatibility check.

### W-P-3
Origin: M-A-1 through M-A-3 and M-A-6 source and identity checks.
Disposition: ARCHIVE.
Rationale: investigative identity checks for this delta, not new maintained tests.

Nothing required for merge beyond ordinary review. The stale topic sentence and the stale pull-request body can wait.

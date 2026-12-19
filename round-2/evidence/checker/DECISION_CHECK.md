# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK. The same agent wrote the sequential investigator papers and this check. Prior exposure: full. Author overlap: none for the pull request; this checker authored the testimony under review. Fresh checker: unavailable.

Draft decision examined: READY, from `case.json` digest `2676007be3fc3ee02db54b0cdc1fbbc5d82ad27b13fcc85e495242b4612e74b0` and the papers prepared from it.

## Decision obligations

CHK-1. The specification holds the extension table. HOLDS. Reopened `spec/parley-vous-v0.3.md` lines 730–736 and `docs/rfc/0001-contracts.md` lines 71–77. Five data rows. Rows 2–5 match. Row 1 last cell matches after dropping `(Codex 16)`.

CHK-2. The specification says the first release advertises no capability. HOLDS. Line 822.

CHK-3. The specification says parsing a capability's members is not offering it. HOLDS. Line 823.

CHK-4. `bun run check` passed. HOLDS. Reopened `evidence/front/bun-run-check.meta.txt` exit 0 and the summary line in stdout: files 65, examples 185, ok 63, skipped 122, invalid 0, passed true.

CHK-5. Only specification and changelog paths changed. HOLDS. Two names in the sealed diff.

CHK-6. Changelog Unreleased records the draft. HOLDS. `CHANGELOG.md` line 20.

CHK-7. Reader behaviour and OG-28 remain excluded. HOLDS as a coverage limit, not as a completed obligation of this issue.

## Material reassurances

CHK-8. The last column was not strengthened. HOLDS for the compared cells.

CHK-9. CI jobs named in `sealed/ci-check-runs.json` succeeded, CodeRabbit neutral. HOLDS as REPORTED, not re-executed.

## Findings and repairs

CHK-10. F-1 CONFIRMED LOW FOLLOW_UP. HOLDS. Line 733 uses reserved-open and stated fallback. The specification has no other reserved-open definition. Adverse-consequence rule: the issue required holding the contracts table. FOLLOW_UP is the correct disposition. Not REQUIRED_REPAIR.

CHK-11. F-2 CONFIRMED LOW FOLLOW_UP. HOLDS. Lines 14–16 and the new text. FOLLOW_UP is correct for this acceptance.

CHK-12. F-3 CONFIRMED INFORMATIONAL FOLLOW_UP. HOLDS. Line 736. INFORMATIONAL cannot be REQUIRED_REPAIR.

No required repair is present. No new factual claim in a required repair needs checking.

## Probe dispositions

CHK-13. P-1 ARCHIVE. HOLDS. The comparison is case evidence.

CHK-14. P-2 ARCHIVE. HOLDS.

CHK-15. P-3 ARCHIVE. HOLDS.

## Decision

CHK-16. READY against the recorded acceptance. HOLDS. No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. No INVESTIGATE. Coverage limits remain: no fresh contexts, sequential self-check, reader behaviour unexamined, full merge gate not the requested decision.

Path to READY: empty, correctly, because the decision is READY.

Recommendation: issue as drafted.

No cross-examination sample was assigned.

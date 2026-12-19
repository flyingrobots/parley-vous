# Watson — recall

Phase: recall. The first deposition is unchanged in `WATSON_FIRST.md`. This recall received that deposition, Holmes, Moriarty, and the probe artifacts. Same sequential context; not a fresh reader.

## Repair menu

No REQUIRED_REPAIR. Both confirmed findings fail the adverse-consequence rule: they are documentation imprecision, not a violation of the recorded acceptance, not a named operator action that would go wrong on the cited settings, and not a loss of essential use.

W-R-1. F-1. DOC. Name `locations_for` beside `state_receipt_dir` on the state-base row, or move the diagnostic sentence to the function that writes it. Audience: maintainers. Scope: FOLLOW_UP. Validation: PROPOSED.

W-R-2. F-2. DOC. Limit the new Table 1 sentence to the no-home, unusable-setting path, and leave the environment-error sentence as its own case. Audience: operators and maintainers. Scope: FOLLOW_UP. Validation: PROPOSED.

Nothing to do before a human merge decision on the recorded acceptance. The follow-ups remain visible.

## Probe triage

W-P-1. Maintained test `a_missing_state_base_says_xdg_state_home_is_unset_empty_or_not_absolute`. Destination: PROMOTE. It already lives in the suite. Oracle follows from spec §5 and the living page. Red on commit `20eb63c191bb873c7e7f4f778475881ecde373f2` and on mutant `restore-old-state-diagnostic`; green on the sealed head. Validation: VALIDATED for that wording change.

W-P-2. Independent diagnostic probe. Destination: ARCHIVE. Investigative evidence; the maintained test already carries the contract.

W-P-3. Mutant `restore-old-state-diagnostic`. Destination: ARCHIVE. Calibration of W-P-1.

W-P-4. Environment-error probe. Destination: ARCHIVE. Supports F-2; not a required new suite row for this acceptance.

## Audiences

Operator: the cited settings now produce the documented sentence. Maintainer: Table 1 still points at `state_receipt_dir`. Merge reviewer: the acceptance witness exists, failed on the old wording, and passed on this head.

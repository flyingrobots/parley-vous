# Watson — recall

Frozen first deposition: `WATSON_FIRST.md`, unchanged.  
This recall is the same sequential reviewer, not a fresh context.

## Repair menu

No REQUIRED_REPAIR. The acceptance fixture, the standing-copy diagnostic, and the record line held under the probes.

### W-R-1
Finding: H-F-1 / W-F-1, test-plan RD-6c omits the provenance witness.  
Type: DOC  
Scope: FOLLOW_UP  
Audience: maintainers using the test plan.  
Wrong action: treating RD-6c as the complete copies witness.  
Adverse-consequence: the living reference already states the standing-copy rule; this is ledger lag, not a false diagnostic.  
Acceptance: RD-6c or a successor row names `a_field_first_supplied_by_a_later_copy_keeps_that_copy_as_its_source`.  
Validation: PROPOSED

### W-R-2
Finding: H-F-2, older disagreement test still asserts digits.  
Type: TEST  
Scope: FOLLOW_UP  
Audience: maintainers.  
The new fixture already uses distinctive values.  
Validation: PROPOSED

## Probe triage

- M-A-1, M-A-4, M-A-5, M-A-6: PROMOTE only the committed regression; extra family probes stay ARCHIVE unless a later change touches standing lookup.
- M-A-2: ARCHIVE as historical RED.
- M-A-3: ARCHIVE as mutation calibration.
- M-A-7: ARCHIVE. A maintained projection test is optional FOLLOW_UP; the §8 diagnostic does not claim a standing copy.
- M-A-8: ARCHIVE.

## Audiences

A maintainer need not change the fold for issue 449 on this evidence. An operator can read the updated core-bundles sentence. Nothing in this recall authorizes merge.

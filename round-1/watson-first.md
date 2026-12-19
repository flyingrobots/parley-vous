# Watson — first deposition

Case: `2026-12-19-pr-671-round-1`  
Phase: first deposition, sequential labeled pass  
Prior exposure: case opening had already read the pull request metadata, author comments, and the sealed diff. This is not a blind first read.  
Author overlap: none.

## Audience and material

Maintainers of the core reader, operators who read `copies.disagree` text, and the code owner deciding whether issue 449 is done.

Available material for this pass: pull request 671 title and body, issue 449 text as data, `docs/topics/parley-read/core-bundles.md`, the new regression in `crates/parley-vous-core/tests/read_bundles.rs`, and `CHANGELOG.md`. Sibling testimony was not used.

## Questions

Do I need to change anything? Can I tell from this?

### Maintainer

The pull request says a later copy's retained field was attributed to the first copy's line, and that a `copies.disagree` defect now names the copy that supplied the standing value while the record keeps the first copy's line. The living reference now says the standing copy is the copy that supplied the retained value. I can tell what behaviour is claimed. I cannot tell, from the pull request alone, whether the projection fold has the same defect; the body says the change is in the core reader only and does not mention projections.

The new test uses distinctive values `kept-from-second` and `later-conflict`, asserts the retained body, asserts the record line is 1, and asserts the diagnostic names line 2 as standing and line 3 as unused. That is readable.

`docs/topics/parley-read/test-plan.md` row RD-6c still describes only that a fuller record is returned and a disagreement is reported. A maintainer using the test plan as the ledger would not see the new provenance witness there.

### Operator

If I read a `copies.disagree` line, I need to know which copy's value stood and where that copy was. The updated reference states that. The changelog says the same. I would follow those sentences rather than the record's own line when looking for the standing field.

### Consumer

No schema moves. The npm pin changed. I would not infer a wire-format change.

## Observations

- W-C-1: The pull request claims issue 449 acceptance. Assessment deferred to evidence; first-read can follow the claim.
- W-F-1: The test plan row RD-6c does not name the new provenance test. A maintainer could treat RD-6c as still complete without the later-copy source assertion.

## Limits

This deposition did not run probes. It records what a reader can tell from the public and documented material after disclosed prior exposure.

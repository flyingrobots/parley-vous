# Watson recall

Phase: recall. Plain voice. New-context recall was unavailable; this is the same agent after Holmes and Moriarty testimony. The first deposition is preserved unchanged.

## Repair Menu

No REQUIRED_REPAIR is proposed for this change.

### W-R-1. Define reserved-open and name the fallbacks in the specification

Finding: F-1 (from H-F-1 / M-F-1 / W-F-1)
Type: DOC
Audience: specification reader implementing a reader
Rationale: Table 4.5 uses `reserved-open` and `stated fallback` without defining them in the specification.
Effort: small documentation, but it would import contracts Table 1 material that issue 585 did not require.
Disposition: FOLLOW_UP
Scope: FOLLOW_UP
Dependencies: none for this pull request
Acceptance: the specification defines reserved-open and points to each fallback, or states that those definitions remain in the contracts file.
Validation: PROPOSED
Wrong action avoided: a later reader treating an unknown reserved-open value as a closed-set invalid line, or inventing a fallback. That risk is real for a specification-only reader, but the recorded acceptance of this task is that the spec holds the contracts table, not that every contracts definition is imported. T18 owns reader behaviour.

### W-R-2. Gloss "fold" and "as today" in Table 4.5

Finding: W-F-2
Type: DOC
Audience: specification reader
Rationale: the first deposition noted that "fold on a line" and "as today" are not defined in the specification.
Disposition: FOLLOW_UP
Scope: FOLLOW_UP
The phrases are the contracts table's own last-column wording. Changing them in this task would be a transcription change, which the known failure mode warns against strengthening. Reader behaviour is excluded.
Validation: PROPOSED

## Probe dispositions

| Probe | Destination | Rationale |
| --- | --- | --- |
| M-A-1 last-column comparison | ARCHIVE | Investigative comparison for this review. A maintained test was not requested by issue 585; evidence is the diff. |
| M-A-2 §4.8 sentence scan | ARCHIVE | The first oracle was faulty because of line wrapping; the correction is retained. Not a product regression. |
| M-A-3 row inventory | ARCHIVE | Same comparison as M-A-1. |
| M-A-4 status cells | ARCHIVE | Same comparison. |
| M-A-5 changed paths | ARCHIVE | Git evidence for this review. |
| M-A-6 changelog | ARCHIVE | Source inspection. |
| M-A-7 reserved-open count | ARCHIVE | Supports F-1; a maintained test is not required for this scoped decision. |

No probe is promoted. Issue 585's evidence line is the diff.

## Audiences

Maintainer: the changelog and §4.5/§4.8 tell what landed. No change required for the recorded acceptance.
Writer: §4.8 does not ask for a capability advertisement.
Reader implementer: the table is present; applying reserved-open fallbacks still needs the contracts file or later schema descriptions. That is follow-up, not a required repair of this transcription task.

# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK. Prior exposure: the same agent performed Watson, Holmes, Moriarty, recall, and this check. Author overlap: none; the reviewer did not write the change. Fresh checker context was unavailable.

## Always check

### Decision obligations

- C-1 spec holds the extension table: HOLDS. Table comparison shows five data rows; rows 2–5 identical; row 1 identical after dropping the contracts citation `(Codex 16)`.
- C-2 last column not strengthened: HOLDS. Last columns match the contracts rules.
- C-3 first release advertises no capability: HOLDS. Spec line 822.
- C-4 parsing is not offering: HOLDS. Spec lines 823–824. Moriarty's first M-A-2 accusation was a faulty probe and is withdrawn in E-1.
- Known failure modes: HOLDS. Neither named failure was reproduced.
- F-1 and F-2: HOLDS as FOLLOW_UP LOW. They do not violate the recorded acceptance. They do not prevent READY.

### Material reassurances

- Author claim that four data rows match exactly and the unknown-member row drops only `(Codex 16)`: HOLDS.
- Author claim that `bun run check` passed with 63 ok and 0 invalid: HOLDS by local execution.
- Author claim that `scripts/spec-rfc0001.test.ts` had 20 pass: HOLDS as part of the focused run; that file's tests passed. The focused command also ran check-examples tests, 29 pass across both files.
- CI checks success: REPORTED, not re-executed as CI.

### Required repairs

None. F-1 and F-2 are FOLLOW_UP. Their consequences do not meet REQUIRED_REPAIR for this scoped acceptance: the issue asks the spec to hold the table and state two capability sentences.

### Probe dispositions

All seven probes ARCHIVE: HOLDS. No maintained-test destination was claimed as validated.

### Decision

Draft decision READY: HOLDS for the recorded acceptance. Local `bun test` exit 1 is a coverage limit, not a spec-acceptance failure. CI success on the same head is REPORTED. Reader behaviour remains excluded.

## Incomplete checks

- Local `bun test` did not pass in the scratch clone. That limits a claim that every repository gate passed locally. It does not leave the spec-text acceptance unresolved.
- Fresh contexts and a fresh blind code pass were not performed.

## Recommendation

Issue READY as drafted, with the coverage limits visible. No repair IDs are required for READY.

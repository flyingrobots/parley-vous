# Decision check

Case: pr-661-1419dd95
Head: 1419dd95ef9f1c9d20886e6a0282d1019a2c640a
Plain voice: true
Reviewer basis: SEQUENTIAL_SELF_CHECK
Prior exposure: Same reviewer who opened the case and wrote the sequential Holmes, Watson, and Moriarty passes. Not a fresh agent. Author overlap: none; the reviewer did not write the pull request.

## Editions examined

First prepared edition `6704ccb2026aadba658715a486ee7e9bb69bb74f6e00c26a283479eb5afe6172` failed: acceptance criteria omitted spec §3.4 and duplicated §1.1 after a bad rewrite. That edition was not issued.

Current edition `6d0b632b59bd0e3860bd5ee33df815107566d02978d46279674d223824ffa8c5` restored §3.4 and recorded errata E-1 and E-2. This check applies to the current edition.

## Always-check items

### Decision obligations

C-2 `--human` renders query and open as prose: HOLDS. Reopened probe_cli.json `query_human`, `open_human`; cli_human tests passed.

C-1 default JSON Lines: HOLDS. Reopened `query_default`, `open_default`, `query_help`; cli.rs 17 passed including schema validation.

Receipts canonical: HOLDS. cli_human receipt validators; probe receipts parse as JSON objects.

§3.4 statuses: HOLDS for the executed cases: success 0, decline 2, refusal 3, broken-pipe tests status 4 in cli_human. Warning relocation paths were not forced; that remains a coverage limit, not a refuted status claim for the tested paths.

C-3 issue "every line validates": HOLDS as a reading of default protocol output plus spec §1.1 prose exception. Human stream lines are not schema lines. Default cli.rs test still validates default invocations.

No demonstrated disqualifier. No open CRITICAL or HIGH finding.

### Material reassurances

"Default output remains JSON Lines": HOLDS for the invocations executed and the maintained cli.rs suite.

"Receipts stay canonical": HOLDS for the human query and open tests.

"CI green": HOLDS as REPORTED for GitHub jobs at this head. Local fmt, clippy on parley-vous, cli and cli_human passed. bun test and wasm were not re-run; the decision statement must keep that limit.

### Required repairs

None proposed. F-1 through F-4 are FOLLOW_UP. Rechecked adverse-consequence rule:

F-1: CONFIRMED MODERATE. JSON path still carries argv. Operator is not forced into a wrong protocol action. FOLLOW_UP HOLDS. Not REQUIRED_REPAIR.

F-2: CONFIRMED LOW documentation. Table 1 already names --human as prose. FOLLOW_UP HOLDS.

F-3: CONFIRMED LOW citation. FOLLOW_UP HOLDS.

F-4: INFORMATIONAL. FOLLOW_UP HOLDS.

### Probe dispositions

P-1 PROMOTE cli.rs: HOLDS. Suite exists and passed.

P-2 PROMOTE cli_human.rs: HOLDS as maintained tests that passed. Oracle weakness on golden text is recorded. Mutation calibration was not done; that does not block this decision because the decision does not depend on claiming calibrated new tests beyond the executed suite.

P-3, P-4, P-5 ARCHIVE: HOLDS. TTY probe correctly archived as a faulty byte-identity oracle.

### Coverage matrix

Stateful rows match the sequential Moriarty record. CLI wiring was exercised. bun test remains a named coverage limit.

### Decision

Draft decision READY. Precedence: no BLOCKED disqualifier; no decision-critical unresolved investigation; no REQUIRED_REPAIR. Follow-ups below HIGH do not prevent scoped READY.

READY HOLDS only with the recorded coverage limits visible: sequential non-blind review, sequential self-check, no fresh blind pass, bun test and wasm not re-run, unpublished binary, unforced warning codes.

Path to READY is empty because READY is the draft decision.

## Failed checks returned

The first edition's missing §3.4 criterion FAILED. Corrected in the current edition. Recheck of the current edition: §3.4 is present.

## Recommendation

Issue READY as drafted on edition 6d0b632b59bd0e3860bd5ee33df815107566d02978d46279674d223824ffa8c5, with follow-ups and coverage limits kept in the decision statement.

Cross-examination sample: not assigned.

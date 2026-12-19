# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK. Prior exposure: this checker is the same sequential reviewer who wrote Watson, Holmes and Moriarty. Author overlap: none. The front office did not author PR #663.

## Mandatory checks

**F-1 HOLDS.** Reopened `tests/host_context.rs` lines 86-95, 346-376 and 469-513 at `bd6e8e48`. `base_identity` sets `home_dir` from the temporary path. The corpus loop calls `evaluate_host_identity`. The production test returns success on `NotEstablished(_)`. Issue #580 acceptance requires a demonstration independent of a supplied path. Adverse-consequence rule: CONFIRMED violation of a recorded acceptance criterion. HIGH is held: this is the authority-context gate, and an open HIGH prevents READY.

**F-2 HOLDS.** Reopened `cases.json` HC04 and `host_context.rs` lines 229-235. The runner does not set HOME, cwd or a request path. #580 requires that negative. MODERATE REQUIRED_REPAIR meets the adverse-consequence rule.

**F-3 HOLDS as FOLLOW_UP.** Public evaluator confirmed by source and by the decoy probe. It does not mint `LocalUserContext`. T8b2 has not landed. Not required for this decision if F-1 is repaired to make the production function the demonstrated check.

**F-4, F-5, F-6 HOLDS as FOLLOW_UP.** Duplicate-key probe established. PR body unchecked boxes observed. Heading vs `main.rs` observed. None is HIGH.

**Material reassurance: production establish ignored spoofed HOME/XDG/cwd on this host.** HOLDS for that method. Probe output `not_established config_absent` with a valid decoy. Not a universal guarantee.

**Material reassurance: crate tests passed.** HOLDS. 35 `parley-vous` tests ok; clippy on that crate ok.

**Material reassurance: command does not consult the check.** HOLDS and is in scope as the safe intermediate state.

**Probe dispositions HOLDS.** All destinations remain PROPOSED. None is claimed as a validated maintained test. P-4 correctly refuses to treat the present corpus oracle as the production contract.

**Coverage HOLDS as disclosed.** Identity row EXERCISED with positive production establishment NOT_ATTEMPTED. That limit stays in the decision. It does not convert the case to INVESTIGATION_REQUIRED: the acceptance failure is already established from the tests that exist.

**Decision CHANGES_REQUIRED HOLDS.** Path to READY is F-1 and F-2. Not BLOCKED: no demonstrated disqualifier that the production check grants authority from a spoofed path. Not READY: open HIGH F-1.

**Repairs W-R-1 and W-R-2** name the acceptance checks without claiming they have been implemented.

## Recommendation

Issue CHANGES_REQUIRED as drafted. Recheck if severity or dispositions change.

No seeded cross-examination was assigned.

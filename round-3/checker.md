# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK. Prior exposure: this worker prepared the header, ran the probes, and wrote the sequential papers. Author overlap: filing account is the pull request author. Fresh checker unavailable.

## Checked obligations

**Framing undecided.** HOLDS. Maintained test and undecided-blank probe.

**Non-empty string event.** HOLDS for omitted and empty event. Non-string event UNRESOLVED as an execution; source requires a non-empty string in all three oracles. This gap does not change the decision because F-10 already withholds READY.

**Partial not overridden.** HOLDS. Source and maintained test.

**Sidecar Table 3 and §2.5.** FAILS for F-10. Two-file-backed control HOLDS. Unobserved coordinate FAILS.

**Live framing identity.** HOLDS on the maintained unframed-file test.

**Bash 3.2 and default suite.** HOLDS on source, local `/bin/bash` 3.2.57, and CI `identity-bash32`.

**Five CodeRabbit items.** Item 1 HOLDS. Item 2 FAILS in the remaining fallback. Items 3, 4 and 5 HOLD.

**Required repair F-10.** HOLDS as a required repair. Adverse consequence: spec §2.5 violation and disagreement among the three oracles. Severity HIGH is supported by the omitted defect and, in TypeScript, the skipped refusal.

**Probe dispositions.** HOLDS. M-A-2 and M-A-3 are MINIMIZE_THEN_PROMOTE and remain PROPOSED. They do not themselves block beyond F-10.

**Decision CHANGES_REQUIRED.** HOLDS. Open HIGH F-10 prevents READY. Not BLOCKED: the oracles are repairable test constructions. Path to READY: repair F-10.

## Material reassurance

The maintained identity suite passed. That does not cover the fallback, because the corpus does not include the unobserved-coordinate mix.

## Recommendation

Issue CHANGES_REQUIRED as drafted.

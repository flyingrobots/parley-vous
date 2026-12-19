# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK.
Prior exposure: this checker wrote the sequential investigator passes in the same context.
Author overlap: none.
Plain voice: yes.

## Checked items

| ID | Result | Evidence |
| --- | --- | --- |
| C-1 mixed warnings on the candidate | HOLDS | Re-read candidate.stdout.json: number runs `[01M81NYC9E28S33150VJB00001]`, depth runs `[01M81NYC9E28S33150VJB00002]`. Maintained fixture passed. |
| C-2 base mixed defect | HOLDS | Re-read base.stdout.json: both warnings named both runs. |
| C-3 pin identity | HOLDS | identity.json, worktree Wasm, and CI artifact all hash to `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`. Head still `44474dc5d40273a83ff104c4f7803124400628a2`. |
| C-4 issue 466 acceptance | HOLDS | Mixed fixture exists, passed locally, and the probe showed the depth-held run is not named by the number warning. |
| F-1 surface-table wording | HOLDS as FOLLOW_UP | Re-read the README table. The quarantine paragraph states the corrected contract. LOW, not REQUIRED_REPAIR. |
| F-2 depth README omission | HOLDS as FOLLOW_UP | Depth section still says only that a query warns. Changelog and core-digest.md name the runs. |
| Required repairs | HOLDS | None. |
| Probe dispositions | HOLDS | Maintained mixed test promoted; extra probes archived. |
| Material reassurances | HOLDS | Author claim that the mixed fixture passed is supported by local execution and CI log. Author claim that the pin is the Linux CI artifact is supported by the downloaded artifact hash. |
| Coverage | HOLDS with limits | Fresh contexts unavailable. Full local `bun test` not re-run; CI log reports 2132 pass. Native CLI number warning inapplicable. Python Wasm suites not run. |
| Draft decision READY | HOLDS | No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. No decision-critical unresolved question within the recorded acceptance. Open LOW follow-ups do not withhold READY. |

## Incomplete checks

Fresh blind code pass: not performed, no fresh context. Sequential self-check is disclosed. These limits stay visible. They do not leave the mixed-fixture acceptance unresolved.

## Recommendation

Issue READY as drafted.

Valid only for the recorded artifacts, environment, and examined scope.

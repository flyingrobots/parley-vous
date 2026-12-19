# Current findings — pull request 658 at b241259a

Decision: READY for head `b241259a2dcdb696a19b5408030efa4694fc69d8` within the examined schema and contract scope. No open CRITICAL or HIGH finding. No required repair. Valid only for the recorded artifacts, environment, and examined scope.

The change adds three draft runner-owned JSON Schemas, positive and negative fixtures, a strict validation suite, and a topic note. The protocol catalog diff is empty. Named flyingrobots/parley-vous#628 fixtures held under the runner suite. GitHub Actions run 50454683572 at this head reported success, including `bun test` after the verified core was staged.

## Open findings

**F-1 MODERATE CONFIRMED FOLLOW_UP.** The draft `parley_runner.artifact` schema and TypeScript `checkRecord` accept retained records whose counters, gap, range spans, or `artifact.bytes` disagree with RFC 0002 section 5 identities. Named issue acceptance does not require the schema to reject those identities. The writer subset cannot express integer addition. RFC 0002 section 7 leaves initial field contracts subject to fixture validation. Positive fixtures at this head are internally consistent. Follow-up: document the semantic limit and add a non-schema accounting oracle before a writer treats schema validity as full capture accounting.

**F-6 LOW CONFIRMED FOLLOW_UP.** The draft schemas also accept a retained range with start greater than end, inherit mode with capture enabled, a retained artifact under inherit, and a 40-character non-hex `git.head_oid`. Spec section 4.7 has no hex format, and the writer subset forbids `pattern`. These combinations are outside the named acceptance fixtures.

**F-3 INFORMATIONAL CONFIRMED ACCEPTED.** Format-only negatives set `check_core: false` because `checkRecord` stubs Parley-vous formats. The runner suite uses real section 4.7 checkers.

**F-4 INFORMATIONAL CONFIRMED ACCEPTED.** The topic README documents record shapes and does not specify filesystem placement or `seq` allocation. RFC 0002 section 6 owns placement. Phase 1 is out of scope.

**F-5 INFORMATIONAL CONFIRMED ACCEPTED.** The pull-request delivery checklist still leaves several boxes unchecked. Author comments record RED and GREEN observations. This examination is the Baker Street review named by the remaining box.

## Withdrawn

**F-2 WITHDRAWN.** Moriarty treated `observed: false` with `drain_truncated: true` as invalid. RFC 0002 section 4 bounds post-exit pipe drain independently of an observed interrupt. The probe is archived as a faulty oracle.

## Checks

- Executed at the sealed head: `bun test scripts/runner-schemas.test.ts` (11 pass), `bun run check`, `bun run typecheck`, protocol-path diff empty.
- Reported: GitHub `checks`, `generate`, and `cargo` jobs success at this head. The reopened `checks` job log shows `bun test` 2112 pass, 0 fail, including the runner-schema suite. The full CI job log was withheld from the public evidence branch because it contains GitHub runner home paths; an excerpt is archived.
- Coverage limit: local full `bun test` in the review worktree failed because the bundled Wasm module was missing. That local run is not a green witness.
- Decision check: fresh agent, issue as drafted.

## Remaining obligations

Follow-up documentation and tests for F-1 and F-6 are optional for this scoped READY. GitHub still shows `CHANGES_REQUESTED` from CodeRabbit on earlier commit `a4de36720f487d5a64c8e7122a4bf9e4cce35c4d`. This review does not dismiss that review. Merge remains the code owner's act after every other repository requirement is met.

Batched follow-ups: F-1, F-6.

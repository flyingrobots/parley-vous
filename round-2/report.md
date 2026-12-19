# Current findings — pull request 658 at b241259a, round 2

Decision: READY for head `b241259a2dcdb696a19b5408030efa4694fc69d8` within the examined schema and contract scope. No open CRITICAL or HIGH finding. No required repair. Valid only for the recorded artifacts, environment, and examined scope.

This is a fresh FULL reassessment. Investigators did not see the earlier case. After inquiries froze, the front office read the earlier papers and later GitHub state. The pull request was merged at 2026-12-19T07:30:06Z as `99e487a4dffcf09b131b2913b1f80733475bde09`. That later merge does not change the examined head.

The change adds three draft runner-owned JSON Schemas, positive and negative fixtures, a strict validation suite, and a topic note. The protocol catalog diff is empty. Named flyingrobots/parley-vous#628 fixtures held. A clone at this head with the CI core whose digest matches `identity.json` ran `bun test`: 2112 pass, 11 skip, 0 fail. `bun run check` and `bun run typecheck` passed. GitHub checks at this head succeeded.

## CodeRabbit findings

All three findings from review 6422022650 on `a4de3672` are closed at `b241259a`:

1. `signals_received` is rejected when `interruption.observed` is false, with negative fixture `completed-unobserved-interrupt-with-signals`.
2. Manifest isolation checks `basename(k).startsWith("parley_runner")` as well as a path substring.
3. The fence loop keeps `abridged` and `illustrative` labels, skips abridged bodies before parse, parses illustrative bodies without schema validation, and uses `String.prototype.match` rather than `RegExp.prototype.exec`.

This examination did not dismiss the CodeRabbit review. After this round's inquiries froze, flyingrobots dismissed review 6422022650.

## Open findings

**F-1 MODERATE CONFIRMED FOLLOW_UP.** The draft `parley_runner.artifact` schema accepts retained records whose counters, gap, range spans, or `artifact.bytes` disagree with RFC 0002 section 5 identities. Named issue acceptance does not require the schema to reject those identities. JSON Schema cannot express integer addition. RFC 0002 section 7 leaves initial field contracts subject to fixture validation. README Table 1 states the contracts remain draft until Phase 0. Follow-up: document the semantic limit and add a non-schema accounting oracle before a writer treats schema validity as full capture accounting.

**F-6 LOW CONFIRMED FOLLOW_UP.** The draft schemas also accept a retained range with start greater than end, inherit mode with capture enabled, a retained artifact under inherit, and a 40-character non-hex `git.head_oid`. Spec section 4.7 has no hex format, and the writer subset forbids `pattern`. These combinations are outside the named acceptance fixtures.

**F-7 INFORMATIONAL CONFIRMED FOLLOW_UP.** The pull-request delivery checklist still leaves several boxes unchecked. Author comments record RED and GREEN observations.

**F-8 LOW CONFIRMED FOLLOW_UP.** The topic README does not document the JSONL fixture row fields.

**F-9 INFORMATIONAL CONFIRMED FOLLOW_UP.** The topic README verification section names only `bun test scripts/runner-schemas.test.ts`.

**F-10 INFORMATIONAL CONFIRMED FOLLOW_UP.** The completed README example omits `correlations`.

**F-3 INFORMATIONAL CONFIRMED ACCEPTED.** A bare `exit_code: 127` validates. RFC 0002 states a numeric code alone cannot distinguish a child 127 from a missing executable.

**F-4 INFORMATIONAL CONFIRMED ACCEPTED.** Open records accept extra properties. Named `raw_bytes` and `sidecar` keys remain forbidden.

**F-5 INFORMATIONAL CONFIRMED ACCEPTED.** Format-only negatives set `check_core: false` because `checkRecord` stubs Parley-vous formats. The runner suite uses real section 4.7 checkers.

**F-11 INFORMATIONAL CONFIRMED ACCEPTED.** Local full `bun test` on the unpackaged worktree failed because the packed Wasm core was missing. That run is not a green witness.

**F-12 INFORMATIONAL CONFIRMED ACCEPTED.** At inquiry time CodeRabbit still showed `CHANGES_REQUESTED` on the earlier commit. Product closure is the head source and probes, not the later dismissal.

## Withdrawn

**F-2 WITHDRAWN.** Treating `observed: false` with `drain_truncated: true` as invalid used a faulty oracle. RFC 0002 section 4 bounds post-exit pipe drain independently of an observed interrupt.

## Checks

- Executed at the sealed head: runner-schemas suite 11 pass; `bun run check`; `bun run typecheck`; protocol-path diff empty.
- Executed on a clone of this head with the packed CI core: `bun test` 2112 pass, 0 fail.
- Reported: GitHub `checks`, `generate`, and `cargo` jobs success at this head.
- Decision check: fresh agent, issue as drafted. No FAILS. No UNRESOLVED.
- Fresh blind pass: not required. This FULL reassessment used investigators who did not see earlier findings.

## Remaining obligations

Follow-ups F-1, F-6, F-7, F-8, F-9, and F-10 are optional for this scoped READY. Phase 1 runner implementation remains out of scope.

Batched follow-ups: F-1, F-6, F-7, F-8, F-9, F-10.

# Current findings — pull request 658 at b241259a, round 3

Decision: READY for head `b241259a2dcdb696a19b5408030efa4694fc69d8` within the examined schema and contract scope. No open CRITICAL or HIGH finding. No required repair. Valid only for the recorded artifacts, environment, and examined scope.

This is a fresh FULL reassessment of the unchanged head. Investigators did not see Reviews 1 or 2. After inquiries froze, the front office read those public cases. Review 2 was already posted when this case was issued, so this examination is filed as series round 3. Finding IDs below belong to this examination. Prior Review 2 used F-2 for a withdrawn drain oracle; this case's F-2 is a different shape.

The change adds three draft runner-owned JSON Schemas, positive and negative fixtures, a strict validation suite, and a topic note. The protocol catalog diff is empty. Named flyingrobots/parley-vous#628 fixtures held. The runner-schema suite passed. `bun run check` and `bun run typecheck` passed. GitHub checks at this head succeeded, including `bun test` 2112 pass, 11 skip, 0 fail. The pull request was merged at 2026-12-19T07:30:06Z as `99e487a4dffcf09b131b2913b1f80733475bde09`. That later merge does not change the examined head.

## Required repairs

None.

## Open findings

> *SHA-lock HOLMES laid the capture sheet beside the schema.* “The counters are present,” he said. *Watson turned the page toward the later writer.* “A reader who trusts the seal alone may miss a hole the draft never promised to close.”

**F-1 MODERATE CONFIRMED FOLLOW_UP.** The draft `parley_runner.artifact` schema types counters, retained ranges, gap, and `artifact.bytes` independently. Strict Ajv with spec section 4.7 formats and TypeScript `checkRecord` accept a retained truncated record with omitted bytes and `truncated_budget` but no gap; a fully processed record whose `sanitized_bytes` is not `retained_bytes` plus `omitted_bytes`; `artifact.bytes` unequal to `retained_bytes`; `gap.omitted_bytes` unequal to `counts.omitted_bytes`; a retained range with start greater than end; and overlapping ranges. Named issue acceptance fixtures hold. RFC 0002 section 7 leaves initial field contracts subject to fixture validation. The writer subset cannot express integer addition. A blanket retained-plus-omitted gap rule may also catch non-truncation omissions. Follow-up: document the semantic limit; add a gap-presence negative only if a precise `truncated_budget` predicate is chosen; add a non-schema custody oracle before a writer treats schema validity as full capture accounting. Evidence: `runner/schemas/parley_runner.artifact.schema.json`, RFC 0002 sections 5 and 7, Holmes and Moriarty probes, and front-office probes `probe-rfc-relations` and `probe-gap-and-interrupt`.

> *Moriarty named the contradiction.* “The child handled the signal,” he said, “and the same record says the child died by a signal.” *Watson asked what a consumer would do.* “Trust the schema, and accept both.”

**F-2 MODERATE CONFIRMED FOLLOW_UP.** `parley_runner.completed` accepts `interruption.child_handled` true together with `termination.kind` signal. RFC 0002 section 4 requires distinguishing a forwarded interrupt from the termination actually observed. The runner note already states that distinction. This is not a named issue negative. A blanket handled-implies-exit repair would be wrong, because a child can handle one signal and later die by another. Follow-up: a carefully scoped predicate, not a guessed one. Evidence: `runner/schemas/parley_runner.completed.schema.json`, RFC 0002 section 4, Moriarty probe, and front-office probe `probe-gap-and-interrupt`.

> *HOLMES compared two oracles.* “The suite fails the path and digest negatives,” he said. “The TypeScript checker does not see those formats.”

**F-3 LOW CONFIRMED FOLLOW_UP.** TypeScript `checkRecord` stubs Parley-vous formats as always true. Format-only negatives in the runner suite set `check_core` false. The suite's Ajv path registers real section 4.7 checkers and rejects those fixtures. Follow-up for later writer and reader tasks: do not treat `checkRecord` as a complete format oracle. Do not repair the pre-existing `check.ts` stub in this schema change. Evidence: `packages/parley-vous/src/write/check.ts`, `scripts/runner-schemas.test.ts`, Holmes and Moriarty probes.

> *HOLMES measured the revision string.* “Forty characters,” he said. “Not one of them need be a Git object name.”

**F-4 LOW CONFIRMED FOLLOW_UP.** `started.git.head_oid` is length-bounded from 40 to 64 characters and is not hex-constrained. A 40-character non-hex string validates. RFC 0002 does not name a hex format for this tool field. Spec section 4.7 has no Git OID format, and the writer subset forbids `pattern`. Evidence: `runner/schemas/parley_runner.started.schema.json` and Holmes and Moriarty probes.

**F-5 INFORMATIONAL CONFIRMED ACCEPTED.** The pull-request body still leaves RED, GREEN, calibration/flake, Footprint, and Baker Street unchecked. Later author comments claim the delivery steps except this review. No product defect.

## Withdrawn

**F-6 WITHDRAWN.** Local repository-wide `bun test` failed because the bundled Wasm module was absent or did not match `identity.json`. GitHub checks at this head ran `bun test` after staging the verified core: 2112 pass, 11 skip, 0 fail. No product defect was established.

## Prior examinations

Reviews 1 and 2 were READY at this same head. Their open follow-ups below HIGH remain optional. After this case's check, source inspection of the topic README at the sealed head still finds Review 2's documentation follow-ups: fixture row fields are undocumented, the verification section names only `bun test scripts/runner-schemas.test.ts`, and the completed example omits `correlations`. Those items were not registered as findings of this examination. Review 2's inherit-mode combinations were not re-probed here.

No earlier required repair is verified, because none was required.

## Checks

- Executed at the sealed head: `bun test scripts/runner-schemas.test.ts` (11 pass), `bun run check`, `bun run typecheck`, protocol-path diff empty.
- Independently executed probes confirmed F-1 and F-2 holes.
- Reported: GitHub `checks`, `generate`, and `cargo` jobs success at this head. The reopened `checks` excerpt shows `bun test` 2112 pass, 0 fail. The full CI job log was withheld from the public evidence branch because it contains GitHub runner home paths; an excerpt is archived.
- Coverage limit: local full `bun test` in the review worktree failed because the bundled Wasm module was missing. That local run is not a green witness.
- Decision check: fresh agent, then recheck after GitHub-state correction, issue as drafted. Series recheck after public Review 2 appeared: sequential self-check, issue as drafted. No FAILS. No UNRESOLVED.
- Fresh blind pass: not required for a code revision. This FULL reassessment used investigators who did not see earlier findings.

## Remaining obligations

Follow-ups F-1 through F-4 are optional for this scoped READY. Phase 1 runner implementation remains out of scope. The pull request is already merged; this verdict is about the examined head.

Batched follow-ups: F-1, F-2, F-3, F-4.

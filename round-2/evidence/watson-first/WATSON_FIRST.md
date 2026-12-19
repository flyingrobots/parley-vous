# Watson first deposition — pr-658-r2

**Phase:** initial inquiries (first deposition, frozen)  
**Reviewed head:** `b241259a2dcdb696a19b5408030efa4694fc69d8`  
**Worktree:** `$TMPDIR/…` — `git rev-parse HEAD` matches the sealed head.  
**Method:** Source inspection and front-office snapshots only. No probes were run. No merge verdict.

---

## Audience

1. **Repository maintainers** deciding whether PR 658 may merge at this head.  
2. **Later Phase 0 fixture authors** (compatibility work that exercises the runner writer and readers against these contracts).  
3. **Schema consumers** of `parley_runner.*` records (tools, readers, or integrators that validate or interpret runner tool lines).

---

## Available material

Read for this deposition:

| Source | Role |
| --- | --- |
| Case packet `packets/watson.md` and case header (scope, acceptance criteria, sealed basis) | Instructions and obligations |
| `docs/topics/runner-schemas/README.md` | Primary reader-facing contract summary and examples |
| `docs/README.md` | Discovery link; labels schemas **draft** and runner-isolated |
| GitHub issue 628 body (`evidence/front-office/issue-628.json`) | Task outcome, acceptance, test plan edges |
| PR 658 body (`evidence/front-office/pr-body.json`) | Change summary and delivery checklist |
| PR comments and reviews (`pr-comments.json`, `pr-reviews.json`, `pr-review-comments.json`) | Process narration, verification posts, CodeRabbit thread |
| `runner/schemas/*.schema.json` (three files) | Normative JSON Schema shapes |
| `runner/fixtures/*.jsonl` | Positive/negative instances and oracle strings |
| `scripts/runner-schemas.test.ts` (header and structure) | What CI-style validation claims to enforce |
| `docs/adr/0012-instrumented-command-runner.md`, `docs/rfc/0002-instrumented-command-runner.md` (§4–§7 as cited) | Background for launch failure, counters, links |
| `docs/adr/0002-writer-validation-of-tool-records.md` (excerpt) | How protocol readers treat tool-owned pairs today |

Sealed copies under `evidence/front-office/sealed/` align with the worktree for the artifacts above; this deposition read the worktree paths directly.

**Not read:** Holmes/Moriarty papers, prior case `pr-658`, `CASE_FILE`, sibling investigator output.

---

## Prior exposure

None before this case assignment. This deposition is not a blind re-read of an earlier Watson pass.

---

## Per-perspective answers

### Repository maintainers (merge decision)

**Do I need to change anything?**  
Not as a direct result of reading the reader-facing docs alone. Whether you must change the branch, update the PR body, or satisfy acceptance is a maintainer gate question; this deposition does not run `bun test`, `bun run check`, or `bun run typecheck`, and does not judge merge readiness.

**Can I tell from this?**  
Mostly yes for *what* the PR claims to deliver: three runner-owned JSON Schemas at `runner/schemas/`, fixtures under `runner/fixtures/`, a dedicated test entrypoint, and a topic page linked from `docs/README.md`. Issue 628 acceptance criteria are restated in the issue body and echoed in fixture `oracle` strings and the test file preamble.

You can tell the change is intentionally **outside** the protocol catalog: the runner-schemas page and issue both say schemas live under `runner/schemas/`, not `schemas/`, and the sealed basis records an empty protocol diff. ADR 0012’s “17 draft protocol schemas unchanged” ruling is consistent with that framing.

You **cannot** tell from the PR description alone whether all acceptance checks pass at `b241259a`; the PR body’s delivery checklist still shows RED/GREEN/commits/calibration/Baker Street as unchecked, while separate PR comments document RED at `9b2addc4`, GREEN at `a4de3672`, and a follow-up at `b241259a` addressing CodeRabbit. A maintainer who reads only `pr-body.json` may think the delivery story is incomplete even when thread comments say otherwise.

You **can** tell CodeRabbit requested changes on commit `a4de3672` (`pr-reviews.json`, state `CHANGES_REQUESTED`). The author states in a later comment that three findings were fixed in `b241259a`, with inline reply on the `signals_received` thread. The bot review status on GitHub may still look stale until someone re-runs or dismisses it; that is visible from review metadata, not from the topic README.

### Phase 0 fixture authors (later compatibility work)

**Do I need to change anything?**  
Eventually yes — but not because this PR tells you to edit protocol SDL. Table 1 in `docs/topics/runner-schemas/README.md` states field contracts **remain draft until Phase 0 compatibility fixtures validate them against the writer and readers**. That is an explicit “later work” signal: this deliverable is input to your fixtures, not proof they already exist.

**Can I tell from this?**  
You can tell **where** to hook in: `runner/schemas/`, `runner/fixtures/`, and `scripts/runner-schemas.test.ts`. The test file comments name follow-on issues `#629` and `#630` for Rust/TS writer fixtures and explain the writer-subset constraint (no `pattern`, `$ref`, `$defs`) so Phase 0 registration is feasible.

You **cannot** tell from the runner-schemas README alone how to author new JSONL fixture rows. The on-disk format (`name`, `oracle`, `record`, optional `check_core`) is evident only by opening `runner/fixtures/*.jsonl`. The topic page documents record **shapes** and verification command, not the fixture table schema.

You can tell important edges are already encoded in fixtures (named in issue 628 test plan): non-UTF-8 args, omitted Git outside a repo, 16 MiB / gap cases, launch-failure anti-patterns on `runner.completed`, protocol sidecar rejection. Oracle strings point to RFC sections and issue acceptance language — useful when tracing *why* a row exists.

### Schema consumers (`parley_runner.*` records)

**Do I need to change anything?**  
Only if you plan to validate or depend on these shapes. Nothing in this PR ships a runner that emits the records; RFC 0002’s CLI examples remain “behavior to build.”

**Can I tell from this?**  
You can tell the three events, version pins (`_schema.id` / `_schema.version` `1.0.0`), and major field rules from the topic README plus the schema files. Artifact disposition rules (counters, gaps, digest only when retained, no raw bytes in sidecars) are spelled out in prose and examples on the README.

You must read **draft vs version** carefully: docs call these **draft** tool schemas (issue outcome, `docs/README.md`, PR summary), while `_schema.version` and JSON Schema `$id` paths use `1.0.0`. That is not a contradiction if you treat `1.0.0` as the draft identity that may still move after Phase 0; it **is** easy to misread as a frozen release-tier schema like protocol `schemas/released/`. The topic page’s Table 1 footnote is the clearest single sentence on that point.

You **cannot** learn from this package alone how **launch failures** appear on the wire: README and `parley_runner.completed` both say launch failure uses structured protocol `parley-vous.error` and must not emit `runner.completed`. No `parley_runner.*` schema here describes that error record; consumers need protocol docs/schemas for launch failure, and negative fixtures only show what **not** to put on `runner.completed`.

You **cannot** assume records are closed objects: the README states schemas are open except `_schema` (spec §4.5). Extra properties are allowed unless you apply stricter policy in your own tooling.

`$id` values are `https://flyingrobots.dev/parley-vous/runner/schemas/.../1.0.0`. The docs do not say whether that URL is fetchable metadata or a nominal identifier; consumers should not assume HTTP resolution without a separate publishing contract.

**Field naming:** `runner.started` uses `links`; `runner.completed` allows `correlations` with the same relation vocabulary. The README example covers `links` on started; completed mentions `correlations` in prose but provides no completed example that includes it — consumers infer shape from the schema file.

**Reader behavior today:** ADR 0002 notes the core reader leaves ordinary tool-owned pairs **Unvalidated** except basic bounds. These runner schemas are a tool contract for producers and for tests; they do not by themselves change what an existing protocol reader validates at runtime.

---

## Cited observations

**W-O-1 — PR body checklist vs thread narration (maintainers).**  
`pr-body.json` leaves RED/GREEN, calibration, footprint currency, and Baker Street `READY` unchecked. Separate author comments document RED/GREEN verification and a `b241259a` fix batch. A reader who stops at the PR template can underestimate what was already posted in comments.

**W-O-2 — Stale bot review state vs author fix claim (maintainers).**  
CodeRabbit’s review remains `CHANGES_REQUESTED` at commit `a4de3672`. Author comments and inline replies on `b241259a` claim three findings addressed (including `signals_received` when `interruption.observed` is false). Reconciliation requires comparing head content to the bot findings, not trusting either side alone.

**W-O-3 — Draft semantics vs `1.0.0` pin (consumers, fixture authors).**  
Issue 628 and `docs/README.md` call these **draft** schemas; `_schema.version` and `$id` use `1.0.0`. Table 1 in the runner-schemas README says contracts stay draft until Phase 0 compatibility fixtures validate them. Without that footnote, a consumer could treat `1.0.0` as releasable/frozen.

**W-O-4 — Launch failure boundary (consumers).**  
`docs/topics/runner-schemas/README.md` (completed section) and `parley_runner.completed.schema.json` forbid fictional child termination on launch failure. Negative fixtures encode anti-patterns. The positive path for launch failure is **not** one of the three `parley_runner.*` schemas; RFC 0002 §4 and protocol error records apply. A consumer who only loads runner schemas will not have a complete launch-failure validator.

**W-O-5 — Fixture authoring gap (Phase 0 authors).**  
Verification is documented as `bun test scripts/runner-schemas.test.ts`. The JSONL fixture envelope is undocumented in the topic README; authors must copy existing `runner/fixtures/*.jsonl` structure.

**W-O-6 — Verification command vs issue acceptance wording (maintainers).**  
Issue acceptance says `bun test && bun run check && bun run typecheck`. The topic page cites only `bun test scripts/runner-schemas.test.ts`. Root `bun test` likely discovers `scripts/runner-schemas.test.ts` (it lives beside other `scripts/*.test.ts` files), but the README does not state that equivalence; maintainers verifying acceptance must know the repo’s default `bun test` scope.

**W-O-7 — Footprint comment caveat (maintainers).**  
A footprint report comment on the PR states test results were unavailable at evaluation time. That sits alongside author comments claiming passing `bun test scripts/runner-schemas.test.ts` on GREEN. Do not treat the footprint line as proof tests failed or passed.

**W-O-8 — `correlations` on completed (consumers).**  
Schema defines `correlations`; README completed example omits it. Started example shows `links`. Relation kinds and `correlated_with` + `basis` are documented for started links; completed consumers need the schema for the parallel field.

---

## Limits

- **No execution:** Tests and repo gates were not run in this deposition (case instruction: no probes for Watson first pass). Claims about pass/fail at `b241259a` come only from author PR comments, not from reproduced output here.  
- **No code-level audit:** Holmes-scope defect hunting, schema `if`/`then` completeness, and fixture coverage versus every RFC bullet were not systematically verified—only reader comprehension and documentation alignment.  
- **No sibling testimony:** Holmes, Moriarty, and prior-round case material were not consulted; observations are independent of their findings.  
- **Phase 1 runner out of scope:** No opinion here on whether a future CLI emits records matching these schemas.  
- **Protocol catalog:** Sealed basis asserts no diff under `schemas/`, `spec/parley-vous.graphql`, `generated/`; this deposition did not re-diff independently beyond trusting the case seal for merge reviewers’ isolation claim.

---

## Closure

From a reader standpoint, the runner-schemas topic page plus issue 628 give a maintainer or consumer a coherent picture of what was added, where it lives, and how it stays separate from protocol messages. The main practical frictions are stale or split process signals on the PR (body checklist, bot review state, footprint), the draft-vs-`1.0.0` naming story, launch failure living outside the three schemas, and fixture-table conventions living only in the JSONL files. None of that requires this deposition to invent confusion; each item traces to named artifacts above.

*Frozen first deposition for pr-658-r2. Errata, if any, append elsewhere; do not silently replace this file.*
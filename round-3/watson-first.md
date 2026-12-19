# WATSON_FIRST — bs-2026-12-18-pr-658-r1

The papers on this head are readable. The remaining question is which of them a later reader is expected to treat as the contract.

## Header

| Field | Value |
| --- | --- |
| Case | `bs-2026-12-18-pr-658-r1` |
| Role / phase | Watson first deposition; freeze on return |
| Timestamp | 2026-12-18T23:17:03-08:00 |
| Target | flyingrobots/parley-vous PR #658, issue #628 |
| Sealed worktree | `$TMPDIR/…` |
| Reviewed HEAD | `b241259a2dcdb696a19b5408030efa4694fc69d8` |
| Tree | `94c85b259184b4bcf025c5fe39bafa2f367aba6d` (packet-stated; not re-hashed here) |
| Base / merge-base | `5fb0610292e3b1df5b6cf64ea7dcb258432e4891` |
| GitHub `headRefOid` | `b241259a2dcdb696a19b5408030efa4694fc69d8` |
| Branch | `feat/628-runner-tool-record-schemas` |
| PR body SHA-256 | `ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec` (matches sealed header) |
| RFC 0002 SHA-256 | `f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503` |
| Worktree | clean (`git status --porcelain -uall` empty) |
| Plain | `false` |
| Review basis | `FULL`, round 1 |
| Probes | none (first-deposition rule) |
| Decision | not issued |
| Repairs | not prescribed |

## Prior exposure

This is a fresh first read of PR #658, issue #628, and the sealed worktree.

Already known before this deposition, and not used as evidence:

- The host injected this repository’s working agreement (`Agents.md`): specification first; protocol schemas under `schemas/`; `bun test` / `bun run check` / `bun run typecheck` as the ordinary gate.
- Conversation-start git status showed `~/git/parley-vous` on `main`, 206 commits behind `origin/main`. That checkout was not opened or mutated.
- Workspace memory indexes name protocol, fixture, and roadmap notes. Those topic files were not opened.
- The Baker Street packet and the skill’s front-office `SKILL.md` were read for assignment rules. Sibling Holmes/Moriarty papers were not read. No earlier Baker Street case on this PR was opened.

PR comments by CodeRabbit, Codex, Footprint, and the author were read as GitHub-visible PR material. They are not sibling testimony.

## Audience

Intended audiences named by the case header, read as informed members:

1. PR reviewers and maintainers deciding merge readiness of flyingrobots/parley-vous#658.
2. Implementers of later Phase 0 writer/reader fixtures (#629, #630).
3. Consumers who will later validate `parley_runner.*` tool records.

A present-day operator of the shipped `parley-vous` CLI is a fourth perspective only because this change does not ship a runner: their decision is whether they must change anything now.

## Available material

Inspected, not executed:

- Sealed worktree `$TMPDIR/…` at `b241259a2dcdb696a19b5408030efa4694fc69d8`.
- Four PR commits: `5e18823f`, `9b2addc4`, `a4de3672`, `b241259a`. Diff vs merge-base: 12 files, +1408/−0.
- Delivered paths: `runner/schemas/parley_runner.{started,artifact,completed}.schema.json`, `runner/fixtures/*.jsonl`, `scripts/runner-schemas.test.ts`, `docs/topics/runner-schemas/README.md`, one-line `docs/README.md` index entry.
- Contracts named by the issue and packet: RFC 0002 §§3–7, ADR 0012 contract boundary, spec `spec/parley-vous-v0.3.md` §1.3, §4.5, §4.6, §4.7.
- Issue #628 body; PR #658 body, commits, files, reviews, comments, and `gh pr checks`.
- Issues #629 and #630, because those implementers are a named audience.
- Supporting repo files a reviewer would open to interpret the delivery: `package.json`, `.github/workflows/checks.yml`, `docs/workflows/check-examples/README.md`, `scripts/check-examples.ts`, `packages/parley-vous/src/write/check.ts`, `crates/parley-vous-core/src/schema/declared.rs`, `CHANGELOG.md`, `schemas/README.md`.

Read-only Git/GitHub observations:

- `git -C $TMPDIR/… diff 5fb06102..HEAD -- schemas/ spec/parley-vous.graphql generated/ CHANGELOG.md schemas/README.md` printed nothing.
- GitHub checks at retrieval: `checks`, `cargo`, `generate`, and the other listed jobs `pass`. CodeRabbit `skipping`. This is REPORTED CI status, not a test run in this deposition.
- Worktree remained at the sealed head after inspection.

Not done: `bun test`, schema compilation, fixture validation, mutation of `$TMPDIR/…`, checkout of `~/git/parley-vous`, comments, sibling papers.

### Material identities (SHA-256 of worktree bytes)

| Path | SHA-256 | Bytes |
| --- | --- | --- |
| `docs/topics/runner-schemas/README.md` | `d22bece11f00dea88d0806e3b53e7e719137ee601a916f24727ab70b37e93431` | 7124 |
| `docs/README.md` | `2721c92320a4c6bffa1a46ac6ba4c03e2d6fff54c2d6a5a35c0de164606157e0` | 5624 |
| `docs/rfc/0002-instrumented-command-runner.md` | `f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503` | 26862 |
| `docs/adr/0012-instrumented-command-runner.md` | `f93131ee6716a03b27fca1ccdcf296dcaf4b5ada9d7f2b0a87af15dd5c660197` | 4887 |
| `spec/parley-vous-v0.3.md` | `afcd2af8c0b055fd68ea862f5b2a7e03dd70ac6ed4011dac4cdd6cb5f5d0e625` | 103072 |
| `runner/schemas/parley_runner.started.schema.json` | `c393069528118e57cb11ad2481379c67ce6847713572e76b4773b572192e612b` | 9550 |
| `runner/schemas/parley_runner.artifact.schema.json` | `87b6860caac811bda77aea5d425ce70a59501d083349faa4afe3244c2a1edaa0` | 6996 |
| `runner/schemas/parley_runner.completed.schema.json` | `def8a5ca4b6b95e779e69b221168394c37e7259ec3d259567bf6d0bdbd8f4d78` | 5291 |
| `scripts/runner-schemas.test.ts` | `c01f10785c6fdb95aa67fcb9413917f4cdfb4ab152efdbb52bdd953b93dec9b4` | 15137 |
| `runner/fixtures/started.positive.jsonl` | `b54194914bf65bd2890c611b30bff95f65849944f75dba3454ce82f6bff71017` | 3817 |
| `runner/fixtures/started.negative.jsonl` | `9d0152a0507ff06446f337c3fdfbb4ebda576001d2203cb616e0fd72eceb90a9` | 5843 |
| `runner/fixtures/artifact.positive.jsonl` | `3ff3d57b1cddf5e6ead977d2b94f67e825e8a7ce37dc2f6ab16652401f9f03c7` | 5992 |
| `runner/fixtures/artifact.negative.jsonl` | `2ab1caaa3852c1fd5a6a3992c8d039ab0e733b7507d6957737b8cd0aaa379826` | 11757 |
| `runner/fixtures/completed.positive.jsonl` | `1535b7452ab2003eebe769de2f6fa12688df41ee3a6df655e4bea6b2ae2056ab` | 2310 |
| `runner/fixtures/completed.negative.jsonl` | `6fe443183d58332588ec7a67905f0dbbba0f12662270a54cd808053684e98e0c` | 4916 |

Fixture inventory at HEAD: 4+9 started, 8+16 artifact, 5+12 completed (17 positive, 37 negative). Names cover the issue golden set, the four test-plan edges, and the four known failure modes, plus extra launch-failure and interrupt cases.

## Per-perspective answers

### 1. PR reviewers and maintainers

**Do I need to change anything?**  
The delivered tree tells a reviewer where the work lives and what it claims not to touch. Merge still depends on checks this deposition did not run, and on treating the PR body as incomplete against the later conversation.

**Can I tell from this?**  
Mostly yes for location, isolation, draft status, and the three record kinds. Less clearly for whether the author’s own delivery checklist is done.

What is clear:

- Schemas are under `runner/schemas/`, not `schemas/`. The runner note, `docs/README.md`, and the PR summary all say they are not protocol schemas, not generated from the SDL, and not in `generated/manifest.json`.
- Issue #628 asked for no protocol changelog entry. `CHANGELOG.md` and the protocol schema/SDL/generated paths are unchanged in the inspected diff.
- Docs say the field contracts remain draft until Phase 0 compatibility fixtures validate them against the writer and readers.
- The test file names the suite `bun test scripts/runner-schemas.test.ts` and states the oracles: strict Ajv 2020-12, spec §4.7 formats, writer-subset, catalog isolation, fixtures, and doc examples. Root `bun test` is what CI’s `checks` job runs; that job’s GitHub status is `pass`. I did not execute it.
- `bun run check` will not validate the new doc examples: ids that do not start with `parley-vous.` are skipped as `tool_owned`. The check-examples workflow documents that skip. The runner note says the dedicated test validates those examples.

What a reviewer cannot take from the PR body alone:

- The delivery checklist still shows RED, GREEN, calibration/flake, Footprint, and Baker Street as unchecked. Later author comments claim RED at `9b2addc4`, GREEN at `a4de3672`, calibration, 10/10 flake checks, `bun run check`, `bun run typecheck`, and a Footprint report at `b241259a`. A reviewer who stops at the body would think those steps are unfinished. A reviewer who reads the comments can see the claims. Those claims remain author-reported here.
- CodeRabbit’s review is still `CHANGES_REQUESTED` against `a4de3672`. The author later commented that `b241259a` addressed the three findings. GitHub still shows the earlier review state. That is process residue, not a schema reading.

### 2. Phase 0 fixture implementers (#629, #630)

**Do I need to change anything?**  
Yes, relative to current `main`: #629 and #630 both list #628 as an unchecked prerequisite and need these three schemas as the shapes to register, emit, and carry. This PR is the supply for that next work. It does not itself add Rust writer fixtures or reader placement tests.

**Can I tell from this?**  
Yes for where to load the schemas, which `(id, version)` pairs to pin, which events they describe, and that the contracts are still draft. The RFC, schemas, fixtures, and runner note together are enough to start. A few writer obligations sit in RFC prose rather than in the schema documents.

What is clear:

- Paths, versions `1.0.0`, event names `runner.started` / `runner.artifact` / `runner.completed`, and emission points are in Table 1 of the runner note and in RFC 0002 §7.
- Started: safely represented request states, optional resolution, absolute `cwd`, project key/scope, optional Git probes, capture policy, sourced links. Started must not carry `exit_code`.
- Artifact: five dispositions named by the issue (retained, truncated-with-gap, discarded, disabled, unavailable) appear as fixtures; retained requires a relative path and SHA-256; non-retained storage is `none`; raw `sidecar` / `raw_bytes` are forbidden; protocol-sidecar storage is rejected.
- Completed: tagged `exit_code` or `signal`; exit 0, exit 3, fatal signal, and handled interrupt are positive fixtures; launch-failure claims are negative fixtures. The note says launch failure uses `parley-vous.error` and never emits `parley_runner.completed`.
- Test-plan edges are named fixtures: exact 16 MiB / zero gap; 16 MiB + 1 byte / 1-byte gap; non-UTF-8 redacted argument; omitted Git probes outside a repository.
- Writer-subset claim is explicit in the note, the PR body, and the test file: no `pattern`, `$ref`, or `$defs`. Issue #628 did not itself require that subset; the delivered contract does.
- #629 asks for post-redaction validation against these schemas. #630 asks readers to load receipts containing these records without failing on unknown tool records. Spec §4.6 already tells a reader that ships no schema for a tool-owned id not to validate it against another schema. This PR does not add discovery publication; RFC 0002 §7 says to publish versioned schemas through discovery before shipping the writer. That is later work, and the issue scoped this task to schemas and fixtures.

What an implementer must not assume from the schema files alone:

- RFC 0002 §5: for a fully processed stream, `sanitized_bytes = retained_bytes + omitted_bytes`; unknown counts stay omitted; retained ranges in the worked example are half-open. The artifact schema requires `retained_bytes` and, when retained, `artifact`, `sha256`, and `retained_ranges`. It does not state the equality, and `start`/`end` have no inclusive/exclusive description. The 20 MiB fixture matches the RFC numbers. The runner note does not restate the equality or the half-open convention. An implementer who reads the linked RFC can follow the fixtures. An implementer who treats the JSON Schema as the whole writer contract cannot.
- Negative fixtures that fail only on §4.7 formats set `check_core: false`. `packages/parley-vous/src/write/check.ts` states that the TypeScript checker accepts any string for Parley-vous formats and that the core decides them. The runner note says the schemas sit inside the writer subset; it does not say that TypeScript `checkRecord` is not a format oracle. #629 is a Rust-core task, so the core path is the intended one. Copying the TypeScript checker as “the” validator would be the wrong action, and the test file is where that split is visible.

### 3. Later consumers validating `parley_runner.*` records

**Do I need to change anything?**  
Not in any shipped reader today: these schemas are not in the protocol catalog, and no runner yet emits the records. Later, yes: validation must use the exact `parley_runner.*` `1.0.0` drafts, not a `parley-vous.*` schema.

**Can I tell from this?**  
Yes for identity, openness, digest-on-retain, relative artifact paths, and the tagged termination union, if the consumer reads the schema files. No for several interpretation rules that live only in RFC 0002, and no for how a packaged reader will discover these schemas, because discovery is not in this change.

What is clear:

- `_schema.id` / `_schema.version` are pinned. `_schema` is closed. Other objects stay open, matching spec §4.5 as applied by the note and the started open-world fixture.
- Spec §4.6: `_schema.id` is not a fetch instruction; `$id` is likewise an identifier. Runner `$id`s use `https://flyingrobots.dev/parley-vous/runner/schemas/<id>/<version>`, distinct from the protocol `$id` path in §4.6.
- Spec §4.5: a draft version string does not identify exact bytes; an outside fixture or test MUST pin a commit or digest. The runner note says the contracts remain draft. It does not restate the pin rule. A consumer who vendors `1.0.0` without a commit or digest cannot tell later whether the draft moved in place.
- Artifact paths use `parley-vous-relative-path`. Absolute and `..` fixtures exist. Spec §4.7 still says a program that joins the path must confirm it stays inside the directory; the schema format is spelling only.
- Launch failure must not be read as a child completion. RFC 0002 §4 also says a numeric 127 cannot by itself distinguish a missing executable from a child exit 127. A completed record with `code: 127` can still be schema-valid. The completed note says launch failure never emits this record; it does not repeat the 126/127 ambiguity.

What a consumer cannot recover from the runner note or schema alone:

- Whether `retained_ranges[].end` is exclusive. RFC examples use `[0, 4 MiB)`. Fixtures use `end: 4194304` for a 4 MiB head. The schema only types the integers.
- Whether `artifact.bytes` must equal `counts.retained_bytes`, and whether a fully processed stream must satisfy the sanitized-byte equality. Positive fixtures do both. The schema does not require either.
- Whether TypeScript `checkRecord` is sufficient validation. Spec §4.7 binds a validating reader to decide the named formats. The TypeScript checker’s own comments say it does not decide Parley-vous formats.

### 4. Present-day operator

**Do I need to change anything?**  
No. This change adds draft schemas, fixtures, a test suite, and a docs note. It does not add `parley-vous run`, change CLI flags, or alter protocol receipts.

**Can I tell from this?**  
Yes. The PR exclusions, issue out-of-scope, ADR 0012 (“implementation … remain separate work”), and the absence of a runner crate in the diff all say the same thing.

## Cited observations

Citations use `repo:path#Lstart-Lend@b241259a2dcdb696a19b5408030efa4694fc69d8` for sealed-tree bytes.

**W-O-1. Delivery is locatable and marked draft.**  
`repo:docs/topics/runner-schemas/README.md#L1-L20@b241259a2dcdb696a19b5408030efa4694fc69d8` names the three schemas, runner-owned paths, isolation from the 17 protocol messages, writer-subset, §4.5 openness, and §4.7 formats. Table 1’s caption: field contracts remain draft until Phase 0 compatibility fixtures validate them. `repo:docs/README.md#L10@b241259a2dcdb696a19b5408030efa4694fc69d8` indexes that note. `repo:docs/rfc/0002-instrumented-command-runner.md#L202-L212@b241259a2dcdb696a19b5408030efa4694fc69d8` is the RFC table those rows follow.

**W-O-2. Issue acceptance names are present as fixtures, by reading, not by execution.**  
Issue #628 acceptance and test plan ask for started; artifact retained / truncated-with-gap / discarded / disabled / unavailable; completed exit 0, exit 3, fatal signal, handled interrupt; negatives for launch failure claiming a child exit, omitted loss reasons, missing retained digest, absolute or `..` path, and unknown link relation; edges for 16 MiB, 16 MiB+1, non-UTF-8 redacted args, and omitted Git probes. Those names appear in `runner/fixtures/*.jsonl` at this head. Whether they actually pass or fail validation was not executed here.

**W-O-3. Protocol isolation is stated and the inspected protocol diff is empty.**  
`git diff 5fb06102..HEAD -- schemas/ spec/parley-vous.graphql generated/` produced no output. `schemas/README.md` does not mention runner schemas. That matches the isolation claim; a reader who looks only at the protocol schema index will not find these drafts. The docs index is the in-repo pointer.

**W-O-4. PR body checklist and later comments disagree about delivery state.**  
PR body SHA-256 `ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec` still lists RED, GREEN, calibration/flake, Footprint, and Baker Street as unchecked. Author comments on the PR claim those steps except Baker Street. Wrong action: a maintainer treats the body as the current delivery record and stalls, or treats unchecked boxes as the only evidence and ignores the comments. Basis: SOURCE of GitHub PR body and comments.

**W-O-5. Count arithmetic and half-open ranges are RFC rules, not schema prose.**  
`repo:docs/rfc/0002-instrumented-command-runner.md#L121-L134@b241259a2dcdb696a19b5408030efa4694fc69d8` states the 16 MiB / 4+12 split, half-open 20 MiB ranges, and `sanitized_bytes = retained_bytes + omitted_bytes` when fully processed. `repo:runner/schemas/parley_runner.artifact.schema.json#L85-L133@b241259a2dcdb696a19b5408030efa4694fc69d8` types the counters and range endpoints without those sentences. `repo:docs/topics/runner-schemas/README.md#L88-L104@b241259a2dcdb696a19b5408030efa4694fc69d8` separates the four counters and omitted unknown counts, and does not restate the equality or half-open rule. Fixture `artifact-truncated-20mib-with-gap` uses the RFC numbers. Wrong action: a later writer or consumer treats `end` as inclusive, or accepts a fully processed record whose sanitized count is not retained plus omitted, because the schema they validate against does not say otherwise.

**W-O-6. Format negatives are Ajv-only in the delivered suite; TypeScript `checkRecord` stubs Parley-vous formats.**  
`repo:scripts/runner-schemas.test.ts#L330-L345@b241259a2dcdb696a19b5408030efa4694fc69d8` runs `checkRecord` on a negative fixture only when `check_core` is true. Format fixtures such as `started-relative-cwd`, `artifact-absolute-path`, and `artifact-retained-invalid-sha256` set `check_core: false`. `repo:packages/parley-vous/src/write/check.ts#L32-L38@b241259a2dcdb696a19b5408030efa4694fc69d8` says Parley-vous formats are decided by the core and this package accepts any string. Spec §4.7 requires a validating reader to decide those formats. Wrong action: a later fixture or consumer treats TypeScript `checkRecord` success as full schema validation, including path and digest formats.

**W-O-7. `bun run check` skips these examples; the runner suite claims to validate them.**  
`repo:scripts/check-examples.ts#L139@b241259a2dcdb696a19b5408030efa4694fc69d8` skips ids that do not start with `parley-vous.` as `tool_owned`. `repo:docs/workflows/check-examples/README.md#L44-L45@b241259a2dcdb696a19b5408030efa4694fc69d8` documents that skip. `repo:docs/topics/runner-schemas/README.md#L182-L187@b241259a2dcdb696a19b5408030efa4694fc69d8` says `bun test scripts/runner-schemas.test.ts` validates the fenced examples. A reviewer who only watches `bun run check` would not see those examples validated. The dedicated command is named.

**W-O-8. Draft identity is warned, pin rule is in the spec.**  
Table 1 caption marks the contracts draft. `repo:spec/parley-vous-v0.3.md#L719-L721@b241259a2dcdb696a19b5408030efa4694fc69d8` requires an outside fixture or test holding a draft to pin a commit or digest. The runner note does not repeat that sentence. Wrong action: a later consumer vendors `parley_runner.artifact` `1.0.0` as if the version string froze the bytes.

**W-O-9. Launch failure is a writer prohibition; a completed `127` remains schema-shaped.**  
`repo:docs/topics/runner-schemas/README.md#L153-L154@b241259a2dcdb696a19b5408030efa4694fc69d8` and RFC 0002 §4/§7 say launch failure must not emit completed or a fictional child exit. Completed negatives reject `launch_failed`, `launch_error`, `stage: "launch"`, and `kind: "launch_failed"`. A completed record with `termination.kind = "exit_code"` and `code: 127` is not among those negatives. RFC 0002 §4 already says a numeric code cannot distinguish child 127 from a missing executable. Consumers still need stage/kind evidence; this schema set does not invent that distinction, and the runner note does not restate it.

**W-O-10. GitHub CI is reported green; this deposition did not re-run the gate.**  
`gh pr checks 658` listed `checks` `pass` (and `cargo`, `generate`, others). Issue acceptance asks `bun test && bun run check && bun run typecheck`. Author comments claim those commands. This first deposition did not execute them. Status of the executable gate remains REPORTED.

## Structured claims

**W-C-1.** An informed Phase 0 implementer can find the three draft schemas, their `1.0.0` pins, fixture tables, and the later tasks’ dependency on them from the delivered tree plus issues #628–#630.  
Assessment: SUPPORTED. Basis: SOURCE. Limits: does not establish that the fixtures validate.

**W-C-2.** A present-day operator of the shipped CLI has nothing to change for this PR.  
Assessment: SUPPORTED. Basis: SOURCE of the diff, issue out-of-scope, ADR 0012. Limits: Phase 1 runner behavior is out of scope.

**W-C-3.** The PR body alone is not a current delivery record for RED/GREEN/calibration/Footprint.  
Assessment: SUPPORTED. Basis: SOURCE of the body versus later comments. Limits: comment claims were not re-executed.

**W-C-4.** JSON Schema documents and the runner note, without RFC 0002 §5, do not state half-open ranges or the fully-processed sanitized-byte equality.  
Assessment: SUPPORTED. Basis: SOURCE. Limits: fixtures illustrate the RFC numbers; this claim is about what the schema/note say, not about whether a validator rejects counter-examples. Counter-example validation was not executed.

**W-C-5.** The delivered test suite and TypeScript checker comments disclose that format-only negatives are not `checkRecord` oracles.  
Assessment: SUPPORTED. Basis: SOURCE. Limits: core writer format behavior was not executed.

**W-C-6.** Executable confirmation that positive fixtures pass and negative fixtures fail is not established by this deposition.  
Assessment: UNRESOLVED. Basis: NONE for execution; author comments and GitHub checks are REPORTED.

## Findings

No W-F records. First deposition records reader observations; it does not adjudicate defects or assign repair dispositions.

The observations most likely to produce a wrong action if left unexamined by later roles: W-O-4 (stale PR checklist), W-O-5 (unstated RFC arithmetic and range convention), W-O-6 (format-oracle split), W-O-8 (draft pin). None of those is a decision.

## Limits

- First deposition only: no probes, no repairs, no verdict.
- Schema compilation, fixture validation, `bun test`, `bun run check`, and `bun run typecheck` were not executed. GREEN/RED/calibration/flake claims are author-reported.
- GitHub CI `pass` is remote metadata, not a local rerun.
- RFC/schema fidelity beyond reader comprehension belongs to later verification and falsification.
- Issue #628’s phrase “closed field constraints” was not treated as overriding spec §4.5 openness; the delivered note and started fixture follow the open-schema rule.
- `schemas/README.md` was inspected only for runner mentions.
- Packet `tree` `94c85b259184b4bcf025c5fe39bafa2f367aba6d` was not recomputed.
- No sibling testimony was used.
- This text is frozen as the first deposition. Later correction belongs in errata, not in this file.

The change can be followed. Whether every later reader can tell the whole contract from the schema note alone is the part that still needs care.

— Watson, first deposition, frozen.

# Moriarty testimony — bs-pr668-572-2026-12-19-r2

Candidate: `e62919104c83f00baa8238bac55e3179c31a4f83`  
Delta: `DELTA_ANCESTOR` from `7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2`  
Role: Moriarty, fresh context, author overlap NONE  
Voice: adversarial toward propositions; no case verdict

The interesting hinge is not whether the pair can be written. It can. The question is whether the candidate now tells the truth about that fact, and whether anything that claims to evaluate the contract actually does.

## Execution and isolation basis

**Read.** Packet `$TMPDIR/…` (SHA-256 `9253547576587862fdb9d892412a475e81e61fb043d92d0d4573172591e94c50`); prior-findings allegations `$TMPDIR/…` (`cfb3a15765c6d3e89ac01ac719e42b6ff9a1d3c6e39fb4502b69ee780a9840b7`); issue snapshot (`491f9ae7390dfa1e9a555fc51a3bdfd5f6ab8d1cd3fd30817cd1052b3346d16c`); PR snapshot (`fe6918d2690443de8aa5d86db68738953e48e194b733834c902c55877ca6982e`); delta (`22f12d885f1c77f6aa2bd02b1d2b8fafa19c14eeb45135b25e4fbaa6f17b8e85`); sealed worktree `$TMPDIR/…` at the candidate. Workspace memory topics named in the indexes were consulted only as pointers; live bytes decided.

**Did not read.** `$TMPDIR/…`, `$TMPDIR/…`, `$TMPDIR/…`, sibling packets, or any sibling paper.

**Wrote.** Only `$TMPDIR/…` and `$TMPDIR/…`. The sealed worktree was not edited. After the examination `git -C $TMPDIR/… status --porcelain` was empty and HEAD remained `e62919104c83f00baa8238bac55e3179c31a4f83`. Material file hashes are in `evidence/moriarty/file-hashes.json`.

**Seal.** Worktree HEAD `e62919104c83f00baa8238bac55e3179c31a4f83`. Delta commits: `ce3aba8eea17fdb4ea9ceb14f807e3b88f30930b` then `e62919104c83f00baa8238bac55e3179c31a4f83`. Eight paths changed.

**Isolation actually used.** Fair copies under `$TMPDIR/…`. Scratch is not a sandbox. Network was used for `gh` only. Credentials were not inspected. `HOME` for `gh` was the login home. No Docker launch.

**Isolation weakness.** The TypeScript count-tool probe appended its run to `~/.local/state/parley-vous/history/2026-12-19.jsonl` and declared history bookkeeping against that login state directory. Those lines remain. They are not candidate evidence of T7a emission; they are a side effect of running the shipped writer without redirecting history. Python writer receipts stayed under the scratch cwd, with state-directory bookkeeping named in the head.

**Resource limit.** Host free space on `/tmp` was about 24 GiB, below the 50 GiB floor in `RESOURCES.md`. Local `bun run generate:check` with Docker was therefore **NOT_ATTEMPTED**. The cheap offline digest check was executed. GitHub’s `generate` job on this head is **REPORTED**, not re-executed here.

**What I already knew.** Repository layout and protocol conventions from workspace memory and `Agents.md`. I did not author the change. I did not read round-1 testimony.

## Claims attacked

### M-C-1 — `from` beside `origin` is invalid under the contract, and the generated schema still admits the pair

- **Asserting source:** issue 572 test plan; PR body; CHANGELOG Unreleased; OG-01/OG-02 READMEs; `docs/topics/parley-emit/README.md`
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `repo:docs/rfc/0001-contracts.md` InputDescriptor section @ `e6291910`; `repo:schemas/parley-vous.receipt.head.schema.json#L145-L165`; fixtures `neg-contract-from-beside-origin` and `neg-contract-from-beside-origin-external`; M-A-2, M-A-3
- **Reasoning:** Contracts require mutual exclusion. The generated descriptor `not` requires only `sha256` and `error`. Independent Ajv, `checkRecord`, and the TypeScript reader all accepted both contract-negative fixtures. Extra records with `from` beside `origin: "vendor-mirror"`, and with the pair on a second descriptor, were likewise schema-admitted.
- **Limits:** This is finite fixture and constructed-record evidence, not a generator proof. The generator limitation itself was not re-run.

### M-C-2 — The suite evaluates `contract_valid` for `from` beside `origin`

- **Asserting source:** PR body; suite comments; OG READMEs; changelog; parley-emit topic
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `repo:scripts/provenance-members.test.ts#L72-L93` and `#L198-L200`; M-A-1, M-A-4
- **Reasoning:** The suite recomputes `okAjv && satisfiesProvenanceContract(record)` and compares it to the fixture’s `contract_valid`. Flipping the OG-01 fixture’s `contract_valid` to `true` failed with `contract=false`. Replacing the exclusivity helper, or the whole contract helper, with `return true` failed with `contract=true` on `neg-contract-from-beside-origin`. That is diagnostic RED, not an import failure.
- **Limits:** The suite evaluates the two named presence rules on the hand-written fixtures. It is not a shipped reader check.

### M-C-3 — `inv_derivation` without `inv` is the same kind of contract negative, and the suite evaluates that expectation

- **Asserting source:** PR body; OG-01 README; suite
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** fixture `neg-contract-inv-derivation-without-inv`; M-A-2, M-A-4
- **Reasoning:** The head fixture is schema-valid and reader-validated. The suite’s `derivationKeepsInv` returns false when `inv_derivation` is present and `inv` is absent. Replacing that helper with `return true` failed on that fixture. Constructed `receipt.inputs` and bootstrap lines with `inv_derivation` and no `inv` were also schema-admitted by Ajv and the TypeScript reader; those carriers have no fixture, but the same helper would reject them if a fixture appeared.
- **Limits:** The inverse Table 5 rule, `inv` without `inv_derivation`, is not evaluated by this suite. A constructed head with `inv` and no `inv_derivation` was schema-valid and reader-validated (M-A-3). T18 owns the readers’ line-level pair rule. Issue 572’s safe intermediate state does not require that reader refusal here.

### M-C-4 — Writers do not emit the new members

- **Asserting source:** issue safe intermediate state; PR body; changelog; parley-emit topic
- **Assessment:** SUPPORTED for the writers actually run and for the construction sites inspected; not a universal proof over every writer entry
- **Basis:** SOURCE, EXECUTED
- **Evidence:** M-A-5; `repo:crates/parley-vous-core/src/write/head.rs#L259-L267`; `inputs.rs#L184-L185` and `#L589-L590`; `start.rs#L720-L721`; `packages/parley-vous/src/write/inv.ts#L86-L96`; `packages/parley-emit-py/parley_emit.py#L2089-L2109` and `#L2432-L2440`
- **Reasoning:** Core construction sets `from`, `origin`, `inv_derivation`, `triggered_by`, `inputs_complete` and `complete` to `None`. TypeScript and Python descriptor builders write `path`/`role`/`sha256`/`error` only. Executed count-tool runs through the TypeScript/core-routed writer and the Python writer emitted bootstrap, head, inputs-equivalent receipt lines, result and end with none of `from`, `origin`, `inv_derivation`, `triggered_by`, `inputs_complete`, or `complete`. Both writers did emit `inv` without `inv_derivation`, which is the pre-existing identity field, not a T7a member.
- **Limits:** Native `parley-vous` CLI was not built or run. Wasm-boundary suites were skipped in the local full `bun test` because `PARLEY_VOUS_WASM_MODULE` was unset. The TypeScript example did load the packaged Wasm core (`packages/parley-vous/core/parley-vous.wasm` SHA-256 matched `identity.json`).

### M-C-5 — Readers do not resolve or refuse the new members

- **Asserting source:** PR body; changelog; parley-emit topic; OG READMEs
- **Assessment:** SUPPORTED for schema admission and absence of a resolution or refusal path in the inspected readers
- **Basis:** SOURCE, EXECUTED
- **Evidence:** M-A-2, M-A-3; `repo:packages/parley-vous/src/read/validate.ts#L154-L171`; `repo:crates/parley-vous-core/src/read/validate.rs`; fold still keys on bare `inv` (`read/fold.ts`, `read/fold.rs`)
- **Reasoning:** The TypeScript reader validated every schema-valid fixture, including both `from`-beside-`origin` records and `inv_derivation` without `inv`. `checkRecord` did the same. No TypeScript reader module mentions `inv_derivation` or `triggered_by`. Core validation is schema validation for the exact pair. Fold still reads `inv` alone. That is non-resolution and non-refusal, which the current PR now states.
- **Limits:** Core reader execution was not run. Load/query of a receipt carrying `from` was not exercised beyond the validator.

### M-C-6 — `origin` is reserved-open, not a `const`; `complete` is not a descriptor member

- **Asserting source:** issue 572 known failure modes and edges; suite; SDL
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** M-A-2, M-A-3; head and inputs schemas; fixture `og02-unknown-origin-validates`; fixture `known-failure-complete-on-descriptor`
- **Reasoning:** Generated `origin` is `{type:string, minLength:1}` with neither `const` nor `enum`. `vendor-mirror` validated. An in-memory schema mutant that set `origin.const = "external"` rejected that same record, so the oracle can tell a const encoding from a reserved-open one. Descriptor `properties` do not name `complete`. An unknown `complete` on an open descriptor still validates, which the known-failure fixture records; the suite pins the absence of the named property, which is the known failure mode.
- **Limits:** Open descriptors admitting an unnamed `complete` is disclosed, not a schema placement of `complete` on the descriptor.

### M-C-7 — Generated schemas match the SDL for the new members

- **Asserting source:** issue 572 acceptance; AGENTS.md generate rules; PR pin claim
- **Assessment:** SUPPORTED for member presence, optionality, reserved-open `origin`, closed completeness enums, and the remaining `sha256`/`error` exclusive `not`. Byte-for-byte regeneration was not re-executed locally.
- **Basis:** SOURCE, EXECUTED, REPORTED
- **Evidence:** SDL `OccurrenceRef`, `InputDescriptor`, bootstrap, head, `receipt.inputs`; committed schemas; `generated/manifest.json` digests matching those schema files; package pins at `1a0d9a874ced70651d1a247411bb42c92ccdba77`; M-A-6; GitHub `generate` check on `e6291910` (`gh-check-runs.json`)
- **Reasoning:** SDL names optional `from`/`origin`, `inv_derivation`, `triggered_by`, `inputs_complete`, and record-level `complete`. Schemas carry those members with the stated shapes. `SCHEMA_SOURCE` digests equal the committed schema files. Offline `generate:check --offline` exited 0. GitHub’s `generate` job concluded success on this head. I did not rebuild the hermetic image.
- **Limits:** Offline check cannot prove the files are what the SDL generates. Local Docker regeneration was not attempted.

### M-C-8 — Documentation now states what the schema admits and what readers do

- **Asserting source:** round-2 delta; parley-emit topic; changelog; OG READMEs
- **Assessment:** SUPPORTED for the repaired T7a surfaces named in the delta
- **Basis:** SOURCE
- **Evidence:** `docs/topics/parley-emit/README.md#L307`; `CHANGELOG.md#L20`; OG-01 README `#L9`; OG-02 README `#L9`
- **Reasoning:** Those texts now say the generated schema admits `from` beside `origin`, that the fixtures carry `contract_valid: false`, that the suite evaluates that expectation, and that no reader resolves or refuses the members. The prior overclaim that “the schema and fixtures pin the vocabulary” without disclosing admission is gone from the repaired paragraph.
- **Limits:** Schema property descriptions still say “Mutually exclusive with origin/from”. Those sentences state the contract, not a JSON Schema constraint. Spec v0.3 still omits the members; see M-F-1. The suite’s first test title still says “mutually exclusive” while that test asserts shapes, not a schema exclusive pair; the later fixture test is what evaluates exclusivity.

### M-C-9 — Issue 572 test-plan edge “`from` beside `origin` is invalid”

- **Asserting source:** issue 572 test plan
- **Assessment:** SUPPORTED if “invalid” is read as contract-invalid and honestly labelled; REFUTED if “invalid” is read as schema-invalid
- **Basis:** SOURCE, EXECUTED, INFERENCE
- **Evidence:** M-C-1, M-C-2, M-C-8
- **Reasoning:** The candidate no longer pretends the schema refuses the pair. It records schema admission and evaluates contract invalidity. Spec §4.4 still makes the committed JSON Schema the contract readers validate against, so a schema-only consumer will accept the pair. That remaining gap is disclosed. Whether disclosure plus a suite-only contract evaluation meets the issue edge is a decision for the front office; the factual claims now match the bytes.
- **Limits:** I do not issue that decision.

### M-C-10 — CI on this head

- **Asserting source:** header acceptance list said the author claimed CI green after the repair; the sealed PR body says CI on `e6291910` is not claimed until checks finish, and the CI checkbox is unchecked
- **Assessment:** The current PR body does not claim CI green. Observed GitHub checks on `e62919104c83f00baa8238bac55e3179c31a4f83` completed successfully, CodeRabbit neutral/skipping.
- **Basis:** SOURCE, REPORTED
- **Evidence:** `evidence/front/pr-668.json`; live `gh pr view` body; `evidence/moriarty/gh-pr-checks.txt`; `gh-check-runs.json`
- **Limits:** I did not re-run GitHub Actions. Local full `bun test` without Wasm env was 2131 pass, 11 skip, 0 fail, which is a different count from the PR’s claimed 2473/3 because Wasm suites were skipped.

## Attempts

### M-A-1 — Run the T7a suite on a fair copy

- **Hypothesis:** The repaired suite passes on the candidate and actually loads the fixtures.
- **Attacked contract:** issue 572 test plan; PR claim of 4 pass, 197 expects
- **Method:** `bun test scripts/provenance-members.test.ts` in `$TMPDIR/…`
- **Oracle:** suite exit 0 and the four named tests passing
- **Outcome:** NOT_REPRODUCED as a defect; suite passed, 4 pass, 197 expects
- **Artifacts:** `evidence/moriarty/A-suite/{command,stdout,stderr,exit}.txt`
- **Limits:** Passing the suite does not by itself prove the helpers are the contract; M-A-4 does that calibration.

### M-A-2 — Independent schema, `checkRecord`, and TypeScript reader probe

- **Hypothesis:** Schema, writer checker and TypeScript reader admit `from` beside `origin` and `inv_derivation` without `inv`, while still enforcing the encoded schema edges.
- **Attacked contract:** M-C-1, M-C-5, M-C-6
- **Method:** `independent-probe.ts` compiling committed schemas with Ajv 2020, calling `checkRecord`, and calling `validator()` from `packages/parley-vous/src/read/validate.ts`
- **Oracle:** contracts presence rules and fixture `schema_valid` flags; reserved-open `origin` must accept `vendor-mirror`
- **Outcome:** CONFIRMED that schema and both checkers admit the contract-negative fixtures; all 29 fixtures matched their `schema_valid` flags; shipped `SCHEMAS` JSON equalled the schema files
- **Artifacts:** `evidence/moriarty/independent-probe.ts`; `A-independent-probe/stdout.txt` SHA-256 `b45e1bef5a43872931029064ee3fde1b1e23e28ea21d1ce5be0557704eae6a44`
- **Limits:** TypeScript reader only. Core reader not executed.

### M-A-3 — Constructed records beyond the fixtures, and schema mutants

- **Hypothesis:** Admission is not confined to the two named fixtures; origin-as-const would be detectable.
- **Attacked contract:** M-C-1, M-C-3, M-C-6
- **Method:** same probe; extra records; in-memory `origin.const = "external"` mutant
- **Oracle:** reserved-open origin accepts unlisted values; a const encoding must reject `vendor-mirror`; Table 5 inverse is a separate rule
- **Outcome:** extra records admitted; const mutant rejected `vendor-mirror`; `inv` without `inv_derivation` admitted
- **Artifacts:** same as M-A-2
- **Limits:** Constructed records are not fixtures and are not in the suite.

### M-A-4 — Mutate fixture labels and suite helpers

- **Hypothesis:** If the suite only compared labels, or ignored a helper, a mutation would still pass.
- **Attacked contract:** M-C-2, M-C-3
- **Method:** four scratch copies; `apply-mutant.py`; rerun the suite
- **Oracle:** each mutant must fail on the contract expectation, naming the fixture
- **Outcome:** CONFIRMED_FINDING against the accusation that evaluation is cosmetic. All four mutants failed diagnostically:
  - `flip-from-beside-origin-contract-valid`: expected true, received false
  - `always-true-contract`: expected false, received true on `neg-contract-from-beside-origin`
  - `skip-exclusivity-rule`: same
  - `skip-derivation-rule`: expected false, received true on `neg-contract-inv-derivation-without-inv`
- **Artifacts:** `evidence/moriarty/A-mut-*/`
- **Limits:** Mutation calibration of this suite, not a claim about other suites. Mutant names are local to this examination; no `run_mutant.py` fair-copy runner was used.

### M-A-5 — Execute the TypeScript/core-routed writer and the Python writer

- **Hypothesis:** A current writer run emits a T7a member.
- **Attacked contract:** M-C-4
- **Method:** `packages/parley-vous/examples/count.ts files` and `packages/parley-emit-py/examples/count.py files` in scratch cwds; scan stdout and receipts for the member names
- **Oracle:** those keys absent
- **Outcome:** NOT_REPRODUCED; both scans `ok: true`, 7 lines each
- **Artifacts:** `A-writer-ts/`, `A-writer-py/`, copied receipts under `evidence/moriarty/writer-{ts,py}/`
- **Limits:** Count tools declare no inputs, so descriptor `from`/`origin` non-emission is also supported by source of the descriptor builders, not by this run’s empty `inputs`. History side effect noted above. Native CLI not run.

### M-A-6 — Offline generate check, repository `check` and `typecheck`

- **Hypothesis:** Generated files are stale relative to the manifest, or the tree fails the cheap gates.
- **Attacked contract:** M-C-7; repository gate
- **Method:** `bun run generate:check -- --offline`; `bun run check`; `bun run typecheck` on the scratch copy
- **Oracle:** exit 0
- **Outcome:** NOT_REPRODUCED; all three exited 0. Offline result: `{"ok":true,"problems":[],"docker":false}`
- **Artifacts:** `A-generate-offline/`, `A-check/`, `A-typecheck/`
- **Limits:** Offline check is digest agreement, not regeneration.

### M-A-7 — Full local `bun test` on the scratch copy

- **Hypothesis:** The repository gate fails on the candidate.
- **Attacked contract:** remaining T7a surface; PR local-test claim, with the Wasm caveat
- **Method:** `bun test` in the scratch copy, Wasm env unset
- **Oracle:** exit 0
- **Outcome:** NOT_REPRODUCED as a failure; 2131 pass, 11 skip, 0 fail. T7a suite passed inside that run.
- **Artifacts:** `A-bun-test/`
- **Limits:** Not the PR’s Wasm-enabled count. CI `checks` job success is REPORTED separately.

### M-A-8 — Docker `generate:check`

- **Hypothesis:** Committed generated files differ from a fresh image build.
- **Outcome:** NOT_ATTEMPTED
- **Reason:** host free space below the 50 GiB floor; Docker is a heavy launch under `RESOURCES.md`
- **Artifacts:** none

### M-A-9 — Core reader validation and native CLI writer

- **Outcome:** NOT_ATTEMPTED as execution; SOURCE inspection only
- **Reason:** no native binary in the sealed tree’s searchable paths; compiling into the sealed `target/` would mutate or share the sealed tree; a scratch Cargo target was not budgeted after the disk measurement

## Findings

### M-F-1 — Spec v0.3 still describes input descriptors without the new optional members

- **Related claims:** M-C-8; prior allegation F-4
- **Status:** CONFIRMED
- **Basis:** SOURCE
- **Evidence:** `repo:spec/parley-vous-v0.3.md#L336-L347` and `#L868-L888` @ `e62919104c83f00baa8238bac55e3179c31a4f83`
- **Impact:** A reader of spec §2.2 or the §5 head paragraph → sees descriptors as path/role/digest/error only → can miss that draft schemas now admit `from` and `origin`. Changelog, SDL, contracts and the repaired topic page do name the members.
- **Severity:** LOW. The omission is real; issue 572 acceptance did not require a spec prose update; drafts under Unreleased may change in place.
- **Prevalence:** any consumer who reads the spec prose and not the SDL or changelog
- **Origin:** PRE_EXISTING relative to this delta; the delta did not touch the spec
- **Intentionality:** UNKNOWN
- **Disclosure:** UNDISCLOSED in spec v0.3; DISCLOSED in CHANGELOG, SDL, contracts, and the repaired parley-emit topic
- **Disposition:** FOLLOW_UP
- **Decision relevance:** does not by itself violate a recorded issue 572 acceptance item; remains a documentation lag
- **Next check:** whether a later spec task is already assigned to carry the members into §2.2/§5

No other confirmed product finding survived the attacks above. The suite’s first test title remains looser than its assertions; that is recorded under M-C-8 as a reading hazard, not as a separate finding, because the fixture test and the repaired prose now state the schema limitation.

## Prior findings rechecked as allegations

| Prior | Allegation at 7f3c054 | At e629191 |
| --- | --- | --- |
| F-1 HIGH | Suite only inspected fixture keys; schema and TypeScript reader admitted `from` beside `origin` | Schema and TypeScript reader still admit the pair (M-A-2). The suite no longer merely inspects keys; it recomputes contract rules and fails when those helpers or labels are broken (M-A-4). The HIGH mechanism “suite does not evaluate the contract check” is not reproduced. Admission remains true and is now disclosed. |
| F-2 MODERATE | parley-emit topic said the pair was mutually exclusive and that schema and fixtures pin the vocabulary, without saying the schema admits the pair | Repaired paragraph now states admission, the generator limitation, `contract_valid: false`, and suite evaluation (M-C-8). Not reproduced as the prior wording. |
| F-3 MODERATE | `inv_derivation` without `inv` validated; fixture claimed a reader check the PR did not evaluate | Still schema-valid and reader-validated (M-A-2). The suite now evaluates `contract_valid: false` for that fixture (M-A-4). No reader refuses it, which the PR now states. T18 still owns the reader pair rule. |
| F-4 LOW | spec v0.3 §2.2 still described descriptors without the new members | Still true (M-F-1). The prior citation of §2.2 is slightly narrow: §2.2’s receipt.inputs example and §5’s head paragraph both still omit the members. |

Prior rulings were not adopted as current verdicts.

## Stateful coverage matrix

This change is schema vocabulary, fixtures, a suite, and documentation. It is not a poll/retry loop, saved-receipt readiness switch, or recovery-command generator. Identity appears only as schema `(id, version)` validation.

| Row | Status | Attempts | Asserted property | Evidence | Outcome | Untested |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | — | no poll/retry in the delta | delta paths | — | — |
| Saved positive evidence | INAPPLICABLE | — | no saved receipt/revocation decision in T7a | delta paths | — | — |
| Identity, switch, or readiness | EXERCISED | M-A-2, M-A-3 | shipped TypeScript reader accepts or refuses by the exact schema pair; it does not add a second exclusivity predicate | `validate.ts`; probe stdout | pair admitted; schema negatives refused | core reader execution; load/query of a receipt carrying `from` |
| CLI and recovery commands | INAPPLICABLE | — | no recovery command in the delta | delta paths | — | native CLI writer emission |
| Repository conventions | EXERCISED | M-A-1, M-A-6, M-A-7 | suite, offline generate digest, `check`, `typecheck`, `bun test` | recorded commands | all executed commands exited 0 | local Docker generate; Wasm-enabled `bun test` |

## Faulty probes

None retracted. The independent probe’s first write used imports relative to the evidence directory; it was corrected before execution to run with cwd = scratch tree. The uncorrected script was not run.

## Limits and untried vectors

- Local Docker regeneration
- Core reader execution and native CLI writer
- Wasm-boundary suites locally
- Reader resolution, T7b transport, T8d emission — out of scope
- Whether a schema-only consumer who ignores the repaired prose will treat the pair as valid — factually yes; decision left to the front office
- Exhaustive writer entry points beyond the two example tools and the inspected constructors
- Spec prose lag beyond M-F-1

I selected the weakest remaining hinge: the claim that the suite now evaluates the contract negatives. It held under mutation. That is a fact the earlier accusation must endure. The schema still admits the pair; the candidate now says so.

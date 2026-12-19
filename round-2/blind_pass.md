# Blind pass testimony: combined Holmes and Moriarty examination of 44474dc5d40273a83ff104c4f7803124400628a2

This is one labeled combined Holmes and Moriarty pass over the sealed candidate for flyingrobots/parley-vous pull request 679, examining issue 466 as data. The pass stayed inside the allowed evidence, confirmed HEAD `44474dc5d40273a83ff104c4f7803124400628a2`, and did not issue a case decision, Repair Menu, or probe graduation.

The mixed-defect fixture on the candidate names only the run whose line holds an unrepresentable number. The same fixture on the base Linux CI core names that run and the unrelated depth-held run. The TypeScript package pin `coreSha256` equals the SHA-256 of the Linux CI artifact `parley-vous-core-wasm` from checks run 50478166605, whose `head_sha` is the sealed candidate.

## Assignment, blindness, and examined identity

The assignment is a merge-gate fresh-context examination. Prior findings, the earlier case directory, pull request comments, reviews, body, and title as author conclusions were forbidden. This investigator did not write the pull request.

HEAD of `$TMPDIR/…` was confirmed as `44474dc5d40273a83ff104c4f7803124400628a2` before examination and again at 2026-12-19T11:26:01Z. The tree id is `f94128368897bba32a98aa7ed9509584c294cceb`. Porcelain status was empty. Base and merge-base are `8cb135f478d43d732103760c77714a400ac5fa15`. The ignored file `packages/parley-vous/core/parley-vous.wasm` is present on disk and is not tracked; its SHA-256 is recorded with the pin claims below.

Allowed sources actually read were the two named packets, the two issue snapshots, `Agents.md` and the reader, changelog, identity, loader, and workflow files at the candidate, git history of the sealed range, and GitHub Actions metadata for the named CI runs. The case directory listing showed sibling folders; those folders were not opened. The prepared diff files under `evidence/diff/` were read for the file list and commit messages, and the same range was regenerated with `git diff` from the candidate. No pull request comment, review, body, or title was opened. No file under `$TMPDIR/…` was opened.

Already known before this pass: the repository is `flyingrobots/parley-vous`; Baker Street record vocabulary; this machine's GitHub login-profile prefix. No prior finding on this pull request was known or used.

Writes were confined to `$TMPDIR/…` and `$TMPDIR/…`. The candidate worktree was not edited. Nothing was committed, pushed, or merged.

## Evidence manifest

Material sources are identified below. Digests bind bytes; they do not prove the claims.

| ID | Locator | SHA-256 or object id | Bytes | Notes |
| --- | --- | --- | --- | --- |
| E-HEAD | `$TMPDIR/…` HEAD | `44474dc5d40273a83ff104c4f7803124400628a2` | N/A | Confirmed twice |
| E-TREE | HEAD tree | `f94128368897bba32a98aa7ed9509584c294cceb` | N/A | Matches sealed header |
| E-BASE | merge-base | `8cb135f478d43d732103760c77714a400ac5fa15` | N/A | Diff base |
| E-ISSUE | `$TMPDIR/…` | `7f3def8ec026915956c635ba2fe1e1da90fc4fbbb3ca51129fab06b70bdfff54` | 2444 | Issue text as data |
| E-INTENDED | `$TMPDIR/…` | `3d630cdcb97833fbeb482d8a6174c3771ba4082eab0cbf33a7179d3cd1ad6ac9` | 916 | Reading aid |
| E-HOLMES-PKT | `$TMPDIR/…` | `f147381d13e9bcb33ab6e4dddc72a29ac5e1876478a3a0d022dc519981b62304` | 47349 | Read fully first |
| E-MORIARTY-PKT | `$TMPDIR/…` | `83b07c48b9060f6a56b7544ad193f149015813f104f425d158416978a9ad7f40` | 48512 | Read fully first |
| E-AGENTS | `repo:Agents.md@44474dc5d40273a83ff104c4f7803124400628a2` | `8317b754df7fd6262ac1a405b33707c50352bc47d08708d7e912d1e308c98332` | 8661 | Candidate instructions |
| E-RESPOND | `repo:crates/parley-vous-core/src/read/respond.rs@44474dc5d40273a83ff104c4f7803124400628a2` | `098ef08ddd6b5f798d2b532657ae272d568d70cdd2bac57e5c1b1f66aa647630` | 12643 | Warning construction |
| E-TEST | `repo:packages/parley-vous/test/read/exact.test.ts@44474dc5d40273a83ff104c4f7803124400628a2` | `b0810b4bafa3c75e72dbe2920a30b8e37468df160a952fde79a2f497d22649de` | 83506 | Mixed-defect witness |
| E-PIN | `repo:packages/parley-vous/core/identity.json@44474dc5d40273a83ff104c4f7803124400628a2` | `5b92d90ed217d24517b9cad55251c4d3f70d4829facc0d789f4c3f97411aa28e` | 284 | `coreSha256` `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f` |
| E-WASM-CI | CI artifact `parley-vous-core-wasm` from run 50478166605 | `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f` | 2187344 | Linux cargo job product |
| E-WASM-BASE | CI artifact `parley-vous-core-wasm` from run 50475570159 | `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa` | 2187382 | Base pin oracle for RED |
| E-RUN | Actions run 50478166605 | head_sha `44474dc5d40273a83ff104c4f7803124400628a2` | N/A | Confirmed by API, not by the assignment's assertion alone |

_Table 1. Material evidence identities for this pass. The candidate Wasm file on disk is gitignored; its digest matches E-WASM-CI and E-PIN._

The candidate range contains five commits: `b4225ca5`, `db165a5b`, `7075da23`, merge `7d6c7ab8`, and pin commit `44474dc5`. Eight paths change: two changelogs, `respond.rs`, three reader docs, `identity.json`, and `exact.test.ts`.

## Runtime path under examination

`queryReceipts` plans in TypeScript and then calls `rankedWithCore`, which loads `packages/parley-vous/core/parley-vous.wasm` against `identity.json` and sends `javascriptNumbers: true`. The core emits `read.number_unrepresentable` only for the JavaScript number profile. Native exact-number reads do not take that warning path. The issue's historical citation of TypeScript `query.ts` is therefore examined at the current host-plus-Wasm boundary, not at a remaining TypeScript warning constructor.

```42:63:crates/parley-vous-core/src/read/respond.rs
pub(super) fn held_back(load: &Load) -> (usize, BTreeSet<(String, bool)>) {
    let mut runs: BTreeSet<(String, bool)> = load
        .bundles
        .iter()
        .filter(|b| {
            b.held_back()
                .any(|d| d.code == DefectCode::BeyondReaderLimit)
        })
        .map(|b| (b.run.clone(), false))
        .collect();
    let mut lines = 0;
    for defect in load
        .quarantined
        .iter()
        .filter(|d| d.code == DefectCode::BeyondReaderLimit)
    {
        lines += 1;
        if let Some(run) = &defect.run {
            runs.insert((run.clone(), defect.run_is_escaped));
        }
    }
    (lines, runs)
}
```

_Listing 1. Candidate `held_back` names only bundles and lines whose defect is `BeyondReaderLimit`. The base named every bundle with any held-back line._

```144:163:crates/parley-vous-core/src/read/respond.rs
    let mut runs: BTreeSet<&str> = load
        .bundles
        .iter()
        .filter(|b| {
            b.held_back()
                .any(|d| d.code == DefectCode::NumberUnrepresentable)
        })
        .map(|b| b.run.as_str())
        .collect();
    runs.extend(
        load.quarantined
            .iter()
            .filter(|d| d.code == DefectCode::NumberUnrepresentable)
            .filter_map(|d| d.run.as_deref()),
    );
    let record=Record::from_map(object(json!({
        "event":"warning","code":"read.number_unrepresentable",
        "problem":format!("{lines} line(s) of {} run(s) hold a number this reader cannot represent exactly; each is kept verbatim, is not among the records of this answer, and its run is never folded",runs.len()),
        "remedy":"read the lines verbatim from the receipts: a load keeps each one's bytes, file and line number as a line.number_unrepresentable defect",
        "detail":{"lines":lines,"runs":runs.iter().take(NAMED_RUNS).collect::<Vec<_>>(),"runs_total":runs.len()},
```

_Listing 2. Candidate number-warning run set is the runs of `NumberUnrepresentable` lines. The base used every held-back bundle and every held-back quarantined run._

## Claims

Each claim is independently assessable. Assessments apply only to the examined artifacts and probes.

### H-C-1 Mixed-defect fixture names only unrepresentable-number runs

- Proposition: On the candidate TypeScript reader, a mixed fixture with one unrepresentable-number run and one run held back only for a line beyond the reader limit makes `read.number_unrepresentable` name only the number run, and does not attribute that defect to the depth-held run.
- Asserting source: issue 466 acceptance; candidate changelog; RD-122e.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: E-ISSUE; E-TEST lines 625-650; M-A-2; M-A-3; M-A-5
- Reasoning: The independent probe and the candidate witness both observed `detail.runs = ["01M81NYC9E28S33150VJB00001"]` and `runs_total = 1`, with the depth run `...00002` absent. The same fixture on the base Linux core named both runs.
- Limits: One mixed pairing of those two defect kinds, receipt files named for the runs, JavaScript profile, macOS Bun host.

### H-C-2 Number warning names only runs whose lines hold an unrepresentable number

- Proposition: The candidate number warning names only the runs whose lines hold a number this reader cannot represent exactly.
- Asserting source: acceptance criterion in the case header; package changelog.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: Listing 2; M-A-2 cases `number-only`, `two-number-one-depth`, `seq-beyond-safe-plus-depth`, `same-run-both-defects`
- Reasoning: Number-only named that run. Two number runs plus one depth run named the two number runs and not the depth run. A `seq` beyond the safe integer range was treated as `line.number_unrepresentable` and named only that run. A run that itself held both defects was named by both warnings, which is attribution to an affected run.
- Limits: Not a proof over every defect combination, history segment, nameless line, escaped run spelling, or more than twenty named runs.

### H-C-3 A run held back only for a beyond-limit line is not named in the number warning

- Proposition: A run held back only because a line is beyond the reader limit is not named in `read.number_unrepresentable`.
- Asserting source: case header acceptance; issue expected result.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-2 `mixed-number-and-depth`, `two-number-one-depth`, `seq-beyond-safe-plus-depth`, `number-outside-window-plus-depth-inside`
- Reasoning: In each mixed load the depth-only run was absent from the number warning's `runs`.
- Limits: Same as H-C-2.

### H-C-4 Depth warning names only runs of lines beyond the reader limit

- Proposition: The candidate `read.beyond_reader_limit` warning names only the runs of the lines beyond the reader limit, including when a different run is held back only for an unrepresentable number.
- Asserting source: both changelogs; `core-digest.md` Table 3.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: Listing 1; M-A-2 mixed cases; M-A-4
- Reasoning: On the candidate mixed fixture the depth warning named only `...00002`. On the base core it named both runs. A sidecar-unrepresentable run beside a depth run did not enter the depth warning on either core.
- Limits: The candidate witness asserts `runs: [depthRun]` and, under Bun 1.4.5, `toMatchObject` rejected an extra run in a separate oracle check. Escaped-run splitting and the twenty-run cap were not re-executed.

### H-C-5 Ordinary behavior elsewhere is preserved

- Proposition: Ordinary exact-number reads, number-only warnings, depth-only warnings, and the exact-number suite still behave as before this attribution change.
- Asserting source: issue safe intermediate state; case header.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-2 `ordinary-exact`, `number-only`, `depth-only`; M-A-6 `exact.test.ts` 109 pass, 0 fail; M-A-7 typecheck exit 0
- Reasoning: Exact values produced neither warning. Number-only and depth-only still warned with the single affected run. The exact-number suite, including RD-122b and RD-124, passed on the HEAD scratch tree using the candidate pin and Wasm.
- Limits: Full repository `bun test`, `bun run check`, and the cargo workspace were not re-run locally. CI run 50478166605 is REPORTED success at the sealed head.

### H-C-6 A check observes the reported behavior and distinguishes the expected outcome

- Proposition: The added witness observes the mixed-defect warning details and fails when the old attribution is restored.
- Asserting source: issue risks; case header.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-3 candidate pass; M-A-4 RED fail naming extra run `...00002` and `runs_total` 2; M-A-8 Bun `toMatchObject` rejected extra array members
- Reasoning: The witness requires `runs: [numberRun]` and `runs_total: 1`, then requires the depth warning. Against HEAD sources plus the base Linux core and base pin, it failed at the number-warning detail assertion. That is diagnostic RED for the reported mis-attribution, not an import failure.
- Limits: RED used HEAD TypeScript sources with the base Wasm, which is the runtime owner of the warning. The original red commit was not replayed as a historical checkout.

### H-C-7 TypeScript pin names the Linux CI Wasm core for this change

- Proposition: `packages/parley-vous/core/identity.json` `coreSha256` names the Linux CI Wasm core built for the sealed head, not a local macOS build.
- Asserting source: case header; `docs/ARCHITECTURE.md`; release workflow docs.
- Assessment: SUPPORTED
- Basis: EXECUTED, REPORTED
- Evidence: M-A-1; E-PIN; E-WASM-CI; E-RUN
- Reasoning: Run 50478166605 `head_sha` is `44474dc5d40273a83ff104c4f7803124400628a2`. The downloaded artifact hashed to `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`, matching the pin and the on-disk bundled module. A local macOS rebuild was not used as the oracle. Base pin `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa` matched the base run's artifact, so the pin moved with this change.
- Limits: Artifact identity is the GitHub-hosted cargo job product. This pass did not rebuild the module.

### H-C-8 Changelog records the verified behavior change

- Proposition: The repository and package changelogs record the number-warning and depth-warning attribution change under Unreleased.
- Asserting source: issue docs-and-changelog instruction; `Agents.md`.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `CHANGELOG.md` Unreleased "Fixed in the core"; `packages/parley-vous/CHANGELOG.md` Unreleased "Fixed"; M-A-2
- Reasoning: Both entries state that each warning now names only the runs of the lines that warning counts. The executed mixed fixture agrees with that statement for the JavaScript profile host.
- Limits: Changelog prose is not itself a test.

### H-C-9 Libraries do not define the protocol in this change

- Proposition: The change alters reader warning attribution in the conforming implementation and its documentation; it does not edit `spec/` or message schemas.
- Asserting source: `Agents.md` hard don't.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: diff name list; spec grep found no `number_unrepresentable` or `beyond_reader_limit` tokens in `spec/parley-vous-v0.3.md`
- Reasoning: Spec §1.5 requires a reader to hold back a line beyond its own limit and report it as unreadable by that reader. The warning codes are reader implementation. No schema version moved in this diff.
- Limits: Spec interpretation of warning run lists is not a dedicated spec sentence naming these codes.

### H-C-10 CI checks at the sealed head succeeded

- Proposition: Checks run 50478166605 completed successfully at the sealed head, including the cargo job that uploads `parley-vous-core-wasm` and the checks job that stages that artifact.
- Asserting source: assignment to confirm CI identity if the pin is examined.
- Assessment: SUPPORTED
- Basis: REPORTED
- Evidence: saved `scratch/blind_pass/ci/run.json` and `jobs.json`
- Reasoning: API `head_sha` matched. Cargo, checks, generate, oldest-bun, and packed-node-writer jobs reported success. This pass independently hashed the artifact; it did not re-execute those jobs.
- Limits: REPORTED CI is not a substitute for unrun local gates.

### H-C-11 Candidate witness runs against the sealed bundled core

- Proposition: The named mixed-defect test passes on the sealed candidate worktree, whose bundled Wasm matches the pin.
- Asserting source: candidate test file; package loader.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-3 candidate run, exit 0; candidate Wasm digest equals pin
- Reasoning: `queryReceipts` loads the bundled core. The test passed on `$TMPDIR/…` and on the HEAD scratch export.
- Limits: Passing the test does not by itself prove every related load shape.

## Findings

No confirmed product finding was established in this pass. Zero findings is the result of the examined claims, not a certification.

H-F-1 is not raised. The weaker earlier concern that the depth-warning assertion might accept extra runs was checked: Bun `toMatchObject` failed when an extra run was present (`scratch/blind_pass/logs/tomatchobject-oracle.stdout`). The witness distinguishes the mixed-fixture outcome.

Observations that are not findings:

- Sidecar-only `sidecar.number_unrepresentable` did not emit `read.number_unrepresentable`. The warning counts `line.number_unrepresentable`. Base and candidate agreed. Issue 466 is about held-back receipt lines.
- The number warning still does not split escaped run spellings the way `held_back` does for the depth warning. That split was already absent on the base number warning. Not introduced here; not required by issue 466's stated acceptance.
- RD-122's parent test-plan row still describes the warning without the run-list restriction; RD-122e records the mixed-fixture rule. Missing parent-row wording is not a behavioral contradiction.

## Attempts

### M-A-1 Pin versus Linux CI artifact

- Hypothesis: The candidate pin might name a local macOS build or a module other than the sealed head's Linux cargo artifact.
- Attacked contract: TypeScript package pin identity.
- Method: Confirm run 50478166605 `head_sha`; download `parley-vous-core-wasm`; SHA-256 the artifact, the candidate bundled module, and `identity.json`. Repeat for base run 50475570159. Exercise the canonical loader on matching bytes, a disagreeing pin, a missing module, and a truncated module.
- Oracle: Pin equals artifact digest; loader accepts matching bytes and refuses disagreement or incomplete files as `bridge.core_digest_mismatch`.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: `scratch/blind_pass/ci/`; `scratch/blind_pass/logs/identity-head.stdout`
- Command: `gh api repos/flyingrobots/parley-vous/actions/runs/50478166605`; `gh run download 50478166605 --name parley-vous-core-wasm`; `bun scratch/blind_pass/probes/identity-probe.ts <head-tree>`
- Working directory: scratch, then HEAD tree
- Exit: 0
- Limits: Dummy instantiate after hash check; identity export of the real bridge was not the subject of this probe. Incomplete files were refused, not accepted as a match.

Exercised sequence: hash match; disagreeing pin refused; missing Wasm refused; truncated Wasm refused. Asserted property: acceptance follows a completed digest match. Untested boundary: live npm pack of a published tarball.

### M-A-2 Independent mixed and related loads on the candidate core

- Hypothesis: The candidate might still name unrelated held-back runs, or might drop a run that does hold an unrepresentable number.
- Attacked contract: issue 466 acceptance; changelog depth-warning claim; ordinary behavior.
- Method: Scratch probe `mixed-warning-probe.ts` against the HEAD export, using the candidate pin and Wasm. Cases: mixed number and depth; number-only; depth-only; ordinary exact; same run both defects; two number runs and one depth run; unsafe `seq` plus depth; sidecar unrepresentable plus depth; number line outside the query window plus depth inside.
- Oracle: Number warning runs equal the runs of `line.number_unrepresentable` defects that name a run; depth warning runs equal the depth-held runs; ordinary exact load warns of neither.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: `scratch/blind_pass/probes/mixed-warning-probe.ts`; `scratch/blind_pass/logs/mixed-head.stdout`
- Exit: 0
- Limits: Finite named cases. History segments, nameless held-back lines, escaped run spellings, and twenty-one-run truncation were not in this probe.

### M-A-3 Candidate witness on HEAD

- Hypothesis: The added test might pass without observing the mixed-defect run lists.
- Attacked contract: issue risk that a check may pass without observing the reported behavior.
- Method: `bun test packages/parley-vous/test/read/exact.test.ts --test-name-pattern "the number warning names only the runs whose lines hold such a number"` on `$TMPDIR/…` and on the HEAD scratch tree.
- Oracle: status 0; number warning `lines: 1`, `runs: [numberRun]`, `runs_total: 1`; depth run absent; depth warning `runs: [depthRun]`.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: `logs/witness-candidate.stderr`; `logs/witness-head.stderr`
- Exit: 0 both
- Limits: One named test.

### M-A-4 Regression sensitivity with the base Linux core

- Hypothesis: The witness might pass even with the old core, or fail for a setup reason.
- Attacked contract: witness distinguishes expected outcome; stateful regression sensitivity.
- Method: HEAD sources and HEAD witness, base pin, base Linux CI Wasm. Same named test and the independent mixed probe.
- Oracle: base mixed fixture names both runs; witness fails at the number-warning detail.
- Outcome: CONFIRMED_FINDING is not used; this is a successful RED of the old behavior. Recorded as the witness detecting the old attribution. For the candidate under test, the attack on the new claim is NOT_REPRODUCED. The attempt outcome for "old core still mis-attributes" is CONFIRMED as historical/base behavior, not as a candidate defect.
- Finding IDs: none against the candidate
- Artifacts: `logs/witness-red.stderr`; `logs/mixed-red.stdout`
- Exit: witness 1; mixed probe 0
- Failed witness excerpt: expected `runs: [numberRun]`, `runs_total: 1`; received both runs and `runs_total: 2`.
- Limits: RED is the base CI module, not a mutation of `respond.rs` in a native rebuild.

### M-A-5 Mixed probe on the base core as a known-bad control

- Hypothesis: If the independent probe cannot see the base mis-attribution, its HEAD pass is not discriminating.
- Attacked contract: probe oracle.
- Method: same probe on the RED tree.
- Oracle: mixed number warning names both runs; depth warning names both runs.
- Outcome: CONFIRMED as control success: the probe observed the base defect. Candidate HEAD did not show it.
- Artifacts: `logs/mixed-red.stdout`
- Exit: 0
- Limits: Control is the base Wasm, not a hand-edited warning function.

### M-A-6 Exact-number suite on the HEAD tree

- Hypothesis: The attribution change might break ordinary exact-number or unrepresentable-number behavior.
- Attacked contract: ordinary behavior elsewhere.
- Method: `bun test packages/parley-vous/test/read/exact.test.ts` in the HEAD scratch tree, `TMPDIR` in scratch.
- Outcome: NOT_REPRODUCED
- Artifacts: `logs/exact-head.stderr`
- Exit: 0; 109 pass, 0 fail, including the new witness
- Limits: One test file, not the whole repository suite.

### M-A-7 Typecheck

- Hypothesis: The test or docs change might not typecheck.
- Attacked contract: repository gate `bun run typecheck`.
- Method: `bun run typecheck` in the HEAD scratch tree.
- Outcome: NOT_REPRODUCED
- Artifacts: `logs/typecheck-head.stderr`
- Exit: 0
- Limits: Typecheck only.

### M-A-8 Witness matcher oracle

- Hypothesis: `toMatchObject({ runs: [depthRun] })` might pass when `runs` also contains the number run.
- Attacked contract: witness distinguishes the expected outcome.
- Method: Bun `expect` of extra versus exact arrays.
- Outcome: NOT_REPRODUCED
- Artifacts: `logs/tomatchobject-oracle.stdout` result `{"extraArray":"failed-with-extra-run","exact":"passed-exact","total":"failed-wrong-total"}`
- Exit: 0
- Limits: Matcher behavior of Bun 1.4.5 only.

### Failed setup, retained

The first mixed-head probe failed to import `@flyingrobots/secret-shapes/matcher` because the git archive omitted `packages/parley-vous/node_modules` workspace links. That failure is not a product result. Logs: `scratch/blind_pass/logs/failed-setup/`. After the links were copied, imports succeeded.

## Stateful code review coverage

Identity, readiness of the Wasm pin, and repository conventions apply. Polling, saved receipts of readiness, and recovery-command rendering do not.

| Row | Status | Attempts | Asserted property | Outcome | Untested |
| --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | N/A: no poll or retry loop in the changed warning or pin path | N/A | N/A |
| Saved positive evidence | INAPPLICABLE | none | N/A: the pin is a recorded digest, examined under identity | N/A | N/A |
| Identity, switch, or readiness decisions | EXERCISED | M-A-1 | Loader accepts only a completed digest match to `coreSha256`; candidate pin equals Linux CI artifact of the sealed head | NOT_REPRODUCED as a pin defect | Packed published tarball; macOS rebuild deliberately not used as oracle |
| CLI and recovery commands | INAPPLICABLE | none | N/A: no CLI recovery command is generated by this change | N/A | N/A |
| Repository conventions | EXERCISED | M-A-6, M-A-7; `Agents.md` changelog and library rules | Changelog records the verified change; libraries consume rather than redefine spec warning codes; typecheck and the exact suite pass locally | NOT_REPRODUCED as a convention breach | Full local `bun test` and `bun run check`; cargo suite relied on REPORTED CI |

_Table 2. Stateful code review coverage for this pass. Identity of the Wasm pin was exercised against the Linux CI artifact._

## Execution controls

Network: GitHub API and artifact download only. Credentials were used through the login-profile `gh` prefix; credentials were not inspected. Candidate worktree: read-only. Scratch trees were exports plus copies of gitignored Wasm, native bindings, and workspace links. Scratch is not a sandbox. Probe scripts were inspected before execution. No project install hooks were run. `TMPDIR` for executions was `scratch/blind_pass/tmp`. Bun 1.4.5, Python 3.9.6. No local Wasm rebuild was used as the pin oracle. Candidate HEAD and porcelain remained unchanged after the probes.

## Coverage limits

Local full `bun test`, `bun run check`, cargo fmt/clippy/test, and Wasm boundary suites were not re-run; their CI success is REPORTED. History-segment mixed defects, nameless held-back lines, escaped run spellings, more than twenty named runs, and the native exact-number CLI path were not executed. The original red commit was not checked out; RED used the base Linux core under the HEAD witness. Finite probes do not establish universal parity. Sibling testimony and prior findings were withheld and unread.

## Next checks, not a decision

A later phase may re-run the repository gate locally if that gate is required beyond CI, and may add a history-segment mixed fixture if that surface is in the merge bar. This pass does not decide merge readiness.

## What this testimony does not do

This document does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED. It does not propose a Repair Menu or graduate probes.

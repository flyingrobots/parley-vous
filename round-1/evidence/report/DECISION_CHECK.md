# Decision check — bs-pr678-r1

plain: true

This paper recommends. It does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.

## Header

- Case: `bs-pr678-r1`
- Phase: decision_check
- Timestamp: 2026-12-19T04:23:21-0800
- Actual reviewer basis: FRESH_AGENT
- Prior exposure: none to pull request 678, issue 462, the draft case, or the investigator papers before this assignment. This check then read the checker packet, Baker Street role/core/records/stateful references, `case.json`, the prepared edition, frozen testimony, cited sealed sources, preserved probe artifacts, GitHub pull-request metadata and comments as data, and the Linux Wasm pin files named in the assignment.
- Author overlap: NONE. This reviewer did not write pull request 678 and did not write the draft case.
- Sealed head confirmed: `git -C $TMPDIR/… rev-parse HEAD` returned `c11c50fa7410cdcd807ee6572d44bf907262fedd` at the start of this check, after the bounded probe, and again before writing. `git status --porcelain` was empty. Merge-base with the recorded base is `8cb135f478d43d732103760c77714a400ac5fa15`.
- GitHub pull-request head at this check: `c11c50fa7410cdcd807ee6572d44bf907262fedd`, OPEN, not draft. Author `flyingrobots`.
- Write locations used: `$TMPDIR/…` and `$TMPDIR/…`.
- `$TMPDIR/…` was not edited. Nothing was committed, pushed, merged, or posted.
- Cross-examination sampling: not assigned. No seed, eligible-ID sample, or selected IDs.

## What this check read, ran, and did not run

Read: packet `$TMPDIR/…`; `~/.cursor/skills/baker-street/roles/checker.md`; `references/core.md`; `references/records.md`; `references/stateful-code-review.md`; `$TMPDIR/…`; edition `CASE_FILE.md`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`, `manifest.json`; frozen `WATSON_FIRST.md`, `HOLMES.md`, `MORIARTY.md`, `WATSON_REPAIRS.md`, `BLIND.md`; front `PROVISIONAL.md`; issue 462 body; pull request 678 body; cited sealed sources listed under each finding; preserved stdout/stderr/exit files and probe scripts for the 8,000-wrap throw and the custom-path counts.

Executed by this check:

- Read-only git identity of `$TMPDIR/…`.
- SHA-256 of the Linux pin artifacts, worktree Wasm, origin base-tree Wasm, `identity.json`, `case.json`, edition papers, frozen papers, and the cited 8,000-wrap stdout files.
- Bounded probe `bun $TMPDIR/…`, cwd `$TMPDIR/…`, exit 0. One validate read of a 200-wrap fraction nest, one default read of the same nest, and one default read of the RD-128a deep-repeat fixture. Stdout SHA-256 `9d608131f5f6a06deec06448088231e7b65085bae6c600a8130326b5ec031e48`.
- `gh` reads of pull request 678, issue comments, review comments, and reviews, with login HOME `~`.

Not executed by this check:

- An 8,000-wrap validate replay. Host memory is 16 GiB. Preserved custom 8,000-wrap runs recorded RSS after of about 9.88e9 to 1.00e10. This check inspected the cited stdout and the probe scripts instead.
- Full `bun test`, `bun run check`, `bun run typecheck`, cargo workspace, Wasm clippy, `generate:check`, Python reader, native CLI, and a Linux rebuild of the module.

Isolation of the bounded probe: local user process, no extra sandbox, writes only under case scratch and `/tmp` via `mkdtempSync`. The sealed worktree was imported read-only. Scratch is not a sandbox.

Provenance: SOURCE inspection of a transcript or preserved stdout is not EXECUTED verification of that command. The 8,000-wrap throws remain REPORTED executions of other roles, corroborated by this check's SOURCE reading of their stdout, exit files, and scripts. This check's 200-wrap places/repeat probe is EXECUTED.

`coderabbitai[bot]` posted one pull-request comment at 2026-12-19T09:56:20Z: a rate-limit notice, not a review of the code. The pull request has no submitted reviews and no inline review comments. Those comments are data.

## Evidence identities used by this check

| Item | Identity |
| --- | --- |
| Sealed HEAD | `c11c50fa7410cdcd807ee6572d44bf907262fedd` |
| Base | `8cb135f478d43d732103760c77714a400ac5fa15` |
| `case.json` raw SHA-256 | `205adcc938d608484640073399e830585f6bbec453b909ee5b4450a4353721c7` |
| `case.json` canonical SHA-256 | `47709dfde4131819347c4f058836404c921381b9d37412d030606fc36499b28f`, matches edition `manifest.json` `current` |
| Edition `CASE_FILE.md` | `629aa2f256275df7ac12e12b1eb911065ef524333775f01fb8e94518281a220e` |
| Frozen `WATSON_FIRST.md` | `9514e97603096a6ccd9df3bc2b8f331aecaaccaad15325ba7fb36ba874d05be8` |
| Frozen `HOLMES.md` | `50ed9f8427fc9ac3bb36f8dfe93d9b583f884ea91441d63f93109df8913ad506` |
| Frozen `MORIARTY.md` | `333f9b5ffc62ec637b3151d86304ab63f337cac524366185d92cf4b6c20f1645` |
| Frozen `WATSON_REPAIRS.md` | `fd62734da6e16e2177e4b9fbdab44c3e83e75d67fdd0125353290a8ebe95502b` |
| Frozen `BLIND.md` | `bb9b93df52ee828859e6d4c14caf51a2416fb428702354072e6d4e099b7c4e36` |
| Head Linux Wasm `$TMPDIR/…` | SHA-256 `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`, 2203426 bytes |
| Worktree `packages/parley-vous/core/parley-vous.wasm` | same digest and size |
| Head `identity.json` `coreSha256` | `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5` |
| Base Linux Wasm `$TMPDIR/…` | SHA-256 `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa`, 2187382 bytes |
| Origin base-tree staged Wasm | same base digest |
| Head custom 8,000 stdout | `7de4167736956b1bcf44d0c0bf8b01e3e3dde54717169a8ba09a0b0a7e206729` |
| Base custom 8,000 stdout | `e815db26b5a90dd1e72cf7ea97132b9d037622f6ec12d8dd6c5f4bf1715374a6` |
| Blind custom 8,000 stdout | `2958060c7f4a10c1dd70524059fbb0f32ee52e538c5ea2ae235a538f1f8c1ddc` |
| Front `validated-places.stdout` | `288b48a701b85989d65740db526d73f375b3eabf79daf7fdad46aa79ca301545` |

A macOS Wasm build was not used as the pin oracle.

## Exact draft decision

`case.json` decision: `BLOCKED`.

Draft notes: BLOCKED for pull request 678 at `c11c50fa7410cdcd807ee6572d44bf907262fedd`. Spec §1.5 says a reader MUST NOT crash on any line, however deeply nested. A caller-validated read of an 8,000-wrap fraction nest threw on this head and on base. Path to READY: repair F-1, F-2, F-3, and F-6. F-1 and F-6 are open HIGH findings. Default-read and pin identity claims hold for the examined fixtures.

Edition `CASE_FILE.md` states `Decision: BLOCKED.`

## Checked IDs

Findings F-1, F-2, F-3, F-4, F-5, F-6.
Rulings MAP-1, R-MAP, REASSURE, BLOCKED-CRASH, BLIND.
Required repairs R-1, R-2, R-3, R-4, R-5, R-6, R-9, and Watson wording W-R-1 through W-R-6.
Follow-up repairs R-7, R-8 and Watson W-R-7, W-R-8.
Probe dispositions P-1 through P-19.
Coverage-matrix rows: polling or retry loops; saved positive evidence; identity, switch, or readiness decisions; CLI and recovery commands; repository conventions.
Decision obligations: acceptance criteria, precedence among BLOCKED / INVESTIGATION_REQUIRED / CHANGES_REQUIRED / READY, path to READY, remaining obligations, material coverage limits.
Material reassurances in REASSURE and in the case notes.

## Per-ID results

### F-1 — HOLDS

CONFIRMED, HIGH, REQUIRED_REPAIR.

Source reopened: `repo:crates/parley-vous-core/src/read/file.rs#L543-L560@c11c50fa7410cdcd807ee6572d44bf907262fedd` calls `ins.deep.hits()`, rebuilds deep paths, and passes those paths to `integer_places` before `is_beyond_limit`. `repo:crates/parley-vous-core/src/read/scan.rs#L145-L180@c11c50fa7410cdcd807ee6572d44bf907262fedd` clones a full path per deep hit. `repo:packages/parley-vous/src/core/reader-standalone.ts#L25-L38@c11c50fa7410cdcd807ee6572d44bf907262fedd` sets the validator slot only when `opts.validate` is present.

Preserved counts: front `validated-places.stdout` at 2,000 wraps records 2,001 places, 2,005,001 segments, max path 2,001, 14,520 ms, then `line.beyond_reader_limit`. Moriarty `integer-places-count.stdout.json` records the same 2,000-wrap counts. Native head and base counts match at 2,000 wraps. Blind `B-A-deep-hits.stdout` records `hit_entries=8128` and `deep_entries=1994872` at 2,000, and `deep_entries=32003872` at 8,000.

This check's EXECUTED 200-wrap validate read received 201 places, 20,501 segments, and max path 201, then `line.beyond_reader_limit`. A bound of 127 would not present max path 201.

Adverse-consequence rule, from evidence not testimony: a caller who supplies `validate` and reads a line nested far past 127 with a non-integer at each level causes the reader to materialize every deep path before hold-back. That violates issue 462's acceptance to bound inspection allocation before applying depth limits, and `validate` is a public read option. CONFIRMED HIGH whose impact chain is availability cost on that public option meets (a) and (c). REQUIRED_REPAIR HOLDS.

Origin PRE_EXISTING for the callback inputs is supported by matching native head/base counts. This change still claims the custom walk is bounded.

Limits: finite depths; default reads do not take this path. The F-1 notes' 4,000-wrap times of about 15 to 27 seconds match the later cheap-validator probes. Holmes `reader-behavior-probe.json` recorded a shipped-`validator()` 4,000-wrap validate read of 201,986 ms and RSS delta 6,900,683,528. Both measurements can be true of different validators. The finding does not depend on which of those two costs is quoted.

### F-2 — HOLDS

CONFIRMED, MODERATE, REQUIRED_REPAIR.

`repo:packages/parley-vous/CHANGELOG.md#L86@c11c50fa7410cdcd807ee6572d44bf907262fedd` says that when a caller supplies a validator, the custom walk "now copies a path only within the limit." `repo:docs/topics/parley-read/test-plan.md#L272@c11c50fa7410cdcd807ee6572d44bf907262fedd` bounds retained hit path entries and deep tree segments. `repo:crates/parley-vous-core/src/read/scan.rs#L763-L791@c11c50fa7410cdcd807ee6572d44bf907262fedd` asserts only those retained counts. Cargo job log and Moriarty core-lib stdout show those four tests passed. Front `deep-hits-rebuild.stderr` panicked with `rebuilt_entries=1994872` while `hit_entries=8128`. This check's 200-wrap validate read still received max path 201.

Adverse-consequence rule: a maintainer or consumer who reads the changelog or RD-128b can treat the custom bound as observed, while the live callback still receives every deep path. That violates issue 462's requirement to record verified behavior changes and to require a witness that observes the reported behavior, and the repository rule that the changelog records verified behavior changes. Named audiences would take a wrong acceptance action. REQUIRED_REPAIR HOLDS.

### F-3 — HOLDS

CONFIRMED, MODERATE, REQUIRED_REPAIR.

`repo:docs/topics/parley-read/README.md#L238@c11c50fa7410cdcd807ee6572d44bf907262fedd` says a line beyond the 127-level limit is never `line.quarantined`. `repo:docs/topics/parley-read/core-lines.md#L39@c11c50fa7410cdcd807ee6572d44bf907262fedd` still says the TypeScript reader holds a deep invalid line back as `line.beyond_reader_limit`. Spec §1.5 judges invalid text independently of depth. `repo:packages/parley-vous/test/read/strict-bound.test.ts#L78-L86@c11c50fa7410cdcd807ee6572d44bf907262fedd` expects `line.quarantined` for a deep repeat. Holmes and Moriarty executed reads returned `line.quarantined`. This check's EXECUTED default `readReceiptFile` of the same deep-repeat shape returned `line.quarantined` and zero records.

Adverse-consequence rule: a reader-library consumer who classifies a deep repeated-name line from the living TypeScript page records the wrong defect code. That violates the repository acceptance that living documentation describes behavior that exists. REQUIRED_REPAIR HOLDS.

Origin PRE_EXISTING for the living sentences, EXPOSED by this change's changelog and RD-128a, is consistent with the bytes.

### F-4 — HOLDS

CONFIRMED, LOW, FOLLOW_UP.

`AGENTS.md` says `bun test` does not run the Rust workspace. The pull-request Evidence list names TypeScript tests and a `bun test` count, not the four RD-128b cargo tests. Cargo job log `front/probes/out/cargo-job.log` shows those four tests passed. The remaining false witness of the live custom bound is F-2. FOLLOW_UP is the right disposition: the cargo execution of the named tests is established, and `AGENTS.md` already discloses the bun/cargo split. This CONFIRMED LOW finding does not itself prevent READY; F-1 and F-6 do.

### F-5 — HOLDS

CONFIRMED, LOW, FOLLOW_UP.

`identity.json` pins `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`. This check independently hashed the Linux artifact and the worktree module to that digest. The #462 changelog entry does not mention the pin. Existing packing pages already state the Linux CI pin rule, and the loader refuses a digest mismatch. FOLLOW_UP for restage guidance HOLDS. The pin identity itself is a reassurance, checked under REASSURE.

### F-6 — HOLDS

CONFIRMED, HIGH, REQUIRED_REPAIR.

Cited stdout, reopened:

- Blind `B-A-custom-8000.stdout`: `threw: true`, `RuntimeError: Unreachable code should not be executed (evaluating 'invoke(...lower())')`, 29,435 ms, RSS after 10,018,824,328. Exit 1. Script imports `readReceiptFile` from `$TMPDIR/…` and calls it with a cheap validator on an 8,000-wrap fraction nest.
- Front `head-custom-8000.stdout`: same error, 12,369 ms, RSS after 9,881,739,400, package root `$TMPDIR/…`. Exit 1.
- Front `base-custom-8000.stdout`: same error, 27,721 ms, RSS after 10,014,417,224, package root the origin base tree whose staged Wasm hashes to the base pin. Exit 1.
- Front and blind default 8,000-wrap controls: `threw: false`, `line.beyond_reader_limit`, about 83 to 238 ms. Exit 0.
- Front custom 4,000-wrap reads quarantined on head and base and did not throw.
- Native custom scan of 8,000 wraps completed on head and base. Head max RSS 1,356,660,736; base max RSS 1,360,281,600.

Scripts inspected: `front/probes/custom-deep-origin.ts`, `front/probes/default-deep-origin.ts`, `blind/evidence/B-A-custom-8000.ts`, `blind/evidence/B-A-default-8000.ts`. They write a JSONL receipt line, call the public `readReceiptFile`, and catch a throw from that call. Failed setup is not what those files record: stdout is a completed JSON object naming the throw.

`readReceiptFile` calls `standaloneLoad`. A Wasm `RuntimeError` that escapes that load is a crash of the public reader API. Spec §1.5 at `repo:spec/parley-vous-v0.3.md#L261-L269@c11c50fa7410cdcd807ee6572d44bf907262fedd` says a reader MUST NOT crash on any line, however long or deeply nested. The living reader page already treats a throw out of `readReceiptFile` as the crash failure mode.

This check did not re-execute the 8,000-wrap validate read. The preserved stdout, empty stderr, exit 1, matching default-path controls, and inspected scripts are sufficient to treat the throw as established for this head and for base. A SOURCE reading of those files is not a new EXECUTED replay.

Adverse-consequence rule: a caller who supplies `validate` and reads that 8,000-wrap nest gets a throw instead of a defect. That violates spec §1.5 and the acceptance criterion that conforming implementations follow the spec. CONFIRMED HIGH with that impact chain meets (a) and (c). REQUIRED_REPAIR HOLDS.

Severity HIGH, not CRITICAL, is supported: default reads of the same nest held back; no data corruption was observed; the throw was observed on the TypeScript/Wasm validate path at 8,000 wraps, not at 4,000, and not on the default path.

Origin PRE_EXISTING HOLDS: the base Linux artifact hashes to the base pin, and the base custom 8,000-wrap read threw the same `RuntimeError`. A pre-existing crash still leaves this head non-conforming.

The exact Wasm trap site remains unexamined. That limit does not undo the public throw.

### MAP-1 — HOLDS

The mapping of testimony IDs to F-1 through F-6 matches the frozen papers. Testimony IDs were left as returned.

### R-MAP — HOLDS with a remaining wording limit

Required repairs R-1 through R-6 and R-9, and follow-ups R-7 and R-8, match Watson recall plus the later F-6 witness. All remain PROPOSED and unimplemented. See the repair-claim section below.

The case `path_to_ready` lists finding IDs F-1, F-2, F-3, F-6. Records also ask a non-READY decision to name the minimal repair IDs. R-MAP names those repair IDs. The issued decision statement should keep both the finding IDs and the repair IDs.

### REASSURE — HOLDS for the stated examined fixtures

- TypeScript `inspect` of a 2,000-level fraction nest keeps a bounded set of paths: supported by Holmes/Moriarty inspect probes and by `strict-bound.test.ts`, whose oracle is retained `loose` path entries `<= 127 * 127`. This is the TypeScript helper, not the live Wasm reader. HOLDS at that scope.
- Default live reads keep an at-limit valid line as one record, hold back an otherwise valid past-limit line, including an 8,000-wrap nest, and quarantine a deep repeated name: supported by preserved default-read stdout and by this check's default 200-wrap hold-back and deep-repeat quarantine. HOLDS for those fixtures.
- A custom 4,000-wrap fraction nest is quarantined: front head/base stdout and blind `B-A-custom-4000.stdout`. HOLDS for that cheap-validator fixture.
- The pin matches the Linux CI artifact from run 50480282634: this check's hashes of the pin file, worktree module, and `$TMPDIR/…` agree. HOLDS. No Linux rebuild was performed.
- Not supported: that the issue 462 bound holds for every supported live read, including `validate`; that a validate read of an 8,000-wrap nest does not throw. HOLDS as a refusal of those broader claims.

Case-note gate claims: Holmes `bun-test.txt` ends `2136 pass / 11 skip / 0 fail`. CI checks-job log records `2136 pass` and `0 fail`. Front-office `bun-test.stderr` once recorded RD-19 failure under suite load, 2135 pass and 1 fail; `rd19-rerun.stderr` then passed that test in isolation. Those notes HOLDS.

### BLOCKED-CRASH — HOLDS

Precedence: apply BLOCKED for an established disqualifier; otherwise INVESTIGATION_REQUIRED for decision-critical uncertainty; otherwise CHANGES_REQUIRED for established required repairs.

The draft uses BLOCKED because spec §1.5 is an explicit MUST NOT crash, the header requires conforming implementations to follow the spec, and F-6 is an established throw of `readReceiptFile` on this head.

That is the right precedence against CHANGES_REQUIRED: CHANGES_REQUIRED would fit if the remaining defects were named bounded repairs that did not violate a non-negotiable bar. Spec §1.5's MUST NOT crash is such a bar. Routine documentation or changelog failure would not by itself make BLOCKED; F-2 and F-3 alone would be CHANGES_REQUIRED. The crash is the disqualifier.

That is the right precedence against INVESTIGATION_REQUIRED: the throw is established from preserved artifacts and script inspection. Missing trap-site detail, Python-reader coverage, and a Linux rebuild are coverage limits, not missing evidence of the throw.

F-6 is HIGH, not CRITICAL. Records say an open CRITICAL finding that prevents essential intended use or violates a non-negotiable bar is BLOCKED. The BLOCKED definition itself is a demonstrated disqualifier that prevents essential intended use or violates an explicit non-negotiable bar. Default reads of the same nest still hold back, which is why the finding is HIGH. The validate path is still a public reader path, and the MUST applies to any line. Pre-existence on base does not retire the MUST on this head.

BLOCKED remains repairable. F-1, F-2, and F-3 remain required repairs and stay on the path to READY.

### BLIND — HOLDS as a process ruling, with isolation treated as REPORTED

B-F-1 corroborates F-1. B-F-2 is F-6. The front office later matched the base Linux artifact and reproduced the throw on base. This check did not re-scan the blind transcript for isolation hits. The separation statement in the header is REPORTED.

### R-1 / W-R-1 — HOLDS as a proposed repair

Proposed CODE bound of the live custom callback. New claims: stop handing every reconstructed deep path to `integer_places`; keep deep custom integer quarantine; restage the pin from the repaired head's Linux CI artifact; a macOS rebuild is not the pin. Those claims match the source mechanism and the pin rule. The repair is unimplemented. Validation remains PROPOSED. The acceptance check does not by itself witness the 8,000-wrap throw; R-9 supplies that witness. Do not treat W-R-1 as already resolving F-6 without that witness.

### R-2 / W-R-2 — HOLDS as a proposed repair

Proposed TEST witness of `integer_places` inputs. The current 2,000-wrap counts fail a bound the repaired head would need to meet. The oracle follows from issue 462 and the changelog claim, not from a private field name. Not extracted, not run as a maintained test, not mutation-calibrated. Destination remains PROPOSED.

### R-3 / W-R-3 — HOLDS as a proposed repair

Rewrite the custom-walk changelog sentence after R-1 and R-2, using measured callback input. New assurance that audiences have nothing to do is correctly withheld until that measurement exists. The current sentence is false of this head.

### R-4 / W-R-4 — HOLDS as a proposed repair

RD-128b and core-lines Table 4 currently name the four core tests that bound hits and tree segments, not `integer_places` inputs. Table 4 at `core-lines.md` L91 lists those four tests. The proposed row change matches F-2.

### R-5 / W-R-5 — HOLDS as a proposed repair

Correct README L238 and Table 2 so they agree with executed `line.quarantined` for a deep repeat and `line.beyond_reader_limit` for an otherwise valid past-limit line. The replacement must keep the true hold-back of an otherwise valid deeper line. RD-128 already states that hold-back. No new false guarantee is required by the proposal.

### R-6 / W-R-6 — HOLDS as a proposed repair

The current Evidence list names inspect and default-read tests. Those tests do not observe `integer_places` inputs. Naming the live custom witness after R-2 exists is required for independent verifiability of the custom bound.

### R-9 — HOLDS as a proposed repair

Proposed TEST/CODE witness: a live validate read of the 8,000-wrap fraction nest does not throw and returns a defect. That oracle follows from spec §1.5. It is not yet a maintained test. The draft correctly says repairing F-1 is the likely way to stop the throw, and that the repair still needs this witness.

### R-7 / W-R-7 and R-8 / W-R-8 — HOLDS as follow-ups

Naming cargo witnesses and mentioning pin restage are guidance placements. They are not required to retire F-4 or F-5, which are FOLLOW_UP. R-8 must not freeze the sealed-head digest if R-1 changes core bytes.

## New claims in repairs

Checked as new claims, not as implemented behavior:

- After R-1, a live 2,000-wrap validate read will not present 2,001 places and 2,005,001 segments. PLANNED.
- A custom integer fraction nested past 127 must still quarantine. Supported on this head; the repair must preserve it. Blind mutant `drop-deep-hits-from-custom-candidates` made the past-limit custom quarantine test fail, so dropping rematerialized paths without another observation would trade F-1 for a spec miss. W-R-1 records that constraint.
- Changelog replacement text cannot be validated until the repaired measurement exists. Correct.
- R-9's "returns a defect" does not over-specify hold-back versus quarantine. The 4,000-wrap cheap-validator fixture quarantined; the 2,000-wrap shipped-schema fraction nest held back. Either defect satisfies "does not throw and returns a defect," provided the line is not returned as a record.
- No repair claims that default-read fixtures currently fail.
- No repair claims that the sealed-head pin is wrong.

## Probe dispositions

- P-1 MINIMIZE_THEN_PROMOTE: HOLDS. Count oracle distinguishes this head. Not a maintained test.
- P-2 MINIMIZE_THEN_PROMOTE: HOLDS. Investigative panic, not a shipped-suite failure.
- P-3 RETAIN_IN_SPECIALIZED_SUITE: HOLDS. Times and RSS, one host, few trials, no justified unit threshold. Do not promote a wall-time assertion from these trials.
- P-4 MINIMIZE_THEN_PROMOTE: HOLDS. Core tests already witness Rust custom quarantine. A live TypeScript caller-schema witness is not maintained. Faulty schemas are archived separately.
- P-5 PROMOTE: HOLDS. Maintained `strict-bound.test.ts` inspect oracles already express the TypeScript helper bound. They do not observe F-1. PROMOTE here means the maintained tests already express that helper contract.
- P-6 PROMOTE: HOLDS. Maintained default-read tests already express at-limit records, past-limit hold-back, and deep-repeat quarantine.
- P-7 ARCHIVE: HOLDS. Pin hashes for this head. A later core repair needs a new identity check.
- P-8 ARCHIVE: HOLDS. Gate and CI log reads do not observe F-1.
- P-9 ARCHIVE: HOLDS. Default-read corroboration. The script's `levels` is wrap count; `levels: 127` held back because the line nests 128.
- P-10 ARCHIVE: HOLDS. Faulty schema that did not name nested `n`. Cannot establish a missed quarantine.
- P-11 ARCHIVE: HOLDS. Faulty schema that marked `/value` integer.
- P-12 ARCHIVE: HOLDS. Inspect-bound setup failure.
- P-13 ARCHIVE: HOLDS. Native count setup failure under `no_std`.
- P-14 ARCHIVE: HOLDS. Incomplete 8,000-level validate read, not used as a measurement.
- P-15 MINIMIZE_THEN_PROMOTE: HOLDS. Same missing rematerialization observation as P-2.
- P-16 MINIMIZE_THEN_PROMOTE: HOLDS as a proposed destination. Oracle: `readReceiptFile` must not throw on a deeply nested line. Not yet a maintained test. Proposed graduation does not block this non-READY decision; the crash itself is the decision-critical observation, and that observation is established.
- P-17 ARCHIVE: HOLDS. Origin replay on base. This check independently hashed the base Linux artifact and the origin base-tree Wasm to the base pin.
- P-18 ARCHIVE: HOLDS. Interrupted AJV probe; incomplete; not a crash measurement.
- P-19 ARCHIVE: HOLDS. Blind failed setups, not product results.

Maintained-test destinations P-5 and P-6 already exist in the repository suite. Proposed destinations P-1, P-2, P-4, P-15, and P-16 remain unvalidated. That is allowed while the decision is not READY.

## Coverage matrix

- Polling or retry loops: INAPPLICABLE HOLDS. This change has no poll or retry loop.
- Saved positive evidence: INAPPLICABLE HOLDS. The change does not keep a prior positive receipt across a later refusal.
- Identity, switch, or readiness decisions: EXERCISED HOLDS for pin, Linux artifact, and bundled bytes. Loader hashes bytes against the pin. Published tarball not examined; that limit is recorded.
- CLI and recovery commands: INAPPLICABLE HOLDS. Reader library change; no recovery command is generated. Native CLI remains an unexamined contract in the notes.
- Repository conventions: EXERCISED HOLDS for the named Holmes gates and the cargo-job RD-128b tests. Full local cargo workspace, Wasm clippy, Wasm-boundary Bun suites, and `generate:check` were not re-run. Those limits stay visible.

Stateful rule: a material invariant with feasible runnable verification cannot support READY from inspection alone. This draft is not READY. The 8,000-wrap throw was executed by other roles and inspected here. Remaining unexecuted contracts stay coverage limits.

## Decision against acceptance, evidence, precedence, coverage, and path to READY

Issue 462 acceptance is not met: the live custom path still allocates with depth before the depth refusal, and RD-128b does not observe that handoff.

Ordinary default-path records on the examined fixtures are preserved. That does not repair the custom path.

Living documentation and the changelog do not fully describe behavior that exists.

The pin names the Linux CI artifact of this head.

Repository gate claims in the notes match the cited Holmes and CI logs, with the recorded RD-19 isolated rerun.

Open HIGH findings F-1 and F-6 prevent READY whatever else holds.

Path to READY in `case.json`: F-1, F-2, F-3, F-6. Completing those findings' required repairs, including R-1 through R-6 and R-9, is the remaining obligation set. Follow-ups F-4 and F-5 do not by themselves withhold READY.

Coverage limits named in the notes remain: Python reader, native CLI, recorded `queryReceipts` timing, 50,000-level validate reads, Linux rebuild of the module, `generate:check`, local Wasm-boundary suites, and the exact Wasm trap site. Those limits do not make the established crash unresolved.

INVESTIGATION_REQUIRED is not the right draft: the decision-critical throw and the custom-path expansion are established.

CHANGES_REQUIRED is not the right draft while F-6 remains an established spec §1.5 crash on this head.

READY is not available.

## Incomplete checks and decision relevance

- This check did not re-execute the 8,000-wrap validate throw. Decision relevance: the preserved artifacts and scripts establish F-6 without that replay. A later repair still needs its own witness.
- Exact Wasm trap site inside the module: coverage limit, not a missing crash observation.
- Full local cargo/Wasm matrix and `generate:check`: coverage limits already named. They do not retire F-1 or F-6.
- Blind isolation scan: REPORTED, not re-counted here.
- Cross-examination sample: not assigned.

No checked ID is UNRESOLVED. No checked ID FAILS.

## Proposed errata

Do not edit original testimony or `case.json`. If the front office wants a visible correction, append these; they do not change the draft decision.

1. F-1 notes quote 4,000-wrap validate cost as about 15 to 27 seconds and about 4.4 to 4.6 GB RSS. That range matches the later cheap-validator probes. Holmes `reader-behavior-probe.json` recorded a shipped-`validator()` 4,000-wrap validate read of 201,986 ms and RSS delta 6,900,683,528. Both can stand if the validator is named. Suggested correction: name the validator beside each 4,000-wrap cost.
2. The issued decision statement should name repair IDs R-1 through R-6 and R-9, each tied to F-1, F-2, F-3, and F-6, in one path-to-READY place. `path_to_ready` currently lists finding IDs, which the case builder requires; R-MAP already names the repairs.

No original investigator assertion examined here needs withdrawal.

## Recommendation

issue as drafted

The draft decision BLOCKED HOLDS against the recorded acceptance criteria, the reopened evidence, precedence, coverage, and remaining obligations. Required repairs meet the adverse-consequence rule. Material default-read and pin-identity reassurances hold at the examined scope. Probe dispositions distinguish proposed work from maintained tests.

This check does not issue the Agency decision.

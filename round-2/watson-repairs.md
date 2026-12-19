# Watson recall — Repair Menu and Probe Triage, PR #663 Round 2

No required product repair is proposed from this recall. The Round 1 demonstration gap is closed on the case evidence a reader of this case can now inspect: zero-argument `establish_local_user_context()` established a real Linux passwd-home context, and it refused a bare launch and HOME/XDG/cwd decoys. What remains is follow-up work so later readers do not mistake the isolated corpus, a green CI cargo job, or a green conformance summary for that demonstration.

This is continuation of the same Watson context that wrote the first deposition. The frozen first deposition remains unchanged at `$TMPDIR/…` (SHA-256 `f14375085936ec71b09741cc87ff8c2c7c2bfe81bddd7226d8949f3470029ce0`, 29991 bytes). This paper does not issue the case verdict.

## Header

| Field | Value |
| --- | --- |
| Case | `bs-2026-12-19-parley-vous-pr663-r2` |
| Role / phase | Watson, recall |
| Timestamp | 2026-12-18T23:56:04-0800 |
| Target | `flyingrobots/parley-vous` PR #663 at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Requested decision | Whether this head meets issue #580 / T8b1 and is ready to merge. This recall does not issue that decision. |
| Reviewer basis | Continuation of the original Watson context; not a new first-read |
| Prior exposure | First deposition; now Holmes, Moriarty, provisional findings, and case evidence. No Round 1 reports or PR comments |
| Worktree | `$TMPDIR/…`, still `e4a8d05f`, tree `9ed353bc`, porcelain empty |
| Execution in this phase | None. Others' preserved runs remain REPORTED. SOURCE inspection of transcripts is not EXECUTED verification |
| Voice | Ordinary register; `plain: false` |
| Write location | `$TMPDIR/…` and `$TMPDIR/…` |

_Table 1. Recall particulars. The first deposition is evidence, not a draft to rewrite._

## What I read, and what I did not do

I re-read the frozen first deposition, then Holmes, Moriarty, and the provisional findings. I inspected the cited production, Darwin, bun, parser, lifecycle, and faulty-setup artifacts, and I re-read the T8b1 surfaces those repairs would change: fixture README, `record.md`, `cases.json` because-lines, living `host-context.md`, default and ignored production tests, the production script, CI cargo job text, `lib.rs` exports, and CLI `main.rs`. Login `host.json` was absent. I did not edit the worktree, write login-home files, re-run probes, or open Round 1 reports.

## What changed after the first deposition

The first deposition could not verify claimed runs. Holmes, Moriarty, and the front office then produced preserved executions of the production demonstration and related probes. Those results change what a reader of *this case* can tell. They do not rewrite what a reader of the repository surfaces alone could tell at first encounter.

| First-deposition item | Recall reassessment | Why |
| --- | --- | --- |
| W-F-1 fixture/conformance overstatement | Remains CONFIRMED as a reader defect. Severity proposed MODERATE, disposition FOLLOW_UP | Holmes H-C-9 and the isolated HC04 source show the corpus is not the channel demonstration. The production demonstration itself is now in the case evidence and passed, so merge evidence is no longer missing. The README still overstates what the corpus run does. |
| W-F-2 Darwin record omits skip/weaken | Remains CONFIRMED. Disposition FOLLOW_UP | Holmes H-F-2 confirms the source branches. This case’s Darwin host had no `host.json`, and the strict assertions ran. |
| W-F-3 production positive outside default tests/CI | Remains CONFIRMED as a coverage/readability gap. First-deposition HIGH INVESTIGATE is withdrawn as a missing demonstration. Proposed MODERATE FOLLOW_UP | Holmes H-A-4, Moriarty M-A-3, and front-office Linux production all report a passing ignored positive test for an ephemeral passwd user. CI still does not run that script. |
| W-F-4 living page omits unique keys | Remains CONFIRMED FOLLOW_UP | Parser rejection is in source and in reported unit and production-path probes. The living page still does not say so. |
| W-F-5 RED baseline SHA mismatch | Remains CONFIRMED FOLLOW_UP LOW | Unchanged source fact. |
| Round 1 F-1 to F-7 | Treated as repaired on this head, subject to front-office adjudication | Production demo, HC04 channels, private evaluator, duplicate keys, PR body, heading, and `from_str` parse were rechecked in Holmes/Moriarty testimony and inspected here as SOURCE of those papers and artifacts. |

_Table 2. First-deposition findings after recall. Original W-F text stays in the frozen first deposition._

The first-deposition HIGH severities are proposed for downward reassessment because the impact chain changed: the demonstration is no longer unverified. Judge later regression or over-reading as MODERATE bounded impairment, not as a still-missing acceptance demonstration. Front office decides.

## Audience check before “nothing to do”

### Code owner

You still need the front office’s merge decision. From the executed case you can tell that the T8b1 demonstration ran and passed on Linux ephemeral users. You cannot treat CI cargo green, default `cargo test`, the isolated HC01–HC21 harness, or `bun run conformance` as that demonstration. No required code repair is proposed here. Follow-ups below are about later regression detection and reader accuracy.

### T8b2 implementer

Call `parley_vous::host_context::establish_local_user_context()`. Do not inject a home path. Do not treat isolated HC04 as proof that HOME/XDG/cwd/request channels were presented; the production HC04 test is that proof for T8b1. Unique keys fail closed even though `host-context.md` does not yet say so. Refusal-code mapping and command argument syntax remain yours. Nothing in this recall says you may skip wiring.

### Operator

Current `query`/`open` reads still do not consult the check. CLI `main.rs` still has no `host_context` reference. You have nothing to install for this merge. After T8b2 you will need the living format page to include unique-key rejection and an install procedure. That is later operator work.

### Maintainer

Run `cargo test -p parley-vous --lib` for the isolated corpus, default `cargo test --test host_context` for Darwin/Linux negatives when `host.json` is absent, and `scripts/check-host-context-production.sh` as Linux root for the positive demonstration. Do not record a Darwin `ConfigAbsent` pass without checking whether passwd-home `host.json` exists.

No audience is told “nothing to do” except the operator’s present read path.

## Adverse-consequence analysis

Required repairs need CONFIRMED status plus at least one of: a recorded contract or acceptance violation; a named audience that would take a wrong action; or a loss of integrity, security, compatibility, or essential intended use. Style is not enough.

| Finding | Rule limb | Why not proposed REQUIRED_REPAIR |
| --- | --- | --- |
| W-F-1 | (b) remains possible: a code owner who opens only the fixture README can treat HC01–HC21 as the shipped command’s production check | #580 asks the task to demonstrate the context and to hold fixtures and their runs. The production demonstration and `record.md` split now exist. The remaining harm is later over-reading, not a still-unperformed demonstration. FOLLOW_UP. |
| W-F-2 | (b) for a maintainer reproducing `record.md` on a host that already has `host.json` | This case’s Darwin host had no such file, so the recorded ConfigAbsent assertion actually ran here. FOLLOW_UP TEST/DOC honesty. |
| W-F-3 | Coverage gap. Acceptance is a demonstration, not a CI rerun | The demonstration is in the case evidence. A later passwd-home regression could leave CI green: MODERATE FOLLOW_UP, not a present missing demonstration. |
| W-F-4 | (b) delayed: a T8b2 implementer or later operator following only `host-context.md` could treat duplicate keys as last-wins | Format is decided and recorded in `record.md` and the PR body. Parser already rejects. Current reads do not consult the check. FOLLOW_UP DOC. |
| W-F-5 | Identity mismatch on the RED page | Does not by itself fail #580. FOLLOW_UP LOW. |
| M-F-2 | INFORMATIONAL for T8b1 | Public function has no path argument. CLI argument syntax is T8b2. FOLLOW_UP note only. |

_Table 3. Why remaining confirmed reader defects stay FOLLOW_UP. The front office may still upgrade a DOC item if it judges the living or fixture surface to be the acceptance statement._

No DOC, CHANGELOG, or PR_BODY repair is proposed as required, so the extra naming rule for required documentation repairs is not triggered. If the front office upgrades W-R-1 or W-R-4, the reader and wrong action are already named above.

## Repair Menu

All items below are PROPOSED. None has been applied or re-validated on a repaired head. Ordered by impact and decision necessity, then yield per effort.

### W-R-1 — Tell fixture readers what the isolated corpus actually runs

- Finding IDs: W-F-1, H-F-3, H-C-9, M-C-4
- Type: DOC
- Audience: T8b2 implementer; code owner; maintainer
- Scope: THIS_CHANGE
- Disposition: FOLLOW_UP
- Validation: PROPOSED
- Effort range: small, about one documentation pass. Assumption: no parser or harness behavior change is required for honesty.
- Dependencies: none
- Concrete edit: In `conformance/og/OG-51/host-context/README.md`, replace “the check that the shipped `parley-vous` command … makes” with a statement that HC01–HC21 specify expected verdicts for the host check, that `cargo test -p parley-vous --lib` evaluates them through private `unix::evaluate` with an injected home, and that the zero-argument production demonstration lives in `tests/host_context.rs` and `scripts/check-host-context-production.sh`. Narrow HC04’s isolated-harness claim: the unit harness writes a decoy and evaluates an empty injected home; production HC04 presents HOME/XDG/cwd. Note that HC18/HC19/HC21 inject identity rather than creating a setuid process, a missing passwd entry, or a differently owned tree. Also qualify `host-context.md` “Current state”: the 21 fixtures are exercised by the isolated evaluator, not by a wired command.
- Rationale: A T8b2 implementer who opens only the fixture README would treat the corpus as the command’s production check. That is a wrong evidence action. Issue #580 evidence is the fixtures; the production demonstration is the Round 2 repair of F-1/F-2. Both must be named accurately.
- Acceptance check: README, and if edited `cases.json` and `host-context.md`, no longer claim that the isolated harness presents request, cwd, HOME, XDG channels or real setuid/passwd-unavailable/owner-mismatch OS conditions. `record.md`’s two-run split remains.
- Limits: Wording proposal only. Not applied.

### W-R-2 — Re-run the production demonstration in the Linux cargo job

- Finding IDs: W-F-3, H-F-1, M-F-1, H-C-22, M-C-6
- Type: CI
- Audience: maintainer; T8b2 implementer; code owner
- Scope: THIS_CHANGE
- Disposition: FOLLOW_UP
- Validation: PROPOSED
- Effort range: medium. Assumption: the existing cargo job already has a Linux runner and can compile the host_context test binary.
- Dependencies: W-P-1 specialized suite remains the demonstration vehicle
- Concrete edit: After `cargo test --workspace --all-features --locked` in `.github/workflows/checks.yml` cargo job, compile the host_context test binary and run `bash scripts/check-host-context-production.sh <binary>` as root on `ubuntu-latest`.
- Rationale: Default CI currently skips the only positive zero-argument demonstration. A later break in passwd-home lookup could leave CI green while isolated evaluator positives still pass. #580 required the task to demonstrate the context; this case’s evidence includes that demonstration. CI re-running it is regression coverage, not a newly missing acceptance demonstration.
- Acceptance check: a candidate cargo job log shows the script’s positive and negative lines, and a deliberately broken `current_host_identity` would fail that step. Mutation calibration is not done.
- Limits: GitHub-hosted runner execution of this step was not observed. Darwin production positive remains unexecuted.

### W-R-3 — Make default production negatives honest when `host.json` exists, and record that condition

- Finding IDs: W-F-2, H-F-2
- Type: TEST
- Audience: maintainer; code owner
- Scope: THIS_CHANGE
- Disposition: FOLLOW_UP
- Validation: PROPOSED
- Effort range: small to medium. Assumption: a disposable account can plant passwd-home `host.json` without writing the review login home.
- Dependencies: W-R-2 if the unconditional oracle moves to ephemeral users in CI
- Concrete edit: Keep a strict oracle when passwd-home `host.json` exists: launch-only must not silently return; HC04 must still require that decoy sources never appear, and should not treat every `NotEstablished` reason as success. Pair with W-R-5 so `record.md` states the Darwin condition.
- Rationale: A maintainer reproducing `record.md` on a machine that already installed the documented file can see PASSED without the recorded assertion.
- Acceptance check: with a planted passwd-home `host.json` in a disposable account, the tests do not report the unconditional ConfigAbsent story. This recall did not plant that file.
- Limits: This case’s Darwin host had no such file, so the recorded Darwin ConfigAbsent result was actually asserted here.

### W-R-4 — Put unique-key rejection on the living format page

- Finding IDs: W-F-4, H-C-11, M-C-8
- Type: DOC
- Audience: T8b2 implementer; later operator
- Scope: THIS_CHANGE
- Disposition: FOLLOW_UP
- Validation: PROPOSED
- Effort range: small. Assumption: living-page completeness is the durable fix; CHANGELOG already omits several parser details.
- Dependencies: none
- Concrete edit: In `docs/topics/parley-read/host-context.md` step 6 and the sentence after the field table, state that object keys must be unique at every nesting level and that duplicates yield `config_malformed`. Optionally add the same clause to the CHANGELOG host-context bullet.
- Rationale: T8b1 decides the format. The parser, tests, `record.md`, and PR body already state unique keys. The living page a later operator will follow does not. Until T8b2, current reads do not change. After T8b2, a duplicate-key file would fail closed without the living page having said so.
- Acceptance check: `host-context.md` contains the unique-key rule; a reader of that page alone can tell duplicates are rejected.
- Limits: CHANGELOG already omits several parser details; living-page completeness is the durable fix.

### W-R-5 — Qualify `record.md` Darwin, request-path, and conformance sentences

- Finding IDs: W-F-2, W-F-3, M-F-2, W-C-6
- Type: DOC
- Audience: maintainer; code owner
- Scope: THIS_CHANGE
- Disposition: FOLLOW_UP
- Validation: PROPOSED
- Effort range: small. Assumption: the record remains the pull-request run log #580 asks for.
- Dependencies: W-R-3 if test oracles change
- Concrete edit: In `record.md`, state that Darwin default tests are conditional on absent passwd-home `host.json`; that production HC04’s “request-path” channel is the unread `PARLEY_VOUS_HC04_REQUEST_PATH` environment variable, not a CLI argument; and that `bun run conformance` checks index integrity and does not execute HC01–HC21.
- Rationale: These sentences are the run record #580 asks the pull request to hold. Over-precise PASSED claims send a maintainer to the wrong reproduction.
- Acceptance check: a maintainer can tell from `record.md` which command demonstrates production establishment, which command runs the isolated corpus, and which bun command does not run the host check.
- Limits: Does not itself add CI coverage.

### W-R-6 — Identify the RED baseline commit the record actually used

- Finding IDs: W-F-5
- Type: DOC
- Audience: maintainer
- Scope: THIS_CHANGE
- Disposition: FOLLOW_UP
- Validation: PROPOSED
- Effort range: small. Assumption: `5fb06102` may have been the RED run’s `origin/main` even though the sealed PR base is later.
- Dependencies: none
- Concrete edit: Keep `5fb06102` if that was the RED run’s `origin/main`, and add that the sealed PR base/merge-base is `b750163d`. Do not silently replace one SHA with the other.
- Rationale: A rerun against the wrong commit cannot reproduce the recorded baseline.
- Acceptance check: `record.md` names both SHAs and which fact each supports.
- Limits: This recall did not compare the two trees.

### W-R-7 — Leave command-line path refusal to T8b2, and say so now

- Finding IDs: M-F-2, H-C-6, M-C-3
- Type: DOC
- Audience: T8b2 implementer
- Scope: FOLLOW_UP
- Disposition: FOLLOW_UP
- Validation: PROPOSED
- Effort range: small note now; T8b2 test later. Assumption: T8b1’s public function takes no path.
- Dependencies: T8b2 command wiring
- Concrete edit: In host-context test comments, README, or T8b2’s own plan, state that T8b1 HC04 proves HOME/XDG/cwd decoys cannot establish context through the zero-argument function, and that a future command-line path is T8b2’s demonstration.
- Rationale: The public function has no path argument. Calling an unread environment variable a request-path channel can make T8b2 skip the real argv test.
- Acceptance check: T8b2’s later suite includes a command-line or request path negative. Out of scope to implement here.
- Limits: INFORMATIONAL for T8b1 product behaviour.

### Batched follow-ups

W-R-1 through W-R-7 are follow-ups. None is proposed as REQUIRED_REPAIR. Open HIGH first-deposition severities are proposed for reassessment downward after the production demonstration entered the case evidence; the front office decides.

## Investigation remaining, separate from defect repair

These are not proposed as code repairs on this head.

| Item | Why investigation, not repair | Suggested later check |
| --- | --- | --- |
| Darwin production positive | Forbidden to write login-home `host.json`; script is Linux-only | Ephemeral Darwin user, if a later case allows it |
| Non-Unix `UnsupportedPlatform` | SOURCE only; Holmes wasm32 check BLOCKED in `getrandom` | Execute the `cfg(not(unix))` branch on a target that compiles |
| Live setuid/setgid | HC18 injects identity | Real setuid binary, bounded |
| Command-line path | T8b2 / argument syntax out of scope | T8b2 |
| Historical RED at `f2339660` / `5fb06102` | Not re-executed | Optional maintainer rerun |
| Darwin default tests with planted `host.json` | Source skip/weaken established; trigger not planted here | Disposable Darwin account, not the login home |

_Table 4. Open investigation that is not a T8b1 defect repair._

## Probe Triage

Every material probe from Holmes, Moriarty, and front-office evidence gets a destination. A proposed destination is not a maintained or validated test. Faulty probes are archived with their corrections. Others’ runs are REPORTED to this recall.

| ID | Originating attempt / artifacts | Intended contract | Disposition | Rationale | Proposed suite / budget | Linked repairs | Validation and remaining work |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W-P-1 | Holmes H-A-4; Moriarty M-A-3 retry; front-office `linux-production.txt`; `scripts/check-host-context-production.sh` | #580 zero-argument positive, launch-only, and HC04 on real passwd users | RETAIN_IN_SPECIALIZED_SUITE | Needs Linux, root, ephemeral passwd users, compiled test binary. Not a default unit test. | Keep the script; add CI invocation under W-R-2. Budget: one Linux job. | W-R-2 | Reported three passing runs in this case. CI wiring unvalidated. Oracle follows from #580 independently of the evaluator: poisoned HOME must not establish, passwd-home trusted config must. Mutation calibration not done. |
| W-P-2 | Holmes H-A-2/H-A-8; Moriarty M-A-1 lib; `crates/parley-vous/src/host_context/tests.rs` | HC01–HC21 isolated evaluator and JSON regressions | PROMOTE | Already a maintained lib test expressing the isolated-evaluator contract. | Existing `cargo test -p parley-vous --lib` | W-R-1 | Passing runs do not prove production passwd lookup. Destination names the existing test; this recall did not re-validate it. |
| W-P-3 | Holmes H-A-3; Moriarty M-A-1 integration; `tests/host_context.rs` default tests | Launch-only and HC04 negatives on the current passwd home when `host.json` is absent | PROMOTE | Already maintained. Oracle weakens if `host.json` exists. | Existing default cargo test, plus W-R-3 | W-R-3 | This case’s Darwin and Linux default runs asserted ConfigAbsent because `host.json` was absent. W-R-3 remains PROPOSED. |
| W-P-4 | Holmes H-A-9 retry; Moriarty M-A-2 removed/mint/public | Public API cannot inject identity or mint `LocalUserContext` | MINIMIZE_THEN_PROMOTE | Compile-fail of `HostIdentity` / `evaluate_host_identity` is the public-surface contract. | Small trybuild or compile-fail test in `parley-vous`. PROPOSED. | none | Compile-fail reported. Extracted test not written or mutation-calibrated. |
| W-P-5 | Moriarty M-A-4 retry `results.txt` | Production-path fail-closed JSON, permissions, FIFO, symlink, poisoned HOME | RETAIN_IN_SPECIALIZED_SUITE | Uses ephemeral passwd users and the public function. Overlaps W-P-1 but adds adversarial configs. | Specialized Linux root suite beside the production script | W-R-2 | Retry reported pass. First stage-0700 run archived under W-P-12. Probe lockfile was not the workspace lockfile. |
| W-P-6 | Moriarty M-A-7 | Newer permission or `enabled: false` refusal dominates a saved establishment | MINIMIZE_THEN_PROMOTE | Readiness must be re-decided from current host state. | Could become an ephemeral-user production test. PROPOSED. | none | Sequential lifecycle held in reported results. Extracted test not validated. Concurrent replace untested. |
| W-P-7 | Moriarty M-A-5 pinned2 | Unique-key visitor versus `Value` last-wins | ARCHIVE | Independent serde oracle, does not call `parley-vous`. Product unit test already covers duplicate keys. | none | W-R-4 | Useful case evidence, not a product suite member. |
| W-P-8 | Moriarty M-A-6 and M-A-8 | Known-bad: ignored positive test must fail without trusted passwd-home config | ARCHIVE | Controls of the test oracle, not product regressions. | none | none | Both failed with `config_absent` as required. |
| W-P-9 | Holmes H-A-7; Moriarty M-A-9; front-office bun OG-51 | Corpus shape and conformance index problems | PROMOTE | Already maintained bun tests. They do not run the host check. | Existing `scripts/og-51-host-context.test.ts` | W-R-1, W-R-5 | Do not promote as the #580 demonstration. |
| W-P-10 | Holmes H-A-1, H-A-5, H-A-6, H-A-12; Moriarty M-A-10; front-office bun retry | Repository fmt/clippy/crate/bun gates | PROMOTE | Gate evidence for this head, already maintained commands. | Existing CI | none | Front-office bun retry with pinned Wasm: 2103 pass, 0 fail, exit 0, reported. Holmes first bun run archived under W-P-11. |
| W-P-11 | Holmes H-A-11, H-A-13; `12-bun-test.txt`, `12c-bun-fail-reason.txt`, `15-bun-setup.txt` | Full bun gate | ARCHIVE | Faulty setup: missing bundled Wasm / pin mismatch. Not diagnostic RED. Front-office retry with staged pin is the valid later run. | none | none | Correction: missing module is setup failure. |
| W-P-12 | Moriarty M-A-2 `--locked` setup; M-A-3 offline rustup; M-A-4 stage 0700; M-A-5 yanked serde pin; Holmes H-A-9 first `--locked` missing lockfile | Probe setup | ARCHIVE | Failed setup, not product results. Retries succeeded. | none | none | Original artifacts retained. Holmes retry then compiled and failed E0432 as intended. |
| W-P-13 | Holmes H-A-10 wasm32 check | Non-Unix compile / UnsupportedPlatform | ARCHIVE | BLOCKED by `getrandom` before host-context compiled. | Later Wasm host-context check if claimed | none | UnsupportedPlatform remains SOURCE-only. |
| W-P-14 | Front-office `darwin-production-call.txt` | Darwin zero-argument call without login `host.json` | ARCHIVE | Negative call only; not the Linux positive demonstration. | none | W-R-3 | Reported `NotEstablished(ConfigAbsent)` with real and poisoned env. |

_Table 5. Probe destinations. PROMOTE of an already maintained test does not create a new test. ARCHIVE of a passing transcript does not remove the maintained command._

Check of the four destinations: PROMOTE for already-maintained corpus, default production negatives, OG-51 bun tests, and repository gates; MINIMIZE_THEN_PROMOTE for public API compile-fail and lifecycle; RETAIN_IN_SPECIALIZED_SUITE for Linux production and adversarial passwd-user probes; ARCHIVE for gate-setup failures, known-bad controls, independent serde oracle, wasm32 block, and the Darwin negative-only call.

## Claims used in this recall

### W-C-10

- Proposition: This case’s preserved evidence includes a passing Linux production demonstration of zero-argument establishment, launch-only refusal, and HC04 decoy refusal.
- Asserting source: Holmes H-A-4; Moriarty M-A-3; front-office linux-production.txt
- Assessment: SUPPORTED
- Basis: REPORTED, SOURCE
- Evidence: `evidence/holmes/05-linux-production-demo.stdout.txt` SHA-256 `86208e86cd122108eaa72f887ef0547a2b1f04ad78eb2857c8e4f113da2c6ed5`; `evidence/moriarty/M-A-3/prod-stdout.txt` SHA-256 `66534ec6416773b433609a0c8ad31438ebe07b9fdd33cfff1f4fa47735fe1f48`; `evidence/front-office/linux-production.txt` SHA-256 `5b8f34c54d56465419e5f79cf4fb9bb4cd6b7fa1b16296e35a36f5cb3442e8ec`
- Reasoning: Three independent preserved transcripts show the ignored positive and negative tests passing for ephemeral Linux users. This recall inspected those bytes; it did not rerun the script.
- Limits: Linux arm64 containers only. Darwin positive not executed. Finite trials.

### W-C-11

- Proposition: Isolated HC04 presents HOME/XDG/cwd/request channels.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: `repo:crates/parley-vous/src/host_context/tests.rs#L235-L241@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`; Holmes H-C-9
- Reasoning: The harness writes a decoy and calls `evaluate` with a different empty temp home.
- Limits: Production HC04 is a different test.

### W-C-12

- Proposition: Default CI cargo test runs the ignored production positive.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: `repo:.github/workflows/checks.yml#L264-L272@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`; Holmes H-A-3 ignore lines
- Reasoning: The cargo job runs workspace tests without `--ignored` and never names the production script.
- Limits: GitHub Actions logs were not fetched.

### W-C-13

- Proposition: Duplicate JSON keys in host-config are rejected as `config_malformed` on this head.
- Assessment: SUPPORTED
- Basis: SOURCE, REPORTED
- Evidence: unique-key visitor in `config.rs`; Holmes H-A-2; Moriarty M-A-4 retry results SHA-256 `3e36f2c0f15e2e93ce06943b83f3543fa204549247e8c62dd6421c2529d74fd4`
- Limits: Not a complete JSON grammar audit.

### W-C-14

- Proposition: An external crate can still import `HostIdentity` or `evaluate_host_identity`.
- Assessment: REFUTED
- Basis: SOURCE, REPORTED
- Evidence: `lib.rs` re-exports; Holmes H-A-9 E0432; Moriarty M-A-2
- Limits: In-crate T8b2 code can still construct crate-private values.

## Limits

This recall did not re-run probes, edit the worktree, or write login-home files. It did not read Round 1 reports or PR comments. Severity and disposition proposals are for front-office adjudication. Passing demonstrations are finite. T8b2 wiring remains out of scope. The first deposition’s original HIGH/INVESTIGATE wording is preserved there and is not silently edited. Shared rules require others’ executions to remain REPORTED even when those authors executed them.

## Freeze

Watson recall for `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` is returned as Repair Menu W-R-1–W-R-7 and Probe Triage W-P-1–W-P-14. No case verdict is issued.

I can now tell a careful reader of this case that the production demonstration ran. I still cannot tell a reader who opens only the fixture README, default CI, or a green conformance summary that that demonstration is what those surfaces show.

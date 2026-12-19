# Watson first deposition — PR #663 Round 2

I could follow the intended split: T8b1 ships a host check, and T8b2 is the later wiring. I could not always tell, from the surfaces an audience actually opens, which run is the production demonstration and which run is the private evaluator.

This is a simulated informed-reader assessment of PR #663 at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`. It is not a usability study, not a verification of claimed test runs, and not a merge decision. No probes were run. No repairs are prescribed. Testimony is frozen here.

## Header

| Field | Value |
| --- | --- |
| Case | `bs-2026-12-19-parley-vous-pr663-r2` |
| Role / phase | Watson, first deposition, initial inquiry |
| Timestamp | 2026-12-18T23:40:52-0800 |
| Target | `flyingrobots/parley-vous` PR #663 at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Worktree | `$TMPDIR/…`, clean, tree `9ed353bcfca74893138dc18df58e0ad930948090` |
| Review basis | `DELTA_ANCESTOR` from `338debe6c6eacec03debf0c58184502c01cd5136` to `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Requested decision | Whether PR #663 at this head meets issue #580 / T8b1 and is ready to merge. This deposition does not issue that decision. |
| Audiences | Code owner; T8b2 implementer; operator; maintainer |
| Voice | Ordinary register; `plain: false` |
| Author overlap | NONE. Investigating agent did not author the candidate. |
| Prior exposure | Workspace memory of protocol, roadmap, ADR 0010, and conformance-fixture rules. No Round 1 reports, PR comments, sibling testimony, or `baker-street/pr-663`. |
| Execution | Source inspection only. Claimed cargo/bun/docker runs in `record.md` and the PR body remain REPORTED. |
| Write location | `$TMPDIR/…` and `$TMPDIR/…` |

_Table 1. Case particulars for this frozen first deposition._

## Available material

The packet, copied issue #580, copied PR body (SHA-256 `64b188217d668c8e5ce6e626ef624b9006809b5dd76b044bbe4ec94b2ca6bdcd`, matching the sealed header), saved delta, and the read-only worktree were available. The saved delta matches `git -C $TMPDIR/… diff 338debe6c6eacec03debf0c58184502c01cd5136..e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`. Digests of inspected files are in `evidence/watson-first/notes.md`.

The delta since the prior reviewed head is one commit, eight files: `record.md`, `config.rs`, `mod.rs`, new `tests.rs`, `lib.rs`, `tests/host_context.rs`, `host-context.md`, and new `scripts/check-host-context-production.sh`. The first deposition still reads the surrounding T8b1 surfaces, because a reader of this head meets the whole candidate.

Not inspected: live GitHub issue/PR pages and comments; CI run logs; Docker demonstration output; login-home `host.json`; sibling reports.

## What I asked

For each audience: do I need to change anything, and can I tell from this?

## Per-audience answers

### Code owner

You need to decide whether this head meets #580 and may merge. You can tell the intended shape: a zero-argument host check, a non-protocol `parley-vous.host-config/1` file at `<pw_dir>/.config/parley-vous/host.json`, Unix trust checks, OG-51 host-context fixtures HC01–HC21, and an explicit safe intermediate state in which reads still do not consult the check.

You cannot tell, from CI or from the default commands a maintainer would rerun, that the production positive demonstration ran. You also cannot treat the fixture README, `cases.json`, or a green `bun run conformance` as proof that the shipped command’s production entry was exercised. `record.md` now separates the production demonstration from the isolated evaluator; that split is not carried by every surface that states the acceptance evidence.

Issue #580’s copied acceptance requires a demonstration that the host establishes the context independently of the request. Launching the command is not that demonstration, and neither is supplying a path. Whether the reported Linux container run actually happened is outside this deposition.

### T8b2 implementer

You will need to wire read refusal later. From this head you can tell the public contract to call: `parley_vous::host_context::establish_local_user_context()`, zero arguments, returning `Established(LocalUserContext)` or `NotEstablished(NotEstablishedReason)`. The delta removed the public identity snapshot and `evaluate_host_identity`, so a later implementer cannot honestly treat a fabricated home path as production authority.

You cannot tell from this task how each `NotEstablishedReason` maps onto `authority.policy_required`, `authority.policy_unsupported`, and `authority.policy_not_applicable`. Issue #580 places refusal wording and carrier in T8b2, so that gap is a handoff limit.

You also cannot take `local_user.sources`, `allow_env_vars`, and `allow_builtin_discovery` as already selecting sources. The living page describes those fields as V1/W1 opt-ins, and T8b2 owns source selection. The page does not say, in one sentence, that T8b1 only loads them.

If you implement from `docs/topics/parley-read/host-context.md` alone, you will miss the unique-key rule that this delta added to the parser, the tests, the record, and the PR body.

### Operator

You do not need to change anything for current reads. `host-context.md`, `CHANGELOG.md`, and `core-cli.md` all say the check exists and that reads do not consult it until T8b2 (#581). Installing `host.json` now would not change `query` or `open`.

You can tell that `local-user` is not multi-tenant authorization. You can tell that `$HOME`, `$XDG_CONFIG_HOME`, `$XDG_STATE_HOME`, `cwd`, and a supplied path are not the host’s trust root.

You cannot tell from the living page that duplicate JSON keys are rejected. Until T8b2, that does not change a read. After T8b2, an operator who writes a duplicate-key file could meet `config_malformed` without having been told.

There is no operator how-to for creating the directory and file. The living page is a specification of the check, not an install procedure. That is tolerable while nothing consults the check, and it becomes an operator job at T8b2.

### Maintainer

You need to know which command runs which evidence. `record.md` now gives distinct commands: production integration tests, the Linux root script, and `cargo test -p parley-vous --lib` for the private evaluator.

You cannot assume `cargo test -p parley-vous --test host_context` always asserts `ConfigAbsent` on Darwin. Two tests skip or weaken when the current user’s passwd home already contains `host.json`. The two production positive/negative ephemeral-user tests are `#[ignore]`. CI’s cargo job runs `cargo test --workspace --all-features --locked` on `ubuntu-latest` only, and never names the production script.

`bun test scripts/og-51-host-context.test.ts` checks corpus shape. `bun run conformance` looks for `fixture.json`. The host-context portion is intentionally not named `fixture.json`. A green conformance summary is therefore not a run of HC01–HC21.

## Cited observations

### Observation 1 — The shipped command still does not consult the check

SOURCE. Issue #580’s safe intermediate state: “The check exists and nothing consults it yet.” PR body, changelog, `host-context.md` § “Current state and enforcement”, and `core-cli.md` line 81 all say the same. `crates/parley-vous/src/bin/parley-vous/main.rs` has no `host_context` or `establish_local_user` reference.

Assessment: the operator and code owner can tell that merging this PR does not change current read behaviour.

### Observation 2 — The living statement of the check is now the library function, with T8b2 named as the command wiring

SOURCE. Delta of `docs/topics/parley-read/host-context.md`: heading changed from “What the command checks” to “What the host authority-context check verifies”; the page now says T8b1 defines and verifies the zero-argument function and T8b2 wires the command.

Assessment: this reduces a prior confusion between “the command checks this today” and “the library can check this”. The copied issue outcome still says “the shipped command, as its own host, has a stated check”. A code owner who reads only the issue may still expect the command itself to perform the check at this merge. The PR and living docs disclose the safe intermediate state.

### Observation 3 — Public API after the delta is the zero-argument production entry

SOURCE. `crates/parley-vous/src/lib.rs` re-exports `HostAuthorityContext`, `LocalUserContext`, `NotEstablishedReason`, `TrustedHostConfig`, and `establish_local_user_context`. Delta of `lib.rs` drops `HostIdentity`, `HostContextVerdict`, and `evaluate_host_identity`. `mod.rs` makes `HostIdentity` and `HostContextVerdict` module-private.

Assessment: a T8b2 implementer can tell what to call. This deposition did not execute the function.

### Observation 4 — The fixture README still says the fixtures test the shipped command’s check

SOURCE. `conformance/og/OG-51/host-context/README.md` lines 7–10: “These fixtures specify and test the check that the shipped `parley-vous` command, as its own host, makes”. HC04 is described as an untrusted caller supplying a path via request/cwd/`$HOME`/`$XDG_CONFIG_HOME`.

SOURCE. `crates/parley-vous/src/host_context/tests.rs` module docs: corpus tests exercise private `unix::evaluate` over isolated temporary home trees; the production demonstration lives in `tests/host_context.rs`. For `caller_supplied_decoy_path`, the evaluator writes a decoy tree and then calls `evaluate` with the empty temporary home identity (`tests.rs` lines 235–241). It does not present HOME/XDG/cwd/request channels to `establish_local_user_context()`.

SOURCE. `record.md` now splits “Zero-argument production demonstration” from “Isolated evaluator corpus”.

Assessment: a reader of the README and `cases.json` cannot tell that HC04’s corpus run is an empty-home evaluator case. The record can tell them, if they open it.

### Observation 5 — Several negative fixtures describe OS conditions that the corpus runner simulates by rewriting identity

SOURCE. `cases.json` HC18 `because`: setuid/setgid. HC19: passwd gives no home, no fallback to `$HOME`. HC21: home/config tree owned by a different UID. `tests.rs` HC18 sets `identity.uid` to a different value; HC19 supplies `user_name: None` and `home_dir: None`; HC21 sets `uid` and `euid` to another id without changing file ownership on disk.

Assessment: the fixture `because` lines state the contract. The corpus runner does not produce those OS conditions. A code owner reading only `cases.json` cannot tell that distinction. This deposition did not execute either path.

### Observation 6 — Darwin production tests are conditional; the record reports unconditional `ConfigAbsent`

SOURCE. `tests/host_context.rs` lines 50–61: `production_launch_only_without_host_config_is_not_established` returns without asserting if `passwd_home_config_path().exists()`. Lines 77–90: HC04, when a real `host.json` exists, only asserts that an established context’s sources do not contain a decoy source; it does not require `NotEstablished(ConfigAbsent)`.

SOURCE. `record.md` lines 26–28: Darwin `cargo test -p parley-vous --test host_context` “PASSED (`NotEstablished(ConfigAbsent)`)” for both tests.

Assessment: a maintainer reproducing the Darwin record on a machine that already has the documented `host.json` can see PASSED without the recorded assertion. The test source discloses the skip; `record.md` does not. Whether the author’s Darwin machine had such a file is UNKNOWN. This deposition did not run the tests.

### Observation 7 — The production positive demonstration is ignored by default and is not in CI

SOURCE. `tests/host_context.rs` lines 133–134 and 159–160: production positive and ephemeral negative tests are `#[ignore]`. `scripts/check-host-context-production.sh` requires Linux, root, and a compiled test binary. `.github/workflows/checks.yml` cargo job: `ubuntu-latest`, `cargo test --workspace --all-features --locked`, with no mention of host-context, the ignore flag, or the script.

SOURCE. PR body and `record.md` REPORT a local Linux `rustc 1.100.1` container run of that script, including a positive establish.

Assessment: a code owner cannot tell from CI that the production positive ran. The repository records a claim; this deposition did not verify it. Darwin is a Unix host; the record claims Darwin negatives and a Linux positive, and does not claim a Darwin production positive.

### Observation 8 — `bun run conformance` is not a run of HC01–HC21

SOURCE. `conformance/og/README.md`: the runner finds `fixture.json`. Host-context README: fixtures “are intentionally not named `fixture.json`”. `scripts/og-51-host-context.test.ts` checks JSON shape and that the conformance runner reports zero index problems. `record.md` reports that bun test as “corpus integrity and `bun run conformance` (`problems: 0`, `passed: true`)”. Conformance README: development phase fails only on `index.problem`.

Assessment: a reader who treats “conformance passed” as “the host-context fixtures passed the check” would be wrong. The bun test itself is honest about corpus integrity; the juxtaposition in `record.md` can still mislead.

### Observation 9 — Unique keys are part of the format in some surfaces and absent from the living page

SOURCE. Delta added unique-key rejection in `config.rs`, a regression in `tests.rs`, a sentence in `record.md`, and the PR body’s format bullet. `docs/topics/parley-read/host-context.md` step 6 and the field table mention unknown fields, not duplicate keys. CHANGELOG’s host-context bullet does not mention unique keys. Grep of `host-context.md` for `unique` or `duplicate`: no matches.

Assessment: T8b1 decides the configuration format. The living page is the command documentation of what is checked. An implementer or later operator using that page cannot tell that duplicate keys fail closed.

### Observation 10 — Operator and docs-spine routing

SOURCE. `docs/README.md` routes to the TypeScript parley-read page, whose README does not mention host-context. `core-cli.md` does, under “What is not done”. `docs/topics/parley-read/test-plan.md` has no host-context hit. CHANGELOG and `host-context.md` exist.

Assessment: an operator who starts at the command reference can find the page. An operator who starts at the docs spine’s parley-read entry meets the TypeScript reader, not this check. Current reads are unchanged, so this is a finding-path issue more than a present wrong action.

### Observation 11 — Non-protocol choices and non-goals are stated

SOURCE. `record.md` records format and trust checks as not protocol. `host-context.md` and CHANGELOG say `local-user` is not multi-tenant authorization. Non-Unix returns `unsupported_platform`. Issue exclusions: T8b2 refusals, source selection, CLI argument syntax, authentication.

Assessment: those boundaries are readable.

### Observation 12 — Baseline identity in the record is not the sealed PR base

SOURCE. `record.md` baseline: `origin/main` at `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`. Sealed PR base and merge-base: `b750163d0d185560352795f8d2fdf2c2d7791e2d`.

Assessment: a maintainer rerunning the RED baseline cannot tell from `record.md` whether `5fb06102` is still the intended baseline after later merges. This deposition did not compare those trees.

## Claims

### W-C-1

- Proposition: After this merge, an operator’s current `parley-vous query` / `open` reads do not consult the host authority-context check.
- Asserting source: issue #580 safe intermediate state; PR body; `host-context.md`; `CHANGELOG.md`; `core-cli.md`.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: Observation 1; CLI `main.rs` has no host-context call.
- Reasoning: Multiple audience surfaces agree, and the command source does not call the check.
- Limits: This is source inspection of the command binary’s `main.rs` and docs, not an executed read.

### W-C-2

- Proposition: The sole public production entry is zero-argument `establish_local_user_context()`.
- Asserting source: `lib.rs`, `mod.rs`, `host-context.md`, PR body, `record.md`.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: Observation 3.
- Limits: Behaviour of that function was not executed here.

### W-C-3

- Proposition: HC01–HC21 as run by `cargo test -p parley-vous --lib` exercise the production zero-argument entry against the real passwd home.
- Asserting source: fixture README lines 7–10; older reading of “fixtures and their runs”.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: `tests.rs` module docs and `evaluate(&base_identity(home, ids))` with a temporary home; `record.md` §2.
- Reasoning: The corpus runner injects a fabricated identity whose `home_dir` is a temp path.
- Limits: The private evaluator may still be a useful layout test. That is a different proposition.

### W-C-4

- Proposition: `record.md` reports that Darwin `cargo test --test host_context` proved `NotEstablished(ConfigAbsent)` for launch-only and HC04.
- Asserting source: `record.md` lines 26–28.
- Assessment: SUPPORTED as a report; UNRESOLVED as a historical execution.
- Basis: SOURCE for the written claim; NONE for the original run.
- Evidence: Observation 6.
- Reasoning: The sentences are present. This deposition did not rerun them, and the tests contain skip/weaken branches the record omits.
- Limits: REPORTED execution remains unverified.

### W-C-5

- Proposition: Default CI cargo tests run the production positive demonstration.
- Asserting source: a code owner treating CI green as the #580 demonstration.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: Observation 7; ignored tests; CI workflow text.
- Limits: A future CI log was not inspected. The workflow file at this head does not invoke the script or `--ignored`.

### W-C-6

- Proposition: `bun run conformance` passing shows HC01–HC21 evaluated the host check.
- Asserting source: possible reading of `record.md` line 33.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: Observation 8.
- Limits: The bun test does check corpus shape and index integrity.

### W-C-7

- Proposition: The living host-context page states every format rule this head added for `host-config/1`, including unique keys.
- Asserting source: T8b1 acceptance that the configuration format is decided here and documented.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: Observation 9.
- Limits: `record.md` and the PR body do state unique keys.

### W-C-8

- Proposition: `local-user` is documented here as multi-tenant authorization.
- Asserting source: issue docs obligation; acceptance criterion “local-user is not multi-tenant authorization.”
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: `host-context.md` line 7; CHANGELOG; module docs.
- Limits: Later T8b2 wording was not in scope.

### W-C-9

- Proposition: T8b2 can tell from this PR which typed refusal to emit for each `NotEstablishedReason`.
- Asserting source: possible implementer expectation from “reports the context as not established, so that `local-user` is refused”.
- Assessment: UNRESOLVED as a T8b1 obligation; the mapping is assigned to T8b2 by issue #580.
- Basis: SOURCE
- Evidence: issue out-of-scope list; contracts U2 three refusals.
- Limits: Handoff clarity is noted under limits, not raised as a T8b1 format defect.

## Findings

### W-F-1 — Fixture and conformance surfaces overstate what the corpus run demonstrates

- Related claims/contracts: W-C-3, W-C-6; issue #580 evidence line; RFC 0001 C4 / V1 that a supplied path does not establish context.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: Observations 4, 5, 8; `README.md` of the host-context portion; `cases.json` HC04/HC18/HC19/HC21; `tests.rs`; conformance README `fixture.json` rule.
- Impact: A code owner reading the fixture README, `cases.json`, or a green conformance summary → treats HC01–HC21 as the shipped command’s production check, including caller-supplied path channels and real setuid/passwd/owner conditions → may accept #580’s demonstration on evidence that the corpus runner does not actually present to `establish_local_user_context()`.
- Severity: HIGH. If triggered, the merge-readiness judgment can rest on the wrong demonstration of a security-sensitive host check. Likelihood is not the severity.
- Prevalence: UNKNOWN. Depends which surface the owner opens. `record.md` now distinguishes the two runs.
- Origin: INTRODUCED with the T8b1 fixtures and README; the delta made the production/evaluator split clearer in `record.md` and test module docs, and left the fixture README’s “command makes” wording in place.
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED to a reader of `record.md` and `tests.rs` module docs; UNDISCLOSED on the fixture README and on a bare conformance pass.
- Disposition: INVESTIGATE. The reader ambiguity is established. Whether the production demonstration itself satisfies #580 is for Holmes/Moriarty, not this deposition.
- Decision relevance: #580 requires positive and negative host-context evidence, and requires that a supplied path not count as establishment. Misreading the evidence surface bears on the requested merge decision.
- Next check: Holmes/Moriarty should treat corpus, production tests, ignored tests, and conformance separately, and should not take this deposition as execution.

### W-F-2 — Recorded Darwin production negatives omit the tests’ skip and weaken branches

- Related claims/contracts: W-C-4; issue #580 launch-only and caller-supplied-path negatives.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: Observation 6.
- Impact: A maintainer or code owner reproducing `record.md`’s Darwin “PASSED (`NotEstablished(ConfigAbsent)`)” on a host that already has `<pw_dir>/.config/parley-vous/host.json` → sees the tests pass → may record the same unconditional ConfigAbsent result when the tests did not make that assertion.
- Severity: MODERATE. The wrong action is a false evidence record, bounded to machines that already installed the documented file. The test source itself discloses the branch.
- Prevalence: UNKNOWN. Whether typical developer or CI homes contain `host.json` was not observed.
- Origin: INTRODUCED in the rewritten `tests/host_context.rs` and the new Darwin paragraph of `record.md`.
- Intentionality: UNKNOWN. The skip comment says dedicated ephemeral-user tests cover both states via the Linux script.
- Disclosure: DISCLOSED in test source comments; UNDISCLOSED in `record.md`.
- Disposition: INVESTIGATE
- Decision relevance: The record is part of #580’s “fixtures and their runs.” A reader cannot take the Darwin paragraph as an unconditional production negative.
- Next check: Inspect a Darwin run on a home with and without `host.json`; this deposition did not run it.

### W-F-3 — The only recorded production positive is outside default tests and CI, and the record claims no Darwin production positive

- Related claims/contracts: W-C-5; issue #580 demonstration that the host establishes context independently of the request; “at least one positive fixture, in which the check passes.”
- Status: CONFIRMED as a reader-evidence gap. The reported Linux container run is REPORTED, not verified.
- Basis: SOURCE
- Evidence: Observation 7; HC01/HC02 are evaluator positives (`record.md` §2).
- Impact: A code owner using CI or default `cargo test` → sees green host-context tests without the ignored production positive → may believe the production entry established context, although those commands skip that demonstration. Separately, a Darwin-focused owner cannot find a recorded production positive on Darwin.
- Severity: HIGH. The acceptance bar is a host-established authority context. Mistaking evaluator positives or skipped ignored tests for that demonstration is a serious evidence error. Whether the unexecuted Linux script would pass is UNKNOWN here.
- Prevalence: CI cargo job is Linux-only and does not run the script. Default cargo test skips ignored tests. That is the ordinary maintainer path.
- Origin: INTRODUCED by moving corpus tests into the library and marking production positives `#[ignore]`.
- Intentionality: YES for the ignore, based on the ignore string naming the Linux script. The CI omission’s intent is UNKNOWN.
- Disclosure: DISCLOSED in test ignore strings, script comments, and `record.md` §1. UNDISCLOSED in CI workflow, living `host-context.md`, and CHANGELOG.
- Disposition: INVESTIGATE
- Decision relevance: #580’s owner obligation is a demonstration, not a launch. The requested merge decision depends on whether that demonstration is in hand. This deposition can say the ordinary checks do not show it.
- Next check: Preserve and inspect an actual production-script run; do not treat this finding as that run.

### W-F-4 — Living format documentation omits unique-key rejection added in this delta

- Related claims/contracts: W-C-7; issue #580 “configuration’s format” decided here; docs obligation for what the command checks.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: Observation 9.
- Impact: A T8b2 implementer or, after T8b2, an operator following `host-context.md` → writes or accepts a JSON object with duplicate keys, expecting ordinary last-wins JSON or a successful parse → the check returns `config_malformed`. Until T8b2, current reads do not consult the check, so the operator’s immediate read path does not change.
- Severity: MODERATE. After wiring, a legitimate local user could fail to establish context without being able to tell why from the living page. At this merge the harm is a wrong implementation or later config, not a present read refusal.
- Prevalence: UNKNOWN. Duplicate keys are uncommon in hand-written configs and common as a JSON footgun.
- Origin: INTRODUCED. The delta added the rule to code, tests, record, and PR body, and the living-page delta did not add it.
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED in PR body, `record.md`, and tests; UNDISCLOSED on `host-context.md` and CHANGELOG.
- Disposition: INVESTIGATE
- Decision relevance: T8b1 acceptance includes stating the format. The living page is the durable statement.
- Next check: Confirm parser behaviour if Holmes/Moriarty execute it. This deposition inspected source only.

### W-F-5 — RED baseline commit in the record is not the sealed PR base

- Related claims/contracts: corpus README rule that each fixture is run against a named `origin/main` commit; `record.md` baseline paragraph.
- Status: CONFIRMED as an identity mismatch on the page. Whether `5fb06102` was a correct RED baseline at fixture time is UNKNOWN here.
- Basis: SOURCE
- Evidence: Observation 12.
- Impact: A maintainer rerunning the recorded RED baseline → checks out `5fb06102` or the sealed base `b750163d` → cannot tell which commit the record means after later merges.
- Severity: LOW. The mismatch can confuse a rerun. It does not by itself change current reads.
- Prevalence: The two SHAs are both present in the case materials.
- Origin: UNKNOWN whether later merges made a once-correct baseline stale.
- Intentionality: UNKNOWN
- Disclosure: The record names `5fb06102`. The sealed header names `b750163d`.
- Disposition: FOLLOW_UP
- Decision relevance: Does not by itself decide #580. Noted so a rerun is not assumed to match the sealed base.
- Next check: Compare those two commits’ host-context absence if a later phase needs the RED claim.

## Stateful-code-review coverage from this deposition

This phase ran no attempts. Identity and readiness decisions are in scope for the candidate, but Watson first deposition is a reader assessment.

| Row | Disposition | Reason |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | No polling or retry loop in the changed host check. |
| Saved positive evidence | NOT_EXERCISED | Reader saw no saved-receipt dominance question in T8b1 docs; no probe. |
| Identity, switch, or readiness decisions | NOT_EXERCISED | Reader inspected the documented predicate and public entry; no runtime attempt. |
| CLI and recovery commands | NOT_EXERCISED | Command does not consult the check yet; no recovery command is rendered. |
| Repository conventions | NOT_EXERCISED | Docs and tests were read; native check commands were not run. |

_Table 2. Stateful-review rows as left by this first deposition. NOT_EXERCISED is a coverage limit, not a product verdict._

## What I already knew, and what I did not do

I already knew, from workspace memory, that this repository is specification-first, that OG fixtures are hand-authored, and that ADR 0010 / RFC 0001 gate the first release. I did not use Round 1 findings. I did not open sibling packets. I did not run cargo, bun, docker, or the production script. I did not fetch GitHub comments.

Claimed passes in the PR body and `record.md` stay REPORTED.

## Limits

This deposition cannot certify that the Linux production demonstration passed, that HC01–HC21 pass, or that Darwin production establishment works. It cannot decide merge readiness. It did not inspect live CI. It did not read every file in the worktree. T8b2 wiring, source selection, and refusal mapping are out of scope except as handoff readability.

Unexamined contracts: whether `nix::unistd::User::from_uid` is exactly `getpwuid_r` as the docs say; ancestor-walk edge cases; whether the conformance runner’s development phase would notice a missing host-context portion. Those are verification questions.

## Freeze

Returned as Watson’s first deposition for Round 2 at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`. Later recall must preserve this text unchanged.

I can tell what an operator should do today: nothing, for current reads. I cannot tell, from every acceptance-facing surface, that #580’s production demonstration is the thing that was run.

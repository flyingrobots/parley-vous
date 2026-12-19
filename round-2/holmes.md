# Holmes testimony — PR #663 Round 2

The host check either stands on the operating system's own state, or it does not. This round asked whether the repaired candidate actually demonstrates that.

## Reading and execution basis

| Item | Value |
| --- | --- |
| Role | Holmes, initial inquiry |
| Case | `bs-2026-12-19-parley-vous-pr663-r2` |
| Timestamp | 2026-12-19T07:50:00Z |
| Target | `flyingrobots/parley-vous` PR #663 at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Review basis | `DELTA_ANCESTOR` from `338debe6c6eacec03debf0c58184502c01cd5136` to `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Worktree | `$TMPDIR/…`, read-only; HEAD and tree verified |
| Author overlap | NONE. Investigating agent did not author the candidate |
| Prior exposure | Packet, issue copy, PR body copy, delta, source digests, case header. Round 1 reports, sibling reports, and PR review comments were not read |
| Isolation slip | A later filesystem walk for the pinned Wasm digest listed paths under `$TMPDIR/…`. No sibling testimony was opened or used |
| Login home | `~/.config/parley-vous/host.json` absent before and after. No login-home file was written |
| Subject mutation | `$TMPDIR/…` remained clean at `e4a8d05f`. Scratch clone, cargo targets, and bun artifacts lived under the case directory |

Verified identities:

- HEAD `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`
- tree `9ed353bcfca74893138dc18df58e0ad930948090`
- merge-base with sealed base `b750163d0d185560352795f8d2fdf2c2d7791e2d`
- from_head is an ancestor of HEAD
- all 18 entries in `$TMPDIR/…` matched worktree bytes

Read, among other target files: issue `#580` copy; PR body copy; Round 2 delta; `crates/parley-vous/src/host_context/{mod,unix,config,tests}.rs`; `crates/parley-vous/src/lib.rs`; `crates/parley-vous/tests/host_context.rs`; `crates/parley-vous/src/bin/parley-vous/main.rs`; `scripts/check-host-context-production.sh`; `scripts/og-51-host-context.test.ts`; `conformance/og/OG-51/host-context/*`; `docs/topics/parley-read/host-context.md`; `docs/topics/parley-read/core-cli.md`; `CHANGELOG.md` Unreleased host-context entry; `.github/workflows/checks.yml` cargo and checks jobs; RFC 0001 C4 and contracts U2/V1/W1; `conformance/og/index.jsonl` OG-51 portion.

Author-reported Darwin, Linux, `bun test`, clippy, and check runs remain REPORTED. This testimony treats only this case's preserved executions as EXECUTED.

Evidence root: `$TMPDIR/…`. Manifest: `MANIFEST.json`.

## Claims

### H-C-1 — Sealed candidate identity

- Proposition: The examined worktree is PR #663 at commit `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`, tree `9ed353bcfca74893138dc18df58e0ad930948090`, with merge-base `b750163d0d185560352795f8d2fdf2c2d7791e2d`.
- Asserting source: case header sealed basis
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `git rev-parse HEAD`, `HEAD^{tree}`, `git status --porcelain`, merge-base and ancestor checks
- Reasoning: Live git output matched the sealed head, tree, and merge-base. The worktree was clean.
- Limits: Identity of the bytes examined. Not a merge-readiness decision.

### H-C-2 — Source-digest agreement

- Proposition: The 18 files named in `source-digests.json` match the sealed worktree by SHA-256 and byte size.
- Asserting source: case source-digests
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: digest verification printed `ALL_MATCH`
- Reasoning: Every listed path hashed to the recorded digest and size.
- Limits: Digest agreement is not behavioral correctness.

### H-C-3 — Zero-argument production entry point

- Proposition: `parley_vous::host_context::establish_local_user_context()` takes zero arguments and is the sole public establishment entry point.
- Asserting source: PR body; `docs/topics/parley-read/host-context.md`; `record.md`
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/parley-vous/src/host_context/mod.rs#L227-L250@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`; `repo:crates/parley-vous/src/lib.rs#L27-L31@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`; H-A-9
- Reasoning: The function signature has no parameters. Public re-exports omit `HostIdentity`, `HostContextVerdict`, and `evaluate_host_identity`. An external crate importing those names failed to compile.
- Limits: Zero arguments do not by themselves prove the body ignores process environment. That is H-C-5.

### H-C-4 — Production identity comes from kernel credentials and `passwd`, not the request

- Proposition: On Unix, the production check reads `getuid`/`geteuid`/`getgid`/`getegid` and `getpwuid_r(geteuid())`, and it does not read `$HOME`, `$XDG_CONFIG_HOME`, `$XDG_STATE_HOME`, cwd, CLI arguments, or a caller-supplied path.
- Asserting source: PR body; host-context docs; CHANGELOG
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/parley-vous/src/host_context/unix.rs#L25-L53@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`; grep of `std::env::` in `crates/parley-vous/src/host_context/` found no matches; H-A-3, H-A-4
- Reasoning: `current_host_identity` queries rustix credentials and nix `User::from_uid`. `evaluate` walks `identity.home_dir`. Production tests and the Linux demonstration poisoned HOME/XDG/cwd and, on the negative path, a request-path environment channel; establishment followed the passwd home.
- Limits: Grep is of the host-context module, not of every crate dependency. Production positive demonstration was executed on Linux ephemeral users, not on this Darwin login user.

### H-C-5 — Launch alone does not establish the context

- Proposition: Launching the check with no trusted `<pw_dir>/.config/parley-vous/host.json` reports the context as not established.
- Asserting source: issue #580 acceptance; HC03; PR body
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-3 Darwin `production_launch_only_without_host_config_is_not_established` ok; H-A-4 Linux default test ok and ephemeral-user `production_negative_launch_only_and_hc04_in_ephemeral_user` ok
- Reasoning: On this Darwin host, passwd home is `~` and `host.json` is absent. The zero-argument call returned `NotEstablished(ConfigAbsent)`. The Linux ephemeral negative user likewise returned `ConfigAbsent` on a bare launch.
- Limits: The Darwin default test returns without asserting if `host.json` exists. That did not occur here. See H-F-2.

### H-C-6 — A caller-supplied path does not establish the context

- Proposition: Presenting a valid-looking `host.json` through HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, cwd, or a request-path channel does not establish local-user context when the OS passwd home has no trusted config.
- Asserting source: issue #580; contracts V1; HC04; PR body
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-3 `production_hc04_caller_supplied_path_channels_never_establish_context` ok; H-A-4 ephemeral negative user ran the same HC04 child and passed
- Reasoning: The production test writes a 0700/0600 decoy tree, points HOME/XDG/cwd at it, sets `PARLEY_VOUS_HC04_REQUEST_PATH`, and requires `ConfigAbsent` when the passwd-home config is absent. That oracle held on Darwin and on the Linux ephemeral negative user.
- Limits: The request-path channel is an environment variable naming the decoy file. The shipped command was not invoked with a path argument. T8b1 places argument syntax out of scope. The check takes no path argument, so a command-line path cannot enter it except through host state the function itself reads.

### H-C-7 — Positive zero-argument demonstration

- Proposition: With a trusted `host.json` in a real OS passwd home, zero-argument `establish_local_user_context()` returns `Established` matching kernel euid, passwd name, and the configured sources, even when HOME/XDG/cwd point at a decoy.
- Asserting source: issue #580; PR body; `record.md`
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-4 Linux container, user `pv_pos_1271` uid 1000, test `production_positive_establishes_local_user_context_without_supplied_path` ok
- Reasoning: The demonstration script created an ephemeral passwd user, installed a 0700/0600 config in that user's passwd home, poisoned HOME/XDG/cwd with a decoy, and ran the ignored positive test as that user. The test asserts euid, `pw_name`, sources `/var/log/parley-vous/receipts`, env var `PARLEY_VOUS_RECEIPTS`, and `allow_builtin_discovery == true`. It passed. The decoy names `/decoy-must-never-be-read`, so a HOME-based read would have failed the source assertion or the trust checks.
- Limits: One Linux arm64 container, one ephemeral user, one config. Darwin login-user positive establishment was not executed, because writing `~/.config/parley-vous/host.json` was forbidden. Default `cargo test` skips this test.

### H-C-8 — Isolated evaluator corpus HC01–HC21

- Proposition: The 21 hand-authored fixtures comprise 2 positive and 19 negative cases, and the private Unix evaluator matches every expected status and reason on Darwin and Linux.
- Asserting source: PR body; `cases.json`; `record.md`
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `cases.json` has HC01–HC21; H-A-2 Darwin lib tests 4 passed; H-A-8 Linux lib tests 4 passed
- Reasoning: `og51_host_context_evaluator_corpus_matches_every_hand_authored_case` asserts length 21, 2 positive, 19 negative, and per-case verdicts. Both platforms passed.
- Limits: These tests inject `HostIdentity.home_dir` at a temporary tree. They do not call `establish_local_user_context()`. HC03 and HC04 in this harness are H-C-9.

### H-C-9 — Isolated HC04 does not present the path channels named in the fixture

- Proposition: The isolated evaluator's HC04 setup presents a caller-supplied path through request argument, cwd, `$HOME`, or `$XDG_CONFIG_HOME`.
- Asserting source: `cases.json` HC04 `because`; OG-51 README
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/parley-vous/src/host_context/tests.rs#L235-L241@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`; `cases.json` HC04
- Reasoning: The harness writes a trusted decoy under `tmp/caller-supplied` and then calls `evaluate` with `home_dir` set to a different empty temp home. It never sets HOME, XDG, cwd, or a request path. The case still returns `config_absent` because the injected home has no config. Production HC04, not this fixture harness, presents those channels (H-C-6).
- Limits: This refutes the fixture citation as executed by the unit harness. It does not refute the production HC04 demonstration.

### H-C-10 — Host configuration format is decided here and is not protocol

- Proposition: The trusted host configuration is `parley-vous.host-config/1` at `<pw_dir>/.config/parley-vous/host.json`, strict UTF-8 JSON, not a wire protocol message.
- Asserting source: issue #580; PR body; docs; `record.md`
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `HOST_CONFIG_FORMAT` and `HOST_CONFIG_RELATIVE_PATH` in `mod.rs`; `config.rs` parser; docs table; CHANGELOG
- Reasoning: The implementation and docs record the format, required `format` and `local_user.enabled`, optional identity claims and source/env/discovery fields, 64 KiB cap, and `deny_unknown_fields`. No schema under `schemas/` was added in the PR file list versus base.
- Limits: Format correctness of every edge is not exhaustively executed here. Duplicate-key and arbitrary-precision cases were executed in lib tests.

### H-C-11 — Duplicate keys and `serde_json::Value` round-trip are rejected or avoided

- Proposition: Host-config parsing rejects duplicate object keys at every nesting level and deserializes typed fields from the original JSON text rather than from `serde_json::Value`.
- Asserting source: Round 2 delta; `record.md`; `config.rs` comments
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/parley-vous/src/host_context/config.rs#L208-L239@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`; H-A-2 `duplicate_keys_private_number_object_and_invalid_fields_are_rejected` ok
- Reasoning: Pass 1 walks the raw text with a unique-key visitor and extracts `format`. Pass 2 uses `serde_json::from_str` into `RawHostConfig`. The unit test rejects duplicate `enabled` and `format` keys and a `$serde_json::private::Number` uid object. `Cargo.toml` enables `serde_json` `arbitrary_precision`.
- Limits: Visitor completeness for every JSON token class was not separately fuzzed. Valid configs with numeric `uid` succeeded in the Linux positive demonstration.

### H-C-12 — Unix trust-check policy as stated

- Proposition: The Unix check rejects setuid/setgid, walks ancestors from `/` with `O_NOFOLLOW`, requires owner-only `.config/parley-vous` and `host.json`, and opens `host.json` with `O_NOFOLLOW | O_NONBLOCK` then `fstat` for regular file, euid owner, `mode & 0o077 == 0`, `nlink == 1`, and size <= 64 KiB.
- Asserting source: PR body; docs; `record.md`
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `unix.rs` `current_host_identity`, `open_trusted_home`, `open_private_owned_subdir`, `read_trusted_config_file`; HC05–HC12, HC18, HC21 in H-A-2/H-A-8
- Reasoning: Source matches the stated sequence. Isolated fixtures for world-readable/group-writable file, non-private directory, group-writable ancestor, file and directory symlinks, hard link, directory-as-file, privilege-escalated identity, and owner mismatch all passed on Darwin and Linux.
- Limits: Production `establish_local_user_context()` was not executed under a real setuid binary. HC18 forges `uid != euid` on an injected identity. Ancestor symlink handling for Darwin `/var` was exercised only insofar as tempfile homes and the login-user launch-only path succeeded far enough to return `ConfigAbsent`.

### H-C-13 — Non-Unix platforms report not established

- Proposition: Platforms with no OS-verified host check report `NotEstablished(UnsupportedPlatform)`.
- Asserting source: PR body; docs; `mod.rs`
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:crates/parley-vous/src/host_context/mod.rs#L246-L249@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`
- Reasoning: The `cfg(not(unix))` branch returns `UnsupportedPlatform` unconditionally.
- Limits: Not EXECUTED. `cargo check -p parley-vous --target wasm32-unknown-unknown` failed in `getrandom` before this crate's host-context module was compiled (H-A-10). `parley-vous-wasm` does not contain `host_context`. The docs' "including WebAssembly" sentence is therefore a source claim about the native crate's non-Unix cfg, not an executed Wasm demonstration.

### H-C-14 — Safe intermediate state: nothing consults the check

- Proposition: The check exists and nothing consults it yet; reads behave as before until T8b2.
- Asserting source: issue #580 safe intermediate state; PR body; core-cli docs
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: grep of `establish_local_user_context` / `host_context` found production callers only in the host-context module, lib re-exports, and tests; CLI `main.rs` does not import it; H-A-6 CLI tests 17+11 passed
- Reasoning: The command's query/open path is unchanged by this crate's production sources. Existing CLI tests passed on Darwin.
- Limits: "Reads behave as before" was checked by the existing CLI tests in this crate, not by a full historical comparison with `main`. Full `bun test` of the TypeScript reader was not validly executed (H-C-20).

### H-C-15 — The shipped command has a stated check

- Proposition: The task states what the shipped command, as its own host, checks to establish the local user's context.
- Asserting source: issue #580 acceptance
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `docs/topics/parley-read/host-context.md`; `core-cli.md` lines 81; CHANGELOG Unreleased
- Reasoning: The command documentation points at the host-context statement. The statement names the zero-argument library check, Unix steps, and non-Unix `unsupported_platform`. Round 2 docs now say T8b1 defines and verifies the check and T8b2 wires read entry points.
- Limits: The command binary does not invoke the check. That is the recorded safe intermediate state, not an unstated omission.

### H-C-16 — `local-user` is not described as multi-tenant authorization

- Proposition: Shipped text added by this change does not describe `local-user` as multi-tenant authorization.
- Asserting source: issue #580 docs/changelog; contracts V1
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: host-context docs; CHANGELOG entry; `mod.rs` module docs; core-cli mention
- Reasoning: Each of those texts states that `local-user` is not multi-tenant authorization.
- Limits: T16 inventory of every shipped sentence is outside this task's examined files.

### H-C-17 — Unusable context is returned as not established

- Proposition: If a usable host authority context cannot be established, that result is returned at once.
- Asserting source: issue #580 acceptance, owner's ruling 2026-12-09
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED, INFERENCE
- Evidence: H-C-5, H-C-7, H-C-13
- Reasoning: The ruling is a process obligation on T8b1: do not proceed as if a usable context exists when it cannot be established. On Unix, this case established a usable context for an ephemeral Linux user and returned `ConfigAbsent` when none existed. The function returns `NotEstablished` immediately on failure, with no fallback to HOME or launch. Non-Unix returns `UnsupportedPlatform` in source.
- Limits: "At once" was not timed. Dependent tasks T8b2 and later were not run.

### H-C-18 — Evidence fixtures exist as a named OG-51 portion

- Proposition: Positive and negative host-context fixtures are written as a named part in the OG-51 directory, whose row is T8b2's.
- Asserting source: issue #580 scope
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `conformance/og/index.jsonl` OG-51 portion `host-context fixtures` owned by T8b1; `cases.json`; H-A-7 bun OG-51 tests passed, including `bun run conformance` problems 0
- Reasoning: The index, directory, cases, and corpus-integrity tests are present. Conformance runner reported zero index problems.
- Limits: Fixture `because` citations were checked for presence, not re-derived line by line against every RFC sentence. HC04 citation versus harness is H-C-9.

### H-C-19 — First commit is fixtures-first RED

- Proposition: Commit `f2339660` added the hand-authored host-context corpus before the implementation commit.
- Asserting source: PR body
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `git log` on the candidate: `f2339660 test(og-51): add hand-authored host-context fixtures...` then `bd6e8e48 feat(host-context): implement...`
- Reasoning: History order matches the fixtures-first claim.
- Limits: RED execution of `f2339660` against `origin/main` `5fb06102` is recorded in `record.md` and was not re-executed in this case.

### H-C-20 — Author's full `bun test` claim

- Proposition: `bun test` passes on this candidate.
- Asserting source: PR body test plan
- Assessment: UNRESOLVED
- Basis: REPORTED, EXECUTED
- Evidence: H-A-11 first `bun test` exit 1 with 512 failures; 944 occurrences of `The bundled module is missing or unreadable.`; H-A-13 pack-core refused a locally built Wasm whose SHA-256 `55b01056...` differs from pinned `80884d75...`; no local file matching the pin was found
- Reasoning: The first run lacked the bundled `packages/parley-vous/core/parley-vous.wasm`. That is failed setup, not diagnostic RED. A scratch rebuild produced a Wasm that the package identity pin rejected. CI stages a prebuilt module. The author's passing `bun test` remains REPORTED.
- Limits: OG-51 host-context bun tests did pass inside the failed full run and in the focused H-A-7 run. `bun run check` and `bun run typecheck` passed (H-A-12).

### H-C-21 — Author's Darwin cargo and Linux demonstration claims

- Proposition: `cargo fmt --all --check`, `cargo test -p parley-vous --all-features --locked`, Darwin host-context tests, and the Linux production demonstration pass as the PR and `record.md` state.
- Asserting source: PR body; `record.md`
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-1 fmt exit 0; H-A-6 crate tests exit 0; H-A-3 Darwin host-context 2 passed 2 ignored; H-A-4 Linux demonstration passed
- Reasoning: This case independently reproduced those commands on the sealed head. The author's earlier runs remain REPORTED; these results are this case's executions.
- Limits: Workspace clippy and `cargo test --workspace` were not run. Clippy was run for `-p parley-vous --all-targets --all-features` and exited 0.

### H-C-22 — Default CI cargo test does not run the positive production demonstration

- Proposition: CI `cargo test --workspace --all-features --locked` executes the positive zero-argument production demonstration.
- Asserting source: implied by PR test plan and by ignored-test comments pointing at the production script
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: `checks.yml` cargo job runs `cargo test --workspace --all-features --locked` and does not invoke `scripts/check-host-context-production.sh`; H-A-3 and H-A-4 default runs skipped the two `#[ignore]` tests
- Reasoning: The positive test and the ephemeral negative test are ignored unless `--ignored` is passed. The production script is absent from workflow files. Default test runs therefore skip the only positive `establish_local_user_context()` demonstration.
- Limits: This is a verification-coverage fact. It does not show that the demonstration itself fails. H-C-7 executed it outside CI.

### H-C-23 — Round 2 repair closed public identity injection

- Proposition: External callers can no longer supply a `HostIdentity` or call `evaluate_host_identity` to mint or evaluate authority.
- Asserting source: Round 2 delta `mod.rs` / `lib.rs`
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `HostIdentity` and `HostContextVerdict` are `pub(super)`; `evaluate_host_identity` was removed; H-A-9 compile failure `E0432`
- Reasoning: The public surface now exports the result types and the zero-argument function only.
- Limits: In-module tests still construct `HostIdentity`. That is intentional for the isolated corpus.

### H-C-24 — Configuration trust-check choices are recorded

- Proposition: The PR records the two non-protocol choices: configuration format and filesystem trust checks.
- Asserting source: issue #580 Definition of Done
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: PR body "Non-protocol decisions"; `record.md`; `docs/topics/parley-read/host-context.md`
- Reasoning: All three places state the path, format, and Unix trust checks, and state that they are not protocol.
- Limits: Completeness of every documented mode bit versus code is covered by H-C-12 for the inspected statements.

## Findings

### H-F-1 — Default CI cargo test skips the positive production demonstration

- Related claims/contracts: H-C-7, H-C-22; issue #580 demonstration of a host-established context
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:.github/workflows/checks.yml#L264-L272@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`; ignored attributes in `tests/host_context.rs`; H-A-3, H-A-4 default runs
- Impact: merge of a candidate whose `current_host_identity` / production positive path is broken → maintainers and T8b2 implementers relying on CI cargo test → the only positive zero-argument demonstration would not run, while isolated evaluator tests with injected homes could still pass
- Severity: LOW. The in-tree script can demonstrate the positive path, and this case executed it. The impairment is CI coverage of that demonstration, not a demonstrated failure of the check
- Prevalence: every default `cargo test` and the current cargo CI job
- Origin: INTRODUCED
- Intentionality: YES. The tests are explicitly `#[ignore]` and the script comments say Linux root is required
- Disclosure: DISCLOSED to readers of the test ignore strings, script, and `record.md`. Not disclosed as a CI step
- Disposition: FOLLOW_UP
- Decision relevance: #580 requires the task to demonstrate the context, not that CI run the demonstration. This finding does not by itself fail the executed demonstration
- Next check: add the production script to the Linux cargo job, or run `--ignored` under ephemeral users in CI

### H-F-2 — Default launch-only and HC04 tests weaken when passwd-home `host.json` exists

- Related claims/contracts: H-C-5, H-C-6
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: `repo:crates/parley-vous/tests/host_context.rs#L50-L91@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`
- Impact: developer or CI host that already has `<pw_dir>/.config/parley-vous/host.json` → default `cargo test` → launch-only returns without asserting `ConfigAbsent`; HC04 child accepts any `Established` whose sources omit the decoy sentinel, and accepts `NotEstablished` for reasons other than `ConfigAbsent`
- Severity: LOW. On this Darwin host and the Linux container root, `host.json` was absent and the strict assertions ran. The ignored ephemeral negative test covers the absent-config case when the script is run
- Prevalence: UNKNOWN for developer machines; this examination's hosts were absent
- Origin: INTRODUCED
- Intentionality: YES. Comments say the assertions run only when the host user has not installed `host.json`
- Disclosure: DISCLOSED in the test comments
- Disposition: FOLLOW_UP
- Decision relevance: does not refute the executed launch-only and HC04 demonstrations on hosts without `host.json`
- Next check: keep a strict oracle when `host.json` exists, for example requiring that established sources never include the decoy and that a missing passwd-home file still yields `ConfigAbsent` under an ephemeral user in CI

### H-F-3 — Isolated HC04 harness does not present the channels named in the fixture

- Related claims/contracts: H-C-8, H-C-9; HC04 `because`
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `cases.json` HC04; `tests.rs` `caller_supplied_decoy_path` arm
- Impact: T8b2 implementers treating the isolated HC04 harness as proof that HOME/XDG/cwd/request channels were presented → they would over-read the unit test → the production HC04 test is the actual channel demonstration
- Severity: LOW. Production HC04 was executed and passed. The fixture file still specifies the negative expectation `config_absent`
- Prevalence: every isolated corpus run
- Origin: INTRODUCED
- Intentionality: UNKNOWN. The harness comment says production demonstration lives in `tests/host_context.rs`
- Disclosure: UNDISCLOSED in `cases.json`; the unit-test module comment distinguishes evaluator tests from production demonstration
- Disposition: FOLLOW_UP
- Decision relevance: #580 evidence includes the fixtures; the production tests, not the isolated HC04 setup, demonstrate caller-supplied path channels against the zero-argument entry point
- Next check: either present the named channels in the HC04 harness or narrow the fixture `because` to what the isolated evaluator actually does

No CONFIRMED CRITICAL or HIGH finding is raised. No product failure of the zero-argument check was observed in the executed positive, launch-only, or HC04 demonstrations.

## Attempts

### H-A-1 — Darwin `cargo fmt --all --check`

- Hypothesis: changed Rust is formatted
- Attacked contract: repository fmt gate
- Method: `cargo fmt --all --check` in `$TMPDIR/…` with case cargo target
- Outcome: NOT_REPRODUCED (fmt clean)
- Finding IDs: none
- Artifacts: `evidence/holmes/01-darwin-fmt.txt`
- Limits: formatting only

### H-A-2 — Darwin lib host-context tests

- Hypothesis: isolated corpus and JSON regressions pass
- Attacked contract: HC01–HC21 evaluator; duplicate keys; size limits
- Method: `cargo test -p parley-vous --lib --all-features --locked`
- Outcome: NOT_REPRODUCED. 4 passed
- Artifacts: `02-darwin-lib-test.txt`
- Limits: injected identity, not production passwd lookup
- Exercised sequence: temp homes, fixture modes, evaluate
- Asserted property: corpus verdicts and named regressions
- Witness: command above
- Untested boundary: production entry point

### H-A-3 — Darwin production host-context tests

- Hypothesis: launch-only and HC04 fail closed on the login user without `host.json`
- Attacked contract: #580 launch and caller-supplied path
- Method: `cargo test -p parley-vous --test host_context --all-features --locked -- --nocapture`
- Outcome: NOT_REPRODUCED. 2 passed, 2 ignored
- Artifacts: `03-darwin-host-context-test.txt`, `04-darwin-passwd-home-modes.txt`
- Limits: positive path ignored; login `host.json` absent
- Exercised sequence: zero-argument call; HC04 child with poisoned HOME/XDG/cwd/request-path
- Asserted property: `ConfigAbsent`
- Witness: command above
- Untested boundary: Darwin positive establishment

### H-A-4 — Linux production demonstration

- Hypothesis: ephemeral passwd users demonstrate positive establishment and launch-only/HC04 refusal
- Attacked contract: #580 demonstration
- Method: inspect script; `docker run --rm -v $TMPDIR/… -v .../05-linux-production-demo.sh:/demo.sh:ro -w /src -e CARGO_TARGET_DIR=$TMPDIR/… df62ac7989cb bash /demo.sh`
- Setup: image `sha256:df62ac7989cb1de3fe91497ed50fdb5148534baafcb75bdabef0a5f7b965f7a2`, Linux arm64, root, rustc 1.100.1; source read-only; container writes ephemeral; network used for crates.io and rustup component sync; no login-home mount
- Outcome: NOT_REPRODUCED of any failure. Positive test ok; negative launch-only+HC04 ok
- Artifacts: `05-linux-production-demo.{sh,meta,stdout,stderr}.txt`
- Limits: one container, one pair of ephemeral users; script decoy for the positive wrapper is 0755/0644, while the positive oracle checks sources from the real passwd-home config
- Exercised sequence: build test binary; default tests; `scripts/check-host-context-production.sh`
- Asserted property: Established with expected sources under poisoned env; ConfigAbsent without passwd-home config
- Witness: stdout transcript
- Untested boundary: Darwin positive; command-line path argument; setuid production process

### H-A-5 — Darwin clippy of `parley-vous`

- Hypothesis: crate clippy with `-D warnings` passes
- Method: `cargo clippy -p parley-vous --all-targets --all-features --locked -- -D warnings`
- Outcome: NOT_REPRODUCED. exit 0
- Artifacts: `06-darwin-clippy.txt`
- Limits: not `--workspace`

### H-A-6 — Darwin `cargo test -p parley-vous`

- Hypothesis: crate tests pass, including CLI reads
- Method: `cargo test -p parley-vous --all-features --locked`
- Outcome: NOT_REPRODUCED. exit 0; host-context integration 2 passed 2 ignored
- Artifacts: `07-darwin-crate-test.txt`
- Limits: ignored production positive/negative skipped

### H-A-7 — OG-51 bun corpus tests

- Hypothesis: corpus integrity and conformance index hold
- Method: `bun test scripts/og-51-host-context.test.ts`
- Outcome: NOT_REPRODUCED. 2 pass
- Artifacts: `08-bun-og51.txt`
- Limits: does not execute the Rust check

### H-A-8 — Linux lib corpus tests

- Hypothesis: isolated corpus also passes on Linux temp homes
- Method: Docker, same image, `cargo test -p parley-vous --lib --all-features --locked`
- Outcome: NOT_REPRODUCED. 4 passed
- Artifacts: `09-linux-lib-tests.*`
- Limits: evaluator, not production entry

### H-A-9 — Public API compile-fail probe

- Hypothesis: `evaluate_host_identity` and `HostIdentity` are not public
- Method: external crate importing those names
- Outcome: NOT_REPRODUCED of public identity injection. Compile failed `E0432`
- Artifacts: `10-public-api-probe.rs`, `10-public-api-probe.txt`
- Limits: probe crate resolved newer transitive crates than the workspace lock because it was unlocked after `--locked` refused a missing lockfile

### H-A-10 — wasm32 check of `parley-vous`

- Hypothesis: native crate compiles for wasm32 and the non-Unix branch is reachable
- Method: `cargo check -p parley-vous --target wasm32-unknown-unknown --locked`
- Outcome: BLOCKED. `getrandom` compile_error before host-context was checked
- Artifacts: `11-wasm32-check.txt`
- Limits: UnsupportedPlatform remains SOURCE-only

### H-A-11 — Full `bun test` without staged Wasm

- Hypothesis: repository bun gate passes
- Method: `bun test` in `$TMPDIR/…`
- Outcome: BLOCKED as a product oracle. Exit 1, 512 fail, missing bundled module
- Artifacts: `12-bun-test.txt`, `12c-bun-fail-reason.txt`
- Limits: failed setup. OG-51 tests inside that run passed

### H-A-12 — `bun run check` and `bun run typecheck`

- Hypothesis: example checker and TypeScript gate pass
- Method: those commands in `$TMPDIR/…`
- Outcome: NOT_REPRODUCED of failure. both exit 0
- Artifacts: `13-bun-check.txt`, `14-bun-typecheck.txt`
- Limits: check does not execute host-context Rust

### H-A-13 — Scratch bun setup with rebuilt Wasm

- Hypothesis: a local Wasm build can be packed for a valid full `bun test`
- Method: scratch clone; `bun install --frozen-lockfile`; wasm build; `pack-core.ts --npm`; native filesystem build
- Outcome: BLOCKED. pack-core: bundled module differs from package SHA-256. Native addon built. Full bun test not re-run
- Artifacts: `15-bun-setup.txt`, `15b-wasm-pin.txt`
- Limits: pinned CI Wasm bytes were not available locally

## Stateful coverage matrix

| Row | Status | Attempts | Asserted property | Outcome | Material untested cases |
| --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | host check is not a poll/retry loop | N/A | none |
| Saved positive evidence | INAPPLICABLE | none | no saved receipt/revocation lifecycle in T8b1 | N/A | T8b2 refusal after a later config change is out of scope |
| Identity, switch, or readiness decisions | EXERCISED | H-A-3, H-A-4, H-A-9 | zero-argument production check uses kernel/passwd state; public API cannot inject identity; launch and caller path channels do not establish; positive path establishes from passwd home | NOT_REPRODUCED of a contract break | real setuid process; Darwin login-user positive path; Wasm execution of UnsupportedPlatform; incomplete-read interruption of open/fstat |
| CLI and recovery commands | EXERCISED | H-A-6 | command does not yet consult the check; CLI tests still pass | NOT_REPRODUCED of a CLI regression in this crate | T8b2 wiring; recovery wording |
| Repository conventions | EXERCISED | H-A-1, H-A-5, H-A-7, H-A-12 | fmt, crate clippy, OG-51 bun tests, example check, typecheck | NOT_REPRODUCED of those failures | workspace clippy; full `bun test` with pinned Wasm; `generate:check` |

## Coverage limits

- Round 1 testimony and PR review comments were excluded by instruction.
- Darwin positive establishment was not executed; writing login `host.json` was forbidden.
- Non-Unix `UnsupportedPlatform` was not executed.
- Production setuid/setgid was not executed.
- Workspace `cargo clippy` and `cargo test --workspace` were not run.
- Full `bun test` is UNRESOLVED: first run lacked the bundled Wasm; local rebuild did not match the package pin.
- `bun run generate:check` was not run.
- Author historical RED at `f2339660` was not re-executed.
- Finite Linux demonstration does not establish every Unix distribution or every ancestor layout.
- T8b2 read refusal, source selection, and command argument syntax are out of scope.
- This testimony does not issue the merge decision.

## Next checks

1. Re-run full `bun test` with the CI-pinned Wasm module and native addons.
2. Run workspace clippy as CI does.
3. Optionally add the production demonstration script to the Linux cargo job so the positive path is not ignore-only.

The count of passing demonstrations is not the whole of the contract. The useful fact is narrower: on this head, the zero-argument check established a real passwd-home context, and it refused both a bare launch and a caller-supplied path.

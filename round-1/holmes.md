# Holmes — verification

Role: Holmes. Case: `bs-2026-12-19-parley-vous-pr663-r1`.
Head: `bd6e8e480a8ac4806fbe2afe1b9a5d8d5478dbd8`. Tree: `735ee2617a0e82691ae4ac5ff10318d26b2995be`.
Basis: sequential pass after Watson's first deposition. I inspected source, fixtures, docs, issue #580, RFC 0001 C4 and contracts U2/V1/W1, and I executed the crate tests named below. I did not author the target.

## Reading and execution

Read: `crates/parley-vous/src/host_context/{mod,config,unix}.rs`, `lib.rs`, `tests/host_context.rs`, command `main.rs`, fixtures, `host-context.md`, `CHANGELOG.md`, `record.md`, `scripts/og-51-host-context.test.ts`, `scripts/conformance.ts` runner contract.

Executed, worktree read-only, `CARGO_TARGET_DIR=$TMPDIR/…`:

- `cargo test -p parley-vous --test host_context --all-features --locked` — 5 passed.
- `cargo test -p parley-vous --all-features --locked` — cli 17, filesystem 8, host_context 5, native 5, all ok.
- `cargo clippy -p parley-vous --all-targets --all-features --locked -- -D warnings` — exit 0.
- `bun test scripts/og-51-host-context.test.ts` — 2 passed.
- `bun run conformance -- --phase development` — `problems: 0`, `passed: true`, OG-51 host-context portion `state: absent`. OG-06 ts-reader `failing` with "The bundled module is missing or unreadable" is outside this PR's diff.

GitHub `cargo` check was still pending when last observed. Author GREEN comment is REPORTED, not re-counted as my execution except where I reran the same commands.

## Claims

**H-C-1.** `establish_local_user_context` takes no request, argument, cwd or environment inputs.
Assessment: SUPPORTED. Basis: SOURCE. `mod.rs` lines 234-257 call `unix::current_host_identity` then `unix::evaluate`. `current_host_identity` uses `getuid`/`geteuid`/`getgid`/`getegid` and `nix::unistd::User::from_uid`, which wraps `getpwuid_r`. Limits: I did not audit every nix/libc path beyond that wrapper.

**H-C-2.** The production check, on this host, does not follow a spoofed `$HOME`, `$XDG_CONFIG_HOME` or cwd that holds a valid decoy `host.json`.
Assessment: SUPPORTED. Basis: EXECUTED. Probe `establish` with real env and with decoy env both printed `not_established config_absent`. The login passwd home has no `.config/parley-vous`. If HOME or cwd were consulted, the decoy tree would have established. Limits: one host, one decoy layout.

**H-C-3.** The shipped `parley-vous` command consults the host check.
Assessment: REFUTED for present behaviour, and DISCLOSED. Basis: SOURCE. `main.rs` never imports `host_context`. `host-context.md`, `core-cli.md` and CHANGELOG say wiring is T8b2. Safe intermediate state of #580 is preserved.

**H-C-4.** Issue #580's demonstration obligation is met by the 21 fixtures.
Assessment: REFUTED as executed. Basis: SOURCE + EXECUTED tests. `og51_host_context_corpus_matches_every_hand_authored_case` builds a temporary home and calls `evaluate_host_identity(&base_identity(home, ids))`. `base_identity` sets `home_dir` to that temporary path. The owner obligation says launching is not the demonstration and neither is supplying a path. The production function is called only from `production_entry_point_ignores_env_and_cwd_decoys`, which treats `NotEstablished(_)` as success.

**H-C-5.** HC04, as executed, is the negative case of an untrusted caller supplying a path via request, cwd, `$HOME` or `$XDG_CONFIG_HOME`.
Assessment: REFUTED. Basis: SOURCE. `caller_supplied_decoy_path` writes a decoy tree under the temp dir, then evaluates the empty temp `home`. It never sets HOME, cwd or a request path on the production function. The fixture `because` names those channels.

**H-C-6.** Non-Unix reports not established.
Assessment: SUPPORTED. Basis: SOURCE. `#[cfg(not(unix))]` returns `UnsupportedPlatform`. Not executed on a non-Unix target in this case.

**H-C-7.** Trust checks match the stated non-protocol rules for the layouts I executed: world-readable `host.json` fails; group-writable home fails; `.config` symlink fails; launch-only fails.
Assessment: SUPPORTED for those layouts. Basis: EXECUTED probes and the passing corpus test. Limits: not every ancestor and ACL case.

**H-C-8.** `LocalUserContext` has no public constructor; only the production function mints it.
Assessment: SUPPORTED. Basis: SOURCE. `evaluate_host_identity` returns `HostContextVerdict`, not `LocalUserContext`.

**H-C-9.** `evaluate_host_identity` is a public API that accepts a supplied identity, including `home_dir`, and can return `Established`.
Assessment: SUPPORTED. Basis: SOURCE + EXECUTED. Probe `eval-decoy` printed `established sources=["$TMPDIR/…"]`.

**H-C-10.** Duplicate JSON keys are rejected.
Assessment: REFUTED. Basis: EXECUTED. Payload `{"enabled":false,"enabled":true}` established. `serde_json` object maps keep one value; last write wins in this probe.

**H-C-11.** The conformance runner executes HC01–HC21.
Assessment: REFUTED. Basis: EXECUTED. Development run: OG-51 portion `host-context fixtures` `state: absent`, because the runner scores `fixture.json` and this portion ships `cases.json`. README discloses that naming. The Rust integration test is the executor.

**H-C-12.** Fixtures-first: first commit added corpus files and no `host_context` implementation.
Assessment: SUPPORTED. Basis: SOURCE. `f2339660` adds eight corpus files only. The failing runner was added with the implementation commit, not as a red test commit.

**H-C-13.** CHANGELOG Unreleased and command documentation exist, and they say `local-user` is not multi-tenant authorization.
Assessment: SUPPORTED. Basis: SOURCE.

**H-C-14.** A usable production establishment can succeed on this host when `host.json` is correctly installed.
Assessment: UNRESOLVED. Basis: NONE for the positive production path. I did not write into the login home. Evaluate-path positives passed. Composition `establish = evaluate(current_host_identity())` is SOURCE-supported.

## Findings

**H-F-1.** Demonstration uses a supplied home path.
Status CONFIRMED. The corpus runner supplies `home_dir` to `evaluate_host_identity`. #580 says supplying a path is not the demonstration. Impact: owner and T8b2 may treat T8b1 as demonstrated when the production zero-argument check has no positive establishment witness. Severity HIGH. Origin INTRODUCED. Disposition REQUIRED_REPAIR.

**H-F-2.** HC04 does not exercise the caller-supplied-path channels named in the fixture.
Status CONFIRMED. Severity MODERATE. Disposition REQUIRED_REPAIR.

**H-F-3.** Public evaluator accepts a supplied identity.
Status CONFIRMED. Does not mint `LocalUserContext`. Severity MODERATE. Disposition FOLLOW_UP.

**H-F-4.** Duplicate `enabled` keys can establish after a leading `false`.
Status CONFIRMED. Host-owned file. Severity LOW. Disposition FOLLOW_UP.

**H-F-5.** Conformance runner leaves the host-context portion absent.
Status CONFIRMED, DISCLOSED in the portion README. Severity INFORMATIONAL for T8b1 because T17 owns additional adapter kinds. Disposition FOLLOW_UP.

## Coverage limits

Positive `establish_local_user_context()` was not executed: that would require writing a trusted `host.json` into the login home. Non-Unix, Linux, setuid binaries, macOS ACLs, and TOCTOU during the ancestor walk were not executed. GitHub `cargo` remained pending. Sequential, not fresh, inquiry.

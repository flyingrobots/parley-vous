# Moriarty testimony — PR #663 Round 2, T8b1 host authority context

One selected hinge held under a real passwd user: the zero-argument check established `local-user` from the ephemeral user’s own trusted `host.json` while `$HOME`, XDG variables, and `cwd` pointed at a decoy. The same campaign did not find a request, path, or environment channel that minted the context. What remains weaker than the prosecution’s loudest exhibits is the merge gate: CI still never runs that positive demonstration, and the OG-51 positives that CI does run are supplied a home path.

This paper is testimony only. It issues no case verdict and no Repair Menu.

## Case particulars

| Field | Value |
| --- | --- |
| Case | `bs-2026-12-19-parley-vous-pr663-r2` |
| Role | Moriarty, initial inquiry, Round 2 |
| Timestamp | 2026-12-19T07:46:35Z |
| Target | `flyingrobots/parley-vous` PR #663 at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Worktree | `$TMPDIR/…`, verified `HEAD` and tree `9ed353bcfca74893138dc18df58e0ad930948090`; porcelain empty before and after |
| Review basis | `DELTA_ANCESTOR` from `338debe6c6eacec03debf0c58184502c01cd5136` to `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Requested decision | Whether this head meets issue #580 / T8b1 and is ready to merge |
| Author overlap | NONE. Investigating agent did not author the candidate |
| Separation | Sibling reports, Round 1 testimony, `baker-street/pr-663`, and PR review comments were not read |
| Write location | `$TMPDIR/…` and `$TMPDIR/…` |

Issue copy: `$TMPDIR/…`. PR body copy: `$TMPDIR/…`. Delta: `$TMPDIR/…`. Packet source digests matched all 18 listed worktree files.

## What was read, run, and already known

Read: the Moriarty packet; header; issue and PR copies; delta; sealed worktree sources for `host_context`, the production script, OG-51 host-context fixtures, host-context docs, CLI entry, changelog, and `.github/workflows/checks.yml`; RFC 0001 C4 and contracts U2/V1/W1; applicable memory notes on architecture, fixtures, ADR 0010, and the task plan.

Already known, then rechecked live: the repository is specification-first; T8b1 is the host-context half of T8b; T8b2 owns read refusal.

Not read: Round 1 reports, sibling testimony, PR review comments, `https://github.com/flyingrobots/parley-vous/tree/baker-street/pr-663`.

Not run: full `bun test`, `bun run check`, `bun run typecheck`, `cargo fmt`, wasm32 builds, live setuid/setgid, Darwin production positive, NSS/LDAP compromise, macOS ACLs, T8b2 wiring.

Login-home `host.json` was absent before and after. No file was written under `~/.config/parley-vous/`. The worktree was not edited.

## Execution and isolation basis

Darwin probes used rustup 1.100.1, `CARGO_HOME=$TMPDIR/…` cloned from the login cargo registry, and `CARGO_TARGET_DIR=$TMPDIR/…`. Cargo was kept off the login home.

Linux probes used image `df62ac7989cb` (`sha256:df62ac7989cb1de3fe91497ed50fdb5148534baafcb75bdabef0a5f7b965f7a2`, `linux/arm64`, rustc 1.100.1). Worktree mounted read-only at `$TMPDIR/…`. Case directory mounted read-write. `--network none`, `--memory 4g`, `--cpus 4` unless noted. Containers were `--rm`. No login-home mount. Network to crates.io or rust-lang.org was not used after the first failed rustup sync.

The production script was inspected before execution. It creates Linux passwd users, writes only those users’ homes, copies the test binary into a 0755 stage directory, and removes the users on exit. It requires root and Linux. Running it as container root is EXECUTED with weak isolation: the container is not a sandbox, but the worktree was read-only and the login home was not mounted.

Resource snapshot: host free space stayed above 50 GiB. Darwin target ~1.19 GB, Linux target ~0.88 GB. No leftover `pv_*` users on the host. No leftover Moriarty containers.

## Ranked failure modes

1. Identity/readiness: can launch, `$HOME`, or a supplied path establish the context?
2. Request/path/env independence of the production entry point.
3. Trust-path bypass: symlink, hard link, permissions, ancestor, owner, setuid.
4. JSON decoding: duplicate keys, `arbitrary_precision`, last-wins `Value`.
5. Demonstration gaps: evaluator positives versus zero-argument production positives.
6. CI versus claimed demonstration.
7. Public API escape hatches.

The strongest consequential claim is #580’s demonstration rule: launching is not the demonstration, and supplying a path is not the demonstration.

## Claims

### M-C-1 — The host establishes local-user context independently of the request

- Proposition: `establish_local_user_context()` takes nothing from a read request, CLI argument, `cwd`, `$HOME`, `$XDG_CONFIG_HOME`, or `$XDG_STATE_HOME`, and resolves the home from `getpwuid_r(geteuid())`.
- Asserting source: issue #580; PR body; `docs/topics/parley-read/host-context.md`; `repo:crates/parley-vous/src/host_context/mod.rs#L219-L227@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`.
- Assessment: SUPPORTED for the Unix production function under the executed conditions.
- Basis: SOURCE, EXECUTED.
- Evidence: production function signature; `unix.rs` credential and passwd lookup; M-A-3, M-A-4 retry, M-A-7.
- Reasoning: SOURCE shows no `env` or `cwd` read in `host_context`. EXECUTED poisoned-HOME positives still returned the real-home sources, not the decoy sources.
- Limits: one Linux container architecture; Darwin production positive not executed; NSS compromise not modeled.

### M-C-2 — Launching the command is not the demonstration

- Proposition: a bare launch without trusted host configuration reports the context as not established.
- Asserting source: issue #580 acceptance; HC03.
- Assessment: SUPPORTED for the library entry point on the examined hosts when the passwd home had no `host.json`.
- Basis: SOURCE, EXECUTED.
- Evidence: M-A-1 Darwin launch-only; M-A-3 Linux production negative; M-A-4 launch-only; M-A-2 Darwin public probe `not_established config_absent`.
- Limits: the shipped `parley-vous` command does not call the check yet. That is the recorded T8b1 intermediate state, not a launch-establishes result.

### M-C-3 — Supplying a path is not the demonstration

- Proposition: a caller-supplied path, including via `$HOME`/`cwd`/request channels, does not establish the context.
- Asserting source: issue #580; V1; HC04.
- Assessment: SUPPORTED for the zero-argument production function against HOME/XDG/`cwd` decoys. UNRESOLVED as a command-line “request path”, because the shipped command is not wired and the HC04 “request-path” channel is an unread environment variable.
- Basis: SOURCE, EXECUTED.
- Evidence: M-A-1 HC04; M-A-3 production negative; M-A-4 poisoned HOME with a trusted decoy still returned `/real-home-source`.
- Reasoning: the public function has no path argument, so a path cannot be supplied to it. HOME/XDG/`cwd` decoys were executed. A future CLI flag is T8b2/argument-syntax territory.
- Limits: HC04’s `PARLEY_VOUS_HC04_REQUEST_PATH` is never read by the check. See M-F-2.

### M-C-4 — OG-51 host-context fixtures include positive, launch-only, and caller-path negatives

- Proposition: HC01–HC21 exist, with at least one positive, launch-only, and untrusted caller-supplied path.
- Asserting source: issue #580; `conformance/og/OG-51/host-context/cases.json`.
- Assessment: SUPPORTED as corpus content. The evaluator execution supplies `HostIdentity.home_dir`.
- Basis: SOURCE, EXECUTED.
- Evidence: cases.json HC01–HC04; M-A-1 lib corpus test; M-A-9 bun corpus integrity.
- Limits: bun test checks corpus shape, not the host check. Evaluator positives are path-supplied. See M-F-1.

### M-C-5 — The production script demonstrates the zero-argument check for ephemeral Linux passwd users

- Proposition: `scripts/check-host-context-production.sh` shows a positive establishment without a supplied path, and launch-only plus HC04 negatives.
- Asserting source: PR body; `record.md`; the script itself.
- Assessment: SUPPORTED by independent re-execution in this case.
- Basis: EXECUTED.
- Evidence: M-A-3 `prod-exit.txt` = 0; stdout SHA-256 `66534ec6416773b433609a0c8ad31438ebe07b9fdd33cfff1f4fa47735fe1f48`.
- Limits: Linux arm64 container only. Known-bad controls M-A-6 and M-A-8 show the ignored positive test fails without that setup.

### M-C-6 — CI runs the claimed production demonstration

- Proposition: the repository merge gate executes the production demonstration the PR body checks off.
- Asserting source: PR body test plan; `record.md` local container run.
- Assessment: REFUTED as a CI claim. The PR body claims a local container run, which this case reproduced; it does not literally say CI runs the script. CI still does not run the ignored production tests or the script.
- Basis: SOURCE, EXECUTED.
- Evidence: `repo:.github/workflows/checks.yml#L272@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` runs `cargo test --workspace --all-features --locked` with no `--ignored` and no production script. M-A-1 and M-A-3 integration runs left the two production tests ignored.
- Limits: GitHub Actions logs were not fetched, to avoid PR review surfaces. Workflow bytes are the CI contract.

### M-C-7 — The public API has no identity/path evaluator escape hatch

- Proposition: external callers cannot supply `HostIdentity` or call `evaluate_host_identity`, and cannot mint `LocalUserContext`.
- Asserting source: delta; `lib.rs` re-exports; module comments.
- Assessment: SUPPORTED for a downstream crate.
- Basis: SOURCE, EXECUTED.
- Evidence: M-A-2 removed APIs failed to compile (`E0432`, `E0603`); minting private fields failed (`E0451`); public zero-argument probe compiled and ran.
- Limits: other modules inside `parley-vous` can still construct crate-private values. T8b2 implementers live in that crate.

### M-C-8 — Host-config decoding rejects duplicate keys and does not round-trip through `serde_json::Value`

- Proposition: unique keys at every object level; typed deserialize from original text; `arbitrary_precision` private Number objects rejected.
- Asserting source: PR body; `record.md`; `config.rs`.
- Assessment: SUPPORTED for the payloads executed on the production path and the private evaluator tests.
- Basis: SOURCE, EXECUTED.
- Evidence: M-A-1 duplicate-key unit test; M-A-4 duplicate `enabled`, Unicode-escaped duplicate `format`, private Number `uid`; M-A-5 pinned serde_json 1.0.154 oracle showing `Value` last-wins while `from_str` into the typed struct rejects duplicates.
- Limits: not a complete JSON grammar audit. Float `uid` and BOM were observed only on the independent serde oracle, not on the production function.

### M-C-9 — Non-Unix platforms report not established

- Proposition: platforms without the Unix check return `UnsupportedPlatform`.
- Asserting source: PR body; `mod.rs` `cfg(not(unix))`.
- Assessment: SUPPORTED by SOURCE. Not executed on Wasm in this inquiry.
- Basis: SOURCE.
- Evidence: `repo:crates/parley-vous/src/host_context/mod.rs#L246-L249@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`.

### M-C-10 — The check exists and nothing consults it yet

- Proposition: T8b1 safe intermediate state: reads behave as before until T8b2.
- Asserting source: issue #580; docs; changelog.
- Assessment: SUPPORTED by SOURCE.
- Basis: SOURCE.
- Evidence: CLI `main.rs` does not import `host_context`; grep of `crates/parley-vous/src` finds the production function only in the host_context module and public re-export.
- Limits: T8b2 wiring is out of scope.

### M-C-11 — `local-user` is not described as multi-tenant authorization

- Proposition: docs and changelog say `local-user` is not multi-tenant authorization.
- Assessment: SUPPORTED by SOURCE for the examined pages.
- Basis: SOURCE.
- Evidence: `docs/topics/parley-read/host-context.md` lines 7 and 16; changelog Unreleased entry.

### M-C-12 — If a usable context cannot be established, that result is returned at once

- Proposition: failed trust or parse returns `NotEstablished` immediately, with no fallback to launch, `$HOME`, or OS readability.
- Assessment: SUPPORTED for the executed failure cases.
- Basis: SOURCE, EXECUTED.
- Evidence: evaluate returns on first error; M-A-4 world-readable, FIFO, `.config` symlink, mode 0000 `io_failure`; M-A-7 later 0644 and `enabled: false` dominate a prior establishment.
- Limits: no injected mid-read cancellation. Mode 0000 returned `io_failure`, which is not establishment.

## Attempts

### M-A-1 — Darwin crate host-context tests

- Hypothesis: Darwin `cargo test` would reveal a corpus or production-negative failure.
- Attacked contract: HC01–HC21 evaluator; production launch-only and HC04 when passwd `host.json` is absent.
- Method: `cargo test -p parley-vous --all-features --locked --lib host_context` and `--test host_context` in `$TMPDIR/…`. Passwd home `~`, `host.json` absent, uid=euid=501.
- Oracle: exit 0; 4 lib tests pass; 2 integration tests pass; 2 ignored.
- Outcome: NOT_REPRODUCED.
- Finding IDs: none from this attempt.
- Artifacts: `evidence/moriarty/M-A-1/`.
- Limits: evaluator supplies temp homes. Ignored production tests were not run. Darwin is not the Linux production demonstration.
- NOT_REPRODUCED witness: commands above; asserted property: corpus and Darwin negatives; untested boundary: Darwin production positive, setuid, command wiring.

### M-A-2 — Public API escape hatches

- Hypothesis: a downstream crate can still supply identity, evaluate a path, or mint `LocalUserContext`.
- Attacked contract: sole public zero-argument entry point.
- Method: three probe crates under `evidence/moriarty/probes/`.
- Oracle: public surface compiles; removed evaluator and private-field mint fail to compile.
- Outcome: NOT_REPRODUCED for the escape-hatch hypothesis. First public compile was a faulty probe (`--locked` with no lockfile) and is archived.
- Artifacts: `evidence/moriarty/M-A-2/`.
- Limits: compile-time only for the removed/mint probes. Darwin public run returned `not_established config_absent`.
- Faulty probe: M-A-2 public `--locked` setup failure, preserved in `public-locked-setup-failure.txt`. Retry without `--locked` succeeded.

### M-A-3 — Linux production demonstration

- Hypothesis: the inspected production script would fail, or would pass only because launching/path supply was treated as success.
- Attacked contract: #580 demonstration; M-C-5.
- Method: after inspecting the script, compile the worktree in image `df62ac7989cb` and run `bash scripts/check-host-context-production.sh <host_context-test-binary>` as container root.
- Oracle: script exit 0; positive ignored test passes for `pv_pos_*`; negative ignored test passes for `pv_neg_*`.
- Outcome: NOT_REPRODUCED as a product failure. The claimed demonstration passed on retry.
- Artifacts: `evidence/moriarty/M-A-3/`.
- Limits: first attempt BLOCKED because `--network none` plus `rust-toolchain.toml` made rustup try to download channel metadata. That failed setup is preserved under `attempt1-offline-rustup/`. Retry pinned `RUSTUP_TOOLCHAIN=1.100.1-aarch64-unknown-linux-gnu`.
- NOT_REPRODUCED witness: production stdout; asserted properties: positive establishment with poisoned HOME/XDG/cwd; launch-only and HC04 `config_absent`. Untested boundary: x86_64, GitHub-hosted CI, command wiring.
- Cleanup: container `--rm`; script trap removes ephemeral users inside the container.

### M-A-4 — Production-path adversarial probes

- Hypothesis: duplicate keys, Unicode-escaped duplicates, private Number `uid`, world-readable config, HOME decoy, unreadable file, FIFO, or `.config` symlink would establish context or hang.
- Attacked contract: trust checks and JSON fail-closed behavior on the zero-argument function.
- Method: ephemeral user `pv_adv_*`; public probe binary; configs written only to that user’s passwd home.
- Oracle: launch-only `config_absent`; positive established with `/var/log/parley-vous/receipts`; attacked configs `not_established`; poisoned HOME still `/real-home-source`.
- Outcome: first run BLOCKED by faulty 0700 stage directory. Retry NOT_REPRODUCED.
- Finding IDs: none.
- Artifacts: `evidence/moriarty/M-A-4/` and `retry/results.txt` SHA-256 `3e36f2c0f15e2e93ce06943b83f3543fa204549247e8c62dd6421c2529d74fd4`.
- Observed retry results: `config_absent`; established; `config_malformed` ×3; `untrusted_file_permissions`; established with real-home source; `io_failure`; `not_regular_file`; `symlink_not_allowed`.
- Faulty probe: `failed-setup-stage-0700.txt`. Production script already chmod 0755’d its stage; this probe initially did not.
- Limits: probe used unlocked serde 1.0.157 rather than workspace 1.0.154. The product tests used 1.0.154.

### M-A-5 — Independent serde_json uniqueness oracle

- Hypothesis: `serde_json::Value` last-wins, Unicode-escaped duplicate keys, or `arbitrary_precision` maps could fool a unique-key visitor.
- Attacked contract: JSON decoding.
- Method: standalone visitor equivalent to `UniqueKeysVisitor`, pinned to serde_json 1.0.154 with `arbitrary_precision`.
- Oracle: record visitor result, typed `from_str`, and `Value` parse for each payload.
- Outcome: NOT_REPRODUCED as a visitor miss on the tried payloads. `Value` last-wins was observed, which is why the old `from_value` path was dangerous; current pass 2 uses `from_str`.
- Artifacts: `evidence/moriarty/M-A-5/pinned2/`.
- Limits: this oracle does not call `parley-vous`. First unpinned run used serde_json 1.0.157 and is preserved. Yanked `serde =1.0.229` pin failed setup and is preserved under `pinned/`.

### M-A-6 — Known-bad control: ignored positive test as container root

- Hypothesis: the ignored positive test might pass without an ephemeral trusted home, making M-A-3 tautological.
- Attacked contract: production positive oracle.
- Method: run the ignored positive test as container root with no `host.json`.
- Oracle: test must fail with `config_absent`.
- Outcome: CONFIRMED_FINDING is the wrong label; this is a successful known-bad control. The test failed as required: `not_established(config_absent)` for user root.
- Artifacts: `evidence/moriarty/M-A-6/`.
- Limits: control of the test oracle, not a product defect.

### M-A-7 — Saved positive versus newer refusal

- Hypothesis: a previously established result would survive a later permission or `enabled: false` refusal.
- Attacked contract: readiness is re-decided from current host state; saved positive does not dominate a newer refusal.
- Method: establish, chmod 0644, restore 0600, then rewrite `enabled: false`.
- Oracle: established; `untrusted_file_permissions`; established; `local_user_disabled`.
- Outcome: NOT_REPRODUCED.
- Artifacts: `evidence/moriarty/M-A-7/results.txt` SHA-256 `04c55ac673454afab7555f246756310aabb356811086516a977ef35a5913d058`.
- Limits: sequential calls in one user, not concurrent mutation during a single read.
- NOT_REPRODUCED witness: results.txt; untested boundary: crash mid-read, directory replacement between ancestor walk and `openat` (the implementation uses directory fds).

### M-A-8 — Known-bad control: Darwin ignored positive without host.json

- Hypothesis: the ignored positive test could pass on the reviewer account by launch alone.
- Method: `cargo test ... production_positive_... -- --ignored --exact`.
- Oracle: fail with `config_absent`.
- Outcome: control held. Exit 101; `not_established(config_absent)` for user james uid 501.
- Artifacts: `evidence/moriarty/M-A-8/`.
- Limits: Darwin only. Login `host.json` remained absent.

### M-A-9 — Bun OG-51 corpus integrity

- Hypothesis: corpus metadata or index wiring is broken.
- Method: `bun test scripts/og-51-host-context.test.ts` in the worktree.
- Oracle: 2 tests pass.
- Outcome: NOT_REPRODUCED as a corpus-integrity failure.
- Artifacts: `evidence/moriarty/M-A-9/`.
- Limits: this does not execute `establish_local_user_context`. Treating it as the #580 demonstration would be a category error.

### M-A-10 — Clippy on `parley-vous`

- Hypothesis: the crate fails the repository’s `-D warnings` clippy gate.
- Method: `cargo clippy -p parley-vous --all-targets --all-features --locked --offline -- -D warnings` on Darwin.
- Oracle: exit 0.
- Outcome: NOT_REPRODUCED.
- Artifacts: `evidence/moriarty/M-A-10/`.
- Limits: host target only; wasm clippy not run. Lint success is not the identity contract.

## Findings

### M-F-1 — CI never runs the zero-argument positive demonstration

- Related claims: M-C-4, M-C-5, M-C-6.
- Status: CONFIRMED.
- Basis: SOURCE, EXECUTED.
- Evidence: `checks.yml` cargo job; ignored attributes on the two production tests; M-A-1 and M-A-3 integration stdout showing those tests ignored; evaluator corpus test injects `home_dir` in `repo:crates/parley-vous/src/host_context/tests.rs#L91-L100@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`.
- Impact: a regression in `current_host_identity` or passwd-home lookup → T8b2 implementers and maintainers relying on CI → the merge gate can stay green while the only CI positives remain path-supplied evaluator cases. Launching `cargo test` is not the #580 demonstration, and supplying a home to `unix::evaluate` is not the #580 demonstration.
- Severity: MODERATE. The production demonstration itself passed when this case ran it. The impairment is the gate’s failure to re-run that demonstration, not a reproduced trust bypass.
- Prevalence: every CI `cargo test --workspace` run at this head, on the workflow text.
- Origin: INTRODUCED. The repair added ignored production tests and a script; CI was not wired to them.
- Intentionality: UNKNOWN. Ignore messages point at the script; the workflow does not mention it.
- Disclosure: DISCLOSED to readers of the ignore messages and `record.md` local-run claim. The CI omission is not stated in the workflow.
- Disposition: FOLLOW_UP for this testimony. Decision relevance belongs to the front office: #580’s demonstration rule is an acceptance criterion, and CI currently does not carry that demonstration.
- Next check: whether a later repair adds the script or `--ignored` production tests to CI, then re-run M-A-3 on that head.

### M-F-2 — HC04 “request-path” is an unread environment variable

- Related claims: M-C-3.
- Status: CONFIRMED.
- Basis: SOURCE, EXECUTED.
- Evidence: `repo:crates/parley-vous/tests/host_context.rs#L68-L75@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` asserts `PARLEY_VOUS_HC04_REQUEST_PATH` is present, then calls the zero-argument function. The function cannot receive that path.
- Impact: a later command flag that accepted a host-config path → T8b2 implementers treating HC04 as proof that a supplied path cannot establish context → the current HC04 oracle would still pass, because it never feeds argv into the check.
- Severity: INFORMATIONAL for T8b1, because the public check has no path argument and CLI argument syntax is out of scope. It becomes material when T8b2 wires the command.
- Prevalence: every HC04 production-test run.
- Origin: INTRODUCED.
- Intentionality: UNKNOWN.
- Disclosure: UNDISCLOSED as a limitation; the test comment calls it a request-path channel.
- Disposition: FOLLOW_UP.
- Next check: T8b2 should demonstrate that a command-line or request path still does not establish context.

No CRITICAL or HIGH product failure was established. The trust-path, HOME-independence, duplicate-key, and public-API accusations that were executed did not reproduce.

## Faulty-probe corrections

1. M-A-2 first public compile used `--locked` without a probe lockfile. Setup failure, not a product result. Retried without `--locked`.
2. M-A-3 first container run used `--network none` while rustup tried to refresh 1.100.1 metadata. Setup failure. Image already had the toolchain. Retried with `RUSTUP_TOOLCHAIN` pinned.
3. M-A-4 first adversarial run left the stage directory at mktemp 0700, so `su` could not execute the probe. Setup failure. Production script already chmod 0755’d its stage. Retried after matching that control.
4. M-A-5 first pin used yanked `serde =1.0.229`. Setup failure. Retried with unyanked compatible serde and serde_json 1.0.154.

Original failed artifacts are retained.

## Stateful coverage matrix

| Row | Status | Attempts | Asserted property | Code or log | Outcome | Material untested cases |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | The host check is a single evaluation, not a poll/retry loop | `unix.rs` `evaluate` | N/A | none |
| Saved positive evidence | EXERCISED | M-A-7 | A later 0644 or `enabled: false` refusal dominates a prior establishment; restore re-establishes | `evidence/moriarty/M-A-7/results.txt` | NOT_REPRODUCED | concurrent replace during one read; crash mid-read |
| Identity, switch, or readiness decisions | EXERCISED | M-A-1, M-A-3, M-A-4, M-A-6, M-A-8 | Production acceptance follows completed OS identity, passwd home, trust walk, and config parse; launch and HOME/path decoys do not establish | production script stdout; adversarial results | NOT_REPRODUCED as bypass | live setuid/setgid; passwd missing; Darwin production positive; Wasm runtime |
| CLI and recovery commands | INAPPLICABLE | SOURCE inspection of CLI | T8b1 leaves the command unwired; no recovery command is generated | `crates/parley-vous/src/bin/parley-vous/main.rs` | N/A | T8b2 command wiring and refusal text |
| Repository conventions | EXERCISED | M-A-1, M-A-9, M-A-10 | Crate tests, OG-51 bun corpus test, and clippy `-D warnings` on `parley-vous` | cargo/bun/clippy artifacts | NOT_REPRODUCED as gate failure | full `bun test`, `typecheck`, wasm clippy, GitHub native review |

Identity/readiness row notes:

- Canonical reader: `establish_local_user_context()` is the sole public entry. Internal `unix::evaluate` is the fixture evaluator and is not public.
- Real producer envelope: ephemeral Linux passwd users with real `/etc/passwd` homes.
- Disagreement candidate: poisoned `$HOME` pointing at a trusted decoy while the passwd home differed; result followed the passwd home.
- Incomplete proof: mode 0000 returned `io_failure`, not Established. FIFO returned `not_regular_file` without hanging.

## Limits and untried vectors

- No live setuid/setgid process.
- No Wasm/`UnsupportedPlatform` runtime execution.
- No Darwin production positive, by the no-login-home-write rule and the script’s Linux requirement.
- No x86_64 Linux.
- No NSS/LDAP falsification of `pw_dir`.
- No macOS ACL versus mode-bit disagreement.
- No T8b2 read refusal, source selection, or command argument syntax.
- Finite trials do not prove universal absence of trust-path bugs.
- Probe crate lockfiles were not the workspace lockfile; product tests used the workspace lockfile.

The prosecution’s cheapest exhibits—launch, `$HOME`, a decoy path, duplicate keys, a world-readable file—did not mint the context. The demonstration that #580 actually asks for exists and ran. The merge gate still prefers the cheaper exhibits.

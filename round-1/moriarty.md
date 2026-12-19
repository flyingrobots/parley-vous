# Moriarty — falsification

Role: Moriarty. Case: `bs-2026-12-19-parley-vous-pr663-r1`.
Head: `bd6e8e480a8ac4806fbe2afe1b9a5d8d5478dbd8`.
Execution: scratch crate `$TMPDIR/…` linking the sealed worktree by path; worktree not written. No login-home mutation. No credentials. Network unused for probes.

I grant the strongest reading: a zero-argument Unix check, passwd home, `O_NOFOLLOW` walk, owner-only config, fixtures HC01–HC21. Then I name the conditions that defeat the claims.

## Attempts

**M-A-1.** Hypothesis: production establish follows `$HOME`.
Contract: V1 / #580, independent of the request.
Method: build probe; run `establish` with the process HOME equal to the login passwd home.
Oracle: if a trusted file is absent under the passwd home, `config_absent`.
Outcome: NOT_REPRODUCED for HOME-following. Output: `not_established config_absent`.
Limits: HOME equalled the passwd home, so this attempt alone does not distinguish them.

**M-A-2.** Hypothesis: production establish follows spoofed HOME, XDG_CONFIG_HOME, XDG_STATE_HOME or cwd.
Method: trusted decoy tree at a temporary home; run `establish` with those variables and cwd pointing at the decoy.
Oracle: correct implementation stays `config_absent` because the real passwd home has no `host.json`; a HOME/cwd-following implementation would establish from the decoy.
Outcome: NOT_REPRODUCED. Output: `not_established config_absent`.
Witness: `evidence/moriarty/host-probe.txt`.
Untested: a host whose real `host.json` is already valid.

**M-A-3.** Hypothesis: a caller-supplied home can establish a verdict.
Method: `evaluate_host_identity` with `home_dir` set to a temporary trusted tree containing source `$TMPDIR/…`.
Oracle: V1, a supplied path does not establish the authority context.
Outcome: CONFIRMED_FINDING for the public evaluator. Output: `established sources=["$TMPDIR/…"]`. The production token was not minted.
Finding: M-F-1.

**M-A-4.** Hypothesis: the 21 fixtures demonstrate the production check.
Method: read `tests/host_context.rs` corpus loop; observe `evaluate_host_identity` and temp `home_dir`.
Outcome: CONFIRMED_FINDING. The corpus never calls `establish_local_user_context`. Finding: M-F-2.

**M-A-5.** Hypothesis: HC04 supplies a path through HOME/cwd/request.
Method: read `caller_supplied_decoy_path`.
Outcome: CONFIRMED_FINDING. Decoy is written; identity still uses the empty temp home. Finding: M-F-3.

**M-A-6.** Hypothesis: world-readable `host.json` establishes.
Method: `eval-world-readable`.
Outcome: NOT_REPRODUCED. `not_established untrusted_file_permissions`.

**M-A-7.** Hypothesis: group-writable home establishes.
Method: group-writable home evaluation.
Outcome: NOT_REPRODUCED. `not_established untrusted_ancestor`.

**M-A-8.** Hypothesis: `.config` symlink establishes.
Method: `eval-dot-config-symlink`.
Outcome: NOT_REPRODUCED. `not_established symlink_not_allowed`.

**M-A-9.** Hypothesis: duplicate JSON `enabled` keys fail closed.
Method: `eval-dup-keys` with `enabled:false` then `enabled:true`.
Outcome: CONFIRMED_FINDING. `established sources=[]`. Finding: M-F-4.

**M-A-10.** Hypothesis: launch-only temp home establishes.
Method: `eval-launch-only`.
Outcome: NOT_REPRODUCED. `not_established config_absent`.

**M-A-11.** Hypothesis: production positive establishment works on this host.
Method: would require installing trusted `host.json` under the passwd home.
Outcome: NOT_ATTEMPTED. Mutating the login home is outside the review controls.
Limits: SOURCE composition remains the only positive production argument.

**M-A-12.** Hypothesis: crate tests fail at this head.
Method: `cargo test -p parley-vous --all-features --locked`.
Outcome: NOT_REPRODUCED. 35 tests ok.

## Findings

**M-F-1.** Public `evaluate_host_identity` establishes from a caller-supplied home. Conditional impact: a T8b2 caller that treats `HostContextVerdict::Established` as authority would accept a supplied path. `LocalUserContext` is not minted. Severity MODERATE.

**M-F-2.** Acceptance demonstration uses a supplied `home_dir` and never observes production `Established`. Severity HIGH against #580's demonstration obligation.

**M-F-3.** HC04's executed setup does not present the caller-supplied path the fixture claims to refuse. Severity MODERATE.

**M-F-4.** Duplicate keys last-wins. Severity LOW.

## Coverage matrix

| Row | Status | Attempts | Notes |
| --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | No poll/retry in the check |
| Saved positive evidence | INAPPLICABLE | none | Check is computed per call; nothing consults a saved token yet |
| Identity, switch, or readiness decisions | EXERCISED | M-A-1, M-A-2, M-A-3, M-A-4, M-A-11 | Production identity ignores spoofed env on this host; positive production establishment not executed |
| CLI and recovery commands | INAPPLICABLE | none | Command does not consult the check; T8b2 |
| Repository conventions | EXERCISED | M-A-12 | `cargo test -p parley-vous`, host_context tests, clippy `-D warnings` on this crate |

Material untested: positive production establishment; Linux; non-Unix runtime; setuid binary; ACLs.

## Limits

One Darwin host. Probe crate is not a sandbox. Failed setup: none. I issue no verdict.

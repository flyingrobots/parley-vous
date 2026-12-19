# Moriarty falsification

Case: bs-2026-12-19-parley-vous-pr663-r2
Head: e4a8d05f0db17a4d8232dd8b7e128dc398366fd5
Voice: plain
Prior exposure: sequential pass after Watson and Holmes. Sibling conclusions were not used as proof.

## Execution basis

Scratch clone of the sealed head. Linux production demonstration ran as root in a container. Darwin tests ran as the login user, whose passwd home had no `host.json`. No login-home `host.json` was written. Subject worktree was not modified.

## Attempts

M-A-1. Hypothesis: production function still trusts `$HOME`. Method: Linux positive run poisoned HOME/XDG/cwd to a decoy; oracle Established with passwd-home sources. Outcome: NOT_REPRODUCED. Artifact: `evidence/gates/production-demo.log`.

M-A-2. Hypothesis: a public evaluator still lets a caller supply a home and mint context. Method: inspect public exports. Outcome: NOT_REPRODUCED. `lib.rs` exports only `HostAuthorityContext`, `LocalUserContext`, `NotEstablishedReason`, `TrustedHostConfig`, and `establish_local_user_context`.

M-A-3. Hypothesis: HC04 still fails to present named channels to the production function. Method: read `tests/host_context.rs` and rerun Darwin HC04. Outcome: NOT_REPRODUCED for the production test. The child sees HOME, XDG, cwd, and `PARLEY_VOUS_HC04_REQUEST_PATH`, then calls the zero-argument function. The request-path variable is not read by the check. INFORMATIONAL.

M-A-4. Hypothesis: duplicate keys or a private Number uid still establish. Method: lib test payloads. Outcome: NOT_REPRODUCED. Both returned `config_malformed`.

M-A-5. Hypothesis: default CI observes a production Established result. Method: inspect workflow, cargo test output, GitHub cargo log. Outcome: CONFIRMED_FINDING that CI skips ignored production tests and does not run the script. The demonstration itself passed when this case ran it.

M-A-6. Hypothesis: isolated HC04 now presents HOME/XDG/cwd. Method: read `src/host_context/tests.rs` `caller_supplied_decoy_path`. Outcome: CONFIRMED_FINDING. The harness writes a decoy and evaluates a different empty injected home.

M-A-7. Hypothesis: local bun test CONS-3 failure is a product regression. Method: inspect scratch `node_modules` symlink to the subject worktree; replace with a real install; rerun. Outcome: NOT_REPRODUCED as a product defect. CONS-3 passed after the scratch directory was real. GitHub checks had already passed CONS-3.

## Findings

M-F-1. CI omits the only Established production demonstration. MODERATE FOLLOW_UP. The demonstration exists and passed in this case.
M-F-2. Isolated HC04 still does not present the named channels. LOW FOLLOW_UP. Production HC04 does.
M-F-3. HC04 production test asserts a request-path env name the check never reads. INFORMATIONAL.

## Coverage matrix notes

Polling: inapplicable. Saved positive evidence: inapplicable. Identity/readiness: exercised by production positive, launch-only, HC04, and parser tests. CLI recovery: inapplicable for T8b1; command does not consult the check. Repository conventions: fmt, clippy, cargo test, bun test, check, typecheck.

## Limits

No live setuid. No Darwin Established production run. No wasm32 host-context execution. Fresh blind pass unavailable.

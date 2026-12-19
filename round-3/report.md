# Current findings

READY at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` for #580 / T8b1.

Round 1 repairs rechecked on this head:

- F-1 WITHDRAWN. Zero-argument `establish_local_user_context()` established a real ephemeral passwd-home context on Linux under poisoned HOME/XDG/cwd, and refused launch-only with `config_absent`.
- F-2 WITHDRAWN. Production HC04 presents HOME, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, cwd, and a request-path environment name, then calls the zero-argument function.
- F-3 through F-7 WITHDRAWN. The evaluator is private, duplicate keys fail closed, the PR test plan is checked, the living heading no longer claims the command already checks, and configuration is decoded from the original text.

The three review threads were rechecked against this head. Thread state was not treated as evidence.

No finding now requires a repair for this scoped decision.

## Batched follow-ups

- F-8 MODERATE. Fixture README can still be read as the shipped command's check. The isolated corpus injects a home into the private evaluator.
- F-9 MODERATE. Default `cargo test` and CI skip the ignored production tests and do not run `scripts/check-host-context-production.sh`. This examination executed that demonstration.
- F-10 LOW. Default Darwin tests skip or weaken if passwd-home `host.json` exists.
- F-11 LOW. Living `host-context.md` omits unique-key rejection.
- F-12 LOW. `record.md` names RED baseline `5fb06102`; the sealed PR base is `b750163d`.
- F-13 INFORMATIONAL. Production HC04 asserts a request-path environment name the check never reads.
- F-14 LOW. Isolated HC04 still evaluates an empty injected home without presenting the named channels.

Checks: cargo fmt, clippy, workspace tests, host_context tests, Linux production demonstration, `bun test` 2445 pass / 3 skip / 0 fail, `bun run check`, `bun run typecheck`. GitHub checks, cargo, and generate SUCCESS at this head.

Coverage limits: fresh blind code pass not performed; Darwin production positive not executed; live setuid not executed; non-Unix runtime not executed; local WIT JSON comparison skipped; GitHub checks ran on the merge commit.

The command still does not consult the check. That is the T8b1 intermediate state. T8b2 remains out of scope.

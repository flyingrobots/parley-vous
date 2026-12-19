# Current findings

Head examined: `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`.
Decision: READY.

No CRITICAL or HIGH finding is open. No required repair is open. The identity contract at this head is supported: spec §2.4–§2.5, 40 receipt vectors, 26 manifest vectors, and three oracles that match the corpus. The lone-surrogate ruling holds: `bytes-unpaired-surrogate-run` is framed, `structural_validity` undecided, `reuse_eligible` false.

## Batched follow-ups

These LOW findings do not withhold READY.

**F-1.** Changelog and PR body still inventory 39 receipt vectors. The corpus and identity README hold 40.

**F-2.** The PR body still names `cat` among Bash oracle commands. `oracle.sh` does not use `cat`.

**F-3.** `conformance/README.md` still says every case-file value is a string or a boolean. Identity vectors carry other JSON types.

**F-4.** OG-14/24/25/45 READMEs say the identity test cross-checks every expectation against the corpus and all three oracles. That test compares OG expected objects to corpus rows and does not invoke the oracles.

**F-5.** The Bash command test is a blacklist and does not invoke Bash 3.2. This review ran `/bin/bash` 3.2 and it matched the corpus.

**F-6.** The OG cross-check skips a missing `expected` object and ignores nested `differs_from` and `with_catalog_9_9_9`.

**F-7.** The OG-14 manifest vector supplies defect `code: invalid`. The oracles encode that input rather than deriving the code from sidecar assessment.

**F-8.** The PR body does not name oracle authors or hold current three-way GREEN output. The identity README names the authors. The identity suite runs all three oracles at this head.

## Checks

- Identity suite: executed, 10 pass, 0 fail, twice.
- `bun run check`: executed, exit 0.
- `bun run typecheck`: executed, exit 0.
- Local `bun test`: executed, failed. 1044 pass, 11 skip, 1067 fail, 2 errors. Dominant error: bundled wasm module missing. Not claimed as a pass.
- CI `checks` at this head: reported success, `bun test` 2111 pass, 11 skip, 0 fail.
- Fresh blind code pass: not performed.
- Decision check: SEQUENTIAL_SELF_CHECK.

## Prior review findings

GitHub reports 47 resolved threads and 0 unresolved. `reviewDecision` remains CHANGES_REQUESTED. Named identity, framing and reuse defects from earlier CHANGES_REQUESTED reviews are closed in substance at this head. Residuals of threads 10, 24 and 25 are F-5, F-6 and F-7. Thread 22 was withdrawn; the lone-surrogate ruling holds.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

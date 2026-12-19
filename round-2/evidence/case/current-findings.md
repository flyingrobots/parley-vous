# Current findings

Head examined: `30293426c3f45ed3b59fa49619c1c5886675fa7f`.
Decision: READY.
Review basis: DELTA_ANCESTOR from `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`.

No CRITICAL or HIGH finding is open. No required repair is open. The identity contract at this head matches the prior READY head: spec §2.4–§2.5, 40 receipt vectors, 26 manifest vectors, and three oracles that match the corpus. The lone-surrogate ruling holds: `bytes-unpaired-surrogate-run` is framed, `structural_validity` undecided, `reuse_eligible` false. This head did not change that expectation.

Merging older main at `9f345cee` did not change an identity claim. Remaining behind current main `0507d440` does not change an identity claim on the files examined: that range adds OG-58 fixtures only.

## Batched follow-ups

These LOW findings do not withhold READY. They remain open from the prior case.

**F-1.** Changelog and PR body still inventory 39 receipt vectors. The corpus and identity README hold 40.

**F-2.** The PR body still names `cat` among Bash oracle commands. `oracle.sh` does not use `cat`.

**F-3.** `conformance/README.md` still says every case-file value is a string or a boolean. Identity vectors carry other JSON types.

**F-4.** OG-14/24/25/45 READMEs say the identity test cross-checks every expectation against the corpus and all three oracles. That test compares OG expected objects to corpus rows and does not invoke the oracles.

**F-5.** The Bash command test is a blacklist and does not invoke Bash 3.2. This review ran `/bin/bash` 3.2 and it matched the corpus.

**F-6.** The OG cross-check still ignores nested `differs_from` and `with_catalog_9_9_9`.

**F-7.** The OG-14 manifest vector supplies defect `code: invalid`. The oracles encode that input rather than deriving the code from sidecar assessment.

**F-8.** The PR body does not name oracle authors or hold current three-way GREEN output. The identity README names the authors. The identity suite runs all three oracles at this head.

## Checks

- Identity suite: executed, 10 pass, 0 fail.
- Three-oracle corpus comparison, including Bash 3.2: executed, 0 mismatches.
- `bun run check`: executed, exit 0.
- `bun run typecheck`: executed, exit 0.
- Local full `bun test`: not run.
- CI at this head: directory-build and generate passed; cargo still pending at last snapshot.
- Fresh blind code pass: not performed.
- Decision check: SEQUENTIAL_SELF_CHECK.

## Prior review findings

GitHub reports 47 resolved threads and 0 unresolved. `reviewDecision` remains CHANGES_REQUESTED. Named identity, framing and reuse defects from earlier CHANGES_REQUESTED reviews remain closed in substance at this head. Residuals of threads 10, 24, 25 and 44 are F-5, F-6 and F-7. Thread 22 was withdrawn; the lone-surrogate ruling holds. Reviews were not dismissed.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

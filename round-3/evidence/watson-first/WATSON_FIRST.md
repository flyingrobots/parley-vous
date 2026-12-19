# Watson first deposition

Role: Watson. Case `bs-2026-12-19-parley-vous-pr657-r3-9c1ff385`. Plain voice.
Head examined: `9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6`.

## Prior exposure

This is not a blind first read. Header preparation, the prior READY case at `30293426`, the five named CodeRabbit items, and the coordinator's fallback question were already known. Fresh contexts were unavailable. Blindness is not claimed.

## Audience and material

A maintainer deciding whether to merge, a spec reader, and a later T15c implementer who will treat the three oracles as independent constructions. Available material: the sealed worktree, the identity README, spec §1.3, §2.4, §2.5 and §4.5, contracts Table 3, the identity suite, and the pull request body.

## Maintainer

The identity README states 40 receipt vectors and reuse conditions that include a restored record naming the receipt run and the sidecar source sequence. The default Bash test no longer requires `/bin/bash` to be 3.2. A maintainer can run the identity suite. The changelog and pull request body still say 39 receipt vectors, and the pull request body still names `cat`. Those statements would lead a reader to look for the wrong corpus count and the wrong Bash command.

## Spec reader and later implementer

Spec §2.5 says a failed sidecar of a loaded receipt adds a defect, a resolved sidecar does not enter the manifest, and an unusable path means no manifest is built. The TypeScript and Python manifest evaluators keep a global `sidecarResolved` flag and skip a sidecar defect when that coordinate was not observed. A reader who takes the spec as the contract cannot tell from the published vectors that this skip exists, because the maintained vectors name at most one resolved file-backed sidecar in the mixed case that the suite now tests.

## Limits

No probes were run in this deposition. Whether the skip actually drops a defect is for later verification.

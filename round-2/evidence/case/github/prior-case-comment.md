<!-- baker-street:role=report pr=657 -->
<!-- baker-street:case-intro -->
Thank you, @flyingrobots, for submitting this pull request and for the care you put into it.

# Identity encodings and independent vectors at 259fd6c

> [!NOTE]
> _[Baker Street](https://github.com/flyingrobots/baker-street) is an automated pull request review. The visit is imagined. The findings come from examining [spec(identity): fix receipt, artifact and evidence-set identity encodings with independent vectors (#561)](https://github.com/flyingrobots/parley-vous/pull/657)._

<details>
<summary>How to read this case</summary>

Start with the latest verdict and the findings and repairs. Follow their evidence links to see the observations or repeat a check. A finding and its proposed repair share a number.

</details>

<details>
<summary>Who does what</summary>

- **SHA-lock HOLMES** checks the claims against the source and results.
- **Watson** reads as a user or maintainer, then considers repairs and tests.
- **Moriarty** looks for a concrete case that could defeat a claim.
- **The decision checker** verifies that the evidence supports the verdict and required repairs.

</details>

<details>
<summary>What happens when you update this PR?</summary>

Push fixes to this same PR. Note the findings you addressed and the checks you ran. Point out any description-only amendments. On the next examination, Baker Street updates this comment in place and keeps the earlier examinations in the case history.

</details>

<details>
<summary>How to access and replay the evidence</summary>

The [evidence branch](https://github.com/flyingrobots/parley-vous/tree/baker-street/pr-657) has its own Git history and holds the reports and available replay materials. To bring those materials into your work, fetch the branch and extract the current round's evidence into a temporary directory.

```sh
evidence_dir=$(mktemp -d)
git fetch https://github.com/flyingrobots/parley-vous.git refs/heads/baker-street/pr-657 &&
  git archive --format=tar --output="$evidence_dir/exhibits.tar" FETCH_HEAD README.md round-N &&
  tar -xf "$evidence_dir/exhibits.tar" -C "$evidence_dir"
```

_Listing 1. Replace `round-N` with the round directory listed in the report links below._

Read any replay instructions among the exhibits. Exercise the relevant regression against the reviewed commit and your repair. Implementation changes belong on the pull request branch.

</details>

> [!IMPORTANT]
> This comment is updated with each examination.

The pull request specifies receipt, artifact and evidence-set identities in the spec, with hand-written vectors and three test oracles. The requested decision is whether head 259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276 is ready to merge.
<!-- baker-street:case-intro-end -->

<!-- baker-street:case-updates -->

<!-- baker-street:case-updates-end -->

## Verdict · `READY`

<details>
<summary>Commit and review timeline</summary>

Author commits are purple. Baker Street reviews are yellow. Times are UTC. Each review corresponds to a changelog row.

```mermaid
---
config:
  theme: base
  themeVariables:
    cScale0: "#AE9CF3"
    cScaleLabel0: "#241C35"
    cScale1: "#F5E384"
    cScaleLabel1: "#241C35"
---
timeline
    title Pull request 657 commits and reviews
    section Author commits — 2026-12-19 · 1
        02h 07m 58s : 2d76d33a — test(identity) — add hand-written identity vectors, OG fixtures and RED tests ( 561)
        02h 09m 39s : bc9c93b8 — spec(identity) — specify receipt-bytes/1, artifact-bytes/1 and evidence-set/1 ( 561)
        02h 28m 06s : d4502a4f — feat(identity) — add bash, TypeScript and Python identity test oracles ( 561)
        02h 57m 32s : a35e9aa2 — fix(identity) — resolve Baker Street and Codex findings and rebuild Python oracle clean-room ( 561)
        03h 16m 48s : c0ad5622 — fix(identity) — tighten oracle schema/manifest checks, UTF-8 output, and test coverage
        03h 22m 12s : 768185b6 — fix(identity) — align oracle edge-case parity from Baker Street round 3
        03h 41m 16s : fbb89831 — fix(conformance) — enforce sidecar containment, source seq coverage, and full catalog schemas
        04h 17m 36s : c0cc0b1c — fix(conformance) — validate restored sidecar records and make Bash manifests dynamic
        04h 28m 21s : 2ca61814 — fix(identity) — preserve manifest string controls and drop cat in bash oracle
        06h 57m 26s : 259fd6c2 — test(identity) — check both M2 catalogs and every declared OG outcome
    section Baker Street review — 2026-12-19 · 2
        07h 32m 50s : Review 1 — READY
```

</details>

### SHA-lock HOLMES’s verdict record

- **Review 1 · READY** at `259fd6c2` on 2026-12-19 07:32 UTC.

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


[Current report](https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-657/round-1/report.md)

<details>
<summary>Investigator reports, case files and decision checks</summary>

- [Round 1 · case](https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-657/round-1/case.md)
- [Round 1 · checker](https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-657/round-1/checker.md)
- [Round 1 · holmes](https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-657/round-1/holmes.md)
- [Round 1 · moriarty](https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-657/round-1/moriarty.md)
- [Round 1 · watson-first](https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-657/round-1/watson-first.md)
- [Round 1 · watson-repairs](https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-657/round-1/watson-repairs.md)

</details>

## Closing account

The examined head supports READY for the identity contract. Merge remains with the reviewer or code owner after the repository's other requirements. Open findings are LOW follow-ups. No approval is invented here.

> [!NOTE]
> This review accepts the examined change. Once the remaining merge requirements are met, the reviewer or code owner can merge it when able.

<!-- baker-street:changelog -->
<details>
<summary>Changelog</summary>

| Timestamp | HEAD SHA | What changed? | Who did it? | Why? |
| --- | --- | --- | --- | --- |
| 2026-12-19 07:32:50 UTC | 259fd6c2 | Review 1 — READY. READY at 259fd6c. No open CRITICAL or HIGH findings. LOW follow-ups remain in docs and test guards. Lone-surrogate ruling holds. | Composer (Cursor) | Standard review of PR 657 identity encodings |

</details>

<!-- baker-street:filing:34f99a5dd59d88a1455e3adadff46672cc0defb890d89b6acded2c75c483aff9 -->

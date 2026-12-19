# Holmes testimony

Role: Holmes.
Case: `bs-2026-12-19-parley-vous-pr657-r1`.
Head examined: `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`.
Manner: plain voice.

## Reading and execution basis

Sequential labeled pass after Watson's first deposition. Blindness is not claimed. This reviewer did not author the change.

Read: issue 561; PR 657 title and body; spec §2.4–§2.5; identity README; changelog Unreleased identity paragraph; `conformance/README.md`; receipt and manifest vectors; OG-14/24/25/45 fixtures and READMEs; `scripts/identity-vectors.test.ts`; the three oracles; `.gitattributes`; GitHub review threads and CHANGES_REQUESTED reviews.

Executed in this case, against the sealed worktree unless noted: `bun test scripts/identity-vectors.test.ts` (two runs, both 10 pass); `bun run check`; `bun run typecheck`; independent SHA-256 of R1 and the unpaired-surrogate fixture; comparison of saved Bash 5, `/bin/bash` 3.2, TypeScript and Python oracle JSONL to the corpus.

Reported, not executed here: GitHub CI at this head. `checks` job log shows `bun test` 2111 pass, 11 skip, 0 fail. `gh pr checks` reports cargo, checks, generate and the remaining required jobs pass.

Local full `bun test` in the sealed worktree exited 1: 1044 pass, 11 skip, 1067 fail, 2 errors. Dominant error: `CoreIdentityError: The bundled module is missing or unreadable`. That local failure is recorded. It is not claimed as a pass.

## Claims

### H-C-1. Spec states the three domains, framing grammar and canonical manifest
Proposition: At this head, `spec/parley-vous-v0.3.md` §2.4 names `receipt-bytes/1`, `artifact-bytes/1` and `evidence-set/1`; states the five framing steps, Table 2.2 / Table 7a, grammar-read members, and the undecided rule; §2.5 states the closed manifest, membership and unusable-path rules.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `repo:spec/parley-vous-v0.3.md` around §2.4–§2.5 at head `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`; identity suite spec test passed.
Limits: Token presence in the spec test is weaker than a full prose audit. The hashing illustration still uses `cat`; that is a reader example, not the oracle contract.

### H-C-2. Corpus inventory is 40 receipt vectors and 26 manifest vectors
Proposition: `receipt-vectors.jsonl` has 40 rows; `manifest-vectors.jsonl` has 26 rows; identity README Table 1 says the same.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED (`wc -l`).
Evidence: worktree files at the sealed head; identity README.
Limits: None for the counts.

### H-C-3. Changelog and PR body still inventory 39 receipt vectors
Proposition: CHANGELOG Unreleased identity paragraph says 39 hand-written receipt/artifact vectors. The PR body delivery sequence says 39 files and 39 receipt vectors.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `CHANGELOG.md` line 20; PR body sha256 `2d1d6e6c5dc49ff51867f6f2c047c3ab9c09064a6ff692e8961943bed120ded1`.

### H-C-4. Three oracles match the corpus at this head
Proposition: Bash 5.3.20, `/bin/bash` 3.2.57, TypeScript and Python each emit 40 receipt rows and 26 manifest rows with zero field mismatches against the corpus for the compared identity fields.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: `evidence/moriarty/oracle-*-receipts.jsonl`, `oracle-*-manifests.jsonl`, `evidence/front/oracle-corpus-compare.txt`.
Limits: Agreement on this corpus is not a universal parser proof. The maintained identity suite also passed 10/0.

### H-C-5. Lone-surrogate ruling holds
Proposition: Corpus row `bytes-unpaired-surrogate-run` expects framing `framed`, `structural_validity` `undecided`, `reuse_eligible` false. All four default oracle runs produced those values and receipt digest `682f53244fce99f341fa7f82fb53a39bb3a33dab2f23c5f6adb1bf698125c3a7`. TypeScript and Python with `--no-lone-surrogates` reported framing `undecided` and `receipt_bytes_1` null.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: receipt-vectors line 32; oracle JSONL; compare file.
Limits: Spec §2.4 pins framing of `\ud800` as grammatical JSON and pins `undecided` for a reader that cannot decide. It does not itself write the corpus default structural verdict. The corpus and the recorded ruling do.

### H-C-6. Independent hashes match V1 and the lone-surrogate fixture
Proposition: R1 is 682 bytes, raw SHA-256 `14fb3b2c547b87e14b7c175703ec3c41b1de639c9d93ef3cccd3e3e494182bb4`, receipt `c013d5660c9b7a750a9bf2555cddc8f859add026cc51cedbada0bbc8b4362bfb`, artifact `87f59153711007d265cb6663d9b563ca8ed956511d3336ea8a938dcf7104d96c`. The unpaired-surrogate file is 384 bytes with the corpus digests.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: `shasum` of the fixtures; Python domain hash using `parley-vous:<over> || 0x00 || bytes`.

### H-C-7. Bash oracle no longer invokes `cat`
Proposition: Non-comment `oracle.sh` does not contain `cat` as a command token. Required external tool is `shasum`. Identity README names `printf`, `shasum` and Bash builtins.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: token scan of `oracle.sh`; README Table 1.
Limits: The maintained test is a blacklist, not an allow-list (H-F-5).

### H-C-8. No schema version or production encoder ships in this diff
Proposition: The PR range touches spec, changelog, conformance identity/OG files, the identity test, `tsconfig.json` and `.gitattributes`. It does not change `schemas/` or a production identity encoder.
Assessment: SUPPORTED. Basis: SOURCE (`git diff --name-only` merge-base..HEAD).

### H-C-9. Issue 561 author-name and three-run evidence
Proposition: Issue 561 Definition of Done asks the pull request to hold three oracle runs at one commit and name each oracle's author. The identity README names the Bash/TypeScript session and the clean-room Python session. The PR body names the three oracle files and still reports only commit-1 RED. The identity suite, which this case ran, invokes all three oracles at this head.
Assessment: SUPPORTED for the README names and the suite execution; REFUTED that the PR body holds current GREEN three-way output or author names. Basis: SOURCE, EXECUTED.
Limits: Whether a README in the PR tree satisfies "the pull request names" is a process reading. The body itself does not.

### H-C-10. Prior CHANGES_REQUESTED substance
Proposition: GitHub reports 47/47 review threads resolved. CodeRabbit CHANGES_REQUESTED reviews remain on the PR (`reviewDecision` CHANGES_REQUESTED). Thread 22 was withdrawn by CodeRabbit. Threads 10, 24 and 25 remain only partly closed in substance: `cat` is gone, but the command test is still a blacklist and does not run Bash 3.2; OG `failed_step` is now compared, but missing `expected` objects are still skipped and nested `differs_from` / `with_catalog_9_9_9` are ignored; Bash now reads `manifest-vectors.jsonl`, but OG-14's manifest `code: invalid` is supplied in the vector input rather than derived from sidecar assessment.
Assessment: SUPPORTED. Basis: SOURCE, REPORTED (thread comments), EXECUTED (identity suite and `/bin/bash` 3.2 corpus run).
Limits: This case did not re-execute every historical Codex probe. Closure of those threads rests on current source, the identity suite, and author recheck comments at this head.

### H-C-11. Repository gates
Proposition: `bun run check` and `bun run typecheck` passed locally. Identity suite passed locally. Full local `bun test` failed for missing bundled wasm. CI `checks` at this SHA passed full `bun test`.
Assessment: SUPPORTED as stated. Basis: EXECUTED for local gates; REPORTED for CI.
Limits: Local full `bun test` is not a pass.

## Findings

### H-F-1. Stale 39-vector inventory
Status: CONFIRMED. Severity: LOW. Origin: INTRODUCED. Intentionality: NO. Disclosure: DISCLOSED to a reader of the changelog or PR body; the identity README states 40.
Impact: maintainer or T15c implementer using changelog or PR body as inventory → looks for 39 receipt vectors → misses one current vector.
Disposition candidate: FOLLOW_UP. Decision relevance: inventory error, not a wrong digest. Corpus and README are the current contract sources.

### H-F-2. PR body still names `cat` as a Bash oracle command
Status: CONFIRMED. Severity: LOW. Origin: INTRODUCED.
Impact: maintainer checking issue 561's `printf` and `shasum` rule against the PR body → believes `cat` is still permitted → wrong account of the shipped oracle. The shipped oracle does not use `cat`.
Disposition candidate: FOLLOW_UP.

### H-F-3. `conformance/README.md` still says every value is a string or a boolean
Status: CONFIRMED. Severity: LOW. Origin: INTRODUCED (sentence retained after adding identity).
Impact: corpus maintainer → treats identity integers, nulls and nested objects as a shape violation → may rewrite vectors.
Disposition candidate: FOLLOW_UP. Identity README is the topic contract.

### H-F-4. OG READMEs overclaim the identity test
Status: CONFIRMED. Severity: LOW. Origin: INTRODUCED.
Impact: reader of OG-14/24/25/45 README → believes the identity test re-runs all three oracles against every OG expectation → the test compares OG `expected` objects to corpus rows and does not itself invoke the oracles in that test.
Disposition candidate: FOLLOW_UP.

### H-F-5. Bash command test is a blacklist and does not invoke Bash 3.2
Status: CONFIRMED. Severity: LOW. Origin: INTRODUCED. Residual of thread 10.
Impact: later oracle edit introducing an unlisted external command, or a Bash-4-only construct → maintained test can stay green on PATH `bash` → identity suite can miss an issue 561 constraint. This case ran `/bin/bash` 3.2 and it matched the corpus.
Disposition candidate: FOLLOW_UP. Current oracle meets the constraint; the guard is incomplete.

### H-F-6. OG cross-check skips missing expected objects and ignores nested outcomes
Status: CONFIRMED. Severity: LOW. Origin: INTRODUCED. Residual of thread 24.
Impact: OG fixture losing `expected`, or changing `receipt_bytes_1.differs_from` or `structural_validity.with_catalog_9_9_9` → OG test can stay green → fixture/corpus drift in those nested fields is not caught by that test. Corpus-level M2 and differs_from checks exist in other tests.
Disposition candidate: FOLLOW_UP.

### H-F-7. OG-14 manifest vector supplies sidecar defect `code` rather than deriving it
Status: CONFIRMED. Severity: LOW. Origin: INTRODUCED. Residual of thread 25.
Impact: OG-14 manifest input already contains `code: "invalid"` → oracles encode that input → the manifest run does not prove the code was computed from the tampered sidecar. Receipt assessment separately refuses reuse on the tampered sidecar. Changing the supplied code to `unavailable` changed all three oracles' manifest bytes, which shows they trust the input code.
Disposition candidate: FOLLOW_UP. Hand-written vectors remain the source of truth; the missing link is a test of derivation, not a wrong shipped digest.

### H-F-8. PR body does not name oracle authors or current three-way GREEN runs
Status: CONFIRMED. Severity: LOW. Origin: INTRODUCED.
Impact: reviewer using only the PR body → cannot see issue 561's author names or current GREEN output → must open the identity README and CI. README names authors. Identity suite at this head ran the three oracles. This case independently ran them.
Disposition candidate: FOLLOW_UP. The PR tree holds the README; the body is stale.

### H-F-9. Withdrawn first-read lone-surrogate ambiguity as a product defect
Status: WITHDRAWN as a digest/verdict defect. The corpus, all default oracles, and the recorded ruling agree: framed, structural_validity undecided, reuse_eligible false. Residual reader confusion is documentation only and is covered if needed under FOLLOW_UP docs, not as a wrong expected value.

## Coverage limits

- Sequential self-review; no fresh blind code pass.
- Local full `bun test` failed; CI full `bun test` is REPORTED.
- Historical review probes were not all re-run one by one.
- Production Rust identity encoding is T15c, out of scope.
- Merge-tree against current `origin/main` exited 0 with a both-changed CHANGELOG hunk and no conflict markers. GitHub reports MERGEABLE / BLOCKED because reviewDecision is still CHANGES_REQUESTED.

## Next checks

Watson recall should decide whether the LOW documentation and test-guard gaps are FOLLOW_UP rather than REQUIRED_REPAIR. The identity contract evidence does not show a CRITICAL or HIGH defect at this head.

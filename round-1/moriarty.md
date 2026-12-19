# Moriarty testimony

Role: Moriarty.
Case: `bs-2026-12-19-parley-vous-pr657-r1`.
Head examined: `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`.
Manner: plain voice.

## Execution and isolation

Sequential pass after Watson freeze. Subject worktree `$TMPDIR/…` was read, not edited. Scratch writes stayed under `$TMPDIR/…`. No sandbox. Network used for GitHub snapshots. Credentials were not inspected.

Oracles and tests were inspected before running. Commands used corpus files and the repository test runner. Failed local `bun test` is recorded separately from identity probes.

## Attempts

### M-A-1. Three oracles versus the hand-written corpus
Hypothesis: one oracle disagrees with a corpus identity field.
Contract: issue 561, three oracles produce every value.
Method: ran Bash 5, `/bin/bash` 3.2, TypeScript and Python in receipts and manifests mode; compared saved JSONL to corpus.
Oracle/control: corpus expected fields.
Outcome: NOT_REPRODUCED. 40/40 receipt rows and 26/26 manifest rows, zero mismatches, all four Bash/TS/Python default runs.
Artifacts: `evidence/moriarty/oracle-*.jsonl`; `evidence/front/oracle-corpus-compare.txt`.
Limits: finite corpus only.

### M-A-2. Independent domain hashes
Hypothesis: corpus V1 or lone-surrogate digests are not the spec formula.
Method: SHA-256 of raw bytes and of `parley-vous:<domain> || 0x00 || bytes`.
Outcome: NOT_REPRODUCED. R1 and lone-surrogate digests match the corpus.
Limits: two fixtures, not every file.

### M-A-3. Lone-surrogate default and limit-bound modes
Hypothesis: default oracles mark the unpaired-surrogate receipt invalid, reusable, or not_framed.
Method: read default oracle rows; ran TypeScript and Python with `--no-lone-surrogates`.
Outcome: NOT_REPRODUCED for the ruling. Default: framed, undecided, reuse false. Limit-bound: framing undecided, receipt digest null.
Finding IDs: none for the ruling. H-F-9 withdrawn as a verdict defect.

### M-A-4. Tampered sidecar reuse
Hypothesis: tampered OG-14 sidecar still yields reuse_eligible true.
Method: assess the tampered receipt with all three oracles.
Outcome: NOT_REPRODUCED. All three: framed, valid, reuse_eligible false, receipt digest `b982267c00ab606bb6f7aecf37a068351d2ae7ce2f0699f0fe1f669e8cc465c6`.
Artifacts: `evidence/moriarty/sidecar-assess.txt` tamper sections.

### M-A-5. Matching-sidecar control
Hypothesis: rewriting only the receipt sha to match sidecar bytes yields reuse_eligible true.
Method: temporary matching sidecar; assess-file.
Outcome: INCONCLUSIVE as a reuse control. All three still returned reuse_eligible false because a restored sidecar must also be a valid stored protocol record (thread 46). The probe was faulty.
Artifacts: `evidence/moriarty/sidecar-assess.txt` match sections.
Correction: archived; cannot establish a product regression.

### M-A-6. OG-14 manifest code mutation
Hypothesis: Bash/TS/Python ignore a change of the supplied OG-14 defect code.
Method: copy corpus, change `code` from `invalid` to `unavailable`, rerun manifests.
Outcome: CONFIRMED_FINDING for H-F-7 as a derivation gap, not as a wrong default digest. All three emitted the mutated code and a new digest `8a9ef59d56a6dbd834816f415c395d739e8d47445e2888c546f07352609f63dd`.
Artifacts: `evidence/moriarty/og14-manifest-code-change.txt`.
Limits: shows oracles encode supplied input; does not show the default vector digest is wrong.

### M-A-7. V3 unit rename
Hypothesis: Bash manifest bytes ignore a unit rename.
Method: rename the V3 receipt unit in a copy and rerun Bash manifests.
Outcome: NOT_REPRODUCED. Digest changed from `52bb8503ce954b40c96fd01b8669fe5aff683cc920785d784ac46a51ef718aaf` to `317f190cfa4e05e4733e7188738e5be09e3599709418bb3f39ad828110fbcb30`.
Artifacts: `evidence/moriarty/v3-unit-change.txt`.

### M-A-8. Bash `cat` and command blacklist
Hypothesis: oracle still calls `cat`, or the test allow-lists commands.
Method: token scan; read identity test lines 676–692.
Outcome: `cat` NOT_REPRODUCED. Blacklist CONFIRMED_FINDING H-F-5. `/bin/bash` 3.2 corpus run matched, but the maintained test invokes PATH `bash`.

### M-A-9. OG fixture nested outcomes
Hypothesis: OG test compares every nested expected outcome.
Method: source read of identity test OG loop; inspect OG JSON.
Outcome: CONFIRMED_FINDING H-F-6. `failed_step` is compared. Missing/`non-object` `expected` skips comparison. Nested `differs_from` and `with_catalog_9_9_9` are not compared. `because` is commentary and need not be.

### M-A-10. Local and CI repository gates
Hypothesis: repository gates fail at this head because of the identity change.
Method: local `bun test`, `bun run check`, `bun run typecheck`; read CI checks log.
Outcome: local check and typecheck NOT_REPRODUCED as failures. Local full `bun test` FAILED from missing bundled wasm (`CoreIdentityError`), 1044 pass / 1067 fail / 2 errors. That is a local setup failure, not an identity digest failure. CI checks REPORTED 2111 pass, 11 skip, 0 fail. Identity suite EXECUTED 10 pass twice.

### M-A-11. Merge with current main
Hypothesis: this head conflicts with current `origin/main`.
Method: `git merge-tree` of merge-base, HEAD, origin/main `b750163d0d185560352795f8d2fdf2c2d7791e2d`.
Outcome: NOT_REPRODUCED as a conflict. Exit 0, no conflict markers. CHANGELOG.md changed in both. GitHub mergeable MERGEABLE.

## Findings

M-F-1 maps to H-F-5. M-F-2 maps to H-F-6. M-F-3 maps to H-F-7. No CRITICAL or HIGH identity failure was produced by these attacks.

## Coverage matrix

| Row | Status | Attempts | Asserted property | Outcome | Untested |
| --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | Identity encodings are not a poll/retry loop | N/A | N/A |
| Saved positive evidence | EXERCISED | M-A-4, M-A-5 | Tampered sidecar cannot reuse; matching-digest alone is not reuse | Tamper refused reuse; matching-sha-only probe faulty | Full writer restore path is core, out of T15a |
| Identity, switch, or readiness | EXERCISED | M-A-1, M-A-2, M-A-3, M-A-7 | Corpus identities, framing, undecided, manifest membership | Oracles matched corpus | T15c Rust encoder |
| CLI and recovery commands | INAPPLICABLE | none | No operator recovery CLI in this change | N/A | N/A |
| Repository conventions | EXERCISED | M-A-10 | bun test / check / typecheck | check and typecheck passed locally; local bun test failed on wasm; CI bun test reported pass | Local wasm pin rebuild did not match committed digest on this machine, same on origin/main |

## Untried vectors

- T15c four-way run including Rust.
- Re-running every historical Codex filesystem probe.
- Fresh blind code pass.
- Local full `bun test` after a pin-matching wasm module on this machine.

## Faulty probes

M-A-5 matching-sidecar control is ARCHIVE. Do not treat reuse_eligible false there as a defect.

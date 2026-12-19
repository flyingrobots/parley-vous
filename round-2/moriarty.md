# Moriarty

Execution basis: scratch copy of sealed head `30293426c3f45ed3b59fa49619c1c5886675fa7f` under the case directory. The subject worktree was not written. No sandbox. Commands used Bash 5.3.20, `/bin/bash` 3.2.57, Bun 1.4.5 and Python 3.9.6.

## Attempts

M-A-1. Hypothesis: three oracles still match the corpus. Method: run receipts and manifests on Bash 5, Bash 3.2, TypeScript and Python; compare to corpus fields. Outcome: NOT_REPRODUCED as a mismatch. 40 receipt rows and 26 manifest rows, 0 mismatches on each oracle. Artifacts: `evidence/moriarty/oracle-*-receipts.jsonl`, `oracle-*-manifests.jsonl`, `oracle-corpus-compare.txt`. Limit: finite corpus.

M-A-2. Hypothesis: the merge or current main changes the lone-surrogate expectation. Method: read corpus line 32; compare default oracle rows. Outcome: NOT_REPRODUCED. Default: framed, undecided, reuse false on all four default runs. `--no-lone-surrogates` on TypeScript and Python: framing undecided, never `not_framed`.

M-A-3. Hypothesis: OG-14 manifest oracles derive sidecar defect `code` from sidecar bytes. Method: change the supplied code from `invalid` to `unavailable` in a scratch corpus copy and rerun manifests. Outcome: CONFIRMED_FINDING F-7. All three oracles built a manifest whose bytes contain `unavailable` and whose digest changed to `8a9ef59d56a6dbd834816f415c395d739e8d47445e2888c546f07352609f63dd`. Artifact: `evidence/moriarty/og14-manifest-code-change.txt`.

M-A-4. Hypothesis: Git CRLF conversion still rewrites identity fixtures. Method: clone, `core.autocrlf=true`, checkout sealed head. Outcome: NOT_REPRODUCED. `r1.jsonl` 682 bytes, `og45-bom.jsonl` 685 bytes with BOM, `r1-crlf.jsonl` kept CRLF; all matched sealed blobs. `.gitattributes` still has `conformance/identity/files/** -text`.

M-A-5. Hypothesis: Python manifest output depends on locale. Method: `PYTHONUTF8=0` manifests versus default. Outcome: NOT_REPRODUCED. 26 rows, equal.

M-A-6. Hypothesis: slashless `oracle.sh` still fails. Method: `bash oracle.sh receipts --corpus ..` from the oracle directory. Outcome: NOT_REPRODUCED. 40 rows.

M-A-7. Hypothesis: `oracle.sh` still invokes `cat`. Method: token scan of non-comment lines. Outcome: NOT_REPRODUCED. No `cat` command. The maintained test remains a blacklist. F-5.

M-A-8. Identity suite at this head: `bun test scripts/identity-vectors.test.ts` 10 pass, 0 fail, 3231 expects. Includes M2, limit-bound undecided, NUL, sidecar digest, backslash path and three-way agreement.

## Findings

M-F-7. Same mechanism as prior F-7. CONFIRMED, LOW, FOLLOW_UP. The OG-14 vector supplies `code: invalid`; oracles encode that input.

No new CRITICAL or HIGH finding. No identity verdict changed after the merge.

## Coverage matrix

| Row | Status | Evidence |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | Identity oracles are batch corpus evaluators. |
| Saved positive evidence | EXERCISED | Tampered sidecar fixture present; edge-case test passed; F-7 probe shows manifest mode encodes supplied defect codes. |
| Identity, switch, or readiness decisions | EXERCISED | M-A-1, M-A-2, identity suite. Oracle catalogs are hardcoded, not the shipped schema set. |
| CLI and recovery commands | INAPPLICABLE | Test oracles, not a production CLI. |
| Repository conventions | EXERCISED | `bun run check` exit 0; `bun run typecheck` exit 0 after workspace modules were present in scratch. |

## Limits

Did not replay every historical CodeRabbit probe. Identity files are unchanged from 259fd6c2, and the identity suite plus targeted probes cover the named product defects. Full `bun test` not run. Cargo CI pending at last snapshot. Fresh blind pass not performed.

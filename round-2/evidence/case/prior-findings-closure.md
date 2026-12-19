# Earlier CHANGES_REQUESTED findings at head 30293426c3f45ed3b59fa49619c1c5886675fa7f

GitHub: 47 review threads, 0 unresolved. `reviewDecision` remains CHANGES_REQUESTED because the CodeRabbit reviews were not dismissed. This table is evidence, not a merge action and not a dismissal.

Identity files are unchanged from 259fd6c2. The identity suite passed 10/0 at this head. Default Bash 5, Bash 3.2, TypeScript and Python matched the corpus.

Lone-surrogate ruling: corpus still expects `bytes-unpaired-surrogate-run` framed, `structural_validity` undecided, `reuse_eligible` false. The current head did not change that expectation. Thread 22 is not reopened.

Reviews examined: 6421053035, 6421057775, 6421374807.

| Thread | Review | Original finding | Closed in substance at 30293426? | Basis |
| --- | --- | --- | --- | --- |
| 4 | 6421053035 | Git CRLF conversion of raw fixtures | Yes | `.gitattributes` `-text`; autocrlf checkout matched sealed bytes |
| 5 | 6421053035 | Closed manifest format before hashing | Yes | Identity files unchanged; manifest suite 26/26; identity suite pass |
| 6 | 6421053035 | Sidecar defect must name a receipt in the same source | Yes | Same |
| 7 | 6421053035 | Reject unlisted inventory observations | Yes | Same |
| 8 | 6421053035 | Split vector input only at LF | Yes | `oracle.py` splits on LF / `\n` |
| 9 | 6421053035 | Python JSONL independent of stdout locale | Yes | PYTHONUTF8=0 manifests equal default |
| 10 | 6421053035 | Forbidden `cat`; Bash command contract | Partial | `cat` gone; Bash 3.2 matched corpus. Test still a blacklist. Residual F-5 |
| 11 | 6421053035 | Validate full decoded string, not STR_PLAIN | Yes | Edge-case suite passed at this head |
| 12 | 6421053035 | Do not strip NUL | Yes | Edge-case suite; identity files unchanged |
| 13 | 6421053035 | Validate complete known records | Yes | Edge-case suite passed |
| 14 | 6421053035 | Finish framing before sidecars | Yes | Identity files unchanged; suite pass |
| 15 | 6421053035 | Require framing before manifest receipt identities | Yes | Same |
| 16 | 6421053035 | Slashless script path | Yes | `bash oracle.sh` from oracle directory emitted 40 rows |
| 17 | 6421053035 | Literal backslash sidecar paths | Yes | Edge-case suite passed |
| 18 | 6421053035 | Containment before reading sidecars | Yes | Edge-case suite passed |
| 19 | 6421053035 | Keep receipt result when sidecar I/O fails | Yes | Same |
| 20 | 6421053035 | Disqualify earlier redaction | Yes | Same |
| 21 | 6421053035 | Tuple keys without NUL separator | Yes | Identity files unchanged; suite pass |
| 22 | 6421053035 | Lone surrogate must be valid and reusable | Withdrawn | Ruling holds; expectation unchanged |
| 23 | 6421053035 | M2 catalog expectations incomplete | Yes | M2 test compares framing, digest, validity and reuse for both catalogs |
| 24 | 6421053035 | OG cross-check incomplete | Partial | `failed_step` compared; nested `differs_from` and `with_catalog_9_9_9` still ignored. Residual F-6 |
| 25 | 6421053035 | Bash manifests hardcoded | Partial | Bash reads `manifest-vectors.jsonl`. OG-14 still encodes supplied `code`. Residual F-7 |
| 26 | 6421057775 | Free-number overflow marked invalid | Yes | `bytes-1e400` framed, valid, reuse true on all default oracles |
| 41 | 6421374807 | Empty schema version treated as malformed | Yes | Identity files unchanged; suite pass |
| 42 | 6421374807 | Reject `receipt_unit` by presence, including null | Yes | `oracle.py` uses `"receipt_unit" in entry` |
| 43 | 6421374807 | Contained sidecar symlink rule | Yes | Identity files unchanged; suite pass |
| 44 | 6421374807 | Derive Bash manifest refusals from inputs | Partial | Bash parser is dynamic. OG-14 defect code still supplied by the vector. Residual F-7 |
| 45 | 6421374807 | Honor explicit depth limit in TypeScript structural pass | Yes | `validationDepthLimit = opts.maxDepth ?? 127` |

Earlier CHANGES_REQUESTED product defects that named a wrong identity, reuse, or framing verdict remain closed at this head on the evidence examined. Residuals T10, T24, T25 and T44 stay FOLLOW_UP and do not reopen those verdicts.

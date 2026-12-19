# Prior CHANGES_REQUESTED findings at head 259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276

GitHub: 47 review threads, 0 unresolved. `reviewDecision` remains CHANGES_REQUESTED because CodeRabbit's CHANGES_REQUESTED reviews were not dismissed. This table is evidence, not a merge action.

Lone-surrogate ruling: corpus expects `bytes-unpaired-surrogate-run` framed, `structural_validity` undecided, `reuse_eligible` false. Default Bash 5, Bash 3.2, TypeScript and Python matched that ruling. CodeRabbit thread 22 withdrew the request to mark the receipt valid and reuse-eligible.

| Thread | Original finding | Closed in substance at this head? | Basis |
| --- | --- | --- | --- |
| 1, 12 | Bash drops raw NUL | Yes | Identity edge-case test; author recheck at this head; source no longer uses command substitution that drops NUL |
| 2 | OG-14 tampered sidecar file missing | Yes | `files/01M81NYC9E28S33150VJB8ZP7E/2.json` present, 16 bytes `{"tampered":123}` |
| 3, 26 | `1e400` marked invalid | Yes | Corpus `bytes-1e400` framed, valid, reuse true; limit-bound flag separate |
| 4 | Git CRLF conversion of raw fixtures | Yes | `.gitattributes` `conformance/identity/files/** -text` |
| 5–9, 11, 14–21, 27–47 | Later Codex/CodeRabbit oracle, sidecar, timeout, catalog and manifest defects | Yes for the named defects, with residuals below | Identity suite 10/0; three-oracle corpus agreement; author rechecks at this head. This case did not replay every historical probe. |
| 10 | Forbidden `cat`; Bash command contract | Partial | `cat` is gone and Bash 3.2 matched the corpus in this case. Maintained test is still a blacklist and does not invoke Bash 3.2. CodeRabbit last comment did not accept the repair. Residual F-5 FOLLOW_UP. |
| 22 | Lone surrogate must be valid and reusable | Withdrawn | CodeRabbit withdrew; ruling holds |
| 23 | M2 catalog expectations incomplete | Yes | Author recheck; identity M2 test |
| 24 | OG cross-check incomplete | Partial | `failed_step` now compared. Missing `expected` still skips; nested `differs_from` and `with_catalog_9_9_9` ignored. CodeRabbit last comment did not accept. Residual F-6 FOLLOW_UP. |
| 25 | Bash manifests hardcoded | Partial | Bash now reads `manifest-vectors.jsonl`; V3 rename changed digest. OG-14 manifest still encodes supplied `code`. CodeRabbit last comment did not accept. Residual F-7 FOLLOW_UP. |

Earlier CHANGES_REQUESTED product defects that named a wrong identity, reuse, or framing verdict are closed at this head on the evidence examined. Residual test-guard and documentation gaps remain FOLLOW_UP and do not reopen those verdicts.

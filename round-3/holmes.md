# Holmes verification

Role: Holmes. Case `bs-2026-12-19-parley-vous-pr657-r3-9c1ff385`. Plain voice.
Head examined: `9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6`.
Basis: DELTA_ANCESTOR from `30293426c3f45ed3b59fa49619c1c5886675fa7f`. Commits `53c7729a`, `1b33d60f`, `e3976fa0`, `9c1ff385`. Prior exposure: header, prior case, and coordinator contracts. Fresh context unavailable.

## Claims

**H-C-1.** A line this reader cannot decide is `undecided`, never `not_framed`. SUPPORTED. EXECUTED. Identity suite test `an undecided interior line is reported undecided even when a later framing step fails` passed. Probe `undecided-blank`: Bash default, TypeScript `--max-depth 127`, and Python `--max-depth 127` all reported `framing: undecided`. Limit: one constructed file.

**H-C-2.** Every line must carry a non-empty string `event`. SUPPORTED for omitted and empty event. SOURCE and EXECUTED. `oracle.ts` lines 1032-1034 require a non-empty string. `oracle.py` lines 1310-1312 use `_is_nonempty_str`. `oracle.sh` lines 1529-1531 treat an empty event as invalid. Suite test `a line that omits event is invalid` passed. Empty-event probe: all three reported `structural_validity: invalid`. Limit: non-string event was not executed.

**H-C-3.** Partial is not overridden by a coverage gap the reader did not check. SUPPORTED. SOURCE and EXECUTED. TypeScript skips the sequence-coverage gate unless `!hasUndecided && !hasInvalid && !hasUnknownSchema`. Python uses `has_partial`. Bash uses `has_unknown_schema`. Suite test `an unknown sidecar version stays partial when its source was not validated` passed.

**H-C-4.** Missing sidecar is unavailable; mismatch is invalid; a resolved sidecar stays out of the manifest; resolution is independent of reuse when both receipts are file-backed. SUPPORTED for those executed cases. EXECUTED. Suite tests for missing sidecar, intact sidecar with status 1, and two file-backed receipts passed. Probe control `control-two-file-one-missing`: all three kept the missing receipt's `unavailable` defect and omitted the resolved sidecar.

**H-C-5.** Sidecar resolution is scoped to the named receipt even when that coordinate was not file-observed. REFUTED for TypeScript and Python. SOURCE and EXECUTED. `oracle.ts` line 1605 and `oracle.py` line 1712 skip when the coordinate is unobserved and some other sidecar resolved. Probe `attack-unobserved-defect-beside-resolved`: Bash kept the `r1.jsonl` defect; TypeScript and Python built a manifest without it.

**H-C-6.** An unusable sidecar path means no manifest. REFUTED for TypeScript when the path defect names an unobserved receipt beside a resolved sidecar. EXECUTED. Probe `attack-unobserved-missing-path-beside-resolved`: Bash and Python refused `sidecar_path_missing`; TypeScript built a manifest. Python refuses earlier in `_resolve_unit_field`.

**H-C-7.** A file-backed receipt uses the live framing identity, not a stored commitment, when live framing fails. SUPPORTED. EXECUTED. Suite test removed the final LF and required `built` false, `receipt_bytes_1` null, and absence of stored hex `b982267c…`. Two-file test required each named file's own digest.

**H-C-8.** The Bash oracle may use only `printf`, `shasum`, and Bash builtins, and must run on Bash 3.2+. SUPPORTED for the checks performed. SOURCE and EXECUTED. Permitted-command scanner is present. Default test runs `/bin/bash` receipts and manifests and asserts 3.2 only when `PARLEY_VOUS_REQUIRE_BASH32=1`. Local `/bin/bash` reported 3.2.57. CI `identity-bash32` succeeded.

**H-C-9.** Prior F-5, F-6 and F-7 are closed at this head. SUPPORTED. SOURCE and EXECUTED. Command guard is a permitted-command check. Nested OG `differs_from` and `with_catalog_9_9_9` are compared. Missing sidecar now emits `unavailable`.

**H-C-10.** Prior F-1, F-2, F-3, F-4 and F-8 remain. SUPPORTED. SOURCE. Changelog line 20 and the pull request body still say 39 receipt vectors. The pull request body still names `cat`. `conformance/README.md` still says every value is a string or a boolean. OG-14/24/25/45 READMEs still say the identity test invokes all three oracles. The pull request body still omits oracle authors.

**H-C-11.** F-9 remains withdrawn. SUPPORTED as the prior ruling. This round did not re-execute the lone-surrogate vector beyond the maintained suite, which passed.

## Findings

**H-F-1.** TypeScript and Python treat an unobserved sidecar coordinate as resolved when some other sidecar resolved. HIGH. REQUIRED_REPAIR. Violates spec §2.5 scoping and the requirement that a failed sidecar stay visible.

**H-F-2.** TypeScript also skips an unusable-path refusal in that same condition. Same mechanism as H-F-1.

## Coverage limits

Local full `bun test`, `bun run check`, and `bun run typecheck` were not run this round. Docker, wasm, and cargo were not run. Fresh blind pass not performed.

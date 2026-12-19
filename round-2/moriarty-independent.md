# Moriarty — falsification

Role: Moriarty. Sequential labeled pass. Prior exposure: Round 1 findings and the repair claim. Blindness is not claimed. Execution used an isolated clone of `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`. The subject worktree was not written.

## Execution and isolation

Network: `bun install`, `npm pack`, `npm install` of local tarballs, and one registry 404 probe. Writes: clone, scratch consumer directories, and case evidence. No production credentials. Timeouts: maintained test 90 seconds. The pin-matching module was copied from a previously downloaded CI artifact whose SHA-256 matched this head. The local macOS rebuild was used only as a mismatch control.

Stateful coverage: inapplicable. The example has no polling, saved-evidence reuse, or recovery command.

## Attempts

M-A-1. Hypothesis: the rewritten README still cannot be followed. Method: follow Listings 1-4 after setting `WASM` to the pin-matching module. Oracle: all listings exit 0 and the doctor reports passed. Outcome: NOT_REPRODUCED. All four listings exited 0. Doctor `passed: true`. Limit: `WASM` was substituted as the prose requires.

M-A-2. Hypothesis: the remaining placeholder leaves F-1 open. Method: run Listing 1 with the literal `/path/to/parley_vous_wasm.wasm`. Oracle: whether a reader who also reads the preceding prose would still be stuck. Outcome: INCONCLUSIVE as an F-1 reopening. The literal paste fails with ENOENT. The prose says to set `WASM` to the extracted module. A placeholder with that instruction is not the Round 1 defect.

M-A-3. Hypothesis: a clean consumer can still `npm install` from the registry. Method: copy the example and run `npm install` with no tarball. Outcome: NOT_REPRODUCED as a silent success. npm exited 1 with 404 for `parley-vous@0.1.0`. The README now discloses that failure.

M-A-4. Hypothesis: packing accepts a local rebuild that does not match the pin. Method: `PARLEY_VOUS_WASM_MODULE` set to the worktree's local `target/.../parley_vous_wasm.wasm`. Outcome: NOT_REPRODUCED. pack-core refused: "The bundled module differs from its package's SHA-256." The pin rule says not to treat that mismatch as a product defect.

M-A-5. Hypothesis: a rejected `greet --nope` is recorded as a different invocation from a successful default greet. Method: run both against the packed tool and compare receipt `resolved` and bootstrap `inv`. Oracle: spec §5 and §2.2. Outcome: CONFIRMED_FINDING. Both receipts recorded `resolved.target` `world` and the same `inv`. `argv` still showed `--nope`. The process exited 2 after the bootstrap line. The doctor passed the failed run.

M-A-6. Hypothesis: the example page documents where arguments are checked. Method: read the README against spec §3.2 and the executed `--nope` run. Outcome: CONFIRMED_FINDING. The page never states the check boundary.

M-A-7. Hypothesis: the first maintained test would fail if the SDL and JSON Schema drifted while still accepting the greeting. Method: source inspection of the substring assertions, plus an independent checklist of current files. Outcome: CONFIRMED_FINDING for the weak oracle. Current files agree. The first test would not lock every agreed constraint.

## Findings

M-F-1. F-1 is not reproduced on this head when the README is followed as written, including the instruction to set `WASM`.

M-F-2. F-2 remains a LOW follow-up.

M-F-3. Rejected `greet --nope` shares `resolved` and `inv` with successful `greet`. Evidence fidelity and invocation identity fail. MODERATE. REQUIRED_REPAIR.

M-F-4. The program does not document where it checks arguments. Spec §3.2 MUST. MODERATE. REQUIRED_REPAIR.

## Limits

The consumer-path probe used one macOS host, Bun 1.4.5, and npm 11.20.0. It does not establish Linux execution. History wrote under the operator's default state directory because the README listings do not isolate `HOME`. That is a probe condition, not a finding against the example.

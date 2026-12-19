# Current findings — pull request 678 at `c11c50fa7410cdcd807ee6572d44bf907262fedd`

Decision: **BLOCKED**.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

Spec §1.5 says a reader MUST NOT crash on any line, however deeply nested. On this head, `readReceiptFile` with a caller validator threw `RuntimeError: Unreachable code should not be executed` on an 8,000-wrap fraction nest. The same throw occurred on base. Issue 462 also remains unmet: the live custom path still rebuilds every deep path for `integer_places` before the depth refusal.

## Required repairs

### F-6 — HIGH — validate read of an 8,000-wrap nest throws

Trigger: a caller supplies `validate` and reads an 8,000-wrap fraction nest. Consequence: `readReceiptFile` throws instead of returning a defect. Spec §1.5 is violated. Default reads of the same nest held back in about 80 to 240 ms and did not throw. Custom 4,000-wrap reads quarantined and did not throw. Native custom scan of 8,000 wraps completed. Origin: PRE_EXISTING. Base Linux Wasm SHA-256 `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa` from cargo run 50475570159 also threw.

Evidence: front `head-custom-8000.stdout` SHA-256 `7de4167736956b1bcf44d0c0bf8b01e3e3dde54717169a8ba09a0b0a7e206729`; front `base-custom-8000.stdout` SHA-256 `e815db26b5a90dd1e72cf7ea97132b9d037622f6ec12d8dd6c5f4bf1715374a6`; blind `B-A-custom-8000.stdout` SHA-256 `2958060c7f4a10c1dd70524059fbb0f32ee52e538c5ea2ae235a538f1f8c1ddc`.

Repairs: R-1 and R-9.

### F-1 — HIGH — live validate path still rebuilds deep custom paths

`scan_for` calls `ins.deep.hits()`, rebuilds every deep custom path, and passes those paths to `integer_places` before the depth refusal. A 2,000-wrap fraction nest still presents 2,001 places, 2,005,001 segments, and max path 2,001. Rematerialized deep entries were 1,994,872 at 2,000 wraps and 32,003,872 at 8,000 wraps, while retained hit entries stayed 8,128. A 2,000-level validate read took about 10 to 16 seconds and about 1.6 to 2.1 GB RSS. Default reads of the same lines stayed under 100 ms. Origin: PRE_EXISTING callback inputs; EXPOSED by this change's bound claim.

Evidence: `file.rs` lines 543–560 at the sealed head; front `validated-places.stdout` SHA-256 `288b48a701b85989d65740db526d73f375b3eabf79daf7fdad46aa79ca301545`; blind `B-A-deep-hits.stdout`.

Repairs: R-1, R-2, R-6.

### F-2 — MODERATE — changelog and RD-128b describe a custom bound the live read does not keep

The Unreleased changelog says that when a caller supplies a validator, the custom walk now copies a path only within the limit. RD-128b bounds retained hit path entries and tree segments. The four named core tests passed while the live callback still received the unbounded path list. Origin: INTRODUCED.

Repairs: R-2, R-3, R-4, R-6.

### F-3 — MODERATE — living TypeScript pages still say a beyond-limit line is never quarantined

`docs/topics/parley-read/README.md` line 238 says a line beyond the 127-level limit is never `line.quarantined`. `core-lines.md` Table 2 still says the TypeScript reader holds a deep invalid line back. Executed `readReceiptFile` of the RD-128a deep-repeat fixture returned `line.quarantined`. Origin: PRE_EXISTING; EXPOSED by this change's changelog and RD-128a.

Repair: R-5. These living sentences are not on a changed line of this pull request, so they stay in this summary.

## Path to READY

R-1 CODE: stop handing every reconstructed deep path to `integer_places`, and keep deep custom integer quarantine. Restage the pin from the repaired head's Linux CI Wasm, not a macOS build.

R-2 TEST: witness the live `integer_places` inputs on the 2,000-wrap custom nest.

R-3 CHANGELOG: rewrite the custom-walk sentence after R-1 and R-2, using the measured callback input.

R-4 DOC: make RD-128b and core-lines Table 4 name the live custom observation.

R-5 DOC: correct README line 238 and Table 2 so they agree with executed deep-repeat quarantine and otherwise-valid hold-back.

R-6 PR_BODY: name the live custom witness in the Evidence list.

R-9 TEST/CODE: a live validate read of the 8,000-wrap fraction nest does not throw and returns a defect.

All of these repairs are proposed and unimplemented.

## Follow-ups

F-4 LOW: name the cargo RD-128b tests in the Evidence list. The cargo job already ran them.

F-5 LOW: mention the pin restage in the #462 changelog entry. The sealed-head pin matches the Linux CI artifact.

## What held on the examined fixtures

TypeScript `inspect` of a 2,000-level fraction nest kept a bounded set of paths. Default reads kept an at-limit valid line as one record, held back an otherwise valid past-limit line including an 8,000-wrap nest, and quarantined a deep repeated name. The pin `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5` matches the Linux CI artifact from run 50480282634 and the worktree module.

## Check and coverage

Fresh checker basis: FRESH_AGENT. Recommendation: issue as drafted. The fresh blind pass ran in a fresh context.

Coverage limits: Python reader, native CLI, recorded `queryReceipts` timing, 50,000-level validate reads, Linux rebuild of the module, `generate:check`, local Wasm-boundary suites, the exact Wasm trap site, and the published tarball. The checker did not re-execute the 8,000-wrap throw; the preserved stdout, exit files, scripts, and default-path controls establish it.

Do not merge on this examination.

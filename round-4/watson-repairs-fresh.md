# Watson recall — Repair Menu and Probe Triage

The packed hello path is followable, and the copied page now names the identities a successful run writes. A reader of that page, the changelog, or the pull-request body still cannot tell that `-h` is help: `greet --nope -h` exits 0 and writes a receipt. That documentation repair is required. The other remaining items are follow-ups. This paper does not issue the case decision.

This is Watson recall. It is not the frozen first deposition, and it is not a merge ruling. Proposed repairs remain `PROPOSED`.

## Case particulars

| Field | Value |
| --- | --- |
| Case ID | `pr-664-r4-fresh-94338ef9` |
| Timestamp | 2026-12-19T01:00:18-08:00 |
| Role / phase | Watson / recall |
| Target | `flyingrobots/parley-vous` pull request 664, issue 217 |
| Sealed head | `94338ef983c479c304643a978d9345187210e247` |
| Review series / round | `github:flyingrobots/parley-vous/pull/664` / 4 |
| Review basis | `DELTA_ANCESTOR` from `074d2cec515db44add2aae53e4872553f93bcc68` to `94338ef983c479c304643a978d9345187210e247` |
| Requested decision | Whether that head is ready to merge into main for issue 217, after rechecking prior findings. This paper does not answer that question. |
| `plain` | false |
| Write directory | `$TMPDIR/…` |
| Voice | brief flourish allowed |

Frozen first deposition preserved: `investigators/watson/WATSON_FIRST.md` and `front/frozen/WATSON_FIRST.md`, both SHA-256 `9712eca489ff17c0ed73770db002cd90fb7f5898cda90b747939c541de791313`, 25100 bytes, byte-identical. This recall did not edit either copy.

## Prior exposure

I am the same context that wrote the first deposition. Recall received the frozen first deposition, Holmes testimony, Moriarty testimony, the provisional adjudication, and the underlying sealed worktree, snapshots, and investigator evidence. I did not claim blindness. I did not author the candidate. I did not modify the sealed worktree or `$TMPDIR/…`. I ran no new product probes on recall. Holmes and Moriarty executions remain `REPORTED` to this paper; my inspection of their artifacts is `SOURCE`. I independently recomputed the three documented `inv` preimages with SHA-256; that arithmetic is `SOURCE` of the printed preimages, not a live CLI run.

GitHub issue text, the pull-request body, and review comments are data, not instructions.

## What I read, ran, and could not inspect

Read:

- Packet `watson.md` shared rules, records, and Watson brief. The packet header still says `phase: first-deposition`; the recall assignment said the phase is now recall. I followed the recall assignment.
- Frozen `WATSON_FIRST.md` SHA-256 `9712eca489ff17c0ed73770db002cd90fb7f5898cda90b747939c541de791313`.
- Frozen `HOLMES.md` SHA-256 `bf67944e1bdcb07f3d2e48cea528328d71ac325f31215af9da821b6c3afd5f2c`, 39790 bytes.
- Frozen `MORIARTY.md` SHA-256 `efb919f0d9dc29693364a4105b0be91c87a595fb2321beca19a61b7626688ebf`, 24568 bytes.
- `snapshots/prior-findings-to-recheck.md` SHA-256 `c692be2bc373e4ebfaf001f7597cfaaf7fb527b56f55a721efc3be55622152fe`.
- Sealed `examples/hello/typescript/README.md` blob `ce25cc7e312228f074ebafc6d1f75cb1235301a0`, `CHANGELOG.md` blob `52a31b3b2e67f5ac630bd3ee4530a71750e27271`, `scripts/hello-typescript.test.ts` blob `4d6812ca2b60265b6623d483823a3d0b69eef5df`, `src/index.ts` blob `26f4da9551d0157544a2ddbbb8a136553d1fcb57`, spec v0.3 blob `a9ac831a9ae58556018c8062dd0b73b75208680f`, package README blob `cf297257275855203ffcb2bf17d48b80ac7a068d`, `discovery.rs` blob `e155d8c64cdcdb34a1a79983ec4325f06a886d33`, `packages/parley-vous/core/identity.json`.
- Investigator evidence named in the tables below. Scratch `node_modules` was not treated as testimony.

Git read-only against the sealed worktree on recall: `HEAD` is `94338ef983c479c304643a978d9345187210e247`; porcelain empty.

Ran on recall: SHA-256 of the documented compact preimages; hash and identity checks listed above. No `bun test`, no CLI, no pack.

Could not inspect: live GitHub beyond snapshots and investigator-saved CI artifacts; full repository `bun test`; Node 22 packed writer; Listing 1 `prepack` as a first-hand run; post-merge packing of tree `bae6be6ae097f85a8f2f9461c038b6b8db020130`. Moriarty's local Darwin Wasm hash `55b01056…` is `REPORTED` in `MORIARTY.md`; I did not find that digest in a saved hash file on recall.

## Audience recheck

I checked every named audience before writing what they still need to do.

| Audience | After this head, do they have something to do? |
| --- | --- |
| Repository maintainers deciding merge of PR 664 | Yes. The copied page, Unreleased changelog sentence, and PR body still omit `-h` while stating a closed discovery exception. The PR body also overstates the documentation test. Follow-ups remain on oracle strength, the leftover rejected-`inv` sentence, and Listing 1's checks-artifact instruction on this unmerged head. |
| Consumers following `examples/hello/typescript/README.md` | Yes for `-h`, and for a checkout of this unmerged head if they download the PR checks Wasm named by Listing 1. The pack, install, greet, and doctor path succeeded in investigator runs that staged a module matching this head's pin `80884d75…`. |
| Operators running the `hello-typescript` greet CLI | Yes. The page names `--help` and `--schema` as the flags read first. `greet -h` and `greet --nope -h` are help discovery. |
| Readers of a rejected greet's streams and receipts | Yes for `-h`. Plain `greet --nope` writes one `startup.failed` line, empty stdout, no receipt, and no `inv`. `greet --nope -h` writes a help receipt. The leftover sentence on README line 62 still speaks of a rejected call's `inv`; line 76 later says a rejected greet writes no receipt and omits `inv`. |

No audience is told there is nothing to do.

## Provisional mapping

Prior statuses were not treated as established. Recheck at this head:

| Prior ID | Mechanism | Recall assessment |
| --- | --- | --- |
| F-1 | README install path | WITHDRAWN. Listings now pack and install. Investigator packed runs installed tarballs outside the workspace. |
| F-2 | First test substring-checks SDL and JSON Schema | CONFIRMED FOLLOW_UP LOW. Current files agree under Holmes and the corrected Moriarty oracle. `minLength` 1→0 still left the first test passing. Maps to W-F-8. |
| F-3 | Rejected greet shared successful `inv` | WITHDRAWN. `greet --nope` wrote no receipt and no `inv`. |
| F-4 | Program does not document where arguments are checked | WITHDRAWN as a missing location statement. README line 62 states the pre-bootstrap check. The remaining `-h` gap is F-8 / W-F-4. |
| F-5 | `inv` derivation and scope undocumented on the consumer page | WITHDRAWN. The copied page documents derivation and scope. Published hashes match independent SHA-256 of the printed preimages and the live heads investigators recorded. |
| F-6 | Closing sentence omitted `greet --nope` | WITHDRAWN. The closing sentence names `greet`, `greet --nope`, and `--schema`. |
| F-7 | PR body omitted rejection, exit 3, and `inv` | WITHDRAWN for those named items. Remaining `-h` omission is tracked with F-8. |
| F-8 | Unqualified exit 3 despite discovery flags | CONFIRMED. `--help` and `--schema` are named. `-h` is still omitted. `greet --nope -h` exits 0. Maps to W-F-4. Severity and disposition are decided below, not by the provisional note. |

New candidates from the provisional note map to W-F-5, W-F-6, W-F-7, and W-F-9.

First-deposition findings: W-F-1 remains the PR-body test overstatement (now W-F-7 as well, same mechanism). W-F-2 was INVESTIGATE pending runtime; runtime is now reported executed, so W-F-4 supersedes it. W-F-3 remains the discovery-test coverage gap (W-F-10).

## Claims used for repairs

**W-C-9.** Proposition: at this head, `greet --nope` exits 3, writes one `startup.failed` line, writes empty stdout, leaves no receipt, and omits `inv`. Assessment: SUPPORTED. Basis: REPORTED, SOURCE of investigator artifacts. Evidence: Holmes `evidence/cli-probe/cases/greet-nope/summary.json` SHA-256 `55930bc7fe80d600da46b9b3bdc22700819fbd385412d275fd7eb7d8b217d097`; Moriarty `evidence/cli-matrix/greet-nope.json` SHA-256 `e6dbbf4605f322646a1d0e3f2945591c59e9eb1346b102e36524dbc92145e50e`. Limits: Bun packed path; finite argv.

**W-C-10.** Proposition: `greet --nope -h` and `greet -h` are help discovery: exit 0, receipt, `resolved` `{"discovery":"help","command":"greet"}`, `inv` `a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca`. Assessment: SUPPORTED. Basis: REPORTED, SOURCE. Evidence: Holmes `greet-nope-h/summary.json` SHA-256 `e973d8a867be898444542c9750d3dc1d33329fab2188bf02222d27b4da1b5700`; Holmes matrix case `greet-h`; Moriarty `greet-nope-h.json` SHA-256 `4503de1f1b0ab9cb4b8bebfcae7bddad53e816dc827450f8fed0370e093ac6e1`. Writer source: `repo:crates/parley-vous-core/src/write/discovery.rs#L257-L262@e155d8c64cdcdb34a1a79983ec4325f06a886d33`. Limits: `--` still ends writer flags; Moriarty `greet -- --help` exited 3.

**W-C-11.** Proposition: the example page, Unreleased changelog example sentence, and snapshotted PR body name `--help` and `--schema` and do not name the flag `-h`. Assessment: SUPPORTED. Basis: SOURCE. Evidence: `repo:examples/hello/typescript/README.md#L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0`; `repo:CHANGELOG.md#L12@52a31b3b2e67f5ac630bd3ee4530a71750e27271`; `snapshots/pr-664.json` body. A token search for the flag `-h` on those three texts found none. `--help` contains the letters `-h` as a substring; that is not the flag.

**W-C-12.** Proposition: the three published README hashes are SHA-256 of the printed compact preimages. Assessment: SUPPORTED. Basis: SOURCE of independent recomputation on recall, REPORTED investigator live heads. Evidence: recall recomputation; Moriarty `evidence/inv-preimage-hashes.txt` SHA-256 `ef9386deb35f35740c2ceff2840294706a8e3f3dc3e7866db4e1644d5edca419`. Values: greet `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`; help `a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca`; schema `3a5f4c7d51c921d36c6c26eb433aa9b8fb93761a2055143b93ffba268bbcb354`.

**W-C-13.** Proposition: the Wasm artifact from PR checks run `50465593854` has SHA-256 `f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758`, while this head's `coreSha256` is `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`, and `pack-core` refuses the mismatch. Assessment: SUPPORTED. Basis: SOURCE of saved modules and stderr; REPORTED download. Evidence: Holmes `wasm-download/parley_vous_wasm.wasm`; Holmes `pack-core-ci-wasm.stderr` SHA-256 `4ccc1e6dcaa74e14d5b10653da45bcbea84b83fce89cfd4ecdd7b29d2a1732a6`; Moriarty `merged-identity.stdout` SHA-256 `90ba6f61b279ae564f017b1acf49b5d1d6e1f92b87a4264f147ee280fac15728` records merge-tree identity `f71a4cce…`. Limits: post-merge packing was not executed.

## Findings

### W-F-4 — Discovery documentation omits `-h`

- Related claims/contracts: W-C-10, W-C-11; prior F-8; first deposition W-F-2; Holmes H-F-1; Moriarty M-F-1; spec §3.2 documentation of argument checking; README line 62; CHANGELOG line 12; PR body.
- Status: CONFIRMED
- Basis: SOURCE, REPORTED
- Evidence: W-C-10, W-C-11; `repo:packages/parley-vous/README.md#L209-L210@cf297257275855203ffcb2bf17d48b80ac7a068d`
- Impact: trigger: a copied-page consumer, greet operator, changelog reader, or PR-body reader treats `-h` as an ordinary greet argument because those papers list `--help` and `--schema` as the flags read first, and say that without a discovery flag an unrecognised argument exits 3 → audience: those readers, and readers of a rejected greet's streams → consequence: they expect `greet --nope -h` or `greet -h` to take the documented rejection path (exit 3, one `startup.failed` line, no receipt) and look for that missing receipt. The writer instead treats `-h` as help, exits 0, writes help lines and a receipt, and does not check `--nope`. The help `inv` is the documented `--help` identity.
- Severity: MODERATE. Rationale: the page now publishes a closed exception that decides usage-error versus discovery. Omitting a writer-owned help alias makes that classification wrong for a common argv. Not HIGH: documented `greet` and `--help` still work; no integrity or compatibility loss of the successful greet. I do not adopt Holmes's LOW: prevalence of `-h` is not the severity question, and the wrong class of outcome is a meaningful bounded impairment of the path this delta documented.
- Prevalence: any invocation that uses `-h` before `--`. Observed on this head in two investigator matrices. No caller census.
- Origin: EXPOSED. The writer already accepted `-h`. The delta added the closed discovery wording that still omits it.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED to example-page, changelog, and PR-body readers. DISCLOSED on the package README, which the test comment says the copied example does not carry.
- Disposition: REQUIRED_REPAIR
- Adverse-consequence rule: CONFIRMED, and (b) holds. Named readers and the wrong action are in the impact chain. Spec §3.2 MUST is that a program document where it checks arguments; that location sentence is present. The closed discovery exception the page uses to qualify that location is false for `-h`. Acceptance records the §3.2 documentation duty. I do not treat the location MUST as wholly unmet. REQUIRED_REPAIR rests on (b), not on style.
- Disagreement: Holmes H-F-1 FOLLOW_UP LOW; Moriarty M-F-1 REQUIRED_REPAIR MODERATE. I follow the adverse-consequence rule rather than either testimony's label.
- Decision relevance: material to merge of the example page this delta asks a copied-example reader to trust. This paper does not issue the merge decision.
- Next check: after wording changes, rerun `greet -h`, `greet --nope -h`, `greet --nope --help`, `greet --nope --schema`, and `greet -- --help`.

### W-F-5 — README still says a rejected call does not share the successful greet's `inv`

- Related claims/contracts: W-C-9; Holmes H-F-2; README lines 62 and 76
- Status: CONFIRMED
- Basis: SOURCE, REPORTED
- Evidence: `repo:examples/hello/typescript/README.md#L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0` and `#L76`; W-C-9
- Impact: trigger: a reader stops at line 62 → audience: copied-page consumers and readers of a rejected greet → consequence: that sentence speaks of a rejected call's `inv` after saying the call leaves no receipt. Line 76 later says a rejected greet writes no receipt and omits `inv`. The live rejected call omitted `inv`.
- Severity: LOW. The later section states the executed behaviour. A hurried reader of line 62 can still form a wrong picture.
- Prevalence: every reader of that paragraph.
- Origin: PRE_EXISTING sentence retained through the delta edit of the same paragraph.
- Intentionality: UNKNOWN
- Disclosure: the later correction is on the same page; it is not marked as a correction of line 62.
- Disposition: FOLLOW_UP
- Adverse-consequence rule: CONFIRMED, but a reader of the copied page as a whole can tell there is no receipt and no `inv`. The leftover sentence is inconsistent, not a current false identity on the page's identity section. Default FOLLOW_UP. Not REQUIRED_REPAIR.
- Decision relevance: spec §2.2 documentation is otherwise present. Follow-up does not by itself settle merge.
- Next check: a repaired paragraph no longer attributes an `inv` to a receipt-less rejection.

### W-F-6 — The new spec 2.2 test does not lock the published hashes or a live receipt

- Related claims/contracts: W-C-12; Holmes H-F-4; Moriarty M-F-3; `scripts/hello-typescript.test.ts` lines 102-108
- Status: CONFIRMED
- Basis: SOURCE, REPORTED
- Evidence: four `toContain` assertions; Holmes hash mutation left the first test passing (`mut-hash.stderr` SHA-256 `6d9effaa19a0aadd2c24307982c3afce56aa16ba9962fea51f224b0902efb60b`); Moriarty `readme-oracle-mutation.json` SHA-256 `ab1c60644b4046bb2649a60ffc227b4d7520926827fb9cbc64c7a3b727bc20e9`
- Impact: trigger: the page keeps the four asserted substrings but publishes a wrong hash → audience: maintainers treating the new assertions as the §2.2 lock → consequence: the first test can pass while the published identity is false. Current hashes matched.
- Severity: LOW. Current page hashes are correct. The gap is oracle strength.
- Prevalence: documentation drift that preserves the four substrings.
- Origin: INTRODUCED by the delta test.
- Intentionality: UNKNOWN as to hashes; the test comment states the §2.2 documentation duty.
- Disclosure: the substring assertions are visible in the test file.
- Disposition: FOLLOW_UP
- Adverse-consequence rule: no current false hash. A future maintainer might miss drift; that is not a present wrong identity. FOLLOW_UP.
- Decision relevance: spec §2.2 requires documentation, which the page now supplies and which execution checked.
- Next check: assert the three published hashes, or recompute `inv` from a packed run.

### W-F-7 — PR body overstates the documentation test

- Related claims/contracts: first deposition W-F-1, W-C-4; PR body sentence "It also requires the example page to state the `inv` derivation and scope."
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: `repo:scripts/hello-typescript.test.ts#L102-L108@4d6812ca2b60265b6623d483823a3d0b69eef5df`; snapshotted PR body
- Impact: trigger: a maintainer treats the PR body's test sentence as true → audience: maintainers deciding merge → consequence: may conclude §2.2 derivation and scope are mechanically required by the test when the test only requires four substrings. The page itself is still there to read.
- Severity: LOW
- Prevalence: the snapshotted body. Holmes reported a live body SHA-256 match.
- Origin: INTRODUCED in this pull request's description as snapshotted.
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED on the PR body as a stronger claim than the test.
- Disposition: FOLLOW_UP
- Adverse-consequence rule: review impairment is bounded; a maintainer can still read the page. FOLLOW_UP, not REQUIRED_REPAIR.
- Decision relevance: does not by itself settle merge.
- Next check: compare any later PR body to the test assertions.

### W-F-8 — First maintained test still does not lock SDL and JSON Schema agreement

- Related claims/contracts: prior F-2; Holmes H-F-3; Moriarty M-F-2
- Status: CONFIRMED
- Basis: SOURCE, REPORTED
- Evidence: test lines 76-87; Holmes `mut-minlength.stderr` SHA-256 `ece2723533636d12f08a5318a4ecc5d862792b6acb0bb9efa1f322d21b4dffa3`; Holmes SDL comparison; Moriarty corrected agreement JSON SHA-256 `d59cff6315ddf6c4a5268263f056709e0764e2fbd87b5d37014a156d0ea67fee`
- Impact: trigger: a later constraint-only drift → audience: maintainers relying on the first test → consequence: the first test can pass while the JSON Schema no longer matches the SDL. Current files agree.
- Severity: LOW
- Prevalence: future drift; current agreement holds.
- Origin: PRE_EXISTING
- Intentionality: UNKNOWN
- Disclosure: the test assertions are visible.
- Disposition: FOLLOW_UP
- Adverse-consequence rule: no current disagreement. FOLLOW_UP.
- Decision relevance: issue 217 does not require a lowering lock.
- Next check: a constraint mutation such as greeting `minLength` should fail a locking test.

### W-F-9 — Listing 1's checks-run Wasm does not match this unmerged head's pin

- Related claims/contracts: README Listing 1; Holmes H-A-6; Moriarty M-A-7; W-C-13
- Status: CONFIRMED
- Basis: SOURCE, REPORTED
- Evidence: README line 16 tells a consumer to download `parley-vous-core-wasm` from the checks run for the checkout commit. Saved PR-run module SHA-256 `f71a4cce…`. Head pin `80884d75…`. `pack-core` stderr: "The bundled module differs from its package's SHA-256." Investigators staged a pin-matching module for packed probes. Merge-tree identity equals `f71a4cce…`, current main's pin.
- Impact: trigger: a consumer of this unmerged head follows Listing 1 and stages the PR checks artifact → audience: README consumers of this head → consequence: packing fails, so the documented consumer path cannot start. After merge into current main, the pin becomes `f71a4cce…`, which matches that artifact. Listing 1 text was not changed in this delta.
- Severity: MODERATE for an unmerged-head consumer: the documented pack path fails. Not HIGH: a pin-matching module lets the same listings succeed, and merge takes main's pin.
- Prevalence: this PR head while main's pin differs. Observed on run `50465593854`.
- Origin: PRE_EXISTING listing wording, exposed by main's pin moving after the merge-base. Not introduced by the three-file delta.
- Intentionality: UNKNOWN
- Disclosure: Listing 1 does not say a pull-request checks run builds the merge commit.
- Disposition: FOLLOW_UP
- Adverse-consequence rule: (b) and a conditional (c) hold for an unmerged-head consumer. REQUIRED_REPAIR is permitted, not automatic. I keep FOLLOW_UP because the requested decision is merge into main; investigator packed runs of this head succeeded with a module matching this head's pin; the mismatch is explained by the merge-ref artifact; Listing 1 was not part of this delta. Unmerged-head consumers are not told they have nothing to do.
- Decision relevance: F-1's missing-install mechanism is withdrawn. This remaining Listing 1 identity issue is a follow-up for this merge examination.
- Next check: after merge, confirm the merged pin matches the checks artifact for that merge commit; on a PR checkout, confirm Listing 1 names a module whose SHA-256 equals that checkout's pin.

### W-F-10 — Discovery-exception claims are not exercised by the example test

- Related claims/contracts: first deposition W-F-3; README and CHANGELOG discovery sentences; W-C-10
- Status: CONFIRMED as test coverage of the papers; not a product failure of `--help` or `--schema`
- Basis: SOURCE, REPORTED
- Evidence: the test runs `greet`, `greet --nope`, and `--schema`. It does not run `--help` or `-h`. Investigator matrices showed `greet --nope --help` and `greet --nope --schema` exit 0.
- Impact: trigger: a maintainer reads the test as proof of the README discovery sentences → audience: maintainers → consequence: the test cannot show those argv.
- Severity: LOW
- Prevalence: this test file at this head.
- Origin: INTRODUCED with the discovery sentences; the test gained substring checks, not discovery runs of `--help`.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED on the PR body; DISCLOSED if the test file is read.
- Disposition: FOLLOW_UP
- Adverse-consequence rule: coverage gap, not a current CLI failure of the named flags. FOLLOW_UP.
- Decision relevance: behavioural truth of `--help` and `--schema` was checked by investigator probes, not by the maintained test.
- Next check: if the maintained test is extended, include `--help`, `-h`, and `--schema` with a bad greet argument, and `-- --help` as the control that remains a rejection.

### Withdrawn prior mechanisms

F-1, F-3, F-4 as a missing location statement, F-5, F-6, and F-7 for rejection, exit 3, and `inv` are WITHDRAWN at this head. WITHDRAWN findings retain no active repair obligation. F-4 and F-7 leave the `-h` remainder on W-F-4.

## Repair Menu

Proposed repairs remain `PROPOSED`. None has been applied to the candidate. Ordered by impact and decision necessity, then yield per effort.

### W-R-1 — Name `-h` on the example page

- Finding IDs: W-F-4
- Type: DOC
- Concrete edit: on `examples/hello/typescript/README.md` line 62, replace the closed list with a list that names `-h`. Proposed wording: "The tool checks `greet` arguments before the bootstrap line, unless the call is discovery. `--help`, `-h`, and `--schema` are read first: `greet --nope --help`, `greet --nope -h`, and `greet --nope --schema` each exit 0 and write a receipt, and the unrecognised argument is not checked. Without a discovery flag, an unrecognised argument, or `--name` with no target, writes one `startup.failed` line on stderr, writes nothing on stdout, leaves no receipt, and exits 3." On line 76, after the `--help` identity sentence, add that a `-h` run is the same help discovery and has the same help `inv`. Do not claim combined-flag order beyond what execution showed: `--schema` wins over `--help`.
- Audience: copied-page consumers; greet operators; readers of rejected-greet streams
- Rationale: required by W-F-4. Reader: a copied-page operator. Wrong action: treat `-h` as a non-discovery argument and expect `greet --nope -h` to exit 3 with no receipt. Contract cited: spec §3.2 documentation of where arguments are checked, as recorded in the acceptance criteria; the page's own closed exception is the operator contract of the copied example. Package README and `discovery.rs` already treat `-h` as help.
- Effort: 15–30 minutes, assuming no CLI change
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: none
- Acceptance check: the copied page names `-h`; `greet --nope -h` still exits 0 with help `inv` `a902fd00…`; `greet --nope` still exits 3 with no receipt
- Validation: PROPOSED. Replacement claims about `-h` match W-C-10. Not implemented.

### W-R-2 — Name `-h` in the Unreleased changelog sentence

- Finding IDs: W-F-4
- Type: CHANGELOG
- Concrete edit: change "unless `--help` or `--schema` is present" to "unless `--help`, `-h`, or `--schema` is present"
- Audience: changelog readers; maintainers
- Rationale: same wrong action as W-R-1 for a changelog reader who never opens the example page. Same citation.
- Effort: 5–10 minutes
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: W-R-1 for a consistent operator story
- Acceptance check: Unreleased example entry names `-h`
- Validation: PROPOSED

### W-R-3 — Name `-h` in the PR body

- Finding IDs: W-F-4
- Type: PR_BODY
- Concrete edit: change "unless `--help` or `--schema` is present" to "unless `--help`, `-h`, or `--schema` is present"
- Audience: maintainers and other PR-body readers
- Rationale: same exclusive list, same wrong action
- Effort: 5 minutes
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: none
- Acceptance check: PR body names `-h`
- Validation: PROPOSED. GitHub body edits are outside this case's authorized actions.

### W-R-4 — Drop the leftover rejected-`inv` sentence

- Finding IDs: W-F-5
- Type: DOC
- Concrete edit: on README line 62, end the paragraph at the exit-3 sentence, or replace the leftover clause with "A rejected greet writes no receipt and omits `inv`." Line 76 already states that.
- Audience: copied-page consumers; rejected-stream readers
- Rationale: removes the implication that a receipt-less rejection has an `inv`
- Effort: 10 minutes
- Disposition: FOLLOW_UP
- Scope: THIS_CHANGE
- Dependencies: convenient to do with W-R-1
- Acceptance check: line 62 no longer speaks of a rejected call's `inv`
- Validation: PROPOSED

### W-R-5 — Tell the truth about the documentation test in the PR body

- Finding IDs: W-F-7
- Type: PR_BODY
- Concrete edit: replace "It also requires the example page to state the `inv` derivation and scope." with a sentence that the test requires four substrings (`SHA-256`, the preimage line, `no declared inputs`, `hello-typescript`) and does not lock the published hashes.
- Audience: maintainers
- Rationale: stops a maintainer treating the test as a complete §2.2 lock
- Effort: 10 minutes
- Disposition: FOLLOW_UP
- Scope: THIS_CHANGE
- Dependencies: W-R-3 if both PR-body edits land together
- Acceptance check: the body no longer claims the test requires derivation and scope as such
- Validation: PROPOSED

### W-R-6 — Lock published `inv` hashes or a live receipt

- Finding IDs: W-F-6
- Type: TEST
- Concrete edit: in the first test, require the three published hashes; or in the packed-run test, recompute `inv` from the live receipt head and compare it to the page
- Audience: maintainers
- Rationale: the current substring lock misses a wrong published hash
- Effort: 1–2 hours, assuming the packed fixture already exists
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none. A hash mutation that currently passes should fail after this lands.
- Acceptance check: replacing the greet hash with 64 zeros fails the test; the current page still passes
- Validation: PROPOSED. Mutation calibration is not a maintained test until landed.

### W-R-7 — Lock SDL and JSON Schema agreement

- Finding IDs: W-F-8
- Type: TEST
- Concrete edit: compare `HelloGreeting` fields and constraints, not substrings and property presence. Exclude `SchemaRef` envelope fields.
- Audience: maintainers
- Rationale: prior F-2 remains an oracle gap. Current files agree.
- Effort: 1–3 hours
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none. Greeting `minLength` 1→0 should fail after this lands.
- Acceptance check: the current mutation that still passes the first test fails the new lock
- Validation: PROPOSED

### W-R-8 — Exercise discovery, including `-h`, in the maintained test

- Finding IDs: W-F-4, W-F-10
- Type: TEST
- Concrete edit: after the packed build, run `greet --nope --help`, `greet --nope -h`, and `greet --nope --schema`; expect exit 0 and a receipt. Keep `greet --nope` as exit 3. Optionally run `greet -- --help` and expect exit 3.
- Audience: maintainers
- Rationale: locks the discovery exception the page now states, including the alias W-R-1 would name
- Effort: 1–2 hours
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: W-R-1 if the test is also to require the page to name `-h`
- Acceptance check: omitting `-h` from the tool would fail the new cases; current head would pass
- Validation: PROPOSED. Investigator matrices are not this maintained test.

### W-R-9 — Tell a PR-checkout consumer which Wasm Listing 1 needs

- Finding IDs: W-F-9
- Type: DOC
- Concrete edit: on README line 16, say that a pull-request checks run builds the merge commit, and that the staged module's SHA-256 must equal this checkout's `coreSha256`. On this unmerged head that pin is `80884d75…`; the saved PR checks artifact is `f71a4cce…`.
- Audience: README consumers of a PR checkout; maintainers
- Rationale: Listing 1 as written sends an unmerged-head consumer to an artifact `pack-core` refuses. After merge into current main the pins match.
- Effort: 20–40 minutes, plus a check of `docs/ARCHITECTURE.md` if that page carries the same rule
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: a consumer of a given checkout can tell which module hash Listing 1 requires
- Validation: PROPOSED. I did not re-read `docs/ARCHITECTURE.md` on recall.

No CODE repair is proposed. The greet CLI matched the documented success, plain rejection, `--help`, and `--schema` paths in the investigator runs. `-h` behaviour is the writer's, and the required change is documentation.

Wider improvements kept separate: documenting `--human`, `--humanize`, and `--dry-run` on the example page; Node 22 repetition; full `bun test`. Those were not findings of this recall.

## Probe Triage

Every material probe from Holmes, Moriarty, and the first deposition is assigned. A proposed destination is not a maintained or validated test. Destinations remain `PROPOSED`.

| ID | Originating attempt / artifacts | Intended contract | Disposition | Rationale | Proposed suite / budget | Linked repairs | Validation and remaining work |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W-P-1 | Holmes H-A-1; Moriarty M-A-3; `hello-test.stderr` / `hello-typescript-test.stderr` | Issue 217 packed install, build, run, doctor | PROMOTE | The maintained test already expresses this contract and passed 2/0 in both investigator runs | Existing `scripts/hello-typescript.test.ts` | none required | Already maintained. Remaining: Node 22 not re-executed here |
| W-P-2 | Holmes H-A-2; Moriarty M-A-3 checker and typecheck | Repository `bun run check` and `bun run typecheck` | PROMOTE | These are already maintained gates and exited 0 | Existing repository scripts | none | Full `bun test` still unrun locally |
| W-P-3 | Holmes H-A-3 `cli-probe.py`; Moriarty M-A-4 `cli-matrix.ts` | Discovery versus rejection, including `-h` | MINIMIZE_THEN_PROMOTE | Extract `greet --nope --help`, `greet --nope -h`, `greet --nope --schema`, `greet -h`, and `greet -- --help` from the matrices | Add those argv to the packed-run test; keep the matrices as case evidence | W-R-8, W-R-1 | Extracted test not written. Oracle: exit, receipt presence, help `inv` for `-h` |
| W-P-4 | Holmes H-A-4; Moriarty M-A-2 `inv-preimage-hashes.txt` | Spec 2.2 published identities | MINIMIZE_THEN_PROMOTE | A three-hash or live-receipt assertion is the lock the current test lacks | First test or packed-run test | W-R-6 | Current hashes match. Proposed test not landed |
| W-P-5 | Holmes H-A-5; Moriarty M-A-8 corrected oracle | SDL / JSON Schema agreement | MINIMIZE_THEN_PROMOTE | Current agreement was inspected; the maintained test does not lock constraints | First test, HelloGreeting fields only | W-R-7 | Proposed lock not landed |
| W-P-6 | Moriarty faulty SDL v1 `followups/sdl-schema-agreement.json` | Same agreement contract | ARCHIVE | Treated `SchemaRef.id` / `version` as HelloGreeting fields and reported a false disagreement. Cannot support an accusation. Correction: `sdl-schema-agreement-corrected.json` | none | none | Archived with correction |
| W-P-7 | Holmes H-A-6; Moriarty M-A-7 CI Wasm download and `pack-core` | Listing 1 pin identity | ARCHIVE | Examination-setup fact for this head: PR-run module `f71a4cce…` versus pin `80884d75…`. Not a maintained example test | Optional later listing check after W-R-9 | W-R-9 | Post-merge packing not executed |
| W-P-8 | Holmes H-A-7 hash/preimage mutations; Moriarty M-A-9 README oracle mutation | Spec 2.2 test oracle | ARCHIVE | Calibration of the current substring lock, not a product regression | Informs W-R-6 | W-R-6 | Keep as case evidence |
| W-P-9 | Holmes H-A-8 red documentation assertion | PR red claim | ARCHIVE | Ancestor page failed on the missing preimage line. Historical red, not a current defect | none | none | Holmes executed; Moriarty inspected only |
| W-P-10 | Holmes H-A-9 `minLength` mutation | Prior F-2 oracle | ARCHIVE | Calibration: first test still passed. Informs W-R-7 | Informs W-R-7 | W-R-7 | One constraint mutation |
| W-P-11 | Holmes H-A-10 cwd probe | `inv` independent of working directory | MINIMIZE_THEN_PROMOTE | Two directories produced the same greet `inv`. A two-cwd packed check would lock the scope sentence | Optional packed-run addition | none | Session variation still untested |
| W-P-12 | Moriarty M-A-5 success-then-reject | Later refusal does not rewrite a successful receipt | ARCHIVE | Maintained test already checks `greet --nope` writes no receipt. This pair is investigative | none | none | Retention after count 10 untested |
| W-P-13 | Moriarty M-A-6 README listings 1–3 | F-1 consumer pack/install path | ARCHIVE | Listings succeeded with a pin-matching module. Listing probe inherited ambient history | none | W-R-9 for Listing 1 identity | Isolated matrix remains the identity witness |
| W-P-14 | Moriarty listing-history side effect, run `01MA6R4ADWMZS36TEV19WSXR32` | History isolation of the listing probe | ARCHIVE | Faulty isolation: ambient HOME/XDG; history line not deleted. Doctor success still stands for the captured scratch receipt, not as an isolated-history witness | none | none | Archived with that correction |
| W-P-15 | Moriarty M-A-1 sealed identity | Case basis | ARCHIVE | Setup check, not a product test | none | none | none |
| W-P-16 | Moriarty local Darwin Wasm build; reported `55b01056…` | Pin identity of a host rebuild | ARCHIVE | Host/pin fact. Packed probes used pin-matching bytes. I did not re-hash that local module on recall | none | none | Linux rebuild not performed |
| W-P-17 | Holmes pin-matching module from merge-base checks run `50459019227` | Staging a module that matches this head's pin | RETAIN_IN_SPECIALIZED_SUITE | Packing needs a module whose SHA-256 equals `coreSha256`. That is compatibility/packing coverage, not an example-unit test | Existing pack-core pin check | W-R-9 | Already how investigators staged the core |
| W-P-18 | First deposition W-A-1, W-A-2, W-A-3 | Packed test, hash match, discovery argv | ARCHIVE | First deposition ran nothing. Later investigator probes cover those hypotheses | none | none | No first-deposition artifacts exist |
| W-P-19 | Moriarty M-A-10 prior-finding battery | Recheck F-1 through F-8 | ARCHIVE | Recheck record, not a suite | none | W-R-1 for remaining F-8 | none |
| W-P-20 | Holmes `mut-schema.stderr` property-rename failure | First test's property-presence check | ARCHIVE | Shows the current test can fail a renamed property. Not a constraint lock | Informs W-R-7 | W-R-7 | Calibration only |

Holmes H-A-3 and Moriarty M-A-4 also rechecked F-3 and the named `--help` / `--schema` exception. Those negative results stay with W-P-3; they do not need a second destination.

## Path this paper would name, without deciding

If a later decision required repairs, the documentation repairs for W-F-4 are W-R-1, W-R-2, and W-R-3. Follow-ups W-R-4 through W-R-9 stay batched. This paper does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.

## Limits

- Recall inspection of investigator artifacts is not a second execution.
- DELTA_ANCESTOR: unchanged pull-request files outside the delta and its contracts were not fully re-audited.
- Finite CLI cases do not prove every argv.
- `--human`, `--dry-run`, secrets, and concurrent retention were not probed by the papers I read.
- Listing 1 `prepack` was executed by Moriarty with a pin-matching module, not by me.
- Two investigators running similar matrices are corroboration only as their methods, inputs, and oracles warrant. Both used a pin-matching module and a packed consumer directory.
- The frozen first deposition remains the first-read record, including its then-unexecuted claims.

I can follow the packed greet path and the identity section. I cannot tell a copied-page operator, from the current page, that `-h` is help. That is the repair this recall requires.

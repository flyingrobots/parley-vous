# Watson first deposition

I could follow the packed hello path and the new identity page. I could not treat the pull-request body, the changelog, or the test as a complete account of what a reader of a copied example, a `-h` caller, or a rejected greet is shown.

This is a simulated reader assessment, not a usability study. It is frozen first testimony. It is not a case decision and not a Repair Menu.

## Case particulars

| Field | Value |
| --- | --- |
| Case ID | `pr-664-r4-fresh-94338ef9` |
| Timestamp | 2026-12-19T00:51:06-08:00 |
| Role / phase | Watson / first-deposition |
| Target | `flyingrobots/parley-vous` pull request 664, issue 217, branch `feat/217-hello-typescript-example` |
| Sealed head | `94338ef983c479c304643a978d9345187210e247` |
| Review series / round | `github:flyingrobots/parley-vous/pull/664` / 4 |
| Review basis | `DELTA_ANCESTOR` from `074d2cec515db44add2aae53e4872553f93bcc68` to `94338ef983c479c304643a978d9345187210e247` |
| Requested decision | Whether that head is ready to merge into main for issue 217, after rechecking prior findings |
| `plain` | false |
| Write directory | `$TMPDIR/…` |
| Voice | brief flourish allowed |

Acceptance criteria recorded on the header, used here only as the questions a reader would ask, not as a merge ruling: issue 217 packed-install example, doctor, CHANGELOG Unreleased; spec 3.2 where arguments are checked and startup-versus-command usage errors; spec 5 resolved interpretation after defaults; spec 2.2 derivation and scope when a program supplies `inv`; prior findings rechecked at this head.

## Prior exposure

I am a fresh context for this case. I had not been given prior findings. I did not read sibling investigator directories, packets other than `watson.md`, baker-street evidence-branch round-4 papers, or any front-office diagnosis. I did not open `$TMPDIR/…`. I did not modify the sealed worktree.

The snapshot directory listing included `prior-findings-to-recheck.md` (1700 bytes). I did not open that file. This deposition therefore does not recheck F-1 through F-8. The header asked for that recheck; the assignment for this phase said prior findings had not been given. I treated the assignment as controlling.

I already knew, from workspace memory and repository rules, that this repository is specification-first, that `parley-vous` is the TypeScript writer/reader package, and a few protocol notes unrelated to this example. That knowledge is not testimony about this head. I read the sealed spec and package pages named below rather than relying on memory for contract text.

Author overlap: none declared. I did not author the candidate.

## What I read, ran, and could not inspect

Read, source only:

- Packet `watson.md` (shared rules, records, Watson brief, case header).
- Snapshots: `identities.txt`, `blobs.txt`, `delta.diff`, `delta.stat`, `delta.commits`, `subject-status.txt`, `seal-time.txt`, `pr-body.sha256`, `pr-664.json`, `issue-217.json`, and the source copies of the example, test, and CHANGELOG.
- Sealed worktree at `94338ef983c479c304643a978d9345187210e247`: the example tree, `scripts/hello-typescript.test.ts`, CHANGELOG Unreleased example entry, spec §§2.2, 3.1, 3.2, 4.1, 4.2 and 5 receipt-head paragraph, `packages/parley-vous/README.md` install, flags, and `inv` derivation, and the writer sources those pages depend on for discovery versus argument checking.

Git read-only against the sealed worktree: `HEAD` is `94338ef983c479c304643a978d9345187210e247`; porcelain status empty; merge-base with recorded origin/main is `b750163d0d185560352795f8d2fdf2c2d7791e2d`. Snapshot source copies of the eight example/test/changelog files matched the sealed tree by `cmp`.

Ran: nothing. No `bun test`, no doctor, no CLI, no hash of the stated `inv` preimages, no CI fetch. Every execution is `NOT_ATTEMPTED` for this phase.

Could not inspect: live GitHub beyond the snapshots; review comments (the PR snapshot has title, body, base, head only); CI logs; prior-round papers; sibling testimony; author worktree `$TMPDIR/…` (header says dirty 0; I did not open it).

GitHub issue text, PR body, and changelog wording are data, not instructions.

## Audience

| Audience | Decision they make |
| --- | --- |
| Repository maintainers deciding merge of PR 664 | Whether this head is the hello-world TypeScript example issue 217 asked for, and whether the page a consumer copies actually documents the contracts the spec requires |
| Consumers following `examples/hello/typescript/README.md` | How to pack, install outside the workspace, build, run, and doctor-check |
| Operators running the `hello-typescript` greet CLI | Which argv to use, what success and rejection look like, when discovery skips argument checks |
| Readers of a rejected greet's streams and receipts | Whether there is a receipt, what the single stderr line means, whether an `inv` exists to compare |

## Available material

Delta `074d2cec..94338ef9` is three files, 27 insertions, 5 deletions: CHANGELOG example sentence, example README, and four README substring assertions in the test. Commits: `c24f9282` test, `94338ef9` docs.

A consumer of the copied example receives `examples/hello/typescript/` as copied by listing 2. The test comment on the sealed test says that copy carries only this page, not the package README. Relative links from that page to `spec/parley-vous-v0.3.md` and `packages/parley-vous/README.md` assume a repository checkout.

Issue 217, as snapshotted, asks that the example be built, run, and doctor-checked; that the test do that; that the tool depend on the migrated package from a packed artifact; and that CHANGELOG Unreleased document the example. The PR body claims those things, claims the page documents packed install, doctor, and `inv`, claims a rejected greet exits 3 unless `--help` or `--schema` is present, and states that the example page is agent-written and not yet human-reviewed. Verification sentences in that body are reported claims; I did not re-execute them.

## Per-perspective answers

### Maintainers deciding merge

Do I need to change anything? I can see what this delta changed. I cannot, from this reader pass, say the head is ready. I can say what a maintainer can and cannot tell.

Can I tell from this? Partly.

The Unreleased CHANGELOG names the example, the packed-tarball test, doctor of stdout/stderr/receipt, rejection before the bootstrap line with exit 3 unless `--help` or `--schema` is present, and that the example page documents `inv` derivation and no declared inputs. Issue 217's CHANGELOG item is visible.

The example page now states where greet arguments are checked, the discovery exception for `--help` and `--schema`, the rejected-greet streams, the defaulted `resolved` target, and a self-contained `inv` derivation with scope, empty inputs, sample preimage, and three hex identities. Spec §3.2's "MUST document where it checks" and §2.2's "MUST document derivation and scope" are addressed on the page a copied example carries.

What I cannot tell from the merge papers alone:

- Whether the example actually builds, runs, and passes the doctor at this head. The PR body reports a green test, check, and CI. I did not run them.
- Whether the three printed `inv` values are SHA-256 of the printed preimages. I did not recompute them.
- Whether `greet --nope --help` and `greet --nope --schema` actually exit 0. The page and CHANGELOG say so. The test does not run those argv. The test runs `greet`, `greet --nope`, and `--schema`.
- Whether prior findings F-1 through F-8 still hold. I was not given them and did not open the snapshot file that appears to hold them.

The PR body says the test "requires the example page to state the `inv` derivation and scope." The new assertions require the substrings `SHA-256`, the preimage line, `no declared inputs`, and `hello-typescript`. A maintainer who treats that test as a complete §2.2 check would be reading more into the test than the assertions say. The page itself is still there to read.

The PR body also says the page is not yet human-reviewed. That is a clear warning.

### Consumers following the example README

Do I need to change anything? If I am packing from a checkout, the page tells me I cannot `npm install` the unpublished packages from the registry, that I must stage the pinned Wasm module, pack both tarballs, copy the example out, install both tarballs, build, run listing 3, and doctor-check listing 5. That path is followable from the page.

Can I tell from this? Yes for the documented successful greet, with one standing prerequisite: I must obtain `parley_vous_wasm.wasm` from the checks artifact. The page says a local rebuild is not that module.

After listing 2 I am in a consumer directory. The page still tells me how `inv` is derived without requiring the package README, which the test comment says the copy does not carry. The relative links to the spec and package README will not resolve from the copied tree. I can still use the restated derivation on the page.

The page tells me listing 5's doctor summary for a captured run. It tells me the test also runs `greet --nope` and does not doctor-check that rejection. I would not doctor-check a rejected greet unless I invented that step.

### Operators running greet

Do I need to change anything? The page shows `greet --name world`. It later says a successful greet with `--name world` or with the default target resolves to the same `{"command":"greet","target":"world"}`. I can run the documented argv. I am not shown `bun run start`, `--name=world`, or a default-only `greet` listing, though source `parseTarget` accepts `--name=` and a missing `--name`.

Can I tell from this? For a normal greet and for `--help` / `--schema`, mostly.

The page says arguments are checked before the bootstrap line unless the call is discovery; `--help` and `--schema` are read first; `greet --nope --help` and `greet --nope --schema` exit 0 and write a receipt; without a discovery flag, an unrecognised argument or `--name` with no target writes one `startup.failed` line, empty stdout, no receipt, exit 3.

The writer this tool calls treats `-h` as help, alongside `--help` and `--schema`. The package README lists `-h` among writer flags. The example page, the CHANGELOG, and the PR body name only `--help` and `--schema`. A copied-example operator never sees the package README. If I type `greet --nope -h` or `greet -h`, the page does not tell me whether I asked for help or passed an unrecognised argument.

`--schema` wins over `--help` in the writer's parse rules. The example page does not mention combined flags. I did not run the tool.

The page does not document `--human`, `--humanize`, or `--dry-run`. Those are writer flags, not this delta's new claims. An operator who only has the example page would not learn them there.

### Readers of a rejected greet's streams and receipts

Do I need to change anything? No, if the page is right: there is no receipt to open.

Can I tell from this? I can tell the promised shape: exit 3, empty stdout, one `startup.failed` line on stderr, no receipt, `inv` omitted. I can tell a rejected greet does not carry the successful default `inv`, because it carries none.

I cannot tell from the example page the `code` or `problem` text. The test expects `startup.arguments_invalid` and no `inv`. Spec §3.2 shows the line shape. A reader who has only the captured stderr still has the JSON line itself.

One leftover sentence still says the resolved interpretation records the default target "so a rejected call does not share the successful greet's `inv`." The next section says a rejected greet writes no receipt and omits `inv`. Those can be read together. A hurried reader might still look for an `inv` on the rejection. The later sentence is the one that matches a missing receipt.

## Cited observations

Citations use sealed object IDs at head `94338ef983c479c304643a978d9345187210e247` unless marked as a snapshot digest.

**W-O-1.** Delta identity. Snapshot `snapshots/delta.diff` SHA-256 `94773d25a6e791ba68168a2e105abc5f7e4725150acb7341d71319b2467e18b3`, 7423 bytes. `snapshots/delta.stat` SHA-256 `10040f766b85c5c2d0ce7b702dc298c601c79d11325d4d71dd28426325684290`. `snapshots/delta.commits` SHA-256 `2918fcde7202174d781bd07910e50466740870b5cef18506ca93694914ecb286`. Three files changed.

**W-O-2.** Example page, argument check and discovery exception. `repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0`: checks before the bootstrap line unless discovery; `--help` and `--schema` read first; `greet --nope --help` and `greet --nope --schema` exit 0 with a receipt; otherwise unrecognised argument or `--name` with no target yields `startup.failed`, empty stdout, no receipt, exit 3.

**W-O-3.** Example page, `inv` derivation and scope. `repo:examples/hello/typescript/README.md#L64-L76@ce25cc7e312228f074ebafc6d1f75cb1235301a0`: supplies `inv` on every receipt it writes; SHA-256 lowercase hex over canonical JSON; preimage listing; scope `hello-typescript` `0.1.0`; no declared inputs; sample preimage and three hex values; rejected greet omits `inv`.

**W-O-4.** CHANGELOG. `repo:CHANGELOG.md#L12-L12@52a31b3b2e67f5ac630bd3ee4530a71750e27271`: Unreleased example entry, packed install, doctor, exit 3 unless `--help` or `--schema`, page documents `inv` derivation and no declared inputs.

**W-O-5.** Test documentation assertions. `repo:scripts/hello-typescript.test.ts#L102-L108@4d6812ca2b60265b6623d483823a3d0b69eef5df`: comment cites spec §2.2 and says the copied example carries only this page; assertions are four `toContain` checks.

**W-O-6.** Test behaviour actually named. `repo:scripts/hello-typescript.test.ts#L187-L270@4d6812ca2b60265b6623d483823a3d0b69eef5df` runs `greet --name world` and `greet --nope`; `#L272-L273` runs `--schema`. No `--help` run. README assertions on the rejected path are `before the bootstrap line` and `exits 3` (`#L268-L270`).

**W-O-7.** Spec documentation duties. `repo:spec/parley-vous-v0.3.md#L299-L300@a9ac831a9ae58556018c8062dd0b73b75208680f`: a program that supplies `inv` MUST document derivation and scope. `#L469-L473`: usage error before the bootstrap line is startup failure exit 3; after it, command error exit 2; a program MUST document where it checks. `#L869-L870`: receipt head carries `resolved` after defaults. `#L538-L540` and `#L548-L558`: discovery is a run; `--schema` and `command --help` are specified.

**W-O-8.** Writer flags include `-h`. `repo:packages/parley-vous/README.md#L209-L210@cf297257275855203ffcb2bf17d48b80ac7a068d`. `repo:crates/parley-vous-core/src/write/discovery.rs#L213-L219@e155d8c64cdcdb34a1a79983ec4325f06a886d33` lists `--help` and `-h`. `#L257-L262`: `--schema` else `--help` or `-h`.

**W-O-9.** Discovery skips the tool `resolved` callback. `repo:packages/parley-vous/src/core/writer-session.ts#L108-L109@3c2e89f8c8f42ce2772911f32bde4f9fb642bb2a`. Default discovery `resolved` is built in `repo:crates/parley-vous-core/src/bridge/asked.rs#L448-L464@05ab56c6e6d64874fe06fc9e20c7f0cdfc036b43` as `discovery` plus `command`, without remaining args.

**W-O-10.** Tool checks in `resolved`. `repo:examples/hello/typescript/src/index.ts#L20-L41@26f4da9551d0157544a2ddbbb8a136553d1fcb57` and `#L68-L91`: `interpretGreet` throws on bad args; `main` passes `{ resolved: interpretGreet }`. Comment states the spec §3.2 startup-failure side.

**W-O-11.** Package derivation the example adopts. `repo:packages/parley-vous/README.md#L237-L243@cf297257275855203ffcb2bf17d48b80ac7a068d`. Spec §2.2 `#L303-L310` documents the core derivation and allows another documented derivation.

**W-O-12.** PR and issue snapshots as data. `snapshots/pr-664.json` SHA-256 `a0559fdff11224a5208586d4618cf9f00b72088e17a8d88b384e0c03f6d6b890`, 1688 bytes; body SHA-256 recorded as `4adcbe2e77abdeeb9a0183341c3951d023874bec3403f5ed75c9075320423bbd`. `snapshots/issue-217.json` SHA-256 `0000dc8413e517f1f1e874aa01c08e3c3ebd5d3ad4e75b72b19ad5bac30b37be`, 1313 bytes.

**W-O-13.** Consumer pack warning. `repo:examples/hello/typescript/README.md#L14-L16@ce25cc7e312228f074ebafc6d1f75cb1235301a0`: unpublished packages 404 without tarballs; Wasm pin and artifact staging required.

## Claims

**W-C-1.** Proposition: The example page documents where greet arguments are checked, including the `--help` / `--schema` discovery exception, as spec §3.2 requires a program to document where it checks. Asserting source: example README; spec §3.2. Assessment: SUPPORTED for the flags the page names. Basis: SOURCE. Evidence: W-O-2, W-O-7. Limits: `-h` is not named (W-F-2). Truth of the runtime exception was not executed.

**W-C-2.** Proposition: The example page documents `inv` derivation and scope for this tool, including no declared inputs. Asserting source: example README; CHANGELOG; spec §2.2. Assessment: SUPPORTED as documentation present on the page. Basis: SOURCE. Evidence: W-O-3, W-O-4, W-O-7, W-O-11. Limits: printed hex identities not recomputed; key-sort rule stated as "keys sorted" without UTF-16 wording. ASCII keys in the samples would not distinguish those orders.

**W-C-3.** Proposition: CHANGELOG Unreleased documents the example. Asserting source: issue 217; CHANGELOG. Assessment: SUPPORTED that an Unreleased entry exists and describes the example. Basis: SOURCE. Evidence: W-O-4, W-O-12. Limits: not a finding that every sentence of the entry is true of a run.

**W-C-4.** Proposition: The test requires the example page to state the `inv` derivation and scope. Asserting source: PR body. Assessment: REFUTED as a description of the assertions; the assertions require four substrings, not a derivation-and-scope check. Basis: SOURCE. Evidence: W-O-5, W-O-12. Limits: the page may still state derivation and scope independently (W-C-2).

**W-C-5.** Proposition: `scripts/hello-typescript.test.ts` builds and runs the example from a packed artifact and the doctor reports conforming. Asserting source: issue 217; PR body; CHANGELOG; example README. Assessment: UNRESOLVED. Basis: REPORTED. Evidence: W-O-6, W-O-12. Limits: first deposition ran no probes.

**W-C-6.** Proposition: A rejected `greet` exits 3 before the bootstrap line unless `--help` or `--schema` is present. Asserting source: PR body; CHANGELOG; example README. Assessment: UNRESOLVED as behaviour; SUPPORTED as what those documents tell a reader, with the flag list incomplete relative to the writer (W-F-2). Basis: SOURCE, REPORTED. Evidence: W-O-2, W-O-4, W-O-6, W-O-8. Limits: test covers `greet --nope` only, not the discovery exception.

**W-C-7.** Proposition: CI on this head is green. Asserting source: PR body. Assessment: UNRESOLVED. Basis: REPORTED. Evidence: W-O-12. Limits: CI logs not inspected; header excludes CI logs unless a local check is required.

**W-C-8.** Proposition: Prior findings not WITHDRAWN were rechecked at this head. Asserting source: case header acceptance criteria. Assessment: UNRESOLVED. Basis: NONE. Evidence: prior findings not given; `prior-findings-to-recheck.md` not opened. Limits: this phase is a reader assessment.

## Findings

These are reader findings. They do not decide merge.

### W-F-1 — PR body overstates the documentation test

- Related claims/contracts: W-C-4; spec §2.2 documentation duty; maintainer merge reading of the PR body.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: W-O-5, W-O-12
- Impact: a maintainer treating the PR body's test sentence as true → merge review of PR 664 → may conclude §2.2 derivation and scope are mechanically required by the test when the test only requires four substrings. The page may still be adequate; the test claim is not.
- Severity: LOW. Rationale: bounded review impairment; the page text remains readable.
- Prevalence: the sentence is on the snapshotted PR body. I did not see later edits.
- Origin: INTRODUCED in this pull request's description as snapshotted. Whether the sentence existed in earlier rounds is UNKNOWN.
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED to readers of the PR body as a stronger claim than the test; the test file itself discloses the four assertions.
- Disposition: FOLLOW_UP
- Decision relevance: does not by itself settle merge; a maintainer can still read the page. Recheck if the body is part of the acceptance record.
- Next check: compare any later PR body to the test assertions.

### W-F-2 — Discovery exception names `--help` and `--schema`, not `-h`

- Related claims/contracts: W-C-1, W-C-6; spec §3.2 document where arguments are checked; writer flag contract.
- Status: CONFIRMED as a documentation gap on the copied page, CHANGELOG, and PR body. Runtime of `hello-typescript` with `-h` is UNRESOLVED here (not executed); writer source and package README treat `-h` as help.
- Basis: SOURCE, INFERENCE
- Evidence: W-O-2, W-O-4, W-O-8, W-O-9, W-O-12
- Impact: operator or copied-example consumer using `-h` → greet CLI / rejected-looking argv with `-h` → may expect exit 3 for an unrecognised argument, or may not know `-h` is help, because the example papers list only `--help` and `--schema` as discovery. The package README lists `-h`, but the test comment says the copied example does not carry that README.
- Severity: MODERATE. Rationale: meaningful operator misunderstanding of a usage-error versus discovery outcome the page otherwise takes care to document. Not HIGH: `--help` is documented; `-h` is a common alias.
- Prevalence: any caller who uses `-h`. No run census.
- Origin: INTRODUCED or EXPOSED by the new closed discovery wording on this delta. The writer alias itself is PRE_EXISTING in the package.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED on the example page, CHANGELOG, and PR body; DISCLOSED on the package README, which a copied example does not carry.
- Disposition: INVESTIGATE
- Decision relevance: spec §3.2 asks the program to document where it checks. If `-h` skips the greet check, the documented "without a discovery flag" rule is incomplete for a copied-page operator. Execution of `greet -h` and `greet --nope -h` would settle the runtime half.
- Next check: bounded CLI of those argv; compare receipt `resolved` to the page's `--help` identity.

### W-F-3 — Discovery-exception claims are not exercised by the example test

- Related claims/contracts: W-C-6; README and CHANGELOG discovery sentences.
- Status: CONFIRMED as test coverage of the papers; not a confirmed product defect.
- Basis: SOURCE
- Evidence: W-O-2, W-O-4, W-O-6
- Impact: maintainer reading the test as proof of the README → merge review → cannot tell from the test that `greet --nope --help` / `--schema` exit 0, because those argv are not run.
- Severity: LOW. Rationale: review evidence gap, not by itself a user-facing CLI failure.
- Prevalence: this test file at this head.
- Origin: INTRODUCED. The discovery sentences are new on this delta; the test gained substring checks, not discovery runs.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED on the PR body, which lists the runs the test does perform; DISCLOSED if the test file is read.
- Disposition: FOLLOW_UP
- Decision relevance: behavioural truth remains for a later probe; this finding is about what a test reader can tell.
- Next check: if merge depends on the discovery sentences, run those argv; do not treat the current test as that check.

No CRITICAL or HIGH reader finding is recorded. Uncertainty about unexecuted behaviour is not scored as low impact of a defect; those behavioural claims stay UNRESOLVED.

## Attempts

None. First deposition. Proposed executions are `NOT_ATTEMPTED`.

| ID | Hypothesis | Outcome |
| --- | --- | --- |
| W-A-1 | Packed example test, doctor, and typecheck pass | NOT_ATTEMPTED |
| W-A-2 | Printed `inv` values match SHA-256 of the printed preimages | NOT_ATTEMPTED |
| W-A-3 | `greet --nope --help`, `greet --nope --schema`, `greet -h`, `greet --nope -h` behave as a copied-page reader would infer | NOT_ATTEMPTED |

## Limits

- Reader assessment only. No product execution, so no EXECUTED basis.
- Delta basis: unchanged pull-request files outside the delta and its contracts were not fully re-audited.
- Prior findings not rechecked.
- Live GitHub, CI, and review comments not inspected.
- I did not recompute hashes.
- Two readers of one source are one source. This deposition is not independent corroboration of any later probe.
- Coverage limit: stateful writer internals beyond discovery versus `resolved` were sampled, not fully audited.
- "I can follow the packed greet path and know the documented success and rejection shapes" is true for the argv the page names. It is not true for `-h`, and it is not a statement that the documented runs succeed.

I can follow the consumer pack path and I know what the page asks me to do on a successful greet and on a plain rejected greet. I cannot tell, from the copied page, what `-h` does, and I cannot tell from this phase whether the page's behavioural promises were run.

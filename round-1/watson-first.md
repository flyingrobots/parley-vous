# Watson first deposition — bs-pr678-r1

This is the frozen first deposition for pull request 678 at sealed head `c11c50fa7410cdcd807ee6572d44bf907262fedd`. Phase: first deposition. Voice: plain. No probes were run. No repairs are prescribed. This paper does not issue the Agency decision.

A maintainer can follow the change and see what was edited. A reader-library consumer cannot tell, from the living reader page alone, whether a deep invalid line is held back or quarantined. An operator who packs the TypeScript package must restage a Wasm module whose SHA-256 matches the new pin. Execution of the new tests, and the pull-request body's CI counts, were not verified in this deposition.

Date: 2026-12-19T03:30:01-08:00. Target worktree `$TMPDIR/…` was confirmed at `c11c50fa7410cdcd807ee6572d44bf907262fedd` before investigation and again before writing. Base: `8cb135f478d43d732103760c77714a400ac5fa15`.

## Audience

The intended audiences named by the case header are:

| Audience | Decision asked of this deposition |
| --- | --- |
| Repository maintainers deciding whether pull request 678 may merge | Do I need to change anything before merge, and can I tell from the artifact? |
| Reader-library consumers who rely on strict inspection, depth refusal, quarantine, and resource bounds | Do ordinary reads still work, and can I tell what a deep or invalid line becomes? |
| Package consumers who load the pinned Wasm core | Must I load a different module, and can I tell which bytes the pin names? |

_Table 1. Audiences and the reader questions this deposition answers. Draft status of the pull request is out of scope._

## Available material

Read:

- Packet `$TMPDIR/…`
- Issue 462 body `$TMPDIR/…` (SHA-256 `1ad1d449e6a1f88f1b2a7039764522003c32dc7867a1779fdf49788ab1ed0d38`)
- Pull request 678 body `$TMPDIR/…` (SHA-256 `57ecc45e1f75da2139f68c35c3e11859f5f2d7a9956adc1ad710b978a53f5ef5`)
- Pull request and issue metadata JSON under `$TMPDIR/…` and `.../issue/`
- Sealed identity, changed-file hashes, and partial manifest under `$TMPDIR/…`
- Diff `$TMPDIR/…` (SHA-256 `8441a7fe48d7b81defe3dc6c87760a644ef714b480763f3b7f42f9e42e3be209`)
- Frozen candidate copies under `$TMPDIR/…`
- Worktree sources, living docs, changelog, tests, `AGENTS.md`, architecture, package README, and `.github/workflows/checks.yml` at the sealed head
- Case Wasm identity records, labeled below as REPORTED
- Workspace memory topic files named in the session index, then checked against the worktree

Not read: pull-request review comments, CodeRabbit comments, prior review conclusions, and `$TMPDIR/…`.

HEAD confirmation: `git -C $TMPDIR/… rev-parse HEAD` returned `c11c50fa7410cdcd807ee6572d44bf907262fedd`. `git status --porcelain` was empty.

## Per-perspective answers

### Maintainer

Do I need to change anything? I cannot finish a merge decision from this deposition. I can see an eight-file change: TypeScript `inspect`, a new TypeScript test file, Rust scan and file-reader changes with unit tests, two living-doc tables, the package changelog, and `core/identity.json`. I can also see that `bun test` does not run the Rust witnesses named for RD-128b, and that the living TypeScript reader page still describes depth refusal in words that conflict with the new changelog sentence and with RD-128a.

Can I tell from this? Partly. The changelog, test-plan rows RD-128a and RD-128b, and the source comments state the intended bound. The pull-request body claims CI on this head passed 12 checks and that `bun test` reported 2136 pass and 0 fail, and it names five TypeScript tests. Those counts are author claims. The sealed run record supplied to this case reports workflow `checks` conclusion `success` for this head; it does not list jobs, test names, or the 2136 count. I did not open job logs.

What I would still need before treating the issue as witnessed: the cargo job result for the RD-128b tests, and a check that the living reader contract a consumer reads matches the defect code the new tests expect.

### Operator

Do I need to change anything? Yes, if I pack or load the TypeScript package from this checkout. `packages/parley-vous/core/identity.json` now pins `coreSha256` `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`. Existing package and architecture pages already say the pin is the Linux CI module and that a local macOS build can differ. After this pin change, a previously staged module with the old digest will fail the load-time hash check.

Can I tell from this? Yes for the pin rule, if I read `identity.json` and the existing packing instructions. The pull-request body names cargo run `50480282634` and the new SHA-256. The package changelog entry for #462 does not mention the pin. There is no new reader flag, environment variable, or receipt-format step in the changed docs.

In this worktree, ignored file `packages/parley-vous/core/parley-vous.wasm` hashed to the new pin (2203426 bytes). That is an identity check of the staged file, not a read of receipts.

### Consumer of the reader library

Do I need to change anything? No public `parley-vous/read` export of `inspect` exists, so a caller of `loadReceipts` or `readReceiptFile` has no inspect API to migrate. The changelog says a line at the 127-level limit is still one record, and that a repeated name nested past the limit is still quarantined. I did not execute those claims.

Can I tell from this? Not from the living TypeScript reader page alone. That page still says a line beyond the limit is held back as `line.beyond_reader_limit` and is never `line.quarantined`. The new test and RD-128a expect a repeated name nested past the limit to be `line.quarantined`. Those two defect codes are different outcomes: held back is this reader's limit; quarantined is invalid text. A consumer who classifies defects from the living page can take the wrong code.

The changelog also says the live reader walks the line in the core. `readReceiptFile` calls `standaloneLoad`, which loads the bundled Wasm core. Issue 462 cites `packages/parley-vous/src/read/strict.ts`. A consumer who reads only the issue can think the production path is that TypeScript walker. The changelog discloses the live path. The living TypeScript page still speaks of "this reader" without saying the load goes through the core.

### Consumer of the pinned Wasm core

Do I need to change anything? Yes if I instantiate the module myself: the recorded digest changed from `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa` to `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`. The loader refuses a byte mismatch as `bridge.core_digest_mismatch`.

Can I tell from this? Yes from `identity.json`. Case evidence reports that an independent download of artifact `parley-vous-core-wasm` from run `50480282634` has that same SHA-256. I treat that download as REPORTED, not as my own retrieval.

## Cited observations

### W-C-1 — Worktree identity

Proposition: The inspected worktree HEAD is the sealed head. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED only as a read-only `git rev-parse`. Evidence: `$TMPDIR/…` HEAD `c11c50fa7410cdcd807ee6572d44bf907262fedd`; sealed identity `$TMPDIR/…`.

### W-C-2 — Public reader surface does not export `inspect`

Proposition: `parley-vous/read` does not export `inspect` or `MAX_DEPTH`. Assessment: SUPPORTED. Basis: SOURCE. Evidence: repo:packages/parley-vous/src/read/index.ts#L1-L15@c11c50fa7410cdcd807ee6572d44bf907262fedd; repo:packages/parley-vous/package.json#L9-L17@c11c50fa7410cdcd807ee6572d44bf907262fedd. `inspect` is imported from `strict.ts` by tests, not by `src/read/load.ts`.

### W-C-3 — Live TypeScript loads go through the Wasm core

Proposition: `readReceiptFile`, `readHistorySegment`, and `loadReceipts` call `standaloneLoad`, which loads the bundled core. Assessment: SUPPORTED. Basis: SOURCE. Evidence: repo:packages/parley-vous/src/read/load.ts#L28-L28@c11c50fa7410cdcd807ee6572d44bf907262fedd; repo:packages/parley-vous/src/read/load.ts#L272-L284@c11c50fa7410cdcd807ee6572d44bf907262fedd; repo:packages/parley-vous/src/core/reader-standalone.ts#L14-L40@c11c50fa7410cdcd807ee6572d44bf907262fedd; repo:docs/ARCHITECTURE.md#L522-L522@c11c50fa7410cdcd807ee6572d44bf907262fedd.

### W-C-4 — Changelog records the inspection bound and the live core walk

Proposition: The package changelog under Unreleased / Fixed records #462, including that `inspect` no longer keeps paths past 127, that the live reader walks in the core, and that a line at the limit is still one record. Assessment: SUPPORTED. Basis: SOURCE. Evidence: repo:packages/parley-vous/CHANGELOG.md#L84-L86@c11c50fa7410cdcd807ee6572d44bf907262fedd. Limit: a changelog sentence is not execution of those outcomes.

### W-C-5 — Pin names a new SHA-256

Proposition: The committed pin changed to `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`. Assessment: SUPPORTED. Basis: SOURCE. Evidence: repo:packages/parley-vous/core/identity.json#L1-L6@c11c50fa7410cdcd807ee6572d44bf907262fedd; base identity `$TMPDIR/…`. Related REPORTED claim: independent download from run 50480282634 matches that digest (`$TMPDIR/…`). I hashed the worktree's ignored staged module and observed the same digest; that is local identity inspection, not a Linux rebuild.

### W-C-6 — Issue 462 acceptance is a bounded fixture plus preserved ordinary records

Proposition: Issue 462 asks for a bounded defensive fixture that shows the resource limit is applied early and that ordinary valid records are still recognized, and it asks that a check not pass without observing the reported behavior. Assessment: SUPPORTED as a statement of the issue text. Basis: SOURCE. Evidence: `$TMPDIR/…`. Whether the shipped tests meet that bar is UNRESOLVED in this phase, because no tests were run.

### W-C-7 — Pull-request CI numbers are author claims

Proposition: The pull-request body states that CI on the sealed head passed all 12 checks, names five TypeScript tests, and states 2136 pass and 0 fail. Assessment: UNRESOLVED as a verification of CI. Basis: SOURCE for the body text; REPORTED for the sealed workflow conclusion `success` in `$TMPDIR/…`. The run record does not include job names, test names, or the pass count.

### W-C-8 — `bun test` does not run the Rust RD-128b witnesses

Proposition: Repository instructions say `bun test` does not run the Rust workspace. RD-128b names tests in `scan.rs` and `file.rs`. Assessment: SUPPORTED. Basis: SOURCE. Evidence: repo:AGENTS.md#L34-L40@c11c50fa7410cdcd807ee6572d44bf907262fedd; repo:docs/topics/parley-read/test-plan.md#L272-L272@c11c50fa7410cdcd807ee6572d44bf907262fedd; repo:docs/topics/parley-read/core-lines.md#L91-L91@c11c50fa7410cdcd807ee6572d44bf907262fedd. The pull-request body lists TypeScript test names under the checks job and does not name the Rust tests.

## Findings

### W-F-1 — Living TypeScript depth text and the new quarantine claim disagree

Related claims: W-C-4, W-C-6. Status: CONFIRMED as a documentation mismatch. Basis: SOURCE.

Evidence: repo:docs/topics/parley-read/README.md#L236-L238@c11c50fa7410cdcd807ee6572d44bf907262fedd says a line beyond the 127-level limit is held back as `line.beyond_reader_limit` and is never `line.quarantined`. repo:packages/parley-vous/CHANGELOG.md#L86-L86@c11c50fa7410cdcd807ee6572d44bf907262fedd says a repeated name nested past the limit is still quarantined. repo:docs/topics/parley-read/test-plan.md#L271-L271@c11c50fa7410cdcd807ee6572d44bf907262fedd records RD-128a with the same quarantine expectation. repo:packages/parley-vous/test/read/strict-bound.test.ts#L78-L86@c11c50fa7410cdcd807ee6572d44bf907262fedd expects `line.quarantined`. repo:packages/parley-vous/test/read/depth.test.ts#L64-L78@c11c50fa7410cdcd807ee6572d44bf907262fedd already expected quarantine for a deep line that is invalid by its text. repo:docs/topics/parley-read/core-lines.md#L39-L39@c11c50fa7410cdcd807ee6572d44bf907262fedd still says the TypeScript reader holds such a line back as `line.beyond_reader_limit`; that Table 2 row was already present at the base commit.

Impact: a reader-library consumer who classifies a deep repeated-name line from the living TypeScript page → treats the line as this reader's limit (`line.beyond_reader_limit`) → records the wrong defect code and the wrong reading of spec §1.5, which quarantines invalid text.

Severity: MODERATE. Rationale: the public load path's defect code is part of the reader's contract; held-back and quarantined are different kept-line outcomes. Prevalence: UNKNOWN; this deposition did not measure how often consumers use that page for classification. Origin: PRE_EXISTING for the living sentence and Table 2 row; EXPOSED by this change because the new changelog and RD-128a now state quarantine for the deep-repeat case the issue's witness uses. Intentionality: UNKNOWN. Disclosure: DISCLOSED in the changelog and test plan; UNDISCLOSED on the living TypeScript reader page. Disposition: INVESTIGATE for whether current `readReceiptFile` on this head actually returns `line.quarantined` for that fixture; the mismatch of the written contract is already confirmed from the bytes. Decision relevance: repository acceptance requires living documentation to describe behavior that exists. This finding does not by itself decide merge.

Next check: read the living page and Table 2 against one executed `readReceiptFile` of the RD-128a deep-repeat fixture. That check belongs to a later phase.

### W-F-2 — A checks-job `bun test` pass does not witness the Rust bound

Related claims: W-C-7, W-C-8. Status: CONFIRMED as a verification-scope fact. Basis: SOURCE.

Evidence: repo:AGENTS.md#L34-L38@c11c50fa7410cdcd807ee6572d44bf907262fedd; repo:.github/workflows/checks.yml#L94-L142@c11c50fa7410cdcd807ee6572d44bf907262fedd (`checks` runs `bun test`); cargo is a separate job in the same workflow. RD-128b's tests live in the core crate. The pull-request body's Evidence section names TypeScript tests and a `bun test` count.

Impact: a maintainer who treats the pull-request body's checks-job evidence as the whole witness for #462 → concludes the core custom-inspection bound was observed by that `bun test` run → can merge without having seen RD-128b's cargo witnesses.

Severity: MODERATE. Rationale: issue 462 requires a witness that distinguishes the expected outcome, and the live TypeScript reader walks the core (W-C-3). Prevalence: N/A as a product rate; this is a reading of the verification path. Origin: INTRODUCED as a documentation-of-evidence gap on this pull request; the `bun test` / cargo split is PRE_EXISTING repository process. Intentionality: UNKNOWN. Disclosure: DISCLOSED in `AGENTS.md` and the test plan; UNDISCLOSED in the pull-request Evidence list. Disposition: INVESTIGATE. Next check: the cargo job log for this head, which this deposition did not read. Decision relevance: the requested decision includes independent verifiability of the bound on the live path.

### W-F-3 — Operator restage after the pin change is stated in existing packing docs, not in the #462 changelog entry

Related claims: W-C-5. Status: CONFIRMED as a guidance split. Basis: SOURCE.

Evidence: pin change in `identity.json`; packing rule in repo:packages/parley-vous/README.md#L1710-L1724@c11c50fa7410cdcd807ee6572d44bf907262fedd and repo:docs/ARCHITECTURE.md#L386-L386@c11c50fa7410cdcd807ee6572d44bf907262fedd; changelog #462 entry has no pin sentence.

Impact: an operator who updates this checkout and reuses a previously staged Wasm module → load or pack fails the digest check, or they pack a mismatched module if they skip the check. The loader is specified to refuse a mismatch.

Severity: LOW for a careful operator who follows the existing packing pages; the failure is loud. Prevalence: UNKNOWN. Origin: INTRODUCED pin value; the Linux-CI pin rule is PRE_EXISTING. Intentionality: the pull-request body states the new digest. Disclosure: DISCLOSED in the pull-request body and `identity.json`; UNDISCLOSED in the #462 changelog entry. Disposition: FOLLOW_UP unless later adjudication finds an operator would pack the wrong bytes without a loud refusal. Decision relevance: the package-pin contract requires the pin to name the Linux CI artifact; identity of the bytes is a separate check from this reader note.

## What each audience can already tell

A maintainer can tell which files moved, that the package changelog records #462, that RD-128a and RD-128b were added to the test plan, and that the pin changed. A consumer of `parley-vous/read` can tell that `inspect` is not a public export. An operator can tell, from existing packing pages, that the pin is a Linux CI SHA-256.

A consumer cannot tell, from the living TypeScript reader page, that a deep repeated name is quarantined. A maintainer cannot tell, from the pull-request Evidence list, that the core witnesses run in cargo. This deposition cannot tell whether the new tests pass, because it ran none.

## Limits

- First deposition: no `bun test`, no `cargo test`, no pack, no receipt read.
- CI job logs and the 12-check / 2136-pass claims were not inspected.
- Case Wasm download records are REPORTED.
- Pull-request comments and sibling investigator papers were not read.
- Table 2 and the living depth paragraph were already stale at the base relative to `depth.test.ts`; this paper records that as pre-existing, and records the new changelog/RD-128a statements as the current written claim of this change.
- Whether retained-path oracles actually distinguish unbounded allocation is outside this reader assessment.
- Unexamined contracts: Python writer, doctor, conformance corpus, and release-gate behavior beyond the pin identity files.

## Prior exposure

This context did not write pull request 678. I had not reviewed that pull request before this deposition. I read the listed memory topic files; those notes did not describe #462 or pull request 678. I did not read review comments or other roles' papers.

## Suggested next checks, not repairs

1. Cargo job evidence at the sealed head for the four RD-128b tests.
2. One `readReceiptFile` of RD-128a's deep-repeat fixture on this head, compared with the living TypeScript depth paragraph.
3. Confirm the Linux artifact digest against `identity.json` from job logs, separately from the REPORTED download record.

This deposition is frozen as returned.

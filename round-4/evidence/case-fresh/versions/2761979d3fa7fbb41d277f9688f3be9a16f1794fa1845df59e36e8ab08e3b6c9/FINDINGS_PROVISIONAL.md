<!-- case-input-sha256: 2761979d3fa7fbb41d277f9688f3be9a16f1794fa1845df59e36e8ab08e3b6c9 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "The example README told a consumer to install the packed artifact, then printed only build and run commands that do not install the package.",
    "notes": "Rechecked at this head. Listings 1 and 2 now pack both unpublished packages and install the tarballs outside the workspace. Front-office packed install recorded a non-symlink realpath outside the repository. The focused test asserts the same packed-artifact properties and passed. Listing 1's unmerged-head Wasm identity is F-13, not a reopening of the missing-install mechanism. No active obligation.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L12-L45@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "front/probes/cli/work-20261219T0905/tool/node_modules/parley-vous",
      "front/probes/hello-test.stderr"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The first maintained test checks SDL and JSON Schema by substring and property presence rather than locking their agreement.",
    "notes": "Rechecked. Current SDL and JSON Schema agree under Holmes inspection and Moriarty's corrected oracle. A greeting minLength 1 to 0 mutation still left the first test passing, as Holmes reported. Issue 217 does not require a lowering lock. Current files agree, so the adverse-consequence rule does not make this a required repair. Origin PRE_EXISTING.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L76-L87@4d6812ca2b60265b6623d483823a3d0b69eef5df"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "When parseTarget fails, resolved still records target world, so a rejected greet --nope shares inv with a successful default greet.",
    "notes": "Front-office packed greet --nope exited 3, wrote empty stdout, one startup.failed line with startup.arguments_invalid, no receipt, and no inv. interpretGreet throws on parse failure and is the resolved callback. No active obligation.",
    "severity": "LOW",
    "sources": [
      "front/probes/cli/cases/greet-nope/summary via front/probes/cli/matrix.json",
      "repo:examples/hello/typescript/src/index.ts#L68-L75@26f4da9551d0157544a2ddbbb8a136553d1fcb57"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-4",
    "mechanism": "The example program does not document where it checks its arguments, although spec section 3.2 requires that documentation.",
    "notes": "The page now states that the tool checks greet arguments before the bootstrap line, unless the call is discovery. The remaining omission of the writer alias -h is F-8, not a missing location statement.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:spec/parley-vous-v0.3.md#L469-L473@a9ac831a9ae58556018c8062dd0b73b75208680f"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "The hello program supplies inv and does not document its derivation or scope on the program page a consumer keeps.",
    "notes": "The Invocation identity section documents SHA-256 over canonical JSON of { tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }, scope hello-typescript 0.1.0, and no declared inputs. Front office recomputed the three printed preimages and matched the published hashes. Live packed receipts recorded greet b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b, help a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca, and schema 3a5f4c7d51c921d36c6c26eb433aa9b8fb93761a2055143b93ffba268bbcb354. Spec 2.2 documentation duty is met on the copied page. The weak substring lock is F-10, not an open F-5.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L64-L76@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "front/probes/inv-preimage-hashes.txt",
      "front/probes/cli/matrix.json"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "README closing sentence said the focused test runs greet and --schema; the test also runs greet --nope.",
    "notes": "The closing sentence now names greet, greet --nope, and --schema. The test runs those argv.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L92-L92@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:scripts/hello-typescript.test.ts#L245-L273@4d6812ca2b60265b6623d483823a3d0b69eef5df"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-7",
    "mechanism": "PR 664 description described the original packed-install plan and did not mention rejection, exit 3, or inv.",
    "notes": "The snapshotted body now names inv derivation and scope, and says a rejected greet exits 3 before the bootstrap line unless --help or --schema is present. The remaining -h omission is tracked with F-8. The overstatement of the documentation test is F-11.",
    "severity": "LOW",
    "sources": [
      "snapshots/pr-664.json body sha256 4adcbe2e77abdeeb9a0183341c3951d023874bec3403f5ed75c9075320423bbd"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "The discovery exception on the example page, changelog, and pull-request body names --help and --schema and omits the writer alias -h, while greet --nope -h is help discovery.",
    "notes": "Round 3 F-8 was an unqualified exit-3 sentence. The delta named --help and --schema. A token search found no flag -h on the example page or Unreleased changelog sentence; --help containing the letters -h is not that flag. Front-office packed greet --nope -h and greet -h exited 0 and wrote help inv a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca. greet -- --help still exited 3. Disagreement preserved: Moriarty M-F-1 and Watson recall W-F-4 asked REQUIRED_REPAIR MODERATE under adverse-consequence clause (b); Holmes H-F-1 and the fresh blind pass treated the omission as not a merge-blocking contract break. Front office: spec 3.2 MUST is the location of the check, which is documented; spec 4.2 names --help and --schema, both named; issue 217 acceptance does not require enumerating writer aliases; typing -h yields help, the conventional result. Clause (a) is not met. Clause (c) is not met: the documented greet, rejection, --help and --schema paths work. Clause (b) is not established for this merge decision: the documented consumer path does not use -h, and an operator who types -h receives help rather than a failed greet. Default FOLLOW_UP. Severity LOW: incomplete alias list, documented primary flags work. Origin EXPOSED.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:CHANGELOG.md#L12-L12@52a31b3b2e67f5ac630bd3ee4530a71750e27271",
      "repo:crates/parley-vous-core/src/write/discovery.rs#L257-L262@e155d8c64cdcdb34a1a79983ec4325f06a886d33",
      "front/probes/cli/matrix.json",
      "front/probes/cli/cases/greet-nope-h/exit"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "mechanism": "README line 62 still says a rejected call does not share the successful greet's inv, after stating that the rejected call leaves no receipt.",
    "notes": "Line 76 states that a rejected greet writes no receipt and omits inv. Front-office greet --nope omitted inv. A reader of the page as a whole can tell there is no receipt and no inv. Inconsistent leftover sentence, not a current false identity in the identity section. FOLLOW_UP.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:examples/hello/typescript/README.md#L76-L76@ce25cc7e312228f074ebafc6d1f75cb1235301a0"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "mechanism": "The new spec 2.2 documentation test asserts four README substrings and does not lock the published inv hashes or a live receipt.",
    "notes": "Current published hashes matched independent recomputation and live receipts. Holmes reported that a wrong-hash mutation still passed the first test. Oracle-strength gap, not a present false identity. FOLLOW_UP.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L102-L108@4d6812ca2b60265b6623d483823a3d0b69eef5df"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "The pull-request body says the test requires the example page to state the inv derivation and scope; the test requires four substrings.",
    "notes": "A maintainer can still read the page. Bounded review impairment. FOLLOW_UP.",
    "severity": "LOW",
    "sources": [
      "snapshots/pr-664.json",
      "repo:scripts/hello-typescript.test.ts#L102-L108@4d6812ca2b60265b6623d483823a3d0b69eef5df"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-12",
    "mechanism": "The maintained example test does not run --help or -h. The page states --help and --schema, not -h.",
    "notes": "The test runs greet, greet --nope, and --schema. Front-office probes showed greet --nope --help and greet --nope --schema exit 0. Coverage gap, not a current failure of the named flags. FOLLOW_UP.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L245-L284@4d6812ca2b60265b6623d483823a3d0b69eef5df",
      "front/probes/cli/matrix.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-13",
    "mechanism": "Listing 1 tells a consumer to download the checks-run Wasm for the checkout commit; on this unmerged head that pull-request artifact is the merge-commit module and does not match this head's pin.",
    "notes": "Investigators saved the PR checks module as f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758 and recorded pack-core refusing the mismatch. Front office staged a module matching this head's pin and the focused test and packed probes succeeded. At seal, merge into origin/main 0507d440 would have taken main's pin. At issue, origin/main is the merge commit. Listing 1 text was not changed in this delta. Unmerged-head consumers are not told they have nothing to do. For the merge decision, FOLLOW_UP. Origin PRE_EXISTING listing wording, exposed by main's pin moving after the merge-base. At issue, origin/main is merge commit d930bed0 and its identity.json coreSha256 is f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758. Post-merge packing was not executed.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L16-L16@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:packages/parley-vous/core/identity.json coreSha256 80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-14",
    "mechanism": "The copied example page uses repository-relative links to the spec, package README, and Architecture; Listing 2 copies only examples/hello/typescript, so those links do not resolve in the consumer directory.",
    "notes": "The derivation and scope text is on the copied page itself, so spec 2.2 documentation still travels with the copy. Broken relative links are a follow-up for copied-page navigation. Not introduced as a new required repair of F-5.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L16-L16@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:examples/hello/typescript/README.md#L37-L43@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:examples/hello/typescript/README.md#L66-L67@ce25cc7e312228f074ebafc6d1f75cb1235301a0"
    ],
    "status": "CONFIRMED"
  }
]
```

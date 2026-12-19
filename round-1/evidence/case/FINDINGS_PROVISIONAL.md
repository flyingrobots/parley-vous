<!-- case-input-sha256: 4aa99745ae53a615d5a7bfd1ff70b260970a2c9f2e76efddf30cca51b68a4f94 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "mechanism": "When a caller supplies validate, scan_for rebuilds every deep custom non-integer path from DeepPaths and passes those paths to integer_places before the depth refusal. The live TypeScript reader uses that custom scan. A 2,000-wrap fraction nest still presents 2,001 places, 2,005,001 segments, and max path 2,001.",
    "notes": "Raised as H-F-1 and M-F-1. Blind B-F-1 corroborates the rematerialization: deep_entries 1,994,872 at 2,000 and 32,003,872 at 8,000 while hit_entries stayed 8,128. Impact: caller supplies validate and reads a line nested far past 127 with a non-integer at each level -> the reader materializes every deep path and walks integerPlaces before hold-back -> 2,000-level validate reads took about 10 to 16 seconds and about 1.6 to 2.1 GB RSS; 4,000-level cheap-validator reads took about 15 to 27 seconds and about 4.4 to 4.6 GB RSS on head and base; a shipped-validator 4,000-level read took 201,986 ms and RSS delta 6,900,683,528; 5,000-level validate read took 361 seconds. Default reads of the same lines stayed under 100 ms. At 4,000 wraps the line was still quarantined. The 8,000-wrap throw is F-6. Origin PRE_EXISTING for the callback inputs, which match base native counts; EXPOSED by this change's bound claim. Decision relevance: issue 462 asks to bound inspection allocation before depth limits, and validate is a public read option. Open HIGH finding prevents READY.",
    "severity": "HIGH",
    "sources": [
      "repo:crates/parley-vous-core/src/read/file.rs#L543-L560@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:crates/parley-vous-core/src/read/scan.rs#L145-L180@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:packages/parley-vous/src/core/reader-standalone.ts#L25-L38@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "mechanism": "The Unreleased changelog says the custom walk now copies a path only within the limit. RD-128b bounds retained hits path entries and tree segments. Neither records that scan_for rebuilds those deep paths for integer_places. The four RD-128b tests passed while the live callback still received the unbounded path list.",
    "notes": "Raised as H-F-2 and M-F-2. Blind B-C-16 independently refuted the changelog/RD-128b custom-bound sentence. Impact: a maintainer or consumer reads the changelog or RD-128b -> treats the custom bound as observed -> the live custom scan still presents 2,005,001 path segments at 2,000 wraps. Origin INTRODUCED. Issue 462 requires verified behavior changes to be recorded and a witness that observes the reported behavior.",
    "severity": "MODERATE",
    "sources": [
      "repo:packages/parley-vous/CHANGELOG.md#L86@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:docs/topics/parley-read/test-plan.md#L272@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:crates/parley-vous-core/src/read/scan.rs#L763-L791@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-3",
    "mechanism": "docs/topics/parley-read/README.md says a line beyond the 127-level limit is never line.quarantined. core-lines.md Table 2 still says the TypeScript reader holds a deep invalid line back as line.beyond_reader_limit. Executed readReceiptFile of the RD-128a deep-repeat fixture returned line.quarantined.",
    "notes": "Raised as W-F-1. The first deposition left execution open; later probes closed that check. Impact: a reader-library consumer who classifies a deep repeated-name line from the living TypeScript page -> treats the line as this reader's limit -> records the wrong defect code. Origin PRE_EXISTING; EXPOSED by this change's changelog and RD-128a, which now state quarantine. Repository acceptance: living documentation describes behavior that exists.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/topics/parley-read/README.md#L238@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:docs/topics/parley-read/core-lines.md#L39@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:spec/parley-vous-v0.3.md#L247-L269@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:packages/parley-vous/test/read/strict-bound.test.ts#L78-L86@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "bun test does not run the Rust workspace. The pull-request Evidence list names TypeScript tests and a bun test count, and does not name the four RD-128b cargo tests. Those four tests passed in cargo run 50480282634 and in local core lib tests.",
    "notes": "Raised as W-F-2. After the cargo logs were read, the missing cargo execution is not established. The remaining false witness of the live custom bound is F-2. FOLLOW_UP because AGENTS.md already discloses the bun/cargo split and the cargo job did run the named tests.",
    "severity": "LOW",
    "sources": [
      "repo:AGENTS.md#L34-L40@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "packages/parley-vous/core/identity.json now pins coreSha256 80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5. The #462 changelog entry does not mention the pin. Existing packing pages already say the pin is the Linux CI module, and the loader refuses a digest mismatch.",
    "notes": "Raised as W-F-3. The sealed-head pin matches the Linux CI artifact. Restage guidance is a placement follow-up, not a pin correction. A later core repair will move the digest again.",
    "severity": "LOW",
    "sources": [
      "repo:packages/parley-vous/core/identity.json#L1-L6@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:packages/parley-vous/CHANGELOG.md#L86@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-6",
    "mechanism": "readReceiptFile with a caller validator throws RuntimeError: Unreachable code should not be executed on an 8,000-wrap fraction nest. The same nest without a validator is held back as line.beyond_reader_limit. Native custom scan of 8,000 wraps completed. The TypeScript/Wasm callback serializes every rematerialized deep path for integer_places_v1.",
    "notes": "Raised as B-F-2. Front office independently reproduced the throw on head and on base. Head custom 8,000: threw in 12,369 ms, RSS after 9,881,739,400. Base custom 8,000: threw the same RuntimeError in 27,721 ms, RSS after 10,014,417,224. Head default 8,000 held back in 110 ms. Base default 8,000 held back in 83 ms. Custom 4,000 quarantined on head and base. Impact: a caller supplies validate and reads an 8,000-wrap fraction nest -> readReceiptFile throws instead of returning a defect -> spec §1.5 MUST NOT crash on any line, however deeply nested, is violated. Severity HIGH: the library throws on a deeply nested line; default reads of the same nest still hold back; no data corruption was observed. Not CRITICAL. Prevalence: observed on the TypeScript/Wasm validate path at 8,000 wraps; not observed at 4,000 wraps; not observed on the default path. Origin PRE_EXISTING: base Linux Wasm SHA-256 8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa from cargo run 50475570159 also threw. Intentionality UNKNOWN. Disclosure UNDISCLOSED in the candidate changelog and RD-128b. Decision relevance: the header requires conforming implementations to follow the spec. Spec §1.5 is an explicit non-negotiable reader bar. The crash is a disqualifier for this head. Repairing F-1's live custom expansion is the likely way to stop the throw; the repair still needs a witness that the 8,000-wrap validate read does not throw.",
    "severity": "HIGH",
    "sources": [
      "repo:spec/parley-vous-v0.3.md#L261-L269@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:crates/parley-vous-core/src/read/file.rs#L543-L560@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:crates/parley-vous-core/src/bridge/read/validator.rs#L170-L198@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  }
]
```

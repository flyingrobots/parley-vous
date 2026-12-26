# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
This file tracks the spec and its message schemas. A version heading names the **spec** version;
the entry under it names each schema version it releases, and those are separate numbers (spec
§4.4). Each package keeps its own changelog under `packages/`.

## [Unreleased]

### Added

- **Explicit project placement fixtures** (flyingrobots/parley-vous#630). Hand-written runner receipts and history segments under `runner/fixtures/explicit-project/` show that an explicit project directory can hold `parley_runner.*` records without writing `.parley-vous/`. The Rust core reader and the TypeScript reader load those receipts as named files and named history segments. Default discovery still looks only in the native locations. Neither reader entry point takes an explicit project directory. A missing named history segment is `history.unreadable` and the query does not report `loss.bound` `none`. A truncated history line is `line.unterminated`, and conflicting `(run, seq)` copies are `copies.disagree`; those two queries still report `loss.bound` `none` when the budget cuts nothing. Whether that bound is incomplete coverage is left for the Phase 0 ruling. Reader protocol is unchanged.

### Added to examples

- **Hello-world Rust round-trip (`examples/hello/rust`)** ([#221](https://github.com/flyingrobots/parley-vous/issues/221)). The program reads the TypeScript hello tool's output with the crate's reader and writes each accepted line back unchanged. `scripts/hello-rust.test.ts` builds the example, runs the packed TypeScript tool, and checks that the output equals the input byte-for-byte. The example is a workspace member, and `scripts/check-native-identity.py` copies that member into the workspace it builds, so the identity check can still load the copied manifest.
- **Hello-world TypeScript tool (`examples/hello/typescript`)** ([#217](https://github.com/flyingrobots/parley-vous/issues/217)). A minimal CLI tool declaring one result message (`hello.greeting@1.0.0`) in Wesley SDL (`schema/hello.graphql`) and using the generated `Messages` types from the migrated `parley-vous` (npm) package. `scripts/hello-typescript.test.ts` installs `parley-vous` from its packed tarball outside the workspace, builds and runs the example, and verifies its `stdout`, `stderr` and receipt pass `scripts/doctor.ts`. A rejected `greet` is checked before the bootstrap line and exits 3, unless `--help` or `--schema` is present. The example page documents how `hello-typescript` derives `inv` and that the tool has no declared inputs.

### Added to the Rust adapter

- **`parley-vous doctor`** (flyingrobots/parley-vous#436, owner's ruling of 2026-12-16 on flyingrobots/parley-vous#554, option A). The command checks a captured stdout, stderr and receipt with the core's `doctor::check` and prints one `parley-vous.doctor.violation` line per finding and one `parley-vous.doctor.summary`. Both schema versions are drafts: `parley-vous.doctor.violation` 1.0.0 and `parley-vous.doctor.summary` 1.0.0. The line's `run` is the doctor's own execution; the capture's run is `capture`, absent when none is named. The command exits 0 when the capture conforms and 1 when it does not. A usage error is status 3 (spec §3.2). `--history` and `--human` are not built. See [the core's doctor](docs/topics/parley-read/core-doctor.md).

- **Host authority-context check for `local-user`** ([#580](https://github.com/flyingrobots/parley-vous/issues/580), RFC 0001 task T8b1; contracts C4, U2, V1 and W1). `parley_vous::host_context::establish_local_user_context()` takes no request, argument, working-directory or environment inputs: on Unix it checks kernel process credentials (`uid == euid`, `gid == egid`), resolves the user's authoritative home directory from the OS `passwd` database (`getpwuid_r`, ignoring `$HOME` and `$XDG_CONFIG_HOME`), walks root-to-leaf ancestor directories with `O_NOFOLLOW`, verifies owner-only permissions on `<pw_dir>/.config/parley-vous` (`0700`) and `<pw_dir>/.config/parley-vous/host.json` (`0600`/`0400`, regular file, `nlink == 1`, owned by `euid`), and parses the strict host-local configuration format (`parley-vous.host-config/1`, not protocol). Non-Unix platforms report `unsupported_platform`. `local-user` is not a multi-tenant authorization mechanism. Nothing consults the check yet; enforcing the three typed refusals before acquisition is [#581](https://github.com/flyingrobots/parley-vous/issues/581) (T8b2). Hand-authored positive and negative fixtures (`HC01`–`HC21`) live in `conformance/og/OG-51/host-context/`. See [host authority context](docs/topics/parley-read/host-context.md).

- **The `parley-vous` command, `query` and `open` (including `--human` / `--humanize`)** (part of [#138](https://github.com/flyingrobots/parley-vous/issues/138)). The crate builds a `parley-vous` binary that reads the working directory's receipts from a shell: `query --asker TOOL --view VIEW` answers with the core's digest, over the whole history unless `--from` and `--to` say otherwise, and `open RUN:SEQ...` is the core's drill-down. Each is the bridge's read, recorded under `parley-vous` and the crate's version. Every canonical line it prints is the core's: `--schema` and `--help` are the core's discovery, and a bad argument or a question the core refuses is the core's `startup.failed` with status 3. Passing `--human` or `--humanize` post-composes human-readable prose onto the stream output (rendering `lens` digests, `open` outcomes and records, diagnostics, and non-zero `end` lines while preserving status 4 sink-failure precedence) without changing receipts on disk, which remain canonical JSON Lines. In JSON Lines mode, `open` prints no line carrying the opened records until the core writes one ([#426](https://github.com/flyingrobots/parley-vous/issues/426)); `doctor` is the entry above. See [the command's reference](docs/topics/parley-read/core-cli.md).

- Native programs construct the adapter with `Adapter::new()?`. It checks the linked core version and both schema-set digests against the identities shipped with the crate and returns `bridge.schema_set_mismatch` before startup on a difference. [#315](https://github.com/flyingrobots/parley-vous/issues/315)

- The Unix crate `parley-vous` links the core directly. Rust tools can start a handler, emit records, open receipts and query a digest. The adapter supplies filesystem access, process streams, clocks, environment and OS randomness. The crate is available in the workspace pending the coordinated release. [#242](https://github.com/flyingrobots/parley-vous/issues/242)

### Changed in the spec

- **A reader bounds the receipts of its own reads** (spec §9, informative, draft under Unreleased; flyingrobots/parley-vous#435, owner's ruling of 2026-12-05). Every read is a recorded run, so observing the history grew it without bound. §9 now says a reader applies §5.1's retention to its own receipts. Its policy counts only receipts of its own reads, declares the deletion before performing it (§4.3), records each deletion in a `receipt.step`, and does not delete while another read is in flight. No message changes: the record is a `receipt.step`, whose `detail` no schema constrains.
- **Required `producer` metadata on the §1.3 envelope** (flyingrobots/parley-vous#696, drafts under Unreleased). Every emitted line's §1.3 envelope now requires `producer` (`tool`, `v`, `hostname`, with optional `pid` and `instance`), scrubbed of declared secrets; all 20 message schemas, generated bindings, `StartConfiguration` / `DirectRunRequest` bridge payloads, and envelope validators (`envelope_gaps` / `envelopeGaps`) require and validate `producer`.

- **Evidence identity encodings and independent conformance vectors** (spec §2.4 and §2.5, drafts under Unreleased; flyingrobots/parley-vous#561, RFC 0001 task T15a, gate rows F2, F5 and F6 under ADR 0010). §2.4 fixes the three domain-separated SHA-256 domains (`receipt-bytes/1`, `artifact-bytes/1`, `evidence-set/1`) and specifies the `receipt-bytes/1` framing grammar with contracts Table 7a in full without referencing any schema, schema catalog or implementation: five line-and-byte steps, the four grammar-read member names (`run`, `_schema`, `id`, `version`) with repeated-name rejection on raw line text, byte-level RFC 8259 JSON semantics (`1e400`, 200-deep nesting, raw invalid UTF-8 never replaced, `\ud800`, code-point escape decoding), the `undecided` rule for limit-bound readers (never reporting `not_framed`), and strict separation of framing, structural validation and reuse eligibility. §2.5 specifies the closed `evidence-set/1` canonical JSON manifest encoding, membership rules (inventory fixed before windowing, failed sidecar defect entries carrying `receipt_unit`, deduplication per `(source, receipt_unit, unit, code)`, unusable sidecar `path` rules preserving Table 3 / Table 3d row 3 loss semantics and the receipt's `receipt-bytes/1` identity, unopened inventory units and non-UTF-8 unit names refusing manifest construction), rules 1–6 (including amended rule 6 for conflicting inventory entries versus distinct receipts sharing a relative sidecar path), and Tables 8–9. `conformance/identity/` holds 39 hand-written receipt/artifact vectors (with raw byte fixtures), 26 hand-written manifest vectors (including round-2 V3–V5), and three independent test oracles (`oracle.sh`, `oracle.ts`, `oracle.py`); `conformance/og/OG-{14,24,25,45}/` hold the owning case fixtures; `scripts/identity-vectors.test.ts` checks every vector and three-way oracle agreement. No schema version moves, no production code changes, and the spec version stays `0.3.0`.
- **The extension table, and that the first release advertises no capability** (spec §4.5 and §4.8, drafts under Unreleased; flyingrobots/parley-vous#585, RFC 0001 task T13, gate row F16, under ADR 0010). §4.5 now holds the extension table of `docs/rfc/0001-contracts.md` Table 1a: how a reader treats a known pair with an unknown member, an unknown reserved-open value, a value outside a closed set, a protocol id at a version it has no schema for, and a tool-owned id. The validation status of each row is §4.5's, and the last column is not strengthened. §4.8 says the first release advertises no capability, and that parsing a capability's members is not offering it. No schema version moves, and the readers' behaviour under the table stays with T18.
- **Provenance and invocation members on draft `parley-vous.receipt.head`, `parley-vous.receipt.inputs` and `parley-vous.run.bootstrap` 1.0.0** (drafts under Unreleased; flyingrobots/parley-vous#572, RFC 0001 task T7a, gate rows F11 and F13, under ADR 0010). Adds the shared shape `OccurrenceRef` and optional members from `docs/rfc/0001-contracts.md`: on `InputDescriptor`, `from` (`OccurrenceRef`) and reserved-open `origin` (known `external`), mutually exclusive; on `parley-vous.receipt.inputs`, `inv_derivation` and record-level `complete` (closed to `claimed_complete` | `known_partial` | `unknown`); on the bootstrap line and the head, `inv_derivation` and `triggered_by`; on the head, `inputs_complete` with the same closed set. `complete` and `inputs_complete` sit at the footprint-record level, never on an input descriptor. `from` beside `origin` is invalid under the contract, and the generated schema still admits the pair: wesley-parley-vous 0.1.0-alpha.3 refuses a second `@parley_vous_exclusive` on `InputDescriptor`. The OG-01 and OG-02 fixtures carry `contract_valid: false`, and `scripts/provenance-members.test.ts` evaluates that expectation. Hand-written OG-01, OG-02 and OG-17 fixtures live under `conformance/og/`. No writer emits the members and no reader resolves or refuses them yet (T7b, T8d, T12).
- **New draft message `parley-vous.receipt.outputs` 1.0.0** (draft under Unreleased; flyingrobots/parley-vous#570, RFC 0001 task T10a, gate row F14, under ADR 0010). Defines `ReceiptOutputs` (`parley-vous.receipt.outputs` 1.0.0) and `OutputDescriptor` in `spec/parley-vous.graphql` per `docs/rfc/0001-contracts.md` Table 5a: `outputs` carries run-unique `slot` descriptors with reserved-open `op`, mutually exclusive optional `sha256` and closed `state` (`unknown` | `withheld`), and optional `bytes`; optional record-level `complete` (absent when no claim is made, never `null`, closed to `claimed_complete` | `known_partial` | `unknown`). Hand-written OG-47 / Table 5a fixtures live under `conformance/og/OG-47/`. The core writer now emits the record ([#571](https://github.com/flyingrobots/parley-vous/issues/571), T10b).
- **The Law of Non-Overstatement, and RFC 0001's rules for §1.3, §3.3, reuse, §9 and §10** (spec §1.2a, §1.3, §2.3, §3.3, §5.3, §5.4, §9 and §10, drafts under Unreleased; flyingrobots/parley-vous#559, RFC 0001 task T3a, under ADR 0010). §1.2a now states the Law as ratified (RFC 0001 C10): no component asserts more than its admitted evidence, its declared scope and its authority justify, material limitations travel with the claim, and no component substitutes a different claim, target, scope or epistemic status without justification; with the three obligations it is read as, Table 0b's forbidden substitutions and Table 0a's vocabularies. §1.3 states C7's rule as the final design review corrected it: `seq` orders records within a run, `t` records the writer's clock, and across runs `t` may define a named display order or a writer-reported window but establishes neither happens-before nor data dependence; the sentence that let ordering across runs use `t` is gone. The cached-answer operation is called reuse, not replay, in §2.3, §5.3 and §5.4 and in the sentences elsewhere that name it (C6). §3.3 replaces "the reader knows the run did not finalise, and nothing more" with the two sentences the owner approved: a missing `end` does not by itself establish whether the run finalized, and an admitted `error` is evidence that the run reported an unrecovered failure, not that the process terminated or of which effects occurred. §9, still informative, names asker, principal, view, budget, authority, evidence and scope apart, makes no same-answer promise from the asker, view, budget and window alone, and says the excluded count is of the records the reader loaded and examined that the answer does not name, other than those of a withheld run, whose units have no loss entry of their own; a drill-down's scope is the records it asks for. §10 questions 3 and 4 are closed, each with a reference to the text that answers it. `scripts/spec-rfc0001.test.ts` checks the approved sentences are applied unchanged and that each §10 reference resolves. No schema version moves, and the spec version stays `0.3.0`.
- **A protocol-owned flag is not a secret's spelling** (spec §5.3, draft under Unreleased; flyingrobots/parley-vous#387, owner's ruling of 2026-12-05, option A). `effects.network` and `effects.idempotent`, at exactly those positions on the receipt head and the discovery `command` record, are written as booleans and record no redaction even when a declared secret's whole value is `true` or `false`; the exemption rests on ownership and position, never type or name, so the same spelling in `resolved`, in a member the tool adds to the effects, or in a result (boolean or string) is replaced as before. A tool must not encode a secret into a protocol-owned field and rely on the exemption, and a program must not refuse a credential for coinciding with the protocol's vocabulary. A program may warn of a short or collision-prone secret only if the warning carries no secret, says nothing of which secret or value matched, and causes no other redaction. The core writer already kept the flags; no schema moves.
- **The history stream's three limits, ruled** (spec §4.3 and §8, drafts under Unreleased; flyingrobots/parley-vous#369, owner's ruling of 2026-12-05: A, B, B). §4.3 now says a bookkeeping effect is declared before it is performed, with placement (the receipt, its directory and the local ignore file, which must exist before the head can be written) the one exception the order forces. §8 gains four informative paragraphs. **The calendar ends at 9999-12-31**: a segment is named for the UTC day of each line's own `t`, decided at every append, and a `t` past that day is never clamped, wrapped, truncated or given a made-up name; the line and the rest of the run are not on the stream, retention deletes nothing on such a clock, each is said in a structured line, and the receipt is unaffected. **Placement is declared, then performed**: the head declares `create`, `append` and `delete` beneath the stream's directory, the directory is created only once that head is in the receipt, and `paths.history` names the intended placement, not a confirmed delivery; a later failure is a `history.unavailable` warning. **Retention has a safety margin and a stated clock basis**: the window is counted back from the clock's UTC day when retention runs, the clock's day and the day before are never deleted, and the filesystem's 24-hour grace still applies. **What the margin does not cover**: no lock is defined, a writer suspended past both guards or with a clock wrong by more than a day can lose a line, and concurrent history retention is not claimed to be lossless. No schema moves. The legacy TypeScript writer is unchanged until it becomes thin over the core (#243).
- **A writer SHOULD report a record it writes that does not validate** (spec §5.3, draft under Unreleased; flyingrobots/parley-vous#328, ADR 0002 option E, owner's decision of 2026-12-04). A program that holds a schema document for a record's pair now SHOULD write one `warning` naming the pair and each failing field by JSON Pointer, under the error's limits, for any record it writes that is invalid under that document, and SHOULD say once per pair per run that a document it cannot evaluate leaves its records unchecked. It relaxes nothing: the record is written as it was, the status does not change, and an invalid record is still the producer's violation.
- **A receipt-only warning** (spec §1.2, draft under Unreleased; flyingrobots/parley-vous#333, owner's decision of 2026-12-05). A writer MAY write a warning to the receipt alone when the tool has opted out of its console copy; the one such warning defined is `input.digested_at_end` for a declared input the tool opted out at run time.
- **A run id that evidence already holds is not used again** (spec §2.1, draft under Unreleased; flyingrobots/parley-vous#362, the retention threat model's SHOULD, owner's ruling of 2026-12-04). §2.1 now says a program SHOULD NOT start a run under a `run` that evidence in its receipt directory already holds (a receipt `<run>.jsonl`, a sidecar directory `<run>`, or what its own retention set aside under that id) and chooses another, since a random id is unique only with high probability and retention takes it to name one run's evidence. When no id can be shown free, the `startup.failed` line's id is unproven (the retention threat model: run-id uniqueness is probable, not an invariant), and the §3.2 placeholder stays reserved for the secret case. No new startup code: a program that cannot choose a free id fails with `startup.receipt_unwritable`, as one whose receipt cannot be created does (§3.2). The legacy TypeScript and Python writers do not check, until they become thin over the core (#243, #218). No schema moves.
- **§2.2 links the core's `inv` derivation** (flyingrobots/parley-vous#339). §2.2 keeps `inv` tool-defined and a program free to supply any derivation it documents; it now links the derivation the Parley-vous core supplies and says its member order, RFC 8785 property ordering (UTF-16 code units), and its vectors. No schema moves.
- **`end.redacted` fails closed** (spec §3.3, §5.3, and the `parley-vous.end` schema's description, drafts under Unreleased; flyingrobots/parley-vous#329, owner's ruling of 2026-12-04). §3.3 said `redacted` is true "exactly when" the head carries `redacted` or a `redaction` event was emitted, which left open what a writer claims when the append of one fails. It is now true when such a line is known to have reached the receipt **or** its append may have written receipt bytes (an append whose outcome is unknown, the filesystem port's `Other`, or one that failed after some bytes landed). The flag is sticky for the run; an outcome that guarantees no byte was written (the file is not there, a write stopped before its first byte) does not by itself set it; the uncertain append is still a failed receipt sink, reported, with status 4, and `redacted: true` says nothing of delivery, durability or completeness; every copy of `end` carries the one value fixed when its emission began. So `end.redacted: true` with neither in the receipt is possible in a run that closed 4, and the doctor's R8 accepts exactly that (a recorded redaction still needs `true` in any `end` that is present, and the head's field or a `redaction` event alone, with no `end`, still makes the receipt redacted). The core writer already behaved this way (flyingrobots/parley-vous#271); its documentation and tests now state each clause. The legacy TypeScript and Python writers are unchanged: they set the flag whenever a redaction is made, whatever the receipt took, so on a receipt that failed with no byte written they claim `true` where the core claims `false`, until they become thin over the core (#243, #218). No schema version moves.
- **What a minor must preserve: a field's meaning is its guarantees** (spec §4.5, draft under Unreleased; flyingrobots/parley-vous#160, owner's decision of 2026-12-04). §4.5 asked a minor to "preserve the meaning and the constraints of every field the previous minor defined" without saying what meaning is, so a description could withdraw a guarantee while every constraint stood, as `parley.lens` 1.1.0 did (flyingrobots/parley#146). Meaning is now every contractual guarantee about a field's interpretation, value and derivation, whether a schema constraint or normative prose states it; a minor must keep each one, and weakening one is a major. A minor may add a new mode only where the previous minor's constraints already accept the new value and its released prose reserves further values and says how a reader handles one it does not know; widening a closed set (an `enum` or a `const`) is a major. A patch is an editorial correction or a clarification that keeps every guarantee, and "descriptions only" no longer reads as permission for a semantic change made in a description. The rule governs versions released from now on: `parley.lens` 1.1.0 stays released as the recorded exception, and a draft under Unreleased still changes in place. No schema moves.
- **Every fallback says why; a symbolic link is not a `.gitignore`; a CR is not part of a line** (spec §5, §5.2, §3.2, drafts under Unreleased; flyingrobots/parley-vous#222, owner's ruling of 2026-12-02 and the review of the core's placement). §5 now requires a `receipt.relocated` warning whenever the receipt goes to the state location although the repository location is the default (before: only §5.2's SHOULD for a user's ignore file), written after the head as one event to the receipt and stderr. §5.2 says that a `.gitignore` that is a symbolic link is a user's file, since git does not read one, and that a CR at the end of a line or of the file is not part of the line, as git reads it. §3.2 says plainly that the zero placeholder is not a run identity and a reader must not group by it. The TypeScript and Python writers gain the link rule, the CR rule and the warning for every cause. No schema moves.
- **A startup line's run id when no id is free of a secret** (spec §3.2, draft under Unreleased; flyingrobots/parley-vous#222, owner's ruling of 2026-12-02). A program that cannot choose a run id free of a declared secret named the last candidate in the `startup.failed` line, which printed the secret, since the envelope is never redacted. The line now names the placeholder `00000000000000000000000000`, public and used even if a declared secret (`0`) occurs in it. No schema moves.
- **The state key, exactly** (spec §5, draft under Unreleased; flyingrobots/parley-vous#223, owner's ruling of 2026-12-02). §5 said the receipt fallback is keyed by "a digest of the canonical path of the git worktree root" and stopped there, so the hash, its length and what is digested were the TypeScript writer's code alone. It now states, in five steps, the hash (SHA-256), the length (16 hex digits), the exact input (the canonical worktree root, UTF-8, no other normalisation), how the root is found (by name, through the working directory's own symbolic links, a `.git` file or directory), what an error probing for `.git` or canonicalising the root means (not there; the root keeps its text), and that a relative or empty `XDG_STATE_HOME` is ignored. `conformance/locations/state-keys.jsonl` holds root-to-key vectors that the Rust core, the TypeScript writer and reader and the Python writer run. The Python writer's key followed `os.path.realpath` and so differed from the others for a missing root under a symbolic link and for a wrong-case spelling on a case-insensitive volume; it now follows step 3. No schema moves.
- **No regular expression in the protocol: seven named string formats** (spec §4.7, new; the schemas, drafts under Unreleased; owner's ruling of 2026-12-02). Fifteen fields carried a `pattern`, six distinct regular expressions, whose meaning was whatever a validator's regular-expression engine made of them. They now carry a named `format` (`@parley_vous_format`, which the pinned generator already renders as `format`), and §4.7 defines each of the seven names in plain prose, with no regular-expression notation: `parley-vous-sha256`, `parley-vous-code`, `parley-vous-startup-code`, `parley-vous-semver`, `parley-vous-absolute-path`, `parley-vous-relative-path` and `json-pointer` (the existing format of `receipt.head` `resolved` and `redaction` `at`, whose spelling is unchanged). `@parley_vous_pattern` is removed from the SDL. One rule is stricter than the expression it replaces: a `parley-vous-relative-path` (a sidecar's `path`) has no empty segment and no `.` segment (`a//b`, `a/`, `a/./b` are refused) and no character below U+0020 (the expression refused a line break only), beside the `..` and leading `/` it already refused. Every message schema that carried a pattern (`command`, `end`, `error`, `history.transform`, `lens`, `query`, `receipt.head`, `receipt.inputs`, `run.bootstrap`, `schema`, `sidecar`, `startup.failed`, `warning`) is a draft, so no version moves (§4.5). `conformance/formats/cases.jsonl` holds the normative cases; the Rust core's `format` module decides each name as plain code and runs them all. Nothing calls it yet. The legacy TypeScript and Python packages and the repository's tools (`scripts/`) check none of the six `parley-vous-*` formats: they accept any string under those names, so they no longer refuse a malformed digest, code, version or path in a line, until they become thin over the core (#243, #218). `json-pointer` is still checked by the writers and the TypeScript reader.

### Changed in the core

- **The reader's eligibility ruling is named for reuse, not replay** (flyingrobots/parley-vous#568, RFC 0001 task T5b, rule C6 and ruling B6). The ruling is an identification and a reading of a receipt's records, and its public names now say so. In the Rust core: `read::Replay` is `read::ReuseEligibility`, `read::ReplayReason` is `read::ReuseReason`, `Bundle::replay` and `Ruling::replay` are `Bundle::reuse` and `Ruling::reuse`, `Load::replay_of` is `Load::reuse_of`, and `OpenCounts::replay_unavailable` is `OpenCounts::reuse_unavailable`, as is the drill-down step's detail member; the private module `read/replay.rs` is `read/reuse.rs`. In the bridge SDL (`spec/parley-vous-bridge.graphql`, not protocol): `OpenedReplay` is `OpenedReuseEligibility` and `OpenedBundle.replay` is `OpenedBundle.reuse`, regenerated in Rust, TypeScript and Python. In the TypeScript package: the type `Replay` is `ReuseEligibility`, and `Bundle.replay`, `BundleRuling.replay` and the drill-down step's `replay_unavailable` are `reuse` and `reuse_unavailable`. The ruling, its reasons and the reason codes are unchanged. Two user-visible messages change: the TypeScript reader's `sidecar.missing` and `sidecar.digest_mismatch` defect messages now end "the bundle is unavailable for reuse" where they said "for replay". Breaking for a caller of the unreleased packages; no alias is kept. The legacy packages under the former name are not touched. The spec's own word is T3a's (flyingrobots/parley-vous#559).

- **A short secret is warned about, secret-safely** (flyingrobots/parley-vous#387). A run handed a declared secret of fewer than six characters (Unicode scalar values: `true`, `false`, `null`, a PIN of up to five digits) writes one `secret.short` warning after the head, to stderr and the receipt, with fixed text that names no secret or value and states only the threshold (with one secret supplied, a bound on its length, which spec §5.3 accepts as the cost of the warning): "a declared secret supplied to this run is shorter than 6 characters, so it can coincide with protocol text", remedy "supply a longer secret". It is written only when no supplied secret occurs in any text it adds (its code, problem, remedy, event name and schema id) and the writer's scrub would leave it unchanged: the code, event and schema id are not scrubbed, so a secret there would be written verbatim, and a marker in the known text would spell one. It changes no status and refuses nothing. A run with such a secret now has one more line after the head, so its later `seq`s move by one. Tests: `tests/write_protocol_booleans.rs` holds the ruling's table row by row (the effects flags kept on the head and the discovery `command` line, `resolved.authenticated`, a result's `true` and `"true"` replaced) and the exact-position guards (a member named `network` that the tool chose is replaced).
- **The history stream's three limits** (flyingrobots/parley-vous#369, owner's ruling of 2026-12-05). The core's writer places every line in the segment of the UTC day of its own `t`, so a run that crosses midnight UTC continues in the next day's segment; a later day's segment is written only under the head's `append` and `create` scopes, and `Started::history_bookkeeping` now declares `append` for the stream's directory (`/hist/`), not the starting segment. A line whose `t` is past 9999-12-31, or whose day the head does not cover, ends the stream with one `history.unavailable` warning (`HistoryUnavailable::ended`'s text: the rest of the run is not in it) and the receipt takes every line as before. A missing stream directory is no longer created by `reserve_run`: it is created, and held open, only after the receipt has taken the head that declares it, and not at all under a head that does not, so the bootstrap line's `paths.history` names an intended placement and a directory that cannot be created is a `history.unavailable` warning after the head (PE-22f changes accordingly). `Run::retain_history` now reads the clock when it runs and places its window from that day, never from the day the run started; it never deletes a segment of that day or the day before (`HISTORY_MARGIN_DAYS`, 2), which it reports in `spared`; and on a clock past 9999-12-31 it deletes nothing, as `HistoryNotRetained::ClockUnusable` with its `receipt.step`. No schema moves.
- The native and WebAssembly bridge conformance suites now exercise the 64 shared numeric corpus cases, distinguish omitted members from explicit null, and read original receipt bytes through the host filesystem (flyingrobots/parley-vous#312).
- **The core writer validates a tool record whose pair has a document, and warns** (flyingrobots/parley-vous#328, ADR 0002). Every tool record (`Scrub::Tool`) whose `(id, version)` the run holds a document for is evaluated as written, each copy a sink took. An invalid one stays written as it was and is followed by one `warning` with code `output.record_invalid`, naming the pair and each failing field by a scrubbed JSON Pointer (no value, no validator text, no part of the schema; the `warning` message has no member for them, so they are in its `problem`). A document the writer cannot evaluate gives one `output.record_unchecked` warning per pair per run. Neither changes the run's status. A writer-built record, its own warnings included, is never evaluated. The merged redaction rule (`redaction.schema_conflict`, `redaction.schema_unchecked`) is unchanged and runs first.
- **Placement announces the canonical receipt path** (flyingrobots/parley-vous#302). On a host that holds directories open, the receipt path placement announces (the bootstrap line's `paths.receipt`) is built from the canonical directory it opened and created the receipt in, not from the alias it was given, so it names where the receipt is. A canonical path that carries a declared secret (a link's target the alias did not show) is not used for that location. A path-only host is unchanged.
- **A declared file the writer digested at settlement is warned about** (flyingrobots/parley-vous#333; the owner's decision on #141). `Inputs::settle` gives one `input.digested_at_end` warning (`Settled::warnings`) for each declared file the program neither read through `read_input`, supplied, nor marked unreadable; a failed fallback read keeps its `input.unreadable` error and no warning. A tool opts a file out by declaring it (`DeclaredInput::digest_at_end`, no warning) or at run time (`Inputs::digest_at_end`: the warning stays in the receipt and off the console, written with the new `Run::emit_receipt_warning`). `DeclaredInput` gains the `digest_at_end` field. What a digest proves is unchanged and stated in the module's reference: an end-of-handler digest describes the bytes at that moment, `read_input` establishes which bytes the helper returned, and the absence of a warning is not proof of consumption.
- **Bridge start reports placement leftovers** (flyingrobots/parley-vous#392). A started or discovered run returns `left` with the paths its placement may have left, including an empty list when it left none. A run abandoned during start returns its remaining bundle paths followed by the placement paths. An ambiguous create may name another writer's receipt. Callers must preserve every reported path.

- **A run id that evidence already holds is never used again** (spec §2.1; flyingrobots/parley-vous#362). Placement created the receipt exclusively, but when the repository's `<run>.jsonl` was taken it fell back to the state directory under the same id, so two receipts could carry one run id, and it never looked for a sidecar directory `<run>` or a retention quarantine name (`.retention-<token>-<run>.held`, `.retention-<token>-<run>-<owner>.sidecars`). Now, once the receipt is created, its directory is listed (through the held directory on a host that holds one), and a taken receipt name, a sidecar directory or a quarantine name for the id holds it: placement takes back the receipt it made, tries no other location with that id, and `reserve_run` places a fresh id, up to sixteen more times (the count it already uses for an id that carries a secret), then fails with `startup.receipt_unwritable`. `place_receipt`, which places a given id, refuses a held one with `startup.receipt_unwritable` where it used to relocate. A receipt directory that cannot be listed cannot show the id free, so the id is retired there: in the repository, a fresh id goes to the state directory, explained with the new cause `RelocationCause::ReceiptDirUnlisted`; in the state directory, it is a startup failure. A host that holds directories open must therefore implement `list_dir_in`, which the WebAssembly adapter and the test hosts already do. Any create that fails other than for a taken name (`AlreadyExists`), on either kind of host, retires its id: a create can fail while staging, before its exclusive publication, so the failure shows nothing about the id. So does a repository receipt directory that cannot be held open. A retired id is never placed in another location; after a failed repository create, later attempts go straight to the state directory with fresh ids, explained as `ReceiptNotCreated` (or `ReceiptDirUnusable`, `ReceiptDirUnlisted`), and a run that places none names the repository's or the state directory's cause, never a collision it did not see. Placement never removes what it cannot show is its own: on a host that creates by path, a create that fails after the name was published (by this writer or by another one in the meantime) leaves the name alone, reports the path as possibly left and retires that id. A receipt it made and cannot take back is reported as left unless its removal succeeds or reports `NotFound`, and its id is retired rather than relocated, so the state directory never gets a second receipt of it. Paths that may remain are reported on a successful start (`Place::left_behind`), on a failed one, an abandoned one or a refused bootstrap, earlier attempts' included (`StartFailed::receipt_left` and `StartError::Refused`'s `receipt_left`, now lists of paths) and, for `place_receipt`, in the failure's `problem`; their owner may not be known (one may be another writer's receipt), and a caller must not delete them. The bridge SDL's `StartOutcome.left` says so: for a run that could not start it may name a path from before the bootstrap line, possibly another writer's, never to be deleted (a new `bridgeSetDigest`). A repeated draw is never placed again. When every candidate is used up, the `startup.failed` line names an id no candidate had and no listing of a directory placement found held shows held (a fresh draw, stepped by its ULID successor; ids carrying a secret have their own allowance of seventeen), so its `(run, 0)` is not a held run's bootstrap event as far as those listings show: when a final listing fails the id is unproven (spec §2.1, the retention threat model), and the line names the §3.2 placeholder only when every allowed step carries a secret. **The placeholder is never placed and never named by any line, except a `startup.failed` line whose id could not be chosen free of a declared secret (§3.2)**, enforced by one type: a `write::RunId` is never the placeholder (`RunId::generate` keeps time 0, and the one draw that would spell the placeholder, time 0 and a random part of zeros, takes the next id, `…0001`, so ids still sort by time; `RunId::parse` refuses the placeholder; `RunId::placeholder` is gone), `place_receipt` takes a `&RunId` instead of a string, and the only writer that names the placeholder is built by the one constructor the secret path uses, so `LineWriter::run` is now an `Option<&RunId>` (`None` for that writer alone) and `LineWriter::id` gives the text a line carries. The exhaustion failure names the last collision, its id and its directory, and counts the draws that were not usable (a repeat, or one carrying a secret) apart from it. No schema moves.
- **The core's private-items documentation builds clean, and CI checks it** (flyingrobots/parley-vous#370). `RUSTDOCFLAGS="-D warnings" cargo doc -p parley-vous-core --no-deps --document-private-items --locked` failed on an unresolved `LineWriter` link in `write/run.rs` and a redundant link target in each of `read/answer.rs` and `write/withhold.rs`; the three doc comments are fixed and the `cargo` job now runs the command. Documentation comments and the workflow only; no behaviour changes.
- **`inv` orders the preimage's members by UTF-16 code units** (spec §2.2; flyingrobots/parley-vous#339, owner's ruling of 2026-12-04, option A). The core's `write::Question::inv` wrote each object of its preimage in the map's order, UTF-8 byte order, while the TypeScript writer's `canonical` sorts names by UTF-16 code unit; the two disagreed wherever one name has a character from U+E000 to U+FFFF at the place another has one beyond U+FFFF (`"～"`, U+FF5E, and `"𐀀"`, U+10000). The core now uses the property ordering of RFC 8785 §3.2.3: names compared as unsigned UTF-16 code units, in every object at any depth and inside arrays, a proper prefix first, array order kept, no locale comparison and no normalization, the preimage still UTF-8. This is RFC 8785's property ordering, not RFC 8785 canonicalization. Escaping, numbers, redaction, the inputs, array order, the tree digest and every line the writer writes are unchanged. `conformance/inv/key-order.jsonl` pins fourteen preimages and their SHA-256, the fixed vector of #339 among them, and the core and the TypeScript writer run them all. The claim is agreement on member order only, not full `inv` parity: the core writes numbers as the numeric corpus pins them, and the TypeScript writer spells some of them otherwise (#293). The legacy Python writer (`parley-emit-py` 0.3.0) orders by code point and runs none of the vectors, so its move to the core (#218) changes its `inv` where the orders differ. No adapter calls the core's `inv` yet, so no installed tool's `inv` changes. No schema moves.

### Fixed in the core

- **Table 2 records the nested out-of-range `seq` that `readReceiptFile` holds back** (flyingrobots/parley-vous#462). The lines page said a line nested past 127 levels with a `seq` out of range was `line.quarantined` on both readers. `scan_line` still quarantines that line. `readReceiptFile` uses the JavaScript number profile, which leaves the `seq` range to a later check, and that check runs after the depth limit. A nested line whose `seq` is above 2^53-1 or below 0 is `line.beyond_reader_limit` there. A nested `1.0` stays `line.quarantined`. `a_nested_seq_outside_its_range_is_held_back_on_the_javascript_profile` records the outcomes. The reader is unchanged; what folding does with a `seq` the TypeScript reader cannot place stays the open decision of the shallow row.

- **A custom read stops asking the validator after it fails** (flyingrobots/parley-vous#462). A line whose custom integer places need several `integer_places` batches kept reconstructing every later path after the first callback failed. The bridge already refused a further host call, and the file read returned the stored failure only after that preparation. The reader now stops preparing later batches once the validator has failed. A validator that has not failed is still asked for later batches, including after the three-pointer cap. `a_custom_read_stops_asking_integer_places_after_the_validator_fails` failed on the previous head because the callback was asked 130 times, and it passes on this change.

- **A folded record keeps the integer violations of every copy** (flyingrobots/parley-vous#450). A record restored from a sidecar was folded with no violations, and a later projection's violations were dropped when the receipt copy stood or when two projections were folded. The restored record now carries the violations the line reader finds in the stored bytes, and a sidecar whose stored line the receipt reader would quarantine is `Unparseable` and restores nothing. A later projected copy's violations stay on the folded record. No schema moves.
- **The number warning names only the runs whose lines hold a number the JavaScript profile cannot represent** (flyingrobots/parley-vous#466). `read.number_unrepresentable` counted those lines and then named every held-back run, including a run held back only because a line was beyond the reader limit. It now names only the runs of the number lines. The matching `read.beyond_reader_limit` warning named every held-back bundle, including a run held back only for an unrepresentable number; it now names only the runs of the lines beyond the reader limit. The TypeScript reader is the host that uses that profile.

- **A receipt the locator cannot inspect refuses its run when another source still names that run** (flyingrobots/parley-vous#452). The locator reports `receipt.unreadable` and names the run, and does not schedule the file for reading. The load already copied that defect into `Load::defects`, and attributed only a failure found while the file was read. When another readable file named the same run, the bundle stayed foldable. A named location-stage receipt failure now refuses that fold and stays in `Load::defects`. A named failure with no readable source builds no bundle. A location failure that names no run stays a load defect only. [core-bundles.md](docs/topics/parley-read/core-bundles.md) states both outcomes.

- **A retained bundle field names the copy that supplied it** (flyingrobots/parley-vous#449). The fold kept one source line for the whole record, so a field first supplied by a later copy was reported as if the first copy had stated it. A `copies.disagree` defect now names the file and line of the copy that supplied the standing value. The record still keeps the first copy's location. No schema moves.

- **The missing state directory says `XDG_STATE_HOME` is not absolute** (flyingrobots/parley-vous#455). When the reader could name no state base, the problem said the setting was not set, empty or absolute. An absolute value is the one it uses. The problem now says the setting is not set, empty or not absolute. A diagnostic test covers an absent, empty and relative setting with no home directory, and the cases that still locate the state directory.

- **A read whose load could not read a source no longer says nothing was lost** (flyingrobots/parley-vous#532). A query whose load had a receipt, a history segment or a receipt location it could not read, or no state base (`Load::defects`), wrote `loss.bound` `none` with no warning and status 0 whenever the budget cut nothing. Such a source has no readable `t`, so its records may be in the window. The lens now says `count-only` whenever `Load::defects` is not empty, and `excluded` still counts only the records the reader saw. The read writes one `warning` with code `read.source_unreadable` (`read::SOURCE_UNREADABLE_WARNING`) on its own run, and its status is unchanged. `DigestSpec` gains `unread`. No schema moves: `LensLoss.bound` defines no value for "evidence may be missing", and `count-only` is the closest existing value that does not claim completeness. The TypeScript reader is fixed in the same way (`packages/parley-vous/CHANGELOG.md`).
- **A read that cannot start reports its status through the bridge** (found on PR #425, part of #138). The bridge's `read` answered a read whose own run could not start with its startup code and no `status`, so a caller could not tell a delivered `startup.failed` line from one stderr refused. It now gives `status` 3 (spec §3.2), or 4 when stderr refused the line, which outranks it (§3.4).
- **A read without a working directory says so** (flyingrobots/parley-vous#427). A query or a drill-down whose working directory could not be read returned having written nothing; it now writes spec §3.2's one `startup.failed` line (`startup.receipt_unwritable`) on stderr, as a tool's own start does, and the bridge's `read` answers with that startup code. `QueryError::Cwd` and the bridge outcome `read.cwd_unavailable` are gone.

### Added to the core

- **Reader retention: a read keeps the newest 100 receipts of its reader's reads** (flyingrobots/parley-vous#435, owner's ruling of 2026-12-05). `QueryOptions::retention` (`ReaderRetention::KeepLast(n)`, by default `DEFAULT_READ_RECEIPTS_KEPT` = 100, or `KeepAll`) applies to `query_receipts` and `open_records`. A read that may delete declares `delete` over its receipt directory in its head. Once its answer is written, it runs the core's own retention (`Run::retain`) in a new reads scope, which counts and deletes only this reader's recorded reads (`argv` the program and `read` or `open`, `resolved.command` the same). It never touches a tool's receipt, another reader's read or a reader run that is not a read. The engine gains rule 15: a reads-scope pass defers while any read of any reader is in flight in the directory, at the decision and again under the quarantine name before each deletion, giving back what it set aside (`RetentionOutcome::Deferred`, step `retention: deferred` naming `detail.active`). A read that finds a listed receipt gone reads it under its `.held` quarantine name, or again under its own. Every reader-retention step carries `detail.scope: "reads"`. A drill-down into a run whose receipt such a step deleted says it expired and names the read that expired it, or says it may have expired when steps record deletions up to a later run. The read's head now declares `delete` by default, so `tests/read_query_run.rs` expects it, and the bridge transcript fixture now holds the read's `retention: not performed` step on its host without a held directory. Reference: `docs/topics/parley-read/core-retention.md`.

- **Wrapper-to-recorder compatibility fixtures** (flyingrobots/parley-vous#629, RFC 0002 §§3–5 and §8). `cargo test` runs `crates/parley-vous-core/tests/wrapper_recorder.rs` on the host. The suite simulates the outer wrapper: it spawns no child process and opens no PTY. It asserts that recorder bootstrap, tool records, warnings, errors and `end` stay off simulated child stdout and stderr; that a simulated child exit 3 records child code 3, a structured error and `end.status` 2 while the outer wrapper returns 3; that protocol `end` status is never 3; that an invalid tool record warns `output.record_invalid`; that a declared secret in runner args and metadata is redacted by the writer independently of any artifact byte filter; that `end.redacted` follows the core receipt rules; and that late sink failure obeys spec §3.3 and §3.4 without amending an already written `end`. The core writer can bind dedicated in-memory protocol sinks through `bridge::Host`. The native `Adapter` still always writes protocol lines to process stdout and stderr, which is the gap recorded for RFC 0002 R0-4 in [the wrapper-to-recorder reference](docs/topics/runner-boundary/README.md). No shipped library or CLI behaviour changed. No schema moves.

- **The core writer records outputs under run-unique slots** (flyingrobots/parley-vous#571, RFC 0001 task T10b, gate rows F13 and F14). `write::Run::record_output` allocates a new slot for each occurrence and binds it; `write::Run::bind_slot` binds a caller-named slot and refuses a second binding of the same slot. Producing the same bytes or the same path again allocates a new slot. `write::Run::emit_outputs` writes `parley-vous.receipt.outputs`. `complete` is the caller's statement only: `claimed_complete`, `known_partial`, `unknown`, or omitted when the caller makes no claim, with no default and no `null`. A missing claim never stops the writer recording an output it knows of: a handled failure after a write, and `end` on success, record that write with no `complete` member. A later record without `complete` neither withdraws nor extends an earlier claim. The writer does not treat `claimed_complete` as verified or as a footprint authority. A run that emits no record has stated nothing about its outputs. Hand-written fixtures: OG-05, OG-18, the writer's portion of OG-33, and the writer's half of OG-50. No schema changes.

- **The recovery anchor, a versioned internal type** (flyingrobots/parley-vous#575, RFC 0001 task T11b; contracts Table 5e). The crate-private `RecoveryAnchor` (`write/retain/anchor.rs`, not part of the core's public API, since the anchor is internal) is what a retention pass will write into `.retention.lock`: the acting run, its receipt's custody token (`repository-receipts` or `state-receipts`) and file name, and the `pass` token its `intended` record will carry. Its format, version 1, is one JSON line ended by its only `\n`, `{"version":1,"run":"<RUN>","receipt":{"custody":"<CUSTODY>","file":"<RUN>.jsonl"},"pass":"<PASS>"}`, with `pass` 1 to 128 bytes of printable ASCII other than the space; version 1 is closed, and a further member needs a further version. The codec is hand-written, not generated: the anchor is not a protocol message, has no schema id and is not in the SDL. Its decoder is total and never panics: an anchor that decodes and validates, a legacy lock (exactly a receipt file name and `\n`, what today's writers put in the lock, which is not an anchor), a non-negative integer `version` written as digits, with a value other than 1 (never read as version 1), or a fault (empty, cut short, not JSON, a repeated, missing, unknown or invalid member); there is no "absent". Nothing calls it yet: the lock a pass takes still holds the receipt file name alone, writing the anchor is T11c and acting on an obstruction is T11d. No protocol contract, schema or spec text changes.

- **A load's allocations are shown linear in the number of receipts** (flyingrobots/parley-vous#409). `read_scale` counts the allocator calls a load makes per receipt at 1,000 and 10,000 receipts of two shapes and fails if the ratio reaches 1.25; the count is the same at both sizes (about 3,385 per five-record receipt, 1,370 per one-record receipt). Grouping by run is n log n by design (`BTreeMap`), which the counter does not see; no step rescans the receipts per receipt. `core-query.md` says what this does and does not establish about #140's timings. The tests in `read_scale` now run one at a time, since its allocator counters are process-wide.
- **The core reader measured at scale** (flyingrobots/parley-vous#140). `tests/read_scale.rs` generates histories of exactly 1,000 to 100,000 records in three shapes and measures load, query and drill-down time and the memory each phase allocates; the smallest size runs in every `cargo test`. The captured numbers are in `docs/topics/parley-read/core-query.md` ("At scale"): there is no default time budget, and every read and drill-down loads the whole history. Follow-ups: #410 (a decision on reading only the receipts a drill-down names) and #409 (whether loading many receipts grows faster than linear).
- **Human stream rendering** (spec §1.2, flyingrobots/parley-vous#287). The bridge honors `--human` and `--humanize` with default prose. Native callers can supply a renderer and choose verbatim output. A failed renderer falls back to default prose, records one warning, and preserves the run status when delivery succeeds. The receipt retains the structured events.

- **The bridge, first slice: start, emit, end and read exported from the core module**
  (part of flyingrobots/parley-vous#311; ADR 0001). `parley_vous_core::bridge::Bridge` is the API a language package calls, and the
  module exports it as `wit/parley-vous.wit`'s `bridge` interface: `identity`, `start`, `emit`,
  `end`, `abort`, `close` and `read`, each taking and returning the bytes of one UTF-8 JSON object
  of a payload type generated from the bridge SDL, and a run handle, a `u32` the core issues from
  1 and never twice in an instance. `start` composes the writer's rules in their order (the
  writer's flags and the command, the declared secrets, the discovery check, the run id, the
  receipt, the bootstrap line, the head and the tool's schema documents), so every package gets the
  same run from the same arguments; `read` makes a read through `read::query_receipts`. Every
  answer the protocol defines is a value with a stable code (`run.started`, `write.written`,
  `startup.unknown_command`, `bridge.payload_invalid` naming JSON Pointers, `bridge.unknown_handle`
  and the rest, `docs/ARCHITECTURE.md` Table 1l), never a WIT error or a trap. A payload is read
  through `messages::from_line` and held to its generated schema by the core's own evaluator; a
  line in a result is the exact text the run wrote, so a wide integer, a decimal, `null` and a
  `_schema` pair cross unchanged. The bridge SDL gains the payloads the exports return:
  `StartOutcome`, `AbortOutcome`, `CloseOutcome` and `Identity`, and `Outcome` gains `expected`
  and `given`, which `bridge.unknown_schema` fills with the type the operation takes and the
  `_schema` pair given (ADR 0001 Table 7), and `tokens` and `withheld`, which
  `write.unrepresentable` fills; `ReadAnswer` carries the read's `status`, whether its query was
  `recorded` (`read.unrecorded` when not) and what a read given up `left`; `StartOutcome` says
  `stderrRefused` when stderr refused the startup line, which it then does not return; and an
  emit the receipt did not confirm is `write.unconfirmed` (a new `bridgeSetDigest`). `start`
  refuses two documents for one tool-owned pair as discovery does, and keeps every known secret
  value secret when a declared variable cannot be read; one start reads each environment variable
  once, for its secrets and its placement alike. `write.unrepresentable`'s tokens are in the
  record's document order and spelt as written, taken from the request's own bytes by a scan
  (never with `serde_json`'s `raw_value`). The core refuses `serde_json`'s private raw-value key,
  `$serde_json::private::RawValue`, wherever it refuses the private number key, at any depth and
  however it is spelt (`messages::from_line`, so the writer, the bridge, the line check and
  retention's head check, and the reader's line scan, which holds such a line beyond its limits):
  Cargo unifies features, so a build that turns on `raw_value` would otherwise read such an object
  as the JSON its string holds. CI runs the core's tests with that feature on too. The core
  reader's `QueryError` gains `Unfinished`, which keeps, through a failure once the read's run is
  underway, whether the receipt confirmed the query record (when it was written) and the status
  of the `end` that closed the run (when one did); the bridge reports both. A Bun and a Python stub host
  run one call script through the module and get the core's native bytes. The rest of #311 is
  not in this slice: a read's `lens` or `page` line, folding and opening a record (they wait on
  the digest, flyingrobots/parley-vous#290, and drill-down, #292; `read.recorded` answers with no
  line), and a fuller `start` (`resolved`, inputs, retention, the history stream, `--human`).
  No package loads the module yet.

- **Built-in history transforms in the Rust core** (flyingrobots/parley-vous#285, spec §8). `DeclaredProjection` scrubs values and member names in the shared stream copy. `SuspectedSecrets` withholds a record matching a shipped credential shape and raises a warning identifying its sequence and location. The local receipt retains the original record. A caller can supply its own precompiled matchers through the configuration callback and compose transforms using the same history interface.
- **The history stream's transform** (flyingrobots/parley-vous#284, slice 7b of #222; spec §8, informative, §1.3, §4.5, §5.3). `write::Run::project_history` configures, before the head, a `write::HistoryTransform` that projects the run's copy on the shared stream; the receipt is never projected. A transform is handed each record the receipt takes, read again from the receipt line, so it sees §5.3's replacements and every number exactly as the line states it (an integer beyond 2^53-1 is that integer), and returns the record to append, nothing to withhold the line, or `write::TransformFailed`. `write::TransformIdentity` names it: the name given (trimmed; `anonymous` when empty) and the SHA-256 of the source text an adapter supplies. The stream's copy opens with a `parley-vous.history.transform` line naming the transform (scrubbed) and the digest, which takes the next `seq` before the head and reaches the stream alone, staged until the head is built, so a refused head leaves no line on the stream and no `seq` taken; the receipt records that `seq` in a `receipt.step` after the head. A run with no stream, or whose head does not declare it, writes neither, and a transform configured with no stream changes nothing. The writer enforces five rules around the transform, each fail closed: the envelope (`event`, `t`, `seq`, `run`, `_schema`) is the receipt line's, taken before the transform runs; a returned body that carries a declared value outside a leaf or member name it left as the receipt line had it at the same place, or a changed number equal in value to a declared number, is withheld as `history.transform_unredacted` (an array element equal by its written text to one of the receipt's, matched in order, is the receipt's own, so dropping an earlier element no longer makes a later one look added: the carried case flyingrobots/parley-vous#205; one that matches none is compared with the receipt's element at its own index, and each receipt element vouches for at most one returned element either way, so `[b, b]` from `[a, b]` cannot carry `b`'s secret twice; the receipt's elements are indexed once, by the SHA-256 of each one's written text, so the rest of the array is not rescanned for every returned element and no level of nesting holds a copy of its subtree, and with no declared secret nothing is matched at all); the body is re-validated against the schema for its exact pair, the shipped one for a `parley-vous.*` pair whatever the tool holds and the document `Run::hold_schema` holds for a tool's own, and a body that breaks it or the line rules, or holds a number the writer cannot write, is `history.transform_invalid`, while a pair with no document or one the writer cannot evaluate is `history.transform_uncheckable`; a transform that fails, or returns a value nested deeper than the writer writes (measured and taken apart without recursion, so no depth overflows the stack), is `history.transform_failed`; and a receipt line holding a number the writer cannot hold exactly is never handed over (`history.number_unrepresentable`). Each withheld line is one warning naming its `seq`, on stderr and in the receipt, which never changes the exit status; a warning about a withheld line that is itself withheld raises none, and neither do the `redaction` events that record a secret replaced in such a warning, so one failure cannot raise another for ever; the withholding of `end`, after which nothing may be written, is `write::Ended::history_withheld`; a transform returning nothing withholds silently. `Run::withheld_from_history` counts the lines kept off. A transform that returns the record unchanged appends the receipt line's own bytes. Where the core differs from the TypeScript writer: a projected integer under a bound beyond the safe range is decided exactly (`history.transform_invalid`, where TypeScript says uncheckable); a record nested past the writer's depth stands for TypeScript's cycle; the warnings quote nothing the transform said and no validator wording; a tool's document never re-validates a protocol pair; the receipt's step is written whenever the opening line took its `seq`, even when its append failed; a panic in a transform is the adapter's to catch. A transform's typed refusal (`refuse`), `declaredProjection` and `refuseSuspectedSecrets` are slice 7c (flyingrobots/parley-vous#285). The three limits of the stream open on flyingrobots/parley-vous#369 stand as they were: a reading after 9999-12-31 has no stream, so no transform runs; retention judges segments as before, whatever a transform appended; and the opening line is written only once the head handed to `write_head` declares the stream, though before that head is in the receipt. No package calls it yet. No spec or schema version moves.

- **The shared history stream** (flyingrobots/parley-vous#283, slice 7a of #222; spec §8, informative, §5.1, §5.3, §4.3). `write::reserve_run` resolves the stream once the receipt is placed: `PARLEY_VOUS_HISTORY` names the directory (created owner-only when missing; `0`, `off`, `false`, `no`, `none` in any case, or empty, switch it off), and with it unset `$XDG_STATE_HOME/parley-vous/history` (or `~/.local/state/parley-vous/history`) is used only when it is already a directory. The run's segment is `<dir>/YYYY-MM-DD.jsonl`, the UTC date of the clock's reading at the start; the bootstrap line names it in `paths.history`, and `write::Started::history_bookkeeping` gives the `create`, `append` and `delete` entries a head declares beside the receipt's. Every line the receipt takes whole is appended to the segment in one write, so the stream holds the receipt's bytes and nothing else (its redactions, a sidecar's event and never the stored record, no bootstrap line). The directory is held open for the run (`Filesystem::open_dir`, under the secure-path rule) and every append, creation and deletion goes through the handle with no link followed: a link planted at a segment's name, dangling or not, neither redirects a line nor is created through; a missing segment is created whole with its line, owner-only. A run whose stream cannot be had writes one `history.unavailable` warning after its head (`write::HistoryUnavailable`, `write::NoStream`): a head that does not declare both `append` and `create` scopes covering the segment (nothing is appended to it or created in it), a declared secret in the segment's path or in the field name `history`, a relative `PARLEY_VOUS_HISTORY`, a directory that cannot be created or held open (or that others can write; a missing one is created only beneath an existing directory that passes the secure-path rule), a host that cannot hold a directory open (an append by path would follow a link at the name), and a clock reading after 9999-12-31, which names no segment: until the owner chooses between ending the believed range there and six-digit years (flyingrobots/parley-vous#207), the core names no file retention could not match and deletes nothing. The first append that fails or is cut short is one `history.write_failed` warning, and nothing more is appended; one that fails on the `end` line, after which nothing may be written, is `write::Ended::history_failed` (unconfirmed: the line may have landed before the host failed). Neither changes the exit status. `write::Run::retain_history` keeps `write::history_days` daily segments (`PARLEY_VOUS_HISTORY_DAYS`: ASCII digits from 1 to 36,500 with white space around them, else 14), the run's own day included, and deletes older dated segments whole, oldest first, recorded as a `receipt.step`: only under a declared `delete` scope covering the directory and a head the receipt took whole, never the run's own segment, never a link or anything but a regular file, never one modified within 24 hours of the run's own segment by the filesystem's clock (so a believed future clock cannot expire a segment still being written), each segment moved aside under a quarantine name (`rename_in`, atomic and no-replace) and deleted only if its length and time are those it was judged by, so a line another run appended up to that check is given back, not deleted (a changed segment goes back, or is left under the quarantine name when its name was taken, `write::HistoryStranded`), with no retention on a host without that rename, stopping at a host error (one met after the move gives the segment back first), and nothing on a dry run (`write::HistoryRetention`). A file that is not a dated segment is never touched. Two limits remain. No lock between a writer and retention is defined: an append that opened a segment idle for more than 24 hours before retention moved it aside, and writes after retention's last check of it, loses its line, whether it finishes before the unlink or after; the window §5.1 accepts for receipts. And a missing directory is created at reservation, before the head can declare its `create`: a limitation of this implementation against §4.3, not an exception the specification grants. No package calls it yet. No spec or schema version moves.

- **Retention** (flyingrobots/parley-vous#282, slice 6 of #222; spec §5.1, §4.3, §5). `write::Run::retain` applies a `write::Retention` policy (by count, the run's own receipt included) to the tool's receipts in the run's receipt directory once the head is written, and records the decision as a `receipt.step` (`retention: deleted`, `would delete`, `nothing to delete` or `not performed`, with the tool's own count in `detail`); within the count nothing is recorded. It deletes only beneath the directory the run has held open since placement, never by path and never through a link: a `.jsonl` name that is a link is not a receipt, and a link, a file or anything but a directory at a sidecar name spares the whole bundle, untouched. A deletion is a bookkeeping effect, so nothing is deleted unless the head declares `{"op":"delete"}` with an absolute `scope` that is the receipt directory or a directory above it, compared by whole components (`NotRetained::Undeclared`); a host that cannot hold the directory open has no retention (`NotRetained::NoHeldDirectory`). Nothing is deleted unless the head reached the receipt whole (a failed or short head append is `NotRetained::HeadNotInReceipt`). Only a file whose first line is the protocol's `receipt.head` naming this tool counts, by the reader's identity rule (`read::identity`: the event is `receipt.head` and a string `_schema.id` is exactly the shipped one; with no string `_schema.id`, absent, `null` or not a string, the event alone decides; a tool's record under that event is not a head, and likewise for `end`), compared with the `tool` exactly as the head publishes it (`/tool` is never scrubbed, so a declared secret that overlaps the name changes nothing): another tool's receipts, a reader's included, are never counted or deleted, and an empty file, a first line that is not one JSON object, repeats a member name at any depth, is not a head, or is longer than 64 MiB, is left alone. Candidates are ordered by the core, oldest modification time first and then by name in byte order, never in the host's listing order. A receipt whose last line is not a newline-terminated `end`, valid by the reader's line rules, is spared until it has gone unmodified for more than 24 hours (`INCOMPLETE_GRACE_NANOS`; exactly 24 hours is spared) **by the filesystem's clock**: its age is the run's own receipt's modification time less its own, so a clock port that believes it is far ahead cannot expire a receipt another run is still writing (flyingrobots/parley-vous#208); the TypeScript writer compares the injected clock with the file's time. The age, the `end` and the owner are read at the decision, a receipt whose length or modification time moved before its deletion is spared (flyingrobots/parley#112), and the deletion is bound to the files checked, under a bounded contract: **(A) one pass at a time, fail safe**: a pass that may act first takes `.retention.lock` beneath the receipt directory by an exclusive create; if it is there, the pass does nothing, recovery included (`NotRetained::Locked`, and the step says another retention pass holds the lock); a lock is never broken or aged out, so one left by a pass that stopped disables retention there until a person removes it; the pass removes its lock on every path, and one it cannot remove is `Retained::lock_left`. **(B) Sidecars move first**: the sidecar directory `<stem>` is moved by an atomic, no-replace rename beneath the held directory to `.retention-<token>-<stem>-<owner>.sidecars` (`<owner>`: the first 16 hexadecimal digits of the SHA-256 of the exact bytes of the receipt's first line, taken when it is moved aside), then the receipt to `.retention-<token>-<stem>.held` (128 random bits; never a `.jsonl` name), and if the receipt cannot move the sidecars go back, so the receipt's name is never free while old sidecars sit at the stem; the receipt is checked under its quarantine name (this tool's head, its first line's digest, the length and time of the decision, still eligible, the stem still empty) and deleted, and then its sidecars under theirs, never by the stem. A file that fails the check goes back under its name, then its sidecars; a part whose name was taken meanwhile is left under its quarantine name, never deleted, and named with both names in `RetentionOutcome::Deleted`'s `stranded` and the step's `detail.stranded`. **(C) Recovery in the reverse order**: before it scans, a pass that holds the lock gives back what a stopped pass left, the receipt before its sidecars, never replacing and never deleting anything (`Retained::recovery`, a step of its own): a `.held` receipt goes back to `<stem>.jsonl`, and `.sidecars` go back to `<stem>` only alongside their own `.held` receipt, by one rule for every case, whatever tool runs the pass: any pass may restore an interrupted bundle, and returns its sidecars only alongside their own `.held` receipt under the same token, given back first, when its first line's SHA-256 digest matches the one the sidecars' quarantine name records (sidecars alone are never restored), since a run id is unique only with high probability (a ULID's 80 random bits; not an enforced invariant), a tool name is not unique, and a receipt given back from `.held` may have been replaced before it was moved aside; recovery admits only a quarantine name the writer generates (a 32-digit lowercase token, a run id and, for sidecars, a 16-digit digest), and never renames any other `.retention-*` entry; sidecars with no `.held` receipt (a stop between the two moves, or after their receipt was deleted), and anything whose name is taken, are reported as stranded. **(D) A dry run is the live pass on an overlay, and mutates nothing** (spec §4.3): it is a dry run when the bootstrap line or the head says so; the same code as a live pass (lock, recovery, decision, deletions) runs against a private overlay of the host's filesystem that reads through to the host and keeps every rename, removal and the lock to itself, so nothing reaches the host and the dry run decides exactly as a live pass from the same state would (a lock held on the host makes it `Locked`); what that pass did is reported as `WouldDelete` and steps that say what would be restored and deleted. There is no separate preview logic. The filesystem port gains `supports_rename_in` and `supports_remove_dir_all_in` (false by default, true in the memory filesystem): a host that says `false` has no retention, live or dry (`NotRetained::Unsupported`), and the overlay answers them as the host does. The parity is of decisions: a write the host would fail at the time stops a live pass (`Deleted`'s `stopped`, `detail.stopped`: no later bundle is touched, and a moved sidecar entry that cannot be looked at stays quarantined), so it can only make a live pass do less than a dry run said. The excess is recomputed as the pass goes: a receipt that went or is no longer this tool's no longer counts, so the pass never deletes below the count; a tail that cannot be read is not taken for one in flight. Candidates are walked oldest first until the excess is actually removed: one spared, stranded or not confirmed does not use up the quota. With none eligible, the outcome is `InFlight` only when every candidate was in flight, and otherwise `NoneConfirmed` (in flight, and changed, gone or no longer this tool's after the scan). Every return of sidecars to the stem, a rollback included, goes through the one ownership rule. Recovery groups quarantine entries by token and stem, so each bundle has its own decision. **A host error is never a confirmed state**: every read and write in recovery, the scan, a judgment, a quarantine check and a deletion is a confirmed state, an expected refusal the port documents (`AlreadyExists`, `NotFound`), or an unexpected host error; only a confirmed state changes the excess or a bundle's fate, and an unexpected host error, a failed listing included, stops the pass after the rollback its step needs (the ownership rule still applying), with no further scan, judgment or deletion: `RetentionOutcome::Stopped` (in recovery or the scan) or `Deleted`'s `stopped`, each a `Stop` naming the step (`StopAt`) and the error's kind, in the step's `detail.stopped`. Each stranded entry carries its cause (`StrandCause`: name taken, ownership unconfirmed, inspection failed, host error, writer resumed, receipt not quarantined), in `detail.stranded` and in the step's text. Only a name of a run id and `.jsonl` is a candidate (never the lock, a quarantine name or any other name); only a directory at the stem is a sidecar directory, and a file, a link or anything else there spares the bundle untouched (`RetentionOutcome::Deleted`'s `spared`, `detail.spared`); a candidate whose length or time changed after the scan is skipped, never re-ordered; and each step says whether the receipt took it (`StepWritten::in_receipt`, from the step's own append or its sidecar reference's, not from lines written after it), since a sink that fails does not refuse the line; a dry run's step records what it would spare (`WouldDelete`'s `spared`, `detail.spared`) as a live step does. A host without the rename deletes nothing. `Run::retain` takes the randomness port for the quarantine name. The last line is read from the last 8 KiB and counts as `end` only when a newline inside that window precedes it or the window starts at the file's first byte, so the `end`-shaped suffix of a longer, malformed last line does not complete a receipt; the line is judged by the reader's line rules (`read::scan_line`, spec §1.5), so one that repeats a member name at any depth (`"event":"receipt.step","event":"end"`) is no `end`, whichever value a parse would keep, and one beyond the reader's limits (nested deeper than 127 levels, a lone surrogate escape) is neither `end` nor not. A bundle goes receipt first, then its `<run>/` sidecar directory; a receipt that cannot be removed is moved back under its name where it is free, and its sidecars behind it by the ownership rule, and a sidecar directory that cannot be wholly removed stays under its quarantine name with what is left of it, both named in `RetentionOutcome::Deleted`'s `unfinished` and `left` and in the step's `detail.unfinished`, without failing the run. A dry run deletes nothing and says what it would have deleted. The filesystem port gains `read_at_in`, `remove_dir_all_in` and `rename_in` (atomic and no-replace), beneath a held directory with no link followed (refused by default, implemented by the memory filesystem, whose faults gain `Op::Rename`, met at the source and then the target; a directory is never moved beneath itself); flyingrobots/parley-vous#358 carries them through the WIT. Any pass, whatever tool runs it, may restore an interrupted bundle, but sidecars go back to the stem only alongside their own `.held` receipt, quarantined with them under the same token and restored first, when its first line's digest matches the one their quarantine name records; sidecars alone under their token (a stop between the two moves, or after their receipt was deleted) are never restored, since two invocations can write byte-identical heads with the same run id, and stay stranded as `StrandCause::ReceiptNotQuarantined` for an operator (flyingrobots/parley-vous#362, refusing run-id reuse, would let this be resolved automatically); the final check before a deletion compares the quarantined receipt's first-line digest with the one taken before the move and finds the stem still empty, and on any disagreement puts the receipt back and deletes nothing, a run that resumed (it makes a new sidecar at the stem first) leaving its old sidecars aside, stranded as `StrandCause::WriterResumed`, a known case for an operator to merge; a stem where recovery left anything stranded is a conflict, and the decision spares every bundle there (`conflicted`, `detail.conflicted`); a dry run keeps a stop (`WouldDelete`'s `stopped`) and says it could not determine the rest; and a rollback reports each part where it is (the receipt under its name or quarantine name, its sidecars under theirs). A scope the head redacted never authorizes a deletion, by the head's own record of its replacements (a scope that literally holds `[redacted]` still counts). A head is read in bounded memory whatever its size, and is taken as evidence of ownership only when it passes these checks, which are the reader's line rules and integer rules (spec §1.5), not full schema validation: the line is valid (one JSON object, nothing after it, no member name repeated in an object at any depth once its escapes are read, nested at most 127 levels, no lone surrogate escape, no key `serde_json` reserves); for every pair, a numeric `t` or `seq` is a plain integer in 0 to 2^53-1, with a string `run` and a `seq` present; and, only when its `_schema` is exactly the shipped v1.0.0 of `parley-vous.receipt.head`, that schema's integer fields are plain integers in their bounds and not `null` (`t`, so a `"t":null` disqualifies such a head; `seq` from 1; `redacted.argv` and `redacted.inputs` items). For any other pair only the envelope's rules apply, as in the reader, so `"t":null` is not caught there. A line up to 64 KiB is judged by `read::scan_line` itself and must be a record with no violation; a longer one goes through a streaming check of the same rules and is read by the writer's line contract (identity and `seq` first, `_schema` last), so a receipt with a large `resolved` is still counted. No other schema rule is checked: a member of the wrong type, such as `"t":"yesterday"`, does not keep a head out, since the reader's line rules do not catch it either. The check keeps no name, only a 128-bit hash of each name of the objects open (a collision can only make a head look repeated, which spares it), and tracks at most `HEAD_MEMBER_BUDGET` (2^18) names at once: a head over that budget, or longer than 64 MiB, is not judged, never counted or deleted, and reported (`Retained::unjudged`, a `receipt.step` of its own with `detail.unjudged`). An `end` the reader reports a violation of (a `status` out of its bounds) completes nothing, and an `end` completes only its own receipt's run (its `run` is the head's), at the decision and at the final check. The last 8 KiB are read with one byte before them, so an `end` of exactly 8192 bytes, its newline included, is verified, and a longer one is not. A head is checked on its first 64 MiB only: a line that goes on past them is not judged, whatever follows. A long head's identity is read from its leading members up to `event`, `run`, `seq` and `tool`, so a long member after them (a `v` of 70 KiB) does not hide it, and a member cut by the 64 KiB window is never taken in part (a string closed by the window's last byte is whole). A head that can no longer be judged at the decision or the final check is put back, never deleted, still counts, and is reported apart from those the scan could not judge (`Retained::unjudged_counted`, the step's `detail.unjudged_counted`; the scan's, never counted, are in `unjudged`); recovery that cannot give a receipt back reports its sidecars as stranded by the host error too. A scope is excluded from authorization only when its `op` or `scope` was redacted. A last line too long to verify, or beyond the reader's limits, makes a receipt eligible by age alone (`EligibleBy::IdleCompletionUnverified`), never called incomplete. The step names each deletion's route (`routes`: completed; idle past 24 hours; or idle past 24 hours with completion unverified; `RetentionOutcome::Deleted`'s and `WouldDelete`'s `routes`, `EligibleBy`) and what remains of each unfinished bundle (`detail.unfinished`'s `left`); a rollback reports the sidecars at the stem or under their quarantine name. The count's floor is the scan's: a cooperating writer that removes its own receipt after the scan can leave fewer than the count, and retention never deletes a receipt it has not confirmed eligible. **Threat model** (owner's ruling of 2026-12-04, cooperating writers): retention defends against concurrent cooperating writers and retention passes, crashes, partial operations, ambiguous filesystem outcomes and ordinary host errors, preserving foreign receipts and sidecars, never overwriting during recovery, sparing evidence on any detected ownership conflict or uncertainty, mutating nothing on the host in a dry run, and keeping the secure-path precondition; it does not defend against deliberate same-user or root interference (an actor swapping a receipt between two system calls in a directory the secure-path rule limits to this user and root, who could delete it outright), a stated boundary that keeps races between cooperating programs in scope. Run-id uniqueness is probabilistic, not an enforced ownership invariant, and retention claims neither atomic bundle deletion nor crash-proof durability. Removing an abandoned `.retention.lock` requires confirmed quiescence: the lock names the receipt of the run that took it, and an operator confirms that run is over (its receipt ends with `end`, or its program is no longer running) and that no other program with receipts there is running; the locked step says so. Rows PE-5a, 5b, 16a to 16f and 26a to 26d, with the carried cases of a bundle whose removal fails partway, the sorted listing and flyingrobots/parley-vous#208 and #209, are in `tests/write_retention.rs`. Nothing calls it from an adapter yet; no spec, schema or package version moves.

- **The reader's query and ranking** (flyingrobots/parley-vous#223, slice 6, flyingrobots/parley-vous#289; spec §9, §2.1, §1.2a, §6.1). `read::plan_query` accepts a read's question or refuses it with every structured refusal at once (`query.asker_unnamed`, `query.view_missing`, `query.view_unknown`, `query.window_missing`, `query.window_invalid`, `query.window_inverted`, `query.budget_invalid`, `query.asker_invalid`, `query.note_empty`, `query.fold_invalid`), reading and writing nothing, and fills in the one default, 20 records, saying it did. `read::query_receipts` makes the read: a refused read touches no port; an accepted one is a run of its own through the core's writer (its `parley-vous.query@1.0.0` record on stdout and in its receipt, two steps, `end`), loads both receipt locations and any history segments named, leaves its own records out, and answers with every record of the window. `read::rank_records` orders them by the view: a failed run's failure surface first under `what-changed`, then the view's surface, then, under `what-changed`, failed, undetermined and succeeded runs, then `(t, run, seq)`, an undated record last; a warning is promoted only with its run's failure, and a run is undetermined when the window holds neither failure evidence (a protocol `error`, `startup.failed` or non-zero `end`) nor an `end` of zero, so a run with no `end` in the window is undetermined only when nothing in it says the run failed. Evidence is the protocol's only: a tool's own `end` or `error` makes no run failed or succeeded. The query record carries the caller's session, the head declares every history segment the read loads, and `QueryAnswer::recorded` is false when the receipt did not confirm the append of the query record (status 4): not proof the record is absent, since an append can fail after its bytes landed, and no promise either way about what a later read finds. The head declares the run's bookkeeping (§4.3: `create` and `append` in the receipt directory in use, and the ignore file whenever placement made it, which the new `write::Place::ignore_created` reports, a placement that fell back to the state directory included), and a read whose run cannot end lets its directory go through the new `write::Run::release`, which keeps the receipt as written. `recorded` is the writer's own outcome, not a re-read: `write::Emitted::receipt` is new, and says whether the receipt confirmed the append of an emitted event, inline or as the reference to its stored sidecar. A read whose head is refused is taken back and says what remains (`QueryError::Abandoned`, with `Run::abort`'s list, which now fails closed: a receipt removed by path counts as gone only when the remove succeeds or the host says `NotFound`), the head's reads cover everything beneath both receipt directories (`<dir>/**`), and placement uses the working directory the read captured. Where the core differs from the TypeScript reader is in `docs/topics/parley-read/core-query.md`. The digest, the budget's cut and the decline are slice 7a. Nothing calls it yet and nothing is published.
- **The reader's drill-down** (flyingrobots/parley-vous#223, slice 8, flyingrobots/parley-vous#292; spec §9, §5, §1.3, §2.3). `read::plan_open` accepts a drill-down or refuses it with every structured refusal at once: a read's own, with `budget.records` the number of ids asked, and `open.records_missing` and `open.records_invalid` for ids that are absent or not a non-empty `run` and a `seq` from 0 to 2^53-1. `read::open_records` records an accepted one through the core's writer as a run of its own (command `open`) whose `parley-vous.query@1.0.0` record names the ids in `records`, loads as a read does (both locations, the history segments named, sidecars and validation as asked), and answers with one outcome per id in the order asked: `opened` (with the sidecar involved, and the record an intact `sidecar` event holds), `sidecar_unavailable` (the pointer alone and the loader's resolution), `run_not_found`, `seq_not_found` (naming a line this reader held back), or `over_budget` past `budget.bytes`, which is spent in order on whole records, inclusive, an outcome with no contents costing nothing. Every outcome whose run resolved carries its bundle's replay ruling. `read::open_in_order` resolves and bounds the ids together and copies a record only when it is returned, so an id past the bound costs no copy. A record restored from a sidecar opens with the sidecar that restored it, and a `sidecar` event opened by its own `seq` brings the stored record only when the bundle's record is exactly it: the loader's new `SidecarResolution::matches_record` says so, by §1.3's equality and without keeping any stored record, and only such a sidecar is named beside the source; `SidecarResolution::disagrees` says whether a sidecar's own record lost a shared member to another copy. A `copies.disagree` defect now names its `seq`. A record's cost is its rendered JSON, so `1E2` costs as `1e+2`. `budget.ms` is the read's deadline (#290's `budget.rs`), checked after the load and after the opening: a drill-down past it declines with `query.over_budget`, status 2, and opens nothing (`OpenOutcome::Declined`, `BudgetPhase::Open`). `query_receipts` and `open_records` share the code that closes a read whose answer failed. A `sidecar` event only a projected history copy holds, for which the loader resolves no file, is `sidecar_unavailable` with an `unchecked` resolution by either `seq`. Where the core differs from the TypeScript reader is in `docs/topics/parley-read/core-drilldown.md`. Nothing calls it yet and nothing is published.

- **The reader's digest, budget and decline** (flyingrobots/parley-vous#223, slice 7a, flyingrobots/parley-vous#290; spec §9, §6, §3.4). A read now answers with its `parley-vous.lens@1.0.0` digest on stdout and in its receipt: `read::digest_for` names the head of the window in rank order after the fold (`fold: false` folds nothing), at most `budget.records` records and, when `budget.bytes` is stated, a line of at most that many bytes, measured on the text the writer writes at the exact `seq` and `t` the line takes (`read::lens_line`); `loss` states what the fold and the bound left out, 0 included. Each entry carries its `event`, `t` and, on the protocol's `error` or `warning`, a well-formed `code` (`read::lens_entry`); each run named has one section (`read::run_section`) off its head, its `inv`, the window's outcome and an undetermined run's `reason`, bounded at `read::RUN_SECTION_BYTES` by dropping whole fields. `budget.ms` is a deadline on the clock port's monotonic reading, from when the read is accepted, checked after the load, after the ranking and before the digest, inclusive; a read past it, or whose `bytes` cannot hold a digest naming no records, declines (`QueryOutcome::Declined`): a step and one `query.over_budget` error stating the bound, the phase, the budget given, what was measured and what would suffice (`read::sufficient_bytes`, exact), then status 2. A read warns `read.beyond_reader_limit` when its load held lines back and names their runs (flyingrobots/parley-vous#198). `QueryAnswer` gains `digest` and `digest_bytes`, its `ranking` holds only the records the digest names, and `AnswerCounts` gains `answered`, `excluded` and `folded`. The writer gains two crate-internal seams, `render_record` and `Run::settle`, so a line can be measured at the envelope it will take. The bridge's `read` carries the digest in `answer`, the `parley-vous.lens` line spliced in as the exact text written (`QueryAnswer::digest_line`), and answers a declined read with the outcome `query.over_budget`, its `status` and `recorded`. The digest's rows slice 7b deferred (RD-90e's loss, RD-90f, RD-90j, RD-100a to RD-100f, RD-110g, RD-110j, and RD-110d's and RD-110h's lens) are tested here. Reference and differences from the TypeScript reader: `docs/topics/parley-read/core-digest.md`. Nothing calls it yet and nothing is published.

- **The WebAssembly boundary carries retention's filesystem operations** (flyingrobots/parley-vous#358).
  `wit/parley-vous.wit` imports `read-at-in`, `rename-in`, `remove-dir-all-in`,
  `supports-rename-in` and `supports-remove-dir-all-in` (33 imports, from 28), with the trait's
  obligations stated beside them: `rename-in` is one atomic step that never replaces anything at
  its new name, a dangling link included, and moves a link itself; `remove-dir-all-in` walks
  through descriptors and removes a link rather than following it; the two capability queries
  are answered without touching the filesystem. `crates/parley-vous-wasm` implements the five over
  the imports, so retention reaches a host through the module, where before it met the trait's
  defaults and did nothing. A host that answers false to either query still has no retention,
  live or dry. The probe mirrors each new import and gains `retain`, which runs the core's
  `Run::retain` for one run that declares deletion over its receipt directory and returns the
  outcome as the core prints it; the conformance checks cover every new import, its error
  branch, `rename-in`'s argument order and both queries' answers. `posix_host.py` implements the
  five beneath a held handle with no link followed and the trust rule applied, renaming through
  `renameat2` with `RENAME_NOREPLACE` on Linux and `renameatx_np` with `RENAME_EXCL` on macOS
  (reached through `ctypes`; a platform with neither answers `supports-rename-in` with false and
  never falls back to `renameat`), and removing a tree through descriptors so it never deletes
  outside the held directory; tests show each of those properties, and that the core deletes
  through them, or does nothing when either query is false. `node-host.ts` and the memory hosts
  answer both queries false and refuse the three operations.
- **The WebAssembly boundary carries the filesystem port's directory-handle operations**
  (flyingrobots/parley-vous#309). `wit/parley-vous.wit` imports `creates-anchored`, `open-dir`,
  `close-dir`, `create-new-in`, `remove-in`, `metadata-in`, `open-dir-to-read`, `list-dir-in`,
  `read-in` and `append-in` (28 imports, from 18), with a `dir-handle` (a `u32` the host issues,
  never 0 and never reused in an instance) and an `entry-metadata` variant, so `metadata-in`'s
  report of a symbolic link itself crosses as one. `crates/parley-vous-wasm` implements the trait's
  operations over them, so the core's tree digest and anchored receipt placement now reach a host
  through the module, where before they hit the trait's refusing defaults. A refusal, a read-only
  handle asked to write included, is the operation's `fs-error`; a host that returns handle 0
  traps the call. The probe mirrors each new import and gains `digest-tree` and `place-receipt`,
  which run the core's rules over the imports (`place-receipt` takes only a run id, checked by the
  new `write::RunId::parse`, so no other text can name a file), and the conformance checks cover every new import,
  its error branch and a new `known-entry-metadata` export. Two real-filesystem hosts show both
  answers: `posix_host.py` holds directories open through Python's `dir_fd` family and answers
  `creates-anchored` with true, under the trait's containment and secure-path obligations, and
  opens a file beneath a handle without blocking, so a FIFO is refused rather than waited on;
  `node-host.ts`, on `node:fs`, which has no `openat`, answers false, applies the secure-path rule
  in `create-new` and `append` (one name at a time, each link judged in the directory that holds
  it and followed, a final one too for `append`; a missing directory on the way and a link
  target that is not UTF-8 are refused before anything is opened), and the core takes its documented fallback (the receipt by path,
  no tree digest). `docs/ARCHITECTURE.md` lists the imports, exports, layouts, codes and known
  answers. No package loads the module yet, so no installed tool changes. No spec or schema
  version moves.

### Changed in the repository's checks

- **One exact comparator for rule (A)** (flyingrobots/parley-vous#117). The schema loader
  (`loadSchemas` in `scripts/check-examples.ts`), `scripts/schemas.test.ts` and
  `scripts/release-check.ts` compare definitions through `scripts/json-value.ts`, which reads
  numbers exactly by the rules of `conformance/numbers` (the writer's `parseExact`) and refuses a
  member name repeated within one object. Before, the loader compared bytes, and the
  release-eligibility checker compared numbers as doubles and equated an overflowing number such as
  `1e400` with `null`; both would have accepted a value rule (A) calls different. A schema holding
  a number those rules cannot hold (a decimal no double states, an underflow, an integer of more
  than 4,096 digits) is refused while it is a draft. The release-eligibility checker reports such
  a text as the new refusal `definition.unreadable`, which `development` refuses, so its output
  schema moves to `parley-vous.tooling.release_check` 1.2.0, a tool-owned id the release rule does
  not govern. No package version moves.
- **The TypeScript bundle's limit is named, and the remaining checks compare by rule (A)**
  (flyingrobots/parley-vous#117, round 2 of its review). A TypeScript bundle is written through
  `JSON.parse`, so an integer a double does not hold (`9007199254740993`, or `1e400`, written as
  `null`) passes the loader but cannot ship in `parley-vous`: release-check now refuses it as
  `copy.inexact`, naming the number and what the bundle holds, where it said `copy.stale`,
  "re-sync the package", which cannot help; `definition.differs` says the same cause.
  `schemas/README.md` and the check-examples workflow state the limit. The SDL agreement test reads
  each hand-written file through `scripts/json-value.ts` and compares by rule (A), where it compared
  doubles, and reads Wesley's IR the same way, so an SDL bound past 2^53 is not rounded before
  it is compared. A bundle that nests too deeply to be checked as a whole is refused for each of its
  entries, where the refusal reached none. The release report says per schema how the bundled
  definition compared with the snapshot (`definition`: `same_json_value`, `differs` or
  `unreadable`), since `snapshot_sha256` is the snapshot file's digest and the bundled bytes may
  differ; it moves to `parley-vous.tooling.release_report` 1.1.0. The parley-read and parley-emit
  test plans no longer say the shipped schemas are byte-identical to the files.
- **The conformance corpus of RFC 0001 has a layout, a runner and a case index** (flyingrobots/parley-vous#558, task T2 of the RFC's task plan). `conformance/og/` holds one directory for each case from OG-01 to OG-64 and an index, `conformance/og/index.jsonl`, that names each case's set (gate or capability), the one task that owns its directory and that task's issue (or `unassigned (deferred)` with the deferral reason and activation condition), the tasks that observe there, and the named portions a second task owns, seeded from the task plan's Table 3 and Table 2c. The index holds no state. `bun run conformance` (`scripts/conformance.ts`, output v1.0.0 of `parley-vous.tooling.conformance`) gives every fixture to each reader it names and computes one result per case and artifact and each case's state: absent, failing or passing. It never fails on an absent or failing fixture before T17; its `integration` phase, which T17 turns on, fails on an absent or failing gate case or gate portion and never on a deferred one. The corpus's README states the rule every owning task follows. The first fixture is OG-06's unreadable receipt, its expected lens written by hand from contracts Table 3 and Tables 3a-i to 3a-iii; run against `origin/main` at `e540b321` it fails in both the TypeScript and Rust readers, which write `count-only` and warn (flyingrobots/parley-vous#534) but state no `loss.by` entry and no `coverage` (`conformance/og/OG-06/unreadable-receipt/record.md`).

### Changed in the repository's tooling

- **A wrapper's inventory is the one schema set its core embeds** (flyingrobots/parley-vous#149, ADR 0001). The release-eligibility checker judged a package by the schemas its bundle listed and the pairs its code stamped. A `parley-vous` artifact whose bundle and pin omitted a draft therefore passed `publication`, although the core it ships would embed and emit that draft and its generated types would advertise it. The checker now computes the digest of the set a package's pin records, as generation computes `schemaSetDigest`, and refuses a package as `inventory.set_differs` when that set is not the `schemaSetDigest` in `generated/manifest.json` or the one its bundled core's `core/identity.json` states. It refuses one as `inventory.types_differ` when a generated module it ships, such as `src/messages.generated.ts`, is not the one the manifest records, or when it leaves out one the manifest records under its home. It also reads the pairs the generated types spell as types as declared, and refuses a core identity that states no set as `inventory.unreadable`. A draft outside the set (a `parley-vous.tooling.*` schema, a bridge payload, a protocol-shaped document not under `schemas/`) still blocks nothing. Cases RLC-37 to RLC-45 hold both sides. The output schema moves to `parley-vous.tooling.release_check` 1.3.0. No package version moves.

- **The release-eligibility checker reads a Rust crate and a Python wheel** (flyingrobots/parley-vous#423). It read only npm tarballs and the vendorable `parley_emit.py`, so a `.crate` or a `.whl` that embedded, advertised or emitted a draft `parley-vous.*` identity had only the core identity check of `release-gate verify-core`, which does not judge drafts. `release-check --artifact` now takes both. The core crate's set is the files under `schema-data/schemas/`, which must have the digest its `schema-data/generated/manifest.json` reports as the core's identity and the one generation made. Another crate's set, and a wheel's, is the one its core's identity names (`core-identity.json`, `parley_vous/core/identity.json`), read from the working tree's `schemas/` only when the identity names exactly that set, and for a crate only when it requires `parley-vous-core` at exactly the version the tree builds; otherwise it is refused as `inventory.set_differs` or `inventory.unreadable`. Every pair in the archive's `.rs` or `.py` files is declared, the Rust types' `SCHEMA_ID` and `SCHEMA_VERSION` constants included, and the generated modules the manifest records under the crate's directory or `packages/parley-emit-py/` must be present and unedited (`inventory.types_differ`). Only the crate named `parley-vous-core` is judged by the schema files it carries, a set read from the working tree that holds a file pinning no identity is `inventory.unreadable`, and a member that is not a regular file is a refusal for that artifact rather than an abort. `release-gate verify-core` checks the adapter crate and a wheel; the core crate's check is `publication` alone. Cases RLC-47 to RLC-55. No refusal code is added, so the output schema stays at `parley-vous.tooling.release_check` 1.3.0. No package version moves.

- The release gate checks a migrated package's bundled core against its build pin and both generated schema sets. The packer verifies the module before staging it, and the package loader checks the bytes and the exported identity before allowing use (flyingrobots/parley-vous#315).

- **The doctor reports a projection's non-string `name` or `sha256` instead of stringifying it** (flyingrobots/parley-vous#355). `bun run doctor --history` put a `history.transform` line's `name` and `sha256` through `String()`, which walks a nested array by recursion, so an array nested 100,000 deep in either field overflowed the stack and the doctor returned no summary; a missing one became an empty string. A value that is not a string is now `R3.invalid` (§4.5), its problem naming the field and only the value's kind, never the value, scalars included (`history.transform name is not a string (an array)`), and the run's `doctor.projection` line is omitted, because a projection always names its transform and digest; such a segment no longer passes. `parley-vous.tooling.doctor` stays 1.1.0: no line's shape changes.
- **The generate pipeline checks every message's version against the released snapshots** (spec §4.5, flyingrobots/parley-vous#122). The hermetic image runs `wesley-parley-vous versions` in the step that renders the schemas, so its success is a dependency of every output and a failure fails `bun run generate` and `bun run generate:check`: a released version must be its snapshot, and an unreleased one must be bumped as far as its change needs and not be below the latest release. The released history is the release checker's baseline (the merge base of `HEAD` and `origin/main`), never a snapshot the candidate adds; history the baseline holds that the tree lacks or has edited is refused (`generate.released_missing`, `generate.released_modified`), and an unresolved baseline is refused (`generate.released_baseline_unresolved`), never read as an empty one; a symbolic link at `schemas` or among the snapshots is `generate.released_symlink`, and generating does not write through a link at an output directory or an output file (`generate.output_symlink`). `schemas/released/` is never created. The pinned generator does not check that a first version is 1.0.0. `bun run generate:versions-cases` shows each rejection by the generator's own verdict in a fixture repository, with a passing control for each; CI's `generate` job runs it. Ordinary local `bun run generate` uses the same image and catches these too, and the Docker-free `bun test` tier alone does not certify the version policy. No message schema moves; the Dockerfile changed, so the manifest was regenerated.

## [0.3.0] — 2026-12-04

### Changed in the spec

- **§2.2 links the core's `inv` derivation** (flyingrobots/parley-vous#339). §2.2 keeps `inv` tool-defined and a program free to supply any derivation it documents; it now links the derivation the Parley-vous core supplies and says its member order, RFC 8785 property ordering (UTF-16 code units), and its vectors. No schema moves.
- **`end.redacted` fails closed** (spec §3.3, §5.3, and the `parley-vous.end` schema's description, drafts under Unreleased; flyingrobots/parley-vous#329, owner's ruling of 2026-12-04). §3.3 said `redacted` is true "exactly when" the head carries `redacted` or a `redaction` event was emitted, which left open what a writer claims when the append of one fails. It is now true when such a line is known to have reached the receipt **or** its append may have written receipt bytes (an append whose outcome is unknown, the filesystem port's `Other`, or one that failed after some bytes landed). The flag is sticky for the run; an outcome that guarantees no byte was written (the file is not there, a write stopped before its first byte) does not by itself set it; the uncertain append is still a failed receipt sink, reported, with status 4, and `redacted: true` says nothing of delivery, durability or completeness; every copy of `end` carries the one value fixed when its emission began. So `end.redacted: true` with neither in the receipt is possible in a run that closed 4, and the doctor's R8 accepts exactly that (a recorded redaction still needs `true` in any `end` that is present, and the head's field or a `redaction` event alone, with no `end`, still makes the receipt redacted). The core writer already behaved this way (flyingrobots/parley-vous#271); its documentation and tests now state each clause. The legacy TypeScript and Python writers are unchanged: they set the flag whenever a redaction is made, whatever the receipt took, so on a receipt that failed with no byte written they claim `true` where the core claims `false`, until they become thin over the core (#243, #218). No schema version moves.
- **What a minor must preserve: a field's meaning is its guarantees** (spec §4.5, draft under Unreleased; flyingrobots/parley-vous#160, owner's decision of 2026-12-04). §4.5 asked a minor to "preserve the meaning and the constraints of every field the previous minor defined" without saying what meaning is, so a description could withdraw a guarantee while every constraint stood, as `parley.lens` 1.1.0 did (flyingrobots/parley#146). Meaning is now every contractual guarantee about a field's interpretation, value and derivation, whether a schema constraint or normative prose states it; a minor must keep each one, and weakening one is a major. A minor may add a new mode only where the previous minor's constraints already accept the new value and its released prose reserves further values and says how a reader handles one it does not know; widening a closed set (an `enum` or a `const`) is a major. A patch is an editorial correction or a clarification that keeps every guarantee, and "descriptions only" no longer reads as permission for a semantic change made in a description. The rule governs versions released from now on: `parley.lens` 1.1.0 stays released as the recorded exception, and a draft under Unreleased still changes in place. No schema moves.
- **Every fallback says why; a symbolic link is not a `.gitignore`; a CR is not part of a line** (spec §5, §5.2, §3.2, drafts under Unreleased; flyingrobots/parley-vous#222, owner's ruling of 2026-12-02 and the review of the core's placement). §5 now requires a `receipt.relocated` warning whenever the receipt goes to the state location although the repository location is the default (before: only §5.2's SHOULD for a user's ignore file), written after the head as one event to the receipt and stderr. §5.2 says that a `.gitignore` that is a symbolic link is a user's file, since git does not read one, and that a CR at the end of a line or of the file is not part of the line, as git reads it. §3.2 says plainly that the zero placeholder is not a run identity and a reader must not group by it. The TypeScript and Python writers gain the link rule, the CR rule and the warning for every cause. No schema moves.
- **A startup line's run id when no id is free of a secret** (spec §3.2, draft under Unreleased; flyingrobots/parley-vous#222, owner's ruling of 2026-12-02). A program that cannot choose a run id free of a declared secret named the last candidate in the `startup.failed` line, which printed the secret, since the envelope is never redacted. The line now names the placeholder `00000000000000000000000000`, public and used even if a declared secret (`0`) occurs in it. No schema moves.
- **The state key, exactly** (spec §5, draft under Unreleased; flyingrobots/parley-vous#223, owner's ruling of 2026-12-02). §5 said the receipt fallback is keyed by "a digest of the canonical path of the git worktree root" and stopped there, so the hash, its length and what is digested were the TypeScript writer's code alone. It now states, in five steps, the hash (SHA-256), the length (16 hex digits), the exact input (the canonical worktree root, UTF-8, no other normalisation), how the root is found (by name, through the working directory's own symbolic links, a `.git` file or directory), what an error probing for `.git` or canonicalising the root means (not there; the root keeps its text), and that a relative or empty `XDG_STATE_HOME` is ignored. `conformance/locations/state-keys.jsonl` holds root-to-key vectors that the Rust core, the TypeScript writer and reader and the Python writer run. The Python writer's key followed `os.path.realpath` and so differed from the others for a missing root under a symbolic link and for a wrong-case spelling on a case-insensitive volume; it now follows step 3. No schema moves.
- **No regular expression in the protocol: seven named string formats** (spec §4.7, new; the schemas, drafts under Unreleased; owner's ruling of 2026-12-02). Fifteen fields carried a `pattern`, six distinct regular expressions, whose meaning was whatever a validator's regular-expression engine made of them. They now carry a named `format` (`@parley_vous_format`, which the pinned generator already renders as `format`), and §4.7 defines each of the seven names in plain prose, with no regular-expression notation: `parley-vous-sha256`, `parley-vous-code`, `parley-vous-startup-code`, `parley-vous-semver`, `parley-vous-absolute-path`, `parley-vous-relative-path` and `json-pointer` (the existing format of `receipt.head` `resolved` and `redaction` `at`, whose spelling is unchanged). `@parley_vous_pattern` is removed from the SDL. One rule is stricter than the expression it replaces: a `parley-vous-relative-path` (a sidecar's `path`) has no empty segment and no `.` segment (`a//b`, `a/`, `a/./b` are refused) and no character below U+0020 (the expression refused a line break only), beside the `..` and leading `/` it already refused. Every message schema that carried a pattern (`command`, `end`, `error`, `history.transform`, `lens`, `query`, `receipt.head`, `receipt.inputs`, `run.bootstrap`, `schema`, `sidecar`, `startup.failed`, `warning`) is a draft, so no version moves (§4.5). `conformance/formats/cases.jsonl` holds the normative cases; the Rust core's `format` module decides each name as plain code and runs them all. Nothing calls it yet. The legacy TypeScript and Python packages and the repository's tools (`scripts/`) check none of the six `parley-vous-*` formats: they accept any string under those names, so they no longer refuse a malformed digest, code, version or path in a line, until they become thin over the core (#243, #218). `json-pointer` is still checked by the writers and the TypeScript reader.

### Changed in the core

- **`inv` orders the preimage's members by UTF-16 code units** (spec §2.2; flyingrobots/parley-vous#339, owner's ruling of 2026-12-04, option A). The core's `write::Question::inv` wrote each object of its preimage in the map's order, UTF-8 byte order, while the TypeScript writer's `canonical` sorts names by UTF-16 code unit; the two disagreed wherever one name has a character from U+E000 to U+FFFF at the place another has one beyond U+FFFF (`"～"`, U+FF5E, and `"𐀀"`, U+10000). The core now uses the property ordering of RFC 8785 §3.2.3: names compared as unsigned UTF-16 code units, in every object at any depth and inside arrays, a proper prefix first, array order kept, no locale comparison and no normalization, the preimage still UTF-8. This is RFC 8785's property ordering, not RFC 8785 canonicalization. Escaping, numbers, redaction, the inputs, array order, the tree digest and every line the writer writes are unchanged. `conformance/inv/key-order.jsonl` pins fourteen preimages and their SHA-256, the fixed vector of #339 among them, and the core and the TypeScript writer run them all. The claim is agreement on member order only, not full `inv` parity: the core writes numbers as the numeric corpus pins them, and the TypeScript writer spells some of them otherwise (#293). The legacy Python writer (`parley-emit-py` 0.3.0) orders by code point and runs none of the vectors, so its move to the core (#218) changes its `inv` where the orders differ. No adapter calls the core's `inv` yet, so no installed tool's `inv` changes. No schema moves.

- **The generated message types refuse `null` where a schema forbids it** (spec §1.5 rule 3; flyingrobots/parley-vous#223, wesley-parley-vous#19). `config.wesleyParleyVous` moves to `0.1.0-alpha.2` and the types are regenerated: an `Option` field refuses a `null` instead of reading it as absent, and the module names `::alloc::` paths, so the core drops its `extern crate alloc as std;` alias. The two `messages_limits.rs` tests that pinned the old reading and the two `line_vectors.rs` pins become refusals. No schema moves.

### Added to the core

- **The reader's query and ranking** (flyingrobots/parley-vous#223, slice 6, flyingrobots/parley-vous#289; spec §9, §2.1, §1.2a, §6.1). `read::plan_query` accepts a read's question or refuses it with every structured refusal at once (`query.asker_unnamed`, `query.view_missing`, `query.view_unknown`, `query.window_missing`, `query.window_invalid`, `query.window_inverted`, `query.budget_invalid`, `query.asker_invalid`, `query.note_empty`, `query.fold_invalid`), reading and writing nothing, and fills in the one default, 20 records, saying it did. `read::query_receipts` makes the read: a refused read touches no port; an accepted one is a run of its own through the core's writer (its `parley-vous.query@1.0.0` record on stdout and in its receipt, two steps, `end`), loads both receipt locations and any history segments named, leaves its own records out, and answers with every record of the window. `read::rank_records` orders them by the view: a failed run's failure surface first under `what-changed`, then the view's surface, then, under `what-changed`, failed, undetermined and succeeded runs, then `(t, run, seq)`, an undated record last; a warning is promoted only with its run's failure, and a run is undetermined when the window holds neither failure evidence (a protocol `error`, `startup.failed` or non-zero `end`) nor an `end` of zero, so a run with no `end` in the window is undetermined only when nothing in it says the run failed. Evidence is the protocol's only: a tool's own `end` or `error` makes no run failed or succeeded. The query record carries the caller's session, the head declares every history segment the read loads, and `QueryAnswer::recorded` is false when the receipt did not confirm the append of the query record (status 4): not proof the record is absent, since an append can fail after its bytes landed, and no promise either way about what a later read finds. The head declares the run's bookkeeping (§4.3: `create` and `append` in the receipt directory in use, and the ignore file whenever placement made it, which the new `write::Place::ignore_created` reports, a placement that fell back to the state directory included), and a read whose run cannot end lets its directory go through the new `write::Run::release`, which keeps the receipt as written. `recorded` is the writer's own outcome, not a re-read: `write::Emitted::receipt` is new, and says whether the receipt confirmed the append of an emitted event, inline or as the reference to its stored sidecar. A read whose head is refused is taken back and says what remains (`QueryError::Abandoned`, with `Run::abort`'s list, which now fails closed: a receipt removed by path counts as gone only when the remove succeeds or the host says `NotFound`), the head's reads cover everything beneath both receipt directories (`<dir>/**`), and placement uses the working directory the read captured. Where the core differs from the TypeScript reader is in `docs/topics/parley-read/core-query.md`. The digest, the budget's cut and the decline are slice 7a. Nothing calls it yet and nothing is published.

- **The WebAssembly boundary carries the filesystem port's directory-handle operations**
  (flyingrobots/parley-vous#309). `wit/parley-vous.wit` imports `creates-anchored`, `open-dir`,
  `close-dir`, `create-new-in`, `remove-in`, `metadata-in`, `open-dir-to-read`, `list-dir-in`,
  `read-in` and `append-in` (28 imports, from 18), with a `dir-handle` (a `u32` the host issues,
  never 0 and never reused in an instance) and an `entry-metadata` variant, so `metadata-in`'s
  report of a symbolic link itself crosses as one. `crates/parley-vous-wasm` implements the trait's
  operations over them, so the core's tree digest and anchored receipt placement now reach a host
  through the module, where before they hit the trait's refusing defaults. A refusal, a read-only
  handle asked to write included, is the operation's `fs-error`; a host that returns handle 0
  traps the call. The probe mirrors each new import and gains `digest-tree` and `place-receipt`,
  which run the core's rules over the imports (`place-receipt` takes only a run id, checked by the
  new `write::RunId::parse`, so no other text can name a file), and the conformance checks cover every new import,
  its error branch and a new `known-entry-metadata` export. Two real-filesystem hosts show both
  answers: `posix_host.py` holds directories open through Python's `dir_fd` family and answers
  `creates-anchored` with true, under the trait's containment and secure-path obligations, and
  opens a file beneath a handle without blocking, so a FIFO is refused rather than waited on;
  `node-host.ts`, on `node:fs`, which has no `openat`, answers false, applies the secure-path rule
  in `create-new` and `append` (one name at a time, each link judged in the directory that holds
  it and followed, a final one too for `append`; a missing directory on the way and a link
  target that is not UTF-8 are refused before anything is opened), and the core takes its documented fallback (the receipt by path,
  no tree digest). `docs/ARCHITECTURE.md` lists the imports, exports, layouts, codes and known
  answers. No package loads the module yet, so no installed tool changes. No spec or schema
  version moves.

- **`receiptExtra`: one event, two copies** (flyingrobots/parley-vous#280, the second part of slice 4 of #222; spec §1.3, §5, §5.3). `write::Run::emit_with_receipt_extra` writes a record whose receipt copy carries members the stream copy omits, and `write::LineWriter::copies` renders the two copies (`write::Copies`) with one `seq`, one `t` and one `event` and different bytes. Before the clock is read or a `seq` taken, and before a queued diagnostic is drained: `t`, `seq`, `run` or `_schema` in the extra is `Refusal::OwnedMember`; a member the record also carries (`event` included) must hold an equal JSON value (objects whatever their key order, numbers by value, arrays in order) or the call is the new `Refusal::CopiesDisagree`, which names the member by a scrubbed pointer and changes nothing in the run; an equal shared member is written once, from the record. The record and the receipt's own members are scrubbed as one record, so a secret in the extra is replaced and recorded in a `redaction` event at its place in the receipt copy (`/note`), and `end.redacted` is true; the stream copy names only the replacements it holds. Both copies are held to the schema document the run holds for the pair and to §1.5, and neither is written when either fails (the rule `write::Check::receipt_only` already described). The receipt copy is the one measured against the sidecar threshold and stored beside the receipt, so a page's rows go to a sidecar while its stream copy stays whole. The receipt's own members are always a tool's text (fail safe; the coordinator's ruling on #349, option B): under `Scrub::Writer` the writer's exemptions (`verbatim`, its verbatim places, its fixed positions such as `/name` and `/code`, its numbers, booleans and names) cover only the members the record's builder supplied, so a secret in a receipt member is replaced and recorded wherever it sits, on every route, and a writer-built record whose receipt member's replacement breaks the document the run holds is withheld before either copy is written, as a tool's record is (judged against the builder's members as scrubbed and the receipt's as handed over). `Emitted` gains `receipt_copy`. One difference from the TypeScript and Python writers: they compare shared values as scrubbed, the core as handed over, so two values that differ only where a secret is replaced are refused by the core and accepted by them. Rows PE-17e and PE-19c's `receiptExtra` half, with the extra's halves of PE-17d and PE-29e, are in `tests/write_receipt_extra.rs`. Nothing calls it from an adapter yet; no spec, schema or package version moves.

- **The bridge's payload types are generated from a bridge SDL of their own** (ADR 0001, Decision 1;
  flyingrobots/parley-vous#330). `spec/parley-vous-bridge.graphql` states the seven payloads that
  cross between the core and a language package and are not protocol messages (`ToolDeclaration`,
  `StartConfiguration`, `EmitRequest`, `EmitOutcome`, `EndOutcome`, `ReadRequest`, `ReadAnswer`).
  The hermetic image lowers it apart from the protocol SDL and writes one JSON Schema per payload
  under `generated/bridge/` (no `$id`, not in the bundle) and the payload types in Rust
  (`parley_vous_core::bridge`), TypeScript (`packages/parley-vous/src/bridge.generated.ts`) and
  Python (`packages/parley-emit-py/parley_vous_bridge.py`). The manifest pins them under `bridge`,
  with `bridgeSetDigest`, and `bun test` and `generate:check` fail when one is stale. An embedded
  protocol message is a JSON object carried as it is (owner decision of 2026-12-04): its payload
  checks nothing inside it, so a valid payload says nothing about the message. No export or package
  uses the types yet (flyingrobots/parley-vous#311). No spec, schema or package version moves.

- **Discovery refuses a declaration that misdescribes a pair** (flyingrobots/parley-vous#305, spec §4.1, §4.2, §4.5). A tool-owned pair a described command can emit with no schema document, a document whose `_schema` stamp, checked as below, does not allow the pair it is declared for (discovery checks the stamp, not whether the document accepts any record at all: a `false` subschema such as `allOf: [false]` is not judged), and two different documents for one pair are `startup.declaration_invalid` refusals naming the pair. The first is a change: such a pair was a `schema.unavailable` warning and the discovery run went on; `schema.unavailable` is now only for a repository-owned pair the core ships no document of. **The supported form for a document's identity** is the root's `properties._schema`: its `const` or `enum`, or its `properties.id` and `properties.version` each a `const` or `enum` (with `type`, `required`, a boolean `additionalProperties` there); that is read directly. Only schemas that apply to the root object instance can constrain its `_schema`: the root and, recursively, its in-place applicators (`allOf`, `anyOf`, `oneOf`, `not`, `if`, `then`, `else`, `dependentSchemas` values) are scanned, and nothing else (`properties.<other>`, `items`, `$defs`, ...). A document that, at those levels, holds a `$ref`, names `_schema` as a member (a `required` other than the root's own: a root `required: ["_schema"]` verifies), holds `patternProperties`, `unevaluatedProperties`, a constraining `propertyNames`, a member-count bound (`minProperties` or `maxProperties`, since a bound can forbid the stamp the writer adds, `not` included), a branch `additionalProperties`, an embedded resource below the root (`$id` or `$schema`, which may switch dialect), a `const` or `enum`, or uses another dialect, is refused as unverifiable, naming the pair and nothing of the document; a `pattern` or `format` on any other member verifies. Once a document passes the dialect and unverifiable checks, a root `additionalProperties: false` with no `properties._schema` forbids the stamp and is a mismatch; one that also holds, say, `maxProperties` is unverifiable first.

- **The core runs a run after its bootstrap line** (flyingrobots/parley-vous#222, fourth slice, first
  part). `write::Run` writes the receipt head as the receipt's first line and then, as spec §5
  requires, the `receipt.relocated` warning (`Started::write_relocation`, `seq` 2) when placement fell back to the state directory (a repository placement writes no relocation warning); routes each
  record to stdout, stderr or the receipt alone, with the receipt's copy one event with the
  stream's; stores a record over 65,536 bytes beside the receipt (`<run>/<seq>.json`, with a
  `sidecar` event of the stored bytes' length and SHA-256 in its place, and the record kept inline
  with an error if it cannot be stored); follows each line that had a secret replaced with a
  `redaction` event; reports `uncaught.exception`; and ends with `end`, whose `redacted` and
  status are the run's. A sink that fails is reported once as an `error` to the sinks that still
  work and makes the status 4, which takes precedence over a reported error; a receipt removed
  while its run writes is not created again; a run is a head once and first, then lines, then `end` once (`Refusal::OutOfOrder`,
  `Refusal::AfterEnd`); the events the writer owns, `end` among them, are never a tool's record
  (`Refusal::ReservedEvent`); `end` refuses `3`, `2` with neither a reported error nor a recorded sink failure (a failed sink ends 4) and `0` after an error
  (`Refusal::ReservedStatus`, `Refusal::StatusContradictsError`); a pointer that, escaped and assembled as it is published, carries a secret over text the tool chose refuses the record (a secret inside the writer's own words in a pointer never does), and a host that cannot create a file inside an open directory (`Filesystem::creates_anchored`, `create_new_in`) gets no sidecar, the record staying inline, a clock refusal is a failed port (status 4), a sidecar is created through the port's `create_new_in` beneath a directory the host holds open since placement (`open_dir` before the receipt is created, which is created through it; the receipt is appended to and, on abandonment, removed through it too: `append_in`, `remove_in`; a memory directory handle names the directory, not its path; `create_new_in` leaves a file whole or not at all and the host cleans up after a failure by identity, so the core never removes after a failed create), which a host checks on every component, and a record the writer could not write (a number it cannot hold, a refused line) is withheld and ends the run 4, with an `error` that names the fields that broke their schema and the record's schema pair, a clock refusal of a record is a failed port told of once the clock recovers (`port.clock_refused`), `end(4)` on a healthy run is refused, an `error` or `warning` goes to stderr whatever route it is given, `Run::abort` gives a run up (the receipt and the sidecars it stored are taken back together), a record redaction made invalid under a schema the run holds (`Run::hold_schema`) is withheld before any copy is written (§5.3), a result is refused on stderr (`Refusal::WrongRoute`), a failed sidecar sink is reported once, an error that names fields by pointer (a withheld record) writes those pointers as they are, once scrubbed, `Place::release` lets go of a standalone placement's directory, `end.redacted` is true once the receipt may hold a redaction (fail closed), and a record whose `sidecar`
  reference a declared secret would rewrite stays inline; a relocation warning that cannot be
  written, and every sink failure found while reporting another, are reported and make the
  status 4. `receiptExtra`
  (rows PE-17e, PE-19c) and the rest of the slice's carried cases are the next part. Nothing calls
  it yet and nothing is published.

- **The writer's declared inputs and `inv`** (flyingrobots/parley-vous#281, slice 5 of #222; spec §2.2). `write::Inputs` records what the program saw of each declared input (`supply` for bytes the writer cannot read, such as standard input; `read_input`, which reads a declared file and records the digest of the bytes it returned; `unreadable`) and `settle` digests the rest and gives the redacted descriptors, `inv` and the `receipt.inputs` record, once. `write::Question::inv` is SHA-256 over the canonical JSON of `{tool, v, command, resolved, inputs}`, with `resolved` and the descriptors redacted as the head redacts them, and `None` when any input has no digest; it reproduces the TypeScript writer's pinned identities. `write::digest_tree` digests a directory by its scrubbed relative names and content digests, sorted by the core (component by component by UTF-16 code unit, never in the port's order), skips `.parley-vous` directories at any depth and the declared `exclude` paths, and makes the tree unreadable (no digest, so no `inv`) when it holds a symbolic link. The tree is read through one handle: the filesystem port gains `open_dir_to_read`, `list_dir_in` and `read_in` (refused by default, implemented by the memory filesystem), and every entry is listed, looked at and read beneath that handle with no link followed, so an entry replaced by a link after it was looked at is refused, not followed into a credential. Each entry is classified from what `metadata_in` says of it beneath the handle alone, never by a path lookup: `Metadata::link` and `Metadata::is_link` tell a link (to anything, a device included) from a device, socket or pipe, which is skipped unread. A host that cannot hold a directory open has no tree digest and no `inv`; the WebAssembly boundary carries these operations since flyingrobots/parley-vous#309. `Settled::record` marks each descriptor's `path` and `role` as verbatim positions, so the run's writer writes them as settled and as `inv` was computed over them (a secret inside the marker, such as `red`, no longer turns `[redacted]` into `[[redacted]acted]`); a writer honours them only where none of its own secrets occurs outside a marker. The places settlement redacted (`Settled::redacted_at`) ride on the record to its line, so the run still records each in a `redaction` event and `end.redacted` is true. A `tree` input is never supplied (`InputError::IsTree`) and supplied bytes never stand for one; a directory `MAX_TREE_DEPTH` (256) levels below the root is walked and one deeper makes the tree unreadable. Refusals are a typed `InputError` that names no path. Nothing calls it from an adapter yet.

- **A pointer in an error the writer builds is checked where it is written** (flyingrobots/parley-vous#222). `Withheld`'s pointers are `ScrubbedPointer`s that only the writer holding the secrets can make, and the writer that renders the error checks each against its own secrets: one that still carries a secret after the token scrub is `/[redacted]` only when that carries none, else it is left out and counted (`detail.withheld_pointers`, or `withheld_pointers` on `output.record_withheld`). `Withheld::to_record`, `replaced_at`, `pointers` and `redacted` change accordingly.
- **A record's verbatim positions are honoured only by a writer that checks them** (flyingrobots/parley-vous#222). The writer's own serialisation re-checks each position against its own secrets, so a record built for one writer cannot leak through another. A `result` routed to the receipt alone is refused (`WrongRoute`); a failed sink fixes `end`'s status at 4 before the `0`-after-an-error check; a head the clock refused queues `port.clock_refused`. Every host applies the secure-path rule (as OpenSSH's `StrictModes`): from the entry's directory up to `/`, each directory is this user's or root's and not writable by group or other, bar a root-owned sticky one such as `/tmp`, with a link checked in its holding directory; a path host does so in `create_new` and `append`, an anchored host in `open_dir` and beneath the handle (`Filesystem::creates_anchored`).
- **TypeScript and Python message types are generated, and checked for staleness** (flyingrobots/parley-vous#310). The hermetic image now also renders the protocol messages as a TypeScript module (`wesley-parley-vous typescript`, `packages/parley-vous/src/messages.generated.ts`) and a Python module of `TypedDict`s (`wesley_parley_vous python`, `packages/parley-emit-py/parley_vous_messages.py`), recorded in `generated/manifest.json` and checked by `bun test` (`typescript.stale`, `python.stale`) and `generate:check` (byte for byte). The Python renderer is two pure-Python wheels, `config.wesleyParleyVousPy` and `config.wesleyPython`, each downloaded at its pinned version and refused unless its SHA-256 matches. `parley-vous` uses the TypeScript module (flyingrobots/parley-vous#120); no package uses the Python one yet (#121); the bridge's payload types are flyingrobots/parley-vous#330.

- **The reader's lines and quarantine** (flyingrobots/parley-vous#223, first slice). `parley_vous_core::read` reads a receipt file through the filesystem port, buffers it to newlines, and gives each complete line one outcome: a record, a quarantined line (`line.quarantined`, `line.blank`, `line.no_envelope`, `line.unterminated`), or a line held back as beyond the reader's limit (`line.beyond_reader_limit`, 127 levels), per spec §1.4, §1.5 and §5.4. It enforces spec §1.5: integer spelling and the 2^53-1 bound (from a table of the shipped schemas that a test holds to `schemas/`) and repeated member names at any depth. The text of a line is walked without recursion, so a line of any depth is judged by its text and keeps its `run` and `seq`. Paths are normalised before any port call, against the stated working directory. The line vectors now pin two cases, down from 14. Where it differs from the TypeScript reader is in `docs/topics/parley-read/core-lines.md`. A file the port cannot read is an error, not an empty file. A held-back line that names no run holds back every run of its file, and the TypeScript reader's `attribute` no longer gives such a line to the file's run (#202). Nothing calls the core's reader yet and nothing is published.

- **The reader validates records, exactly** (flyingrobots/parley-vous#223, fourth slice). Each merged record of a bundle is validated against the schema for its exact `(id, version)` (`read::Validator`): `Validated`, `Invalid` with the errors, `Partial` (a pair the core ships no schema for, or a keyword it cannot decide, never guessed), or `Unvalidated` (a tool's own pair, or no pair), as spec §4.5 and §4.6 say. The schemas are the repository's, embedded and held to it by a test; a string field's `format` is decided by `format::check` (spec §4.7), a format name outside the seven is a named error, and a schema holding `pattern` is refused as unsupported. Integers of any size and exponent are compared by their exact value (`number::compare`, `is_integer`, `is_multiple_of`), so a status past 2^53-1 is refused for its bound and never set aside as undecided (#172); a name every object inherits in some languages is a present member only when the object has it (#200); two subschemas with one relative `$id` do not make a failure undecidable (#204). `t` and `seq` are bound to 0 to 2^53-1 on every pair. The four `null` line vectors the reader alone used to read are refused: it pins none. Where the core differs from the TypeScript reader is in `docs/topics/parley-read/core-validate.md`. Nothing calls it yet and nothing is published.

- **The reader rules on replay** (flyingrobots/parley-vous#223, fifth slice). Each `Bundle` says `status`, `redacted` and `replay` (`unavailable` and the reasons, each once, in the order found): a sidecar that is not intact (or not checked), no `end`, a status that is not exactly zero, a redacted receipt (head, `redaction` event or `end.redacted`), a held-back line, an unreadable receipt. `Load::lookup(run, seq)` opens one record with its bundle's ruling, and says `SidecarUnavailable` or `SeqNotFound` (naming a held-back line) when it cannot; `Load::replay_of(run)` rules on a run known only by a held-back line. Reference: `docs/topics/parley-read/core-replay.md`.

- **The reader folds runs** (flyingrobots/parley-vous#223, slice 7b). `read::fold_runs` names the runs of a ranked window that are one invocation with one result once, by the most recent, which says how many others it stands for, how many of their records were left out and which runs they are (`RunFold`, `Folding`); two runs fold only when their `inv`, outcome, `end` statuses, error, warning and startup-failure codes, the head's `resolved`, every result record and, under a view that holds them, every decision record are equal, each number by its exact value and each object by its members. A run with no `inv`, a redacted run, a run the window cannot show to be unredacted and a run with a line held back never fold. `read::coverage` says what a window holds of a run by membership, not by time (#165). The digest, the ranking and the query that call it are later slices. Reference: `docs/topics/parley-read/core-fold.md`. A result stored in a sidecar is compared by the record it restores, the body without the envelope (flyingrobots/parley-vous#162): two runs whose equal result is stored beside the receipt fold, though each file's `sha256` covers its own run, `t` and `seq`; a sidecar whose record is not in the window is compared by `bytes` and `sha256`, so one that cannot be restored never reads as equal.

- **The reader takes a record for evidence only by its exact schema id** (flyingrobots/parley-vous#295). One predicate, `is_protocol_record(record, event)`, decides it everywhere in the reader: the loader (a protocol `end` terminates a run, a protocol `sidecar` is resolved, a protocol `history.transform` marks a projection), the replay ruling and the fold. A record is the protocol's `<event>` when its event is `<event>` and its `_schema.id` is exactly the id the repository ships for it (`parley-vous.<event>`, or, for the bootstrap line `run`, `parley-vous.run.bootstrap`), or names no pair; a tool's own `end` or `receipt.head`, or a record that only resembles the lens (`parley-vous.future-result`), supplies no key, no termination and no proof of no redaction, and keeps its `session` and `query` in the fold comparison. A claim of redaction still blocks by event token, on every head of the window. The bootstrap line (`event: "run"`) is recognised by the id it ships under, `parley-vous.run.bootstrap` (flyingrobots/parley-vous#299): the identity module holds one table of the events whose shipped id is not `parley-vous.<event>`, and a test checks it against every shipped schema, so a message added with such an id cannot be missed.

- **The writer's discovery and command selection** (flyingrobots/parley-vous#286, slice 8 of #222). `write::parse_invocation` sets the writer's own flags aside, ends them at the first `--` and chooses the command by position (`startup.unknown_command` when a tool with several names none and asks for no discovery); `write::discovery_records` builds the `command` and `schema` lines of a `--schema` or `--help` run, with the writer's two error types for a command that declares none, a `schema.unavailable` warning for a repository-owned type the core ships no document of (a tool-owned type with no document is refused since flyingrobots/parley-vous#305), and the tool's schema documents published as declared. Every command names `parley-vous.error` and `parley-vous.startup.failed` whatever errors it declares, a `parley-vous.*` pair is always the core's shipped definition, a document is measured before it is cloned, and each line is validated against its own schema (a declaration that breaks it is `startup.declaration_invalid`, naming the field). `StartConfig` gains `early_failure` (a failure found before any receipt exists) and `StartupFailure` gains `arguments_invalid`, `unknown_command` and, by `DiscoveryError::startup_failure`, `declaration_invalid`.

- **The reader folds receipts into bundles** (flyingrobots/parley-vous#223, third slice). `read::load_receipts` locates and reads the files and groups their lines by run: copies of one `(run, seq)` fold under spec §1.3 (numbers compared by value, a disagreement a defect), the receipt copy wins over a history projection (§8), sidecars are resolved beside the receipt and the records they hold restored (§5), and each defect is attributed to the run it names, or, for a held-back line, a quarantined line or an unterminated fragment that names none (after a torn line is read for the run it was writing), to every run of its file. A line quarantined for its text (a `seq` above 2^53-1 among them) or held back is a line missing from its run's sequence: the bundle records it in `fold_refusals` and a fold must not fold the run (owner's ruling of 2026-12-02), while the run's other records stay readable and it is not held back whole. A sidecar with a repeated member name or that is not an object is `sidecar.unparseable`. Where the core differs is in `docs/topics/parley-read/core-bundles.md`. Nothing calls it yet and nothing is published. The exact value of a number (sign, significant digits, a power of ten as exact decimal text of any length: no threshold) is now one shared module, `number::value_key`, moved from the writer, which both compare and render by. A sidecar's stored record must be the run's own at `source`, and a file outside the canonical receipts directory is never read; the TypeScript reader had both defects and is repaired, with copies whose nested members are in another order no longer disagreeing. A run whose receipt could not be read, or whose sidecar cannot be used, or that has a quarantined line or fragment that names no run, is not foldable.

- **The reader locates receipts** (flyingrobots/parley-vous#223, second slice). `read::locate_receipt_files` and `read_located` find both receipt locations for a working directory (`.parley-vous/receipts`, and the state directory keyed as spec §5 now states it: the first 16 hex digits of the SHA-256 of the canonical worktree root), list the regular `*.jsonl` files sorted by name, and read them and any history segments the caller names, resolved against the stated working directory, through the ports and creating nothing. A location the port cannot inspect is `Unknown`, not absent, a component of its path that is not a directory means absent, and a directory that cannot be listed, a state base the environment cannot give and a history name that cannot be resolved are problems beside what can be read, not a throw. `digest::sha256_hex` is new, over the audited `sha2` crate (0.10.9, `no_std`). The TypeScript reader resolved a named history segment against the process's working directory even when `cwd` was stated; it now uses the stated one. Where the core differs is in `docs/topics/parley-read/core-locate.md`. Nothing calls it yet and nothing is published.

- **The core places the receipt and starts a run** (flyingrobots/parley-vous#222, second slice).
  `write::place_receipt` chooses where the receipt goes and creates it, empty and exclusively
  (spec §5, §3.1): `.parley-vous/receipts/<run>.jsonl` under the initial working directory when the
  ignore-file rule (§5.2) holds there, otherwise the state directory, whose path comes from the
  derivation the reader shares (`location::state_receipt_dir`, the exact §5 key), otherwise a startup
  failure that names both causes. The ignore file is written whole to a temporary name (created
  exclusively, and removed only when this run made it) and linked into place, never overwritten, and
  judged by `write::ignore_verdict`: no line `*`, a negation that can match `receipts` or that the
  writer cannot evaluate, or a symbolic link (git does not read one) is a user's file. Nothing is
  created through a link that does not resolve, a receipt that a failed create may have left is
  removed (and nothing this run did not create), and every path given to a port is normalised.
  `write::reserve_run`, `Reserved::bootstrap` or `Reserved::abandon` start a run: a run id free of a
  declared secret (seventeen tried, as the other writers), a session free of one, the receipt
  reserved, then the bootstrap line on stdout (`seq` 0, the first line, naming the absolute path of
  the receipt that exists) or the one `startup.failed` line on stderr and status 3, with no receipt
  and nothing on stdout; a startup line for a run with no id free of a secret names the public
  placeholder `00000000000000000000000000` (spec §3.2). A bootstrap the clock refuses removes the
  receipt, and an abandon names the receipt it could not remove and the refusal that kept it from
  writing its line. The members of those two lines follow the specification's example.
  **Every fallback to the state directory is explained** (owner ruling of 2026-12-02): `Place::relocated`
  is a `Relocation` with one of eleven causes, a `problem`, a `remedy` and a `remedy_target`, and
  `Started::write_relocation` writes the `receipt.relocated` warning after the head, to the receipt
  and stderr as one event (spec §5, draft). The TypeScript and Python writers now explain every cause too, with the same code and words (their changelogs say so).
  `conformance/ignore/` holds the verdicts on 173 `.gitignore` negation lines and 47 whole files
  (33 relocated, 14 used; the TypeScript writer's, held to by `scripts/ignore-vectors.test.ts`, and
  run by the core and the Python writer; real git fixed them), generated by
  `scripts/ignore-vectors.ts`, and `conformance/locations/state-keys.jsonl` also runs through the
  writer's placement. The state key, the locations and path normalisation moved to
  `parley_vous_core::location`, which the reader keeps re-exporting under its own names. Decisions:
  a stdout that refuses the bootstrap line is held in `Started::stdout_failure` for the report after
  the head; a clock a line cannot hold is `StartError::Refused`, a failed port, with nothing left
  behind; a `.parley-vous` that is a live link to a directory is followed (the port documents it and
  git tracks only the link); on a filesystem without hard links every run relocates and says so.

- **The head scrubs the effects a tool chose, and its Debug prints no value** (flyingrobots/parley-vous#222,
  repair of slice 3a). `build_head` scrubs the effects' members that are not the protocol's own
  (`reads`, `writes`, `network`, `idempotent`, `bookkeeping`) in full, names, numbers and booleans
  included, as `resolved` is, so a declared PIN cannot appear as a number or a key there; the
  protocol's own members keep the writer's exemptions, and the head's `redacted` has no place for
  these pointers. `Debug` of `HeadInput`, `Head` and `Record`, which hold the tool's values, counts
  members and prints none.

- **The core builds the receipt head and holds a run's secrets** (flyingrobots/parley-vous#222,
  third slice). `write::DeclaredSecrets` sorts every command's declared names into flags,
  variables and credential sources (a secret is declared when any command declares it, whichever
  runs); `write::collect_secret_values` collects the values from `argv` (a flag's next argument, or
  the text after `=`) and from the environment, with the names of the declared variables that are
  present (`Supplied`); `write::redact_argv` redacts `argv` as spec §5.3 says (the element after a
  declared flag even when empty, `--name=[redacted]`, a secret inside any other element) and returns
  the indexes. `write::build_head` builds the `receipt.head` record: the redacted `argv`, the tool's
  `resolved` scrubbed in full with the JSON Pointers of every replacement, the input descriptors
  scrubbed by value and never by name, the effects, and `redacted` (`argv`, `resolved`, `inputs`,
  `env`, `sources`), present and non-empty exactly when a declared secret was supplied, even an
  empty one. `Head::line` gives it its envelope as `seq` 1, leaving `resolved` and `redacted` as they
  were built (`argv`, `inputs`, `resolved` and `redacted` are scrubbed once, as they are built, so
  a secret that is a piece of `[redacted]` cannot damage a marker or a declared flag's name).
  `Supplied::with_credentials` takes `(source name, credential)` pairs for what a running command
  resolved from its declared sources: the values join the set and the names are
  `redacted.sources`, so a credential is replaced wherever the receipt would carry it. Every name
  that is not a flag is read as a variable, whatever its spelling. An input's `sha256` is carried
  into the head when the program has read the input. `Debug` of `Supplied` and `SecretSet` never
  prints a value. Writing the head to the receipt, and calling `Started::write_relocation` after
  it, are the sinks part. A declared variable that cannot be read as text (not UTF-8) is an
  `UnreadableVariable`, whose text names the variable and never its value or the host's message:
  the run cannot know the value it must replace, and an adapter ends it at startup (awaiting the
  owner's confirmation). Differences from the TypeScript writer, deliberate: only the head's
  top-level members are in its order (nested ones are sorted); a name collision after a
  replacement is refused (`RepeatedName`) where TypeScript drops a member; `redacted.resolved`
  lists one pointer per place; a number secret replaces equal numbers by value; overlapping
  secrets leave no tail; a secret equal to the marker is recorded.

### Changed in the schemas

- **A line's validity: integers, repeated names, `null`** (flyingrobots/parley-vous#256). The
  owner's rulings of 2026-12-02 are spec §1.5: an integer field is at most 2^53-1 and is written
  without a fraction or an exponent; a repeated member name, at any depth, makes a line invalid;
  `null` makes a line invalid wherever the schema does not allow it; a reader refuses such a line
  and never picks or drops a value. Every integer field of the seventeen message schemas, which are
  drafts, gains `maximum: 9007199254740991` (`parley-vous.end` `status` keeps 255; a constant is
  bounded by itself). No schema version moves (spec §4.5).
  Spec §1.5 also forbids `-0` in an integer field (written `0`), as the owner confirmed on
  2026-12-02, so the core's `i64` refusal of it matches the protocol.
  `conformance/lines/cases.jsonl` holds the normative examples of all three rules, one whole line
  with its verdict per case, and `conformance/README.md` says how a runner uses it. The Rust core
  (`messages::from_line`), the TypeScript reader (`readReceiptFile`) and the Python writer
  (`validate_line`) each run it, and `scripts/line-vectors.test.ts` runs the three and requires
  each to report every case. Two readers had accepted what §1.5 forbids and are repaired: the
  TypeScript reader read the last value of a repeated member name and rewrote `1.0` as `1` and
  `-0` as `0` (it now quarantines such a line, §1.4, and holds a `t` or `seq` above 2^53-1 invalid
  whatever the line's pair), and the Python writer's `validate_line` accepted a float in an
  integer field and `_dumps` could write one name twice. Nesting depth is no rule of the line: §1.5 says a reader never crashes, may have limits of its own and reports a line beyond one as unreadable by it, never as invalid, and every reader reads at least 64 levels. A line nested without end made `readReceiptFile` throw a stack overflow (at the base commit too); the TypeScript reader reads 127 levels and holds a deeper line back as `line.beyond_reader_limit`, the core reads 127, and the Python writer writes to the interpreter's recursion limit. The Bats runners are
  flyingrobots/parley-vous#226's.
- **Every message is `parley-vous.*` at `1.0.0`** (flyingrobots/parley-vous#212). The seventeen
  top-level schemas move from `schemas/parley.<name>.schema.json` to
  `schemas/parley-vous.<name>.schema.json`, with `$id`
  `https://flyingrobots.dev/parley-vous/schemas/<id>/1.0.0`, title `parley-vous <name>` and a
  `_schema` const of the new pair. Five version numbers restart: `parley.run.bootstrap` at 1.1.1,
  `parley.receipt.head` and `parley.error` at 2.0.0, and `parley.query` and `parley.lens` at 1.1.0
  each become 1.0.0 of the renamed message, with the same definition. This release freezes the following versions: `parley-vous.run.bootstrap` 1.0.0, `parley-vous.receipt.head` 1.0.0, `parley-vous.error` 1.0.0, `parley-vous.warning` 1.0.0, `parley-vous.startup.failed` 1.0.0, `parley-vous.end` 1.0.0, `parley-vous.sidecar` 1.0.0, `parley-vous.redaction` 1.0.0, `parley-vous.receipt.step` 1.0.0, `parley-vous.receipt.inputs` 1.0.0, `parley-vous.cache.hit` 1.0.0, `parley-vous.page` 1.0.0, `parley-vous.command` 1.0.0, `parley-vous.schema` 1.0.0, `parley-vous.query` 1.0.0, `parley-vous.lens` 1.0.0, `parley-vous.history.transform` 1.0.0.
  The Wesley SDL moves from `schemas/parley.graphql` to `spec/parley-vous.graphql`, and its interim
  directives are renamed `@parley_vous_*`. The old snapshots under `schemas/released/parley.*`
  are not versions of any `parley-vous.*` message, and are deleted (below).
- **The 19 released `parley.*` snapshots are deleted** (flyingrobots/parley-vous#213), under the
  owner's one-time exception to the immutability of a released snapshot
  ([the reinvention as Parley-vous](docs/workflows/release-review/README.md#the-one-time-reinvention-as-parley-vous)).
  No released snapshot exists until the first Parley-vous release, so `schemas/released/` is
  absent and every message is a draft. The release-eligibility checker does not refuse the
  deletion of those 19 exact paths, against the baseline or a frozen-since reference
  (`RETIRED_SNAPSHOTS` in `scripts/release-check.ts`); an edit to one of them, and the deletion
  or edit of any other released snapshot, is refused as before. `packages/parley-vous`'s schema
  sync (the reader's rule, `scripts/sync-schemas.ts`) runs on a tree with no `schemas/released/`;
  its copy is unchanged, since it held no `parley.*` snapshot.
- The repository's tooling follows the reserved prefix: the example checker, the doctor and the
  release-eligibility checker validate and count `parley-vous.*` ids as the protocol's, and treat
  any other id, `parley.*` included, as a tool's.
- **The repository's tooling output is `parley-vous.tooling.*`** (flyingrobots/parley-vous#214).
  The example checker, the doctor, the release-eligibility checker, the release gate, its report
  and the clean consumer stamp `parley-vous.tooling.<name>` where they stamped
  `parley.tooling.<name>`, at the same versions, and each schema beside its script has the new
  `_schema` const and the `$id` `https://flyingrobots.dev/parley-vous/tooling/<id>/<version>`.
  They are tool-owned ids, which the release rule does not govern. The repository's `.gitignore`
  ignores `.parley-vous/`.

### Changed in the spec

The protocol is renamed, which is why the spec version moves to `0.3.0`.

- **Spec `0.2.1` → `0.3.0`: Parley becomes Parley-vous.** The spec moves from
  `spec/parley-v0.2.md` to [`spec/parley-vous-v0.3.md`](spec/parley-vous-v0.3.md) and names every
  protocol identity Parley-vous: the reserved message-id prefix `parley-vous.`, the schema `$id`
  base `https://flyingrobots.dev/parley-vous/schemas/<id>/<version>`, and the runtime paths
  `.parley-vous/receipts/` and `$XDG_STATE_HOME/parley-vous/`. Every message in its examples is at
  `1.0.0`, and §4.5 says every message type starts there. A new History section records the rename
  and says nothing else changes in meaning. The runtime paths, the `PARLEY_*` variables and the
  repository's tooling ids (flyingrobots/parley-vous#214), the npm package name
  (flyingrobots/parley-vous#216) and the deletion of the released snapshots under the former name
  (flyingrobots/parley-vous#213) follow in their own entries; the PyPI name follows in
  flyingrobots/parley-vous#218 (flyingrobots/parley-vous#211).
- **§4.4–§4.6: the message SDL is the source, and a released version is its snapshot as a JSON
  value** (flyingrobots/parley-vous#117, deciding flyingrobots/parley-vous#116). §4.4 says
  `spec/parley-vous.graphql` defines every `parley-vous.*` message shape, and each committed
  `schemas/<id>.schema.json` **MUST** equal, as a JSON value, the schema generated from it; the
  JSON Schema, not the SDL, is the contract a reader validates against, and a reader **MUST NOT**
  need the SDL. Generation was not wired yet at that change (flyingrobots/parley-vous#119, since done, below):
  the files under `schemas/` were hand-written and a test held them to the SDL. §4.5 replaces "only with the
  snapshot's exact bytes" with rule (A): a top-level file holds a released version when it states
  the same JSON value as the snapshot, by JSON Schema 2020-12 equality, numbers by the mathematical
  value their text states (`1`, `1.0` and `1e0` are one value; `9007199254740992` and
  `9007199254740993` are two); the snapshot stays frozen byte for byte. A schema file **MUST NOT**
  repeat a member name within one object. §4.6 says the same of resolution. This changes the draft
  spec `0.3.0`, which is still under Unreleased, so its version does not move. No schema or schema
  version changes.

### Changed in the repository's checks

- **The message schemas are generated from the SDL, in a hermetic Docker image**
  (flyingrobots/parley-vous#119). `bun run generate` builds `spec/generate/Dockerfile`, which
  installs `wesley-cli` and `wesley-parley-vous` at exactly the versions `config.wesley` and
  `config.wesleyParleyVous` in `package.json` name (`0.3.0-alpha.4` and `0.1.0-alpha.1`, with
  `cargo install --locked --version =X`, the one step with a network) and then lowers the SDL and
  renders the schemas with `--network=none`, as a non-root user. The one base image and the
  BuildKit frontend are pinned by digest. It writes the 17 `schemas/*.schema.json`, the bundle
  `generated/parley-vous.schema.json` and `generated/manifest.json`. **This departs from the
  wording of flyingrobots/parley-vous#119**, "the hand-written schemas are replaced by the generated
  bundle", as the owner ruled on flyingrobots/parley-vous#215: the 17 per-message files, each at
  its versioned `$id`, remain the contract and are now generated; the bundle is packaging beside
  them. The 17 files state the same JSON values as the hand-written ones they replace (rule (A) of
  §4.5, compared file by file); 16 differ in bytes, in string escapes (`§` is written itself) and in
  the order of members in 12 objects across 7 files, neither of which is part of a JSON value, so
  the packages' copies were synced. No schema version moved.
  - **The bundle is packaging, not a schema identity** (owner decision,
    flyingrobots/parley-vous#215). It has no `$id` and no version, it is not under `schemas/`, and no
    check counts it as a message schema. It embeds every message schema under `$defs` so a validator
    can be given them all in one document; no package here reads or ships it, and whether it is
    published is not decided. `generated/manifest.json` pins it to the set of schemas it was
    generated from (`bundle.schemaSetDigest`, a digest over each schema's path and digest; the
    schemas are drafts, so it is not a released snapshot), beside the digests of the SDL, of the
    Dockerfile and of every file, and the generator versions. No version of the bundle comes from
    the generator.
  - **Freshness, and where each check runs.** `bun test` runs the cheap check (`bun run
    generate:check -- --offline`, no Docker): the SDL, the Dockerfile, the generator versions,
    every schema and the bundle must be the ones the manifest recorded, so editing the SDL without
    regenerating fails. It cannot show the files are what the SDL generates, since a file edited
    together with the manifest passes, and any SDL edit, a comment included, needs a regeneration
    and so Docker. `bun run generate:check` builds the image again and compares what it writes with
    the committed files byte for byte; it runs in CI's new `generate` job, in the release gate of
    both packages (`release-parley-vous.yml` and `release-parley-emit-py.yml`) and in their dry
    runs, but not inside `scripts/release-gate.ts` itself.
  - **The packages' pins.** A package's copy pins the commit `sync-schemas` was run at, so the order
    is: regenerate, commit the schemas, `sync-schemas` in each package, commit.
    `scripts/release-check.test.ts` `RLC-18b` fails when a pin names a commit that does not hold the
    bytes the copy carries. `pin.unreachable` remains in the `development` report until the pinned
    commit is on the default branch, since it is judged against that baseline.
  - **Deleted:** `scripts/sdl-to-json-schema.ts` and `scripts/sdl-agreement.test.ts`, the
    transitional derivation and its agreement test. The generator's refusals of SDL it cannot
    translate faithfully (the old cases SDL-6a to SDL-6n except 6g) **now run only in
    flyingrobots/wesley-parley-vous**, at its `tests/refusals.rs`, and not in this repository's CI;
    nothing here compares the SDL's meaning with the schemas independently any more, only the pinned
    generator's output. The directive-table check, the message-set check and the
    one-definition-per-type check (SDL-6g, run before the image is built) remain, in
    `scripts/message-sdl.test.ts`; `docs/topics/message-sdl/test-plan.md` says where each case went.
    CI no longer installs Wesley for `bun test`.
  - `scripts/generate-entry.test.ts` holds the script's entry point (which command runs the image,
    what generating writes) and the Dockerfile's hermetic properties to account.
  - `spec/parley-vous-v0.3.md` and the docs say the schemas are generated, where they said
    generation was not wired.

- **One exact comparator for rule (A)** (flyingrobots/parley-vous#117). The schema loader
  (`loadSchemas` in `scripts/check-examples.ts`), `scripts/schemas.test.ts` and
  `scripts/release-check.ts` compare definitions through `scripts/json-value.ts`, which reads
  numbers exactly by the rules of `conformance/numbers` (the writer's `parseExact`) and refuses a
  member name repeated within one object. Before, the loader compared bytes, and the
  release-eligibility checker compared numbers as doubles and equated an overflowing number such as
  `1e400` with `null`; both would have accepted a value rule (A) calls different. A schema holding
  a number those rules cannot hold (a decimal no double states, an underflow, an integer of more
  than 4,096 digits) is refused while it is a draft. The release-eligibility checker reports such
  a text as the new refusal `definition.unreadable`, which `development` refuses, so its output
  schema moves to `parley-vous.tooling.release_check` 1.2.0, a tool-owned id the release rule does
  not govern. No package version moves.
- **The TypeScript bundle's limit is named, and the remaining checks compare by rule (A)**
  (flyingrobots/parley-vous#117, round 2 of its review). A TypeScript bundle is written through
  `JSON.parse`, so an integer a double does not hold (`9007199254740993`, or `1e400`, written as
  `null`) passes the loader but cannot ship in `parley-vous`: release-check now refuses it as
  `copy.inexact`, naming the number and what the bundle holds, where it said `copy.stale`,
  "re-sync the package", which cannot help; `definition.differs` says the same cause.
  `schemas/README.md` and the check-examples workflow state the limit. The SDL agreement test reads
  each hand-written file through `scripts/json-value.ts` and compares by rule (A), where it compared
  doubles, and reads Wesley's IR the same way, so an SDL bound past 2^53 is not rounded before
  it is compared. A bundle that nests too deeply to be checked as a whole is refused for each of its
  entries, where the refusal reached none. The release report says per schema how the bundled
  definition compared with the snapshot (`definition`: `same_json_value`, `differs` or
  `unreadable`), since `snapshot_sha256` is the snapshot file's digest and the bundled bytes may
  differ; it moves to `parley-vous.tooling.release_report` 1.1.0. The parley-read and parley-emit
  test plans no longer say the shipped schemas are byte-identical to the files.

### Added

- **The core writes a line** (flyingrobots/parley-vous#222, the first of its parts). The module
  `parley_vous_core::write` holds the first of the writer's rules, written once and tested through the
  in-memory ports: a `Record` (an event, its schema pair and its body, with no envelope); a
  `LineWriter` that gives it one, `t` from the clock port, the next `seq` of the run's single
  sequence, the run id from the clock and randomness ports (`RunId`, a ULID: 10 characters of time,
  16 of randomness), and renders exactly one JSON line; scrubbing of declared secrets per spec §5.3
  (`SecretSet`, `Scrub`); and `check_line`, which holds a finished line to §1.5. The numeric corpus
  (`conformance/numbers`, 50 cases) and the line corpus (`conformance/lines`, 100) each have a test in
  the core that runs every case. Decisions the specification does not make, taken here and open to
  the owner:
  - `t` is exactly the clock's reading, from 0 to 2^53-1 (owner ruling, 2026-12-02). A reading
    outside that refuses the line (`Refusal::ClockOutOfRange`), takes no `seq`, and is a failed port:
    a later part ends the run with status 4 (§5.4). Only the run id's own 48-bit timestamp is
    clamped (0 to 2^48-1); it never appears as a `t`.
  - Replacing secrets is one pass over the original text, and overlapping occurrences become one
    `[redacted]`. The TypeScript writer replaced the secrets one after another, longest first, so a
    secret that is a piece of `[redacted]` (`red`) ate the marker of another, and an overlap left the
    tail of one. A record whose two member names come out as one after redaction is refused
    (§1.5 rule 2), not mended by keeping one.
  - A line's members are in the order envelope (`event`, `t`, `seq`, `run`), the body sorted by name,
    then `_schema`; the generated types' field order is not kept.
  - A record handed over as text names an unrepresentable number as the text spells it
    (`1E-400`); one handed over as a value names it as `serde_json` holds it (`1e-400`).
  - The integer-field and `null` rules (§1.5 rules 1 and 3) are a table in the core, one row per
    message schema in `schemas/`, written by `scripts/shape-table.ts` and held to the schemas by
    `bun test` and by `tests/write_shape.rs`. A pair with no row (a tool's own) is held to rule 2
    and to `t` and `seq` until the schema check; a repository message never needs a reader's
    refusal. A typed field that holds another kind of value (an integer or a boolean field that a
    declared secret turned into `[redacted]`) is refused (`Violation::Type`, `NotAnInteger`), from
    columns of the generated table for every typed member; §5.3 asks for a structured error and
    status 4, which the schema check builds.
  - A tool record's `_schema` id and version are its declared public identity (owner ruling,
    2026-12-02): the writer never redacts them and never refuses a record because a declared
    secret occurs in them, a short one (`1` in `1.0.0`) included. Every other occurrence is
    scrubbed. The event name is different: it is refused if it carries a secret.
  - A number is a declared secret when it has the secret's exact decimal value, whatever either
    is spelt (`1.50`, `1.5`, `15e-1`; `1e-400`, `10e-401`; `1e5000`, `10e4999`; any exponent, its
    leading zeros and `+` included). The key is sign, significant digits and the exponent as an exact
    decimal integer of any length (the written exponent plus the point's and the trailing zeros'
    shift, added as text): no double, no saturation, no threshold. A tool's record has such a number
    replaced; a refusal never names it, nor a number that holds a secret as text
    (`Refusal::Unrepresentable` counts them in `withheld`).
  - A writer-built record leaves strings alone only at the writer's own positions (digests, the
    tool's identity, its own `code`), never inside a free value or a tool's object.
  - A record nested beyond 127 levels is refused as `Refusal::TooDeep` by all three constructors,
    before anything serialises, walks, clones or drops it (`from_message` measures the message with
    a serializer that writes nothing; `parse` maps the reader's recursion limit), and a `LineWriter`
    is not `Clone`. The clock's reading in `ClockOutOfRange` is public like `t` and is named even
    when a secret equals it.
- **The Rust message types are generated, and the core holds them** (flyingrobots/parley-vous#123).
  `spec/generate/Dockerfile` now lowers the SDL once and also runs `wesley-parley-vous rust`;
  `bun run generate` writes `crates/parley-vous-core/src/messages/generated.rs`, and
  `generated/manifest.json` records its digest (`messages`), so a stale module fails `bun test` and
  CI's Docker check compares its bytes. The types live in the core, not in a separate crate as the
  issue worded it before the core and adapters design: the core holds every rule and the types they
  use, and the Rust adapter will re-export them (flyingrobots/parley-vous#242). The core stays
  `no_std` and `forbid(unsafe_code)`, built for `wasm32v1-none`; it depends on `serde` and
  `serde_json` (no default features, `alloc`, and `arbitrary_precision`, so a free JSON value keeps a
  number a double cannot hold). Tests parse the writer's real lines, the doctor's fixtures and the
  spec's complete examples into their types and require the same JSON value back. The integer
  fields are `i64`: a value that does not fit an `i64` (2^63 or more), or an integer written
  `1.0`, `1e2` or `-0`, is refused, which the tests pin; the schemas and spec §1.5 bound every
  integer field at 2^53-1, which the types do not check.
  **`messages::from_line` is the one way to read a line into a message type.** With
  `arbitrary_precision`, `serde_json` reads the object `{"$serde_json::private::Number": "12"}`,
  which the schemas allow in any free JSON value, as the number 12; `from_line` refuses any line one
  of whose objects has that key, spelt with or without JSON escapes, found by decoding the keys of
  the raw text. It also refuses a line in which any object names the same member twice, at any
  depth and however the name is spelt (`LineError::DuplicateKey`, naming the key): the owner ruled
  on 2026-12-02 that such a line is invalid and never last-wins. Plain `serde_json` keeps the last
  value without a word, which is why `from_line` is the entry point.
  **What these types do not guarantee** (each is pinned by a test in
  `crates/parley-vous-core/tests/messages_limits.rs`; the core's rules must enforce what the schemas
  say and the types do not):
  - They refuse what the schemas allow: an integer of 2^63 or more (the schemas' own maximum is
    2^53-1, so spec §1.5 refuses it too), an integer written `1.0` or `1e2` or `-0` (integers to
    JSON Schema, and invalid on a line by spec §1.5), a lone surrogate escape, and a free value
    nested 127 deep or more (a repeated member name is refused too, as ruled above).
  - They accept what the schemas refuse: a null in an optional field of another type (read as absent
    and not written back), a value outside `minimum` or `maximum`, any `event`, `_schema.id` and
    `_schema.version`, text that breaks a `pattern` or `minLength`, and a line that breaks an
    `if`/`then` or a `not`.
  - They keep the JSON value, not the bytes: keys are written sorted (and a line in field order), an
    escape as its character, an exponent respelt (`1E5` as `1e+5`); `extra` is a public map that a write does not check
    against the fields.
  - `==` compares numbers by their text, so `0.1` and `0.10`, `1` and `1.0` differ. Rule (A),
    numbers by mathematical value, is the core's rules' to apply, not these types'.
  - Decided by the owner on 2026-12-02 and stated in spec §1.5: integers are at most 2^53-1 and
    written without fraction or exponent, so the `i64` refusals of a spelling match the protocol,
    and the bound is enforced by the core's rules, not by these types
    (flyingrobots/parley-vous#223); and null is refused where the schema forbids it, which needs
    the generator to emit `Option` fields that refuse null
    (flyingrobots/wesley-parley-vous#19), so the behaviour above stays until it lands.
  - `bookkeeping` in a head's `effects`, and `detail` on an `error` or a `warning`, are not declared
    by their schemas, so the types keep them in `extra`.
- **The core's ports** (flyingrobots/parley-vous#241). A Cargo workspace at the repository root
  holds `crates/parley-vous-core`, the crate the core's rules will live in, `no_std` (built in
  CI for `wasm32v1-none`, which has no std) and compiled in CI for `wasm32-unknown-unknown`. It
  declares five ports as Rust traits: the filesystem, stdout and stderr, the clock, the
  environment and randomness, each operation taking and returning bytes or plain values so a
  WebAssembly host can provide it as an import, through an interface defined in
  flyingrobots/parley-vous#249 (flyingrobots/parley-vous#240). A writing operation's close or
  flush failure is that operation's error (§5.4). Every path the core passes is normalised and
  a host refuses any other (`FsErrorKind::InvalidPath`), and no operation creates through a
  final symbolic link. An in-memory implementation of every port
  passes a test of each operation, and a test can make any filesystem operation fail
  (`MemoryFilesystem::inject`, `make_read_only`). [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#the-ports)
  lists the ports, their operations and what is not a port. A `cargo` job in
  `.github/workflows/checks.yml` runs `cargo fmt`, `cargo clippy -D warnings`, `cargo test` and
  both target builds. Nothing calls the ports yet; no spec text, schema or package changes.
- **The core's WebAssembly interface, defined once** (flyingrobots/parley-vous#249). The owner
  decided on 2026-12-01 to define the boundary in WIT, build it with `wit-bindgen`, and ship the
  plain core module, which each adapter lifts and lowers by hand; a hand-written ABI and a shipped
  component were rejected ([docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#the-design), Table 1a).
  [`wit/parley-vous.wit`](wit/parley-vous.wit) imports the five ports as 18 operations, with the
  port enums, `IfAbsent`, `FsErrorKind` (`InvalidPath` and `ShortWrite`'s `written` included) and
  each port's error; until the core has rules, it exports a `probe` that calls each operation
  through its port trait, and `conformance`, known answers fixed in the core by Rust variant and
  field name, which every adapter runs through its own lifting and lowering (a probe echo alone
  cannot catch a wrong code or two swapped fields). `crates/parley-vous-wasm` holds the generated `unsafe`
  bindings and implements every port trait over the imports, so `parley-vous-core` keeps
  `forbid(unsafe_code)`; it builds a `no_std` cdylib for `wasm32-unknown-unknown` (dlmalloc, a
  panic that traps, a `wasm` profile with `panic = "abort"`). A clock or randomness failure, and
  any host fault, is a trap, and the adapter discards the instance.
  [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#the-webassembly-boundary) lists every import and
  export with its core signature, the return-area layouts, the integer codes, the known answers
  and the rules a host keeps (a `u32` crosses as an `i32`, one static return area, post-return
  exactly once, no re-entry, an invalid value is undefined behaviour rather than a trap). The
  `cargo` CI job lints and builds the module, checks it with `wasm-tools` 1.263.0, and runs Bun
  1.4.5 and Python 3.9 (wasmtime 50.0.1) suites: the known answers, a round trip of every
  operation through a stub host (each error kind and empty, 16 MiB and non-ASCII values
  included), each stub's lowering against byte images from the tables, the tables against the
  WIT, the known-answer values and the module, and post-return. The known answers call all 18
  imports and ask every result shape for its error branch, so a swapped `hard-link` argument, a
  removal bound to the wrong import, a `home-dir` that never answers and an error lowered at the
  wrong offsets each fail them alone. With `PARLEY_VOUS_REQUIRE_WASM=1`, which the `cargo` job sets, a missing
  `PARLEY_VOUS_WASM_MODULE` or `PARLEY_VOUS_WIT_JSON` fails the suites rather than skipping them. One port's
  documentation changes: `Randomness::fill` may now allocate a buffer of `dest`'s length, which
  the WebAssembly implementation does because its import returns the bytes; its signature is
  unchanged. No adapter loads the module yet; no spec text, schema or package changes.
- The owner's one-time decision to rename Parley to Parley-vous, recorded in
  [docs/workflows/release-review](docs/workflows/release-review/README.md#the-one-time-reinvention-as-parley-vous):
  the project, protocol, message ids, schema `$id`s, runtime paths and packages are renamed, the
  released `parley.*` snapshots are deleted, and every message restarts at `1.0.0`. `AGENTS.md`
  names it as the only exception to the `schemas/released/` rule. No spec text, schema or package
  changes yet (flyingrobots/parley-vous#210).
- Two additions to the release-review page
  ([docs/workflows/release-review](docs/workflows/release-review/README.md)). A release that
  fixes a privacy defect of a published version is announced in a GitHub security advisory,
  drafted when the defect is confirmed and kept current, and by a deprecation notice on the
  affected npm versions, both published by the owner once the fix is on the registry. And a
  finding the owner rules outside the contract is recorded there, with the first: a declared
  secret that is JSON text is not recognised in its parsed parts. No spec text, schema or package
  changes.

- A release-review rule, in [docs/workflows/release-review](docs/workflows/release-review/README.md):
  a confirmed finding that violates evidence fidelity, privacy, identity or a published contract
  blocks a release by default, whether the change under review introduced it or not, and a
  release that goes ahead despite one records an exception the owner accepted, with its artifact,
  reproduction, containment, follow-up and deadline. The one exception on record is
  `@flyingrobots/parley-read` 0.2.0 and flyingrobots/parley#159, which now blocks the next reader
  release. No spec text, schema or package changes (flyingrobots/parley#168).
- A shared numeric corpus, [conformance/numbers](conformance/numbers/README.md): 50 JSON texts,
  each with the exact value it states and the text an exact writer emits for it. It pins the
  integer rule (a `number` inside the safe-integer range however spelt, an exact integer
  outside it), the decimal rule of flyingrobots/parley#173, and the 4,096-digit cap. The
  TypeScript writer is held to it from `@flyingrobots/parley-emit` 0.5.0, which accepts a
  `bigint` and writes it as exact digits (its own changelog; flyingrobots/parley#171). The Python
  writer's suite runs the same file and pins where that writer differs
  (flyingrobots/parley#176). No spec text or schema changes.

### Changed

- **`@flyingrobots/parley-emit` and `@flyingrobots/parley-read` are one npm package, `parley-vous`**
  (flyingrobots/parley-vous#216), under `packages/parley-vous`: the writer is `parley-vous/write`,
  the reader `parley-vous/read`, and the root exports both, each subpath under the names its
  former package used. It starts at 0.1.0 and is not released. Its changelog keeps both former
  histories. The writer and the reader ship one schema bundle, written by one sync script.
  `.github/workflows/release-parley-vous.yml` replaces the two release workflows, and the release
  tests, the root `typecheck` script and the oldest-Bun job follow the one package. No schema and
  nothing in the spec's meaning moved.
- The checks workflow runs both packages' own suites on Bun 1.2.0, the oldest version their
  `engines` and READMEs promise, in a job of its own. The first run found one difference: on Bun
  1.2.0 a boxed `bigint` from another realm was not recognised, which parley-emit 0.5.0 now
  handles. The repository's tooling under `scripts/` needs a newer Bun and is not part of that
  promise.
- **BREAKING in `@flyingrobots/parley-emit` 0.5.0: `NaN`, `Infinity` and `-Infinity` are refused,
  never written as `null`** (flyingrobots/parley#177; the package's changelog). The TypeScript
  writer wrote `null` for them, silently and with status 0, since 0.1.0; `parley_emit.py` has
  always refused them, and the two writers now agree. In the same version `inv` becomes the
  identity of `resolved` as the head writes it: a `Date` in `resolved` was identified as `{}`, so
  two dates shared an `inv`. Plain JSON data keeps its `inv`. No spec text or schema changes.

### Fixed

- **PRIVACY: a history transform could put a declared secret on the shared stream** when the
  secret holds a quote, a backslash or a newline (review case 2026-11-25). Present in
  `@flyingrobots/parley-emit` 0.4.0 and earlier, fixed in 0.5.0. In the same version the writer
  reads a payload once, never asks a `toJSON` on `BigInt.prototype` (which removes the limit of
  flyingrobots/parley#180 before any release carried it), and no longer drops a member named
  `__proto__` beside a secret. A fresh review pass then found three more routes for a secret, each
  in 0.4.0 too and fixed in 0.5.0: a secret that JSON escapes in captured console output of an
  object, a result's event name, and a history transform's name. The package's changelog lists
  what breaks.
- **PRIVACY: `@flyingrobots/parley-emit` published a declared secret that only a `toJSON` hook
  returns** (flyingrobots/parley#178), on stdout and in the receipt with status 0: a `URL` holding
  the secret, or any object whose hook returns it. Present in the published 0.4.0 (measured from
  npm) and earlier. With a secret present the same code wrote a `Date` or a boxed primitive as
  `{}`. Fixed in parley-emit 0.5.0: what is scrubbed is what is written. The Python writer is not
  affected: `json.dumps` calls no hook and raises on a value it cannot write.

- **The reader returns the integers a receipt holds** (`@flyingrobots/parley-read` 0.3.0, unreleased;
  flyingrobots/parley#159). The `0.2.1` entry below records this as a known exception of reader
  0.2.0, and its wording is broader than the behaviour was: in 0.2.0 an integer outside the range
  every JSON implementation agrees on, −(2^53)+1 to (2^53)−1, *might* not be returned exactly, and
  two results that differed only in such integers *could* compare equal and fold, which they did
  when both parsed to one double (`9007199254740993` against `…992` folded; `…993` against `…994`
  did not, though `…993` still came back as `…992`). The reader now loads an integer-valued number
  outside that range as a `bigint`, which is a breaking change to what it returns, compares by
  the exact value, and holds back, verbatim and said, a line holding a number it cannot represent
  at all. It takes the exact parser and serialiser from `@flyingrobots/parley-emit` 0.5.0, is
  held to every case of `conformance/numbers`, and a lens section carries a `resolved` holding
  such an integer exactly, with `dropped` still meaning left out for size alone. A fold is again what the lens message's description says it is. No schema's shape,
  meaning or version moves; the package's own changelog is the record.

- An intermittent test failure, in both writers' suites (flyingrobots/parley#142). Several
  redaction tests declared a short numeric secret (`4321`, `8675309`) and searched whole receipts
  for it, and a receipt also holds the clock in milliseconds, run ids and hex digests: `4321`
  turned up inside the timestamp `1795564321150` and failed the `sanity` job of the parley-emit
  0.4.0 release, which passed when rerun. The numeric test secrets are now fifteen digits, longer
  than a timestamp. No writer behaviour changes.

- The repository ignores Python bytecode (`__pycache__/`, `*.pyc`). The Python writer's release
  workflow runs the file's tests before the release gate, the tests leave bytecode beside the
  file, and the gate refused the run with `gate.dirty_tree`. Found by the first dry run of that
  workflow on a runner, before any tag was pushed (flyingrobots/parley#148).

### Changed in the repository's tooling

- **The generate pipeline checks every message's version against the released snapshots** (spec §4.5, flyingrobots/parley-vous#122). The hermetic image runs `wesley-parley-vous versions` in the step that renders the schemas, so its success is a dependency of every output and a failure fails `bun run generate` and `bun run generate:check`: a released version must be its snapshot, and an unreleased one must be bumped as far as its change needs and not be below the latest release. The released history is the release checker's baseline (the merge base of `HEAD` and `origin/main`), never a snapshot the candidate adds; history the baseline holds that the tree lacks or has edited is refused (`generate.released_missing`, `generate.released_modified`), and an unresolved baseline is refused (`generate.released_baseline_unresolved`), never read as an empty one; a symbolic link at `schemas` or among the snapshots is `generate.released_symlink`, and generating does not write through a link at an output directory or an output file (`generate.output_symlink`). `schemas/released/` is never created. The pinned generator does not check that a first version is 1.0.0. `bun run generate:versions-cases` shows each rejection by the generator's own verdict in a fixture repository, with a passing control for each; CI's `generate` job runs it. Ordinary local `bun run generate` uses the same image and catches these too, and the Docker-free `bun test` tier alone does not certify the version policy. No message schema moves; the Dockerfile changed, so the manifest was regenerated.

## [0.2.1] — 2026-11-24

The second release of the schemas, with spec `0.2.1`. It releases two schema versions, and the
spec gains six normative sentences. Everything the `0.2.0` entry released stays released and
unchanged: no released snapshot's bytes move.

Released schema versions, snapshotted byte for byte at
`schemas/released/<id>/<version>.schema.json` and immutable from this entry on (spec §4.5, §4.6):

- `parley.query` 1.1.0
- `parley.lens` 1.1.0

`parley.query` 1.0.0 and `parley.lens` 1.0.0 stay released beside them. The other fifteen
messages are at the versions the `0.2.0` entry names.

**Compatibility.** Both are minor versions: each adds optional fields, removes no field and
narrows no constraint of 1.0.0. Spec §4.5 asks more of a minor than that: it "**MUST** preserve
the meaning and the constraints of every field the previous minor defined". `parley.query` 1.1.0
does. `parley.lens` 1.1.0 preserves the constraints and is a decided exception to "preserve the
meaning" in two places, both stated below: one sentence of 1.0.0, that `loss.folded` depends on
the window alone, does not hold of a 1.1.0 line, and what a fold is, is narrower. The owner
decided on 2026-11-24, with that sentence in view, that the version is 1.1.0 and not 2.0.0
(flyingrobots/parley#146). §4.5 does not say what "meaning" is for a description whose stated
invariant weakens while its constraints stand; whether it should is flyingrobots/parley#160.
(Since decided: §4.5 now counts such an invariant as meaning, and this version stays the recorded
exception; see the Unreleased entry.)
Three things a consumer must know:

- **A line is validated against the schema for its own advertised pair, never a neighbouring
  one** (spec §4.5). A reader that holds 1.0.0 and not 1.1.0 can give a 1.1.0 line only the
  partial check §4.5 permits, and must report it as partial. The 1.0.0 schemas are open, so a
  1.0.0 `parley.query` may carry an unknown `fold` of any type and a 1.0.0 `parley.lens` an
  unknown `fold` or `stands_for`; 1.1.0 defines those names and would reject such a value. Old
  lines therefore keep validating only against 1.0.0, which a reader keeps shipping.
- **One statement of `parley.lens` 1.0.0 does not hold of a 1.1.0 line.** 1.0.0 says
  `loss.folded` depends on the window alone. In 1.1.0 it depends on the window, the view and
  `fold`. It still never depends on the budget. The version on a lens line says which rule
  produced it.
- **What a fold is, is narrower.** Under 1.1.0 two runs fold only when their result records are
  equal as well, compared one for one in `seq` order, and under a view whose surface holds
  decision records those too: `receipt.step` under `how-it-decided` and `everything`, `cache.hit`
  under those two and `what-ran`.

The sentence-by-sentence review that preceded this freeze, with its findings, is
[docs/topics/reader/freeze-review-1.1.0.md](docs/topics/reader/freeze-review-1.1.0.md)
(flyingrobots/parley#146).

Released alongside, each versioned on its own: `@flyingrobots/parley-emit` 0.4.0 and
`@flyingrobots/parley-read` 0.2.0, each on npm once the owner approves the version its release
workflow stages (parley-read depends on parley-emit `^0.4.0`, so parley-emit is approved first),
and `parley_emit.py` 0.3.0, a vendorable file pinned by its SHA-256. Each package's changelog says what changed in it. `@flyingrobots/parley-emit` 0.3.0,
`@flyingrobots/parley-read` 0.1.2 and the package versions before them that this entry mentions
below were steps on `main` between the two schema releases; npm holds the versions it holds, and
the package changelogs say which were published.

### Released: `parley.query` 1.1.0

- An optional boolean `fold`. `false` asks the reader to fold nothing; absent or `true`, the
  reader folds runs of one invocation with one result (flyingrobots/parley#133).
- `fold`'s description says where a fold's runs are named: in the section of the run that stands
  for them. A budget that leaves that run out leaves a count alone (flyingrobots/parley#146).

### Released: `parley.lens` 1.1.0

- An optional boolean `fold`, echoed from the query when the query states it
  (flyingrobots/parley#133).
- An optional `stands_for` in a run section's `folded`: the run ids of the other runs the section
  stands for, this run excluded, as many as `others`. 1.0.0 gave a count and no way to the folded
  runs. Each entry has `minLength: 1`, as every other run id in the schema has
  (flyingrobots/parley#133, flyingrobots/parley#146).
- `runs[].folded` states the fold's criterion: runs with an equal `inv` whose outcome, reason,
  `end` status, diagnostic codes and head's `resolved` are equal, and whose result records are
  equal one for one in `seq` order. A read's own `lens` and a record the protocol does not define
  are results; a sidecar is compared by `bytes` and `sha256`; a run the window does not show to be
  unredacted never folds. Records are compared without the envelope's `t`, `seq` and `run`, and a
  read's own `lens` also without its `session` and the `query` it names. A top-level `session` on
  a tool's own record or on a `page` is that record's own field and is compared. As first
  snapshotted for this release the sentence said every record was compared without `session`; a
  review of the release found that false of a tool's record, and the sentence, the snapshot and
  the reader were corrected before anything was merged or published (flyingrobots/parley#146). Decision records are compared under the views named above.
- `runs[].folded` says the comparison is of the records the window holds. A run only partly
  inside the window is compared by that part, so runs that stand for one another under one
  window can differ under a wider one. A section marks such a run with `head: "not_in_window"`
  or with `outcome: "undetermined"` and `reason: "no_end_in_window"`; a run the window shows to
  have failed carries neither when only its `end` is outside. As first snapshotted for this
  release the description said two runs whose results differ "never stand for one another" and
  that "a redacted run" never stands for another; a later review found both false at a window
  edge, and the sentences and the snapshot were corrected before anything was merged or
  published. The reader's behaviour did not change.
- `runs[].folded` and `stands_for` state the order: the latest `t` among a run's records in the
  window, then the greater run id, a run with no dated record last.
- `stands_for` names runs and not their records' `seq`. A schema cannot check its length against
  `others`. `budget.bytes` never shortens it: the section is whole or absent.
- `loss.folded` counts every record the fold left out, so the sections' `folded.records` sum to
  less than it when the budget cut a run that stands for others.

### Changed in the spec

These add or move a normative term, which is why the spec version moves to `0.2.1`.

- **§5.1.** A program **MUST NOT** delete an incomplete receipt, one whose final line is not a
  newline-terminated `end`, under its policy until the receipt has gone unmodified for at least 24
  hours. It still counts toward the policy, so a complete receipt may be deleted in its place. No
  lock is defined: a run that writes nothing for over a day and then appends while retention
  deletes its receipt loses it. That window is accepted rather than closed by a cross-writer lock
  protocol (flyingrobots/parley#112).
- **§5.2.** A `.parley/.gitignore` that has the line `*` but also a negation pattern that can match
  the directory `receipts` is a user's file. The program leaves it alone and uses the
  state-directory fallback, and it **MUST** treat a negation it cannot evaluate as one that
  matches. Before this, a file of `*`, `!receipts/` and `!receipts/**` met the letter of §5.2 while
  leaving receipts where `git add` stages them (flyingrobots/parley#109).
- **§5.3.** The schema document a `schema` line publishes is the program's static declaration and
  **MUST** be published as declared. It is no longer scrubbed of a declared secret value that
  occurs in it by coincidence, which rewrote `"type": "object"` when the secret was `object`
  (flyingrobots/parley#111).
- **§5.3, with one sentence added to the `4` row of §3.4.** A program **MUST NOT** publish a record
  that redaction made invalid under its declared schema. It checks the redacted record before any
  copy leaves the process, gives a failing record no `seq` and writes it nowhere, reports a
  structured error naming each field by JSON Pointer and the schema's `id` and `version`, and
  closes the run with status `4`. That error **MUST NOT** carry the value, a validator's message or
  any part of the schema. Before this, an integer field equal to a declared secret was published
  as the string `[redacted]` under the original schema by a run that ended with status 0
  (flyingrobots/parley#131). No error code is enumerated by the spec or by any schema, so the
  writers' new code `redaction.schema_conflict` changes neither.
- **§5.3, with the same sentence of the `4` row of §3.4 widened.** A program that holds no schema
  document for the record's pair is exempt from that rule. A program that holds one and cannot
  evaluate it is not: it cannot show that the redacted record is valid, so it **MUST** withhold
  the record in the same way, with no copy, no `seq`, a structured error under the same limits
  that names the schema, and status `4`. The owner chose, for flyingrobots/parley#131, that
  privacy and the contract both hold and the answer is lost; a program that published a redacted
  record it could not check would be publishing the silent invalid line that rule exists to
  prevent. Decided under the owner's delegation of 2026-11-24 and recorded on
  flyingrobots/parley#144. The writers' code for it is `redaction.schema_unchecked`.
- **§4.5**, with no normative term added, removed or moved: it now says what the first release
  did. A top-level schema file may hold a released version only with the snapshot's exact bytes,
  and the first change after a release moves it to a new version
  (flyingrobots/parley#107).

### Changed in the packages

Each package's own changelog is the record; this is the summary.

- **A fold no longer hides a run whose result differs** (`@flyingrobots/parley-read` 0.2.0,
  flyingrobots/parley#133). It emits `parley.query` and `parley.lens` at 1.1.0 and ships 1.0.0
  beside them, so it validates the lines of both versions. **One known exception:** the reader
  parses numbers as doubles, so two results that differ only in an integer beyond 2^53 compare
  equal and still fold, and such an integer is not returned exactly. That falls short of what the
  `parley.lens` 1.1.0 description says a fold is; the description is right and the reader is to
  meet it (flyingrobots/parley#159).
- **A record that redaction made invalid is never published** (`@flyingrobots/parley-emit` 0.4.0,
  `parley_emit.py` 0.3.0, flyingrobots/parley#131): the writers implement the §5.3 sentences above
  for a tool's record the scrub changed, with a `redaction.schema_conflict` error and status 4.
  Still not checked: a record of a type with no schema document, which §5.3 exempts; a record
  that was already invalid in the same way before redaction; and the records the writers build
  themselves, whose scalars and identity fields are not scrubbed.
- **BREAKING for a tool whose declared schema uses a keyword outside a writer's checker**
  (`@flyingrobots/parley-emit` 0.4.0, `parley_emit.py` 0.3.0, flyingrobots/parley#144). Any
  redaction in a record whose declared schema document uses such a keyword (`format:
  "date-time"`, `multipleOf`, `uniqueItems`, a `$ref`, even an empty `$defs`) is now withheld
  with a `redaction.schema_unchecked` error and status 4, even when the redacted record would
  still have been valid, for example a token inside an unconstrained string. Before, such a
  record was published with status 0. The code means not checked: it does not say the record was
  invalid, and no secret was exposed. The remedies are to keep the declared schema within the
  keywords each writer's README lists, or to keep declared secrets out of emitted records.
  Deleting the `schema` document removes the refusal and the check together, so it is not a fix.
  A record the scrub did not change is written as before, whatever its schema.
- **A declared file input can be read through the run** (`run.readInput`, `run.read_input`;
  flyingrobots/parley#132), so the receipt records the digest of the bytes the tool read. A
  declared file not read that way is still digested when the handler finishes, and the writers'
  references say so.
- **A receipt-only field can no longer contradict the record** (flyingrobots/parley#130): both
  writers refuse a `receiptExtra` value that differs from the record's.
- Both npm release workflows stage a version (`npm stage publish`) for the owner to approve, in
  place of `npm publish` (flyingrobots/parley#85).

### Added: the SDL and the release gates

- `schemas/parley.graphql`: Wesley SDL for all 17 messages, with interim `parley_` directives
  where Wesley 0.3.0-alpha.4 has no construct yet, each tied to the Wesley issue that retires it
  (flyingrobots/wesley#850 to flyingrobots/wesley#857). **It is not the source.** The hand-written
  JSON Schemas stay the source of truth until flyingrobots/parley#119. A transitional test,
  `scripts/sdl-agreement.test.ts`, derives each message's JSON Schema value from the SDL and
  requires it to equal the hand-written schema as parsed JSON. All 17 agree. Wesley is pinned
  exactly in `package.json` `config.wesley`; CI installs that version and fails if it is missing,
  and without it `bun test` skips those cases and says why (flyingrobots/parley#118).
  `scripts/sdl-to-json-schema.ts` refuses SDL it cannot represent instead of passing it
  (flyingrobots/parley#125).
- **The release rule and the checker that enforces it** (`scripts/release-check.ts`,
  flyingrobots/parley#145, flyingrobots/parley#152, flyingrobots/parley#153): a stable Parley
  distribution must not embed, advertise or emit a repository-owned protocol schema identity
  unless that exact `(id, version)` has been released and resolves to its frozen definition. The
  checker reads what each package bundles and declares from a source tree, an npm tarball or
  `parley_emit.py`, in three phases: `development`, `candidate` and `publication`. Released
  snapshots are compared byte for byte with references the candidate did not choose (`--base` and
  `--frozen-since`), a package copy's source pin is verified by content at the commit it names,
  and a new version is released only by a heading that is itself new. Its output is JSON Lines
  stamped `parley.tooling.release_check` 1.1.0, a tooling schema beside the script.
  [docs/workflows/release-spec](docs/workflows/release-spec/README.md) holds the rule, the phases
  and the procedure this release followed: the schema release in one commit, the package copies
  re-synced from it in a second, joined by a merge commit.
- The release gate, `bun run release-gate -- <package>` (`scripts/release-gate.ts`): for one
  package at the current commit it builds the artifact once, runs the checker's `publication`
  phase on that file with `--frozen-since` set to the package's previous release tag, refuses a
  tag that is not the version's, a missing dated changelog heading, a commit off `main`, a dirty
  tree and a tarball whose manifest is not the repository's, and writes a release report
  (`release-report.json`): package, source commit and tree, spec release, the bundled schema
  inventory with snapshot digests, the artifact's digests and the gate's result. A release tag is
  pushed only after it exits 0. With `--consumer` it also runs `scripts/clean-consumer.ts`, which
  installs the packed reader and its writer from npm into a directory outside the workspace,
  refuses a writer that resolved from a link or a file, and runs a smoke read there. Three tooling
  schemas beside the scripts: `parley.tooling.release_gate`, `parley.tooling.release_report` and
  `parley.tooling.clean_consumer`, each 1.0.0 (flyingrobots/parley#147).
- `.github/workflows/release-parley-emit-py.yml`: a tag `parley-emit-py-vX.Y.Z` runs the gate on
  `parley_emit.py` and creates its GitHub release with the changelog section, the file, its
  SHA-256 as `--vendor-info` prints it, and the report. The release was made by hand before
  (flyingrobots/parley#147).
- The two npm release workflows run the gate as a job between `sanity` and `release`, and nothing
  public is created unless it passes. The tarball is packed once, by the gate; `release` and
  `publish` take that file, compare its SHA-256 with the gate job's output, and pack nothing.
  `publish` has no checkout and stages the file by path, `npm stage publish <tarball>`, where it
  used to pack a second tarball from a second checkout. The GitHub release carries the tarball,
  `SHA256SUMS` and the report. The job that stages authenticates by OIDC and cannot list, view or
  download what it staged, so comparing the staged tarball with the report's digest before
  approving is the owner's step, and the release pages say so, with the protections that depend
  on settings the workflow cannot verify. No spec text, schema byte, schema version or package
  version changes (flyingrobots/parley#147).
- Each release workflow can be started by hand as a dry run: it packs once, runs the release gate
  with no tag, hands the artifact to a second job that checks its digest, and for the npm
  packages offers the tarball to `npm stage publish --dry-run`. It makes nothing public and the
  tag-triggered jobs do not run. A pushed tag cannot be taken back, so this is how a workflow is
  seen to work on a runner first (flyingrobots/parley#156).

## [0.2.0] — 2026-11-22

The first release of the schemas, with spec `0.2.0`. **From this entry on, no schema listed here is
a draft:** each version below is released and immutable, snapshotted byte for byte at
`schemas/released/<id>/<version>.schema.json` (spec §4.5, §4.6), and any change to one of them,
a description included, needs a new version, recorded under `Unreleased` until the next release.
The top-level file `schemas/<id>.schema.json` holds the same bytes as the snapshot until such a
change moves it on; a test fails if a top-level file changes a released pair's bytes.

Released schema versions:

- `parley.run.bootstrap` 1.1.1
- `parley.receipt.head` 2.0.0
- `parley.error` 2.0.0
- `parley.warning` 1.0.0
- `parley.startup.failed` 1.0.0
- `parley.end` 1.0.0
- `parley.sidecar` 1.0.0
- `parley.redaction` 1.0.0
- `parley.receipt.step` 1.0.0
- `parley.receipt.inputs` 1.0.0
- `parley.cache.hit` 1.0.0
- `parley.page` 1.0.0
- `parley.command` 1.0.0
- `parley.schema` 1.0.0
- `parley.query` 1.0.0
- `parley.lens` 1.0.0
- `parley.history.transform` 1.0.0

Released alongside, each versioned on its own: `@flyingrobots/parley-emit` 0.2.0 and
`@flyingrobots/parley-read` 0.1.0 on npm (parley-read depends on parley-emit `^0.2.0`, so parley-emit
is published first), and `parley_emit.py` 0.1.0, a vendorable file pinned by its SHA-256 and not
published to a registry. Each package's changelog says what changed in it. The spec version does
not move with this release: the spec status line now says what implements it and §4.5 no longer
says nothing is released, and no normative sentence changed (flyingrobots/parley#85).

The sections below record what changed while these versions were drafts.

### Changed in a draft schema

Both reader schemas were drafts under this entry until it was cut (spec §4.5), so a change to one
was recorded here rather than moving its version.

- `parley.lens` 1.0.0 (draft), `loss.bound`: the **description** of the `none` value changed, and
  nothing else in the schema did. It said "the view is the identity on the window and nothing was
  left out", which would have read as a rule that only `everything` may ever claim a lossless
  result. It now says that `none` means nothing in the window was left out and `excluded` must be
  0, and that this is not restricted to the identity view, because a view orders a result and
  filters none of it (flyingrobots/parley#49) — so any view whose result reached the end of its
  order lost nothing. No constraint changed: the schema's `if`/`then` already refused `none`
  beside a non-zero count, and still does. The shipped copies in both packages were re-synced,
  which is a digest change and no version change.
- `parley.query` 1.0.0 (draft) gains an optional **`records`** field (flyingrobots/parley#51): an
  array of at least one `{run, seq}`, the identity a `parley.lens` names records by, present only
  on a **drill-down** — a read that opens those records in full rather than answering with a
  digest. The view and window are recorded and select nothing on a drill-down, and
  `budget.records` is the number of ids asked; the schema says so. Nothing required changed, so
  every `parley.query` line written before still validates. The decision behind it: opening
  records reads history, so by the reasoning of flyingrobots/parley#48 it is a recorded read with
  an asker and a view, and recording it as the same message rather than a new one keeps "which
  questions get asked" and "which records get opened" in one place. Rejected: a new message type
  for one optional field; recording the ids only in a `receipt.step`, where a reader of the query
  line could not tell a drill-down from a read. The shipped copies in both packages were
  re-synced, which moves no version.
- `parley.lens` 1.0.0 (draft): each entry in `records` may carry a **summary** of the record it
  names (flyingrobots/parley#77): `event` (a non-empty string), `t` (a non-negative integer) and
  `outcome` (`failed`, `undetermined` or `succeeded`, the window's verdict on the record's run).
  All three are optional, because a record with no usable event or `t` is named without one rather
  than with a placeholder. Nothing required changed, so every `parley.lens` line written before
  still validates. The decision behind it: in the cold resume
  (`docs/topics/reader/cold-resume.md`) most drill-downs were spent learning what an entry was.
  Rejected: summaries on a separate line, which a reader has to correlate with this one; inlining
  whole records, which is the drill-down and breaks the byte bound. The summary is part of the line
  `budget.bytes` bounds, so a byte budget names fewer records than before. The shipped copies in
  both packages were re-synced, which moves no version.
- `parley.lens` 1.0.0 (draft) gains an optional **`runs`** section, and each `records` entry
  loses `outcome` and gains `code` (flyingrobots/parley#83). `runs` is an array with one item per
  run the entries name: `run` (required), and, each optional, `tool`, `v` and `argv` off the run's
  head, `inv`, the run's `outcome` (moved here from the entries), a `reason` from
  `no_end_in_window` / `end_status_unusable` that the schema requires exactly when the outcome is
  `undetermined`, `head: "not_in_window"`, and `dropped`, the fields left out whole to bound the
  section. An entry's `code` is spec §6's pattern, carried on an `error` or `warning`. `outcome` is
  no longer declared on an entry; entries were never closed to extra keys, and `runs` is
  optional, so every `parley.lens` line written under the earlier draft still validates. The
  decision behind it: the re-run of the cold resume opened 26 heads out of 49 ids to learn a
  run's arguments, and could not tell from a digest why a run was `undetermined`. Stating the
  identity once per run rather than per entry, and moving the outcome with it, is what the byte
  budget can afford. Rejected: `argv` on every entry, which repeats one identity per record and
  spends the budget fastest; `resolved` instead of `argv`, which is larger and tool-shaped. The
  shipped copies in both packages were re-synced, which moves no version.

- `parley.query` 1.0.0 (draft), the **description** of `records` and nothing else: it now says
  `budget.bytes`, when stated on a drill-down, bounds the records opened — whole records in the
  order asked while their summed size stays within it, and an `over_budget` outcome with no
  contents for each id past it (flyingrobots/parley#78). `bytes` was already an optional positive
  integer in the schema, so no constraint moved. Both packages were re-synced; no version moved.
- `parley.lens` 1.0.0 (draft) gains **`loss.folded`** and **`runs[].folded`**
  (flyingrobots/parley#79). `loss.folded` is a non-negative integer: how many of `loss.excluded`
  were left out because their run was folded into another run of the same invocation and the same
  result, rather than by the budget. `runs[].folded` is `{runs, records}`, `runs` at least 2 and
  `records` at least 0: on a representative's section, how many runs it stands for, itself
  included, and how many of the others' records the fold left out. The schema's `if`/`then` now
  also requires `loss.folded` to be 0 beside `bound: "none"`. Both fields are optional, so every
  `parley.lens` line written under the earlier draft still validates; parley-read always writes
  `loss.folded`, 0 included. The decision is under *Decided*. The shipped copies in both packages
  were re-synced, which moves no version. `runs[].folded` was since renamed to
  `{others, records}` (flyingrobots/parley#100, below).
- `parley.lens` 1.0.0 (draft), **`runs[].folded` is `{others, records}`**, replacing `{runs,
  records}` (flyingrobots/parley#100). `others` is an integer of at least 1, `records` at least
  0, and both exclude the representative: the section reads as "this run, plus `others` like it,
  whose `records` records are not named", so it stands for `others + 1` runs where `runs` said the
  same number with the representative included. A run that stands alone has no `folded`, as
  before. The fourth cold reader could not tell whether `runs` included its own run
  (`docs/topics/reader/cold-resume.md`), and two numbers on different bases in one object was the
  cause, so both now count the others only. `others` is required, so a line in the old shape no
  longer validates; the draft has not been released, so the change is made in place. `loss.folded`
  is unchanged. The decision is on the issue: a renamed field that still counted the
  representative, and a top-level run count, were rejected. The shipped copies in all three
  packages were re-synced, which moves no version. On footprint's 50 receipts, a read naming every
  run states 17 sections whose `1 + others` sum to the window's 50 runs.
- `parley.lens` 1.0.0 (draft): a run section gains an optional **`resolved`**, an object, and
  `dropped` gains `resolved` in its enum, with `maxItems` raised from 4 to 5
  (flyingrobots/parley#90). `resolved` is the head's `resolved` (spec §5), copied whole and already
  redacted there (§5.3), and it is the first field dropped to fit the section's bound. Every line
  written under the earlier draft still validates. The decision is under *Decided*. The shipped
  copies in all three packages were re-synced, which moves no version.

### Decided

- **What a run section says about what a run compared** (flyingrobots/parley#90). The issue left
  the mechanism open; this is the decision, and an owner may overrule any part of it. A section
  carries the head's **`resolved` whole**, when it is a JSON object, and the reader picks none of
  its keys. It is the first field dropped to fit `RUN_SECTION_BYTES`, before `argv`, whole and
  named in `dropped`; the drop order is `resolved`, `argv`, `inv`, `v`, `tool`. Carrying it whole
  keeps every tool's field names out of the reader: `base_commit` and `head_commit` are footprint's,
  and parley-read does not know them. Nothing chosen from `resolved` can drift from the head,
  because nothing is chosen. A value §5.3 redacted stays `[redacted]`, since the copy is the
  head's. Rejected:
  - *a tool-declared subset of keys*, declared on the head or in a §2.2-style tool document. It
    needs a new head field or a new document, and the subset can drift from what the head holds;
  - *`resolved` on every entry*, which repeats one identity per record, as flyingrobots/parley#83
    already rejected for `argv`;
  - *dropping `argv` before `resolved`*, which would keep the richer field. `resolved` is the
    larger, tool-shaped one, and `argv` is the protocol's, so when only one fits the protocol's is
    kept.

  Because a section now states `resolved`, the fold of flyingrobots/parley#79 also requires the
  heads' `resolved` to be equal: §2.2 keeps the working directory out of `inv`, so one `inv` can
  carry two interpretations, and a fold must not state one run's for another (RD-100g).

  The cost is bytes: under RD-22b's `{records: 20, bytes: 2048}` a digest names 12 records where it
  named 13. On footprint's own receipts every section still fits, the largest at 495 of 512 bytes.

- **How a digest folds repeated runs, and how the lens says so** (flyingrobots/parley#79). The
  issue left the lens field open; this is the decision, and an owner may overrule any part of it.
  - *What folds.* Two runs fold when their `inv` is equal and every summary the lens states about
    their result is equal too: the outcome, the `reason`, the `end` status, and the error, warning
    and startup-failure codes in the order emitted. Equal `inv` alone is not enough, because §2.3
    makes "same `inv`, different result" a divergence, and the issue's risk is a flaky run folded
    into a passing one. A run with no `inv` never folds, and neither does a redacted run, which
    §2.3 says shares its `inv` with every run that differed only in a secret.
  - *Which run is named.* The most recent of the group: the run whose latest dated record in the
    window is latest, ties to the greater run id.
  - *How the lens says so.* On the representative's run section, `folded: {runs, records}`, where
    `runs` counts the group, the representative included, so a digest over N identical runs
    states N. (Superseded by flyingrobots/parley#100: the section now says `{others, records}`,
    both excluding the representative, so it states N − 1 others.) The folded runs' ids are
    **not** listed, to keep the line small. A narrower read, or a load of the window, finds them.
  - *How the loss tells fold from budget.* `loss.excluded` still counts every record of the window
    the digest does not name, the folded ones included, and a new `loss.folded` says how many of
    those the fold left out. `excluded − folded` is what the budget cut. `loss.folded` depends on
    the window alone, so the same window folds the same way under any budget. It is always
    written, 0 included, so "folded nothing" reads differently from a lens written before the
    field.
  - *Where it happens.* The fold is part of how the digest is built: the ranking still orders
    every record and drops none, the fold removes the folded-away runs' records from what the
    digest may name, and the bound cuts the tail of what is left. It applies under every view.
  - Rejected: a new view token, because grouping is orthogonal to purpose, as the issue says;
    folding by `argv`, because argv is not identity; folding on `inv` and outcome alone, which
    would merge two failures with different errors; listing the folded ids, which costs about 30
    bytes a run and would let a burst of a thousand runs crowd out the budget again; demoting the
    folded runs' records to the tail of the ranking instead of leaving them out, which keeps the
    ranking's "never filters" literally true but makes a wide budget name every repeat again and
    leaves fold loss and budget loss indistinguishable.

- **How a read states its observer and its purpose** (flyingrobots/parley#46). §9 asks a query for
  an observer and a purpose. The observer-geometry treatment §9 cites uses "observer" for the
  *view* — a map from a history to the shape of an answer — and holds that a view without a
  resource budget is not a view, because with no bound every view collapses into "return every
  record". A query therefore carries **three** fields under names that do not collide with the
  source:

  - `asker` — who the read is for, and the context the rest is inferred from. A record: `tool`
    required, `cwd` (absolute POSIX) and `task` optional. `tool` comes from the calling program's
    own identity and is never invented (§2.1), so a read that cannot name its caller is refused;
    `cwd` comes from the process, omitted when absent. `task` is always supplied by the caller and
    never inferred — there is no environment variable for it (flyingrobots/parley#61) — omitted
    when the caller does not state it.
  - `view` — the shape of the answer, one token from a closed set of five: `what-ran`,
    `what-failed`, `what-changed`, `how-it-decided`, `everything`. Four are projections the
    treatment's taxonomy recognises as distinct families; `everything` is the identity, and is in
    the set so a caller who suspects the view hid what they needed can widen without learning a
    second interface. Never inferred: there is no privileged view, and a guessed view is one the
    caller cannot see in the lens, so a missing view is refused. Changing the vocabulary moves the
    two schema versions below.
  - `budget` — the size of answer the asker will accept. A record of bounds: `records` required,
    `bytes` and `ms` optional. One documented default, `{"records": 20}`, applies when it is not
    supplied, and the applied budget is carried verbatim by the result's lens, so a default is
    never invisible. It is the only field with a default, because a defaulted budget can be shown
    in the lens and a defaulted view cannot be anything but a different answer to a different
    question.

  Optional free text is `note`: recorded, never parsed, nothing branches on it.

  **Cost.** Supplying all three explicitly costs one argument each and each argument is one token:
  `--asker <tool>`, `--view <token>`, `--budget <kind>=<n>[,<kind>=<n>]` (`--budget 20` means
  `records=20`), with `--note <text>` optional. Nothing is positional and no form of the interface
  requires writing JSON on a command line. In practice a read costs one argument, `--view`, since
  the asker comes from context and the budget has a default.

  **Schema ids and versions.** Two new draft schemas, each with a validated example:
  `parley.query` 1.0.0 (the read, recorded as an event: asker, view, budget, window, optional
  note) and `parley.lens` 1.0.0 (what a result carries: the query it answers by `(run, seq)`, the
  asker, the view, the budget actually applied, the window, a `loss` bound, and the records it was
  built from by `(run, seq)`). The budget is in the lens because results computed under different
  budgets are not comparable. `loss.bound` is `none` (the identity view on its window; `excluded`
  must then be `0`) or `count-only`; `loss.excluded` ships as the cheapest proxy and the schema
  says it is a weak one, because what a view loses is worst-case and one withheld record can
  matter more than fifty. A bound measured from a real translator is a later version of
  `parley.lens`, written when something exists to measure it.

  Rejected: free text for either field, because free text cannot be refused, compared or stated as
  a claim; an opaque observer id or registry, because it names a viewer and leaves the shape of the
  answer undeclared; two fields as §9 has them, because a lens without a budget does not identify
  the view that produced the result; keeping the word "observer" for the asker, because it is the
  treatment's term for the view; an open view vocabulary or a predicate language, which is the
  ceremony failure mode and a view no lens can state; defaulting the view from context; the
  excluded count as the only loss statement, which a cardinality cannot be; one combined
  query-and-result message, since the two are emitted at different times by different parties and
  each message type is versioned on its own; and a shared `$ref`'d lens definition, because every
  schema in this repository compiles standalone.

  The spec's normative text is unchanged and §9 is still informative: the proposed §9 wording lives
  on the research page. New living reference: `docs/topics/reader/README.md`. Research:
  `docs/topics/related-work/observer-geometry.md` (flyingrobots/parley#45). `parley-emit`'s shipped
  copy of the drafts is re-synced, so discovery serves sixteen schemas; that moves no version.

- **There is no environment variable for `asker.task`** (flyingrobots/parley#61). The #46 entry
  above said `task` came "from the environment" without naming a variable, and the query entry
  point (flyingrobots/parley#48) implemented the gap literally: the task comes from the request
  and is omitted when the caller does not state it, because reading an invented variable name
  would itself be inventing an identity field (§2.1). The decision corrects the record rather than
  the code: a task id is always supplied by the caller, never inferred. `parley.query` 1.0.0's
  description of `asker.task` is corrected in place, since the schema is still a draft under this
  `Unreleased` section (§4.5); that moves no version.

- **What `budget.ms` bounds, and how a read declines** (flyingrobots/parley#71). `ms` is a
  **deadline for the whole read**, measured from the call and checked between phases: after the
  load, after the ranking, before the digest is written. A read never answers from a partial load.
  A read that passes its deadline, or whose `budget.bytes` cannot hold even a digest naming no
  records, **declines**: it is still a recorded run, and it answers with a structured
  `parley.error`, code `query.over_budget`, whose `detail` states the budget given, what was
  measured, and a budget that would have sufficed where that is known — the elapsed time for `ms`
  when the read stopped at its last check (a lower bound, `at_least`, when phases were still to
  run), and the size of the smallest digest for `bytes`, which is exact. The run ends with status
  2, the §3.4 status for a reported structured error; this is the one part of the decision an
  owner may most reasonably overrule, since a decline is an answer rather than a failure and §3.4
  has no status for that. `ms` stays in `parley.query`. Rejected:
  - *`ms` bounds the load*, abandoning it part-way and naming what was not reached. A digest drawn
    from part of the history carries an excluded count of records the read *saw*, which reads as a
    loss bound over the window and is not one.
  - *Remove `ms`*, which moves `parley.query`. A caller with a deadline is the observer-geometry
    treatment's own case, and a bound that is recorded and ignored was the defect, not the bound.
  - *A field on a later `parley.lens`* saying what budget would suffice. A lens is a digest of
    records; a declined read has none, and the verdict is a §6 error with `measured` and `limit`.
  - *Another refusal code beside those `planQuery` returns*. A refusal is pure and pre-load; a verdict about whether
    real history fits a budget can only come from a read that ran. No schema moved.

- **Three places the spec left a second writer to guess, written into it** (flyingrobots/parley#91,
  flyingrobots/parley#92, flyingrobots/parley#93). The Python writer (flyingrobots/parley#84) found
  them; the decisions are recorded on those issues, and each is now a sentence of the spec:
  - **§3.2, §3.4: the bootstrap line is the boundary for a usage error.** One found before it is a
    startup failure, exit 3, one `startup.failed` line, no receipt; one found after it is a command
    error, exit 2, a complete failed receipt. A program **MUST** document where it checks its
    arguments and **SHOULD** check them before the bootstrap line, because a mistaken call did no
    work and a receipt of it is noise. Both writers' example tools now check in `resolved`, before
    it. Rejected: always 3, and always 2, as hard rules, because each forbids a conforming program
    for no gain to a caller, who already tells the two apart by the exit status.
  - **§4.2: "every error type it can produce" includes `parley.startup.failed`**, because every
    command can produce one and a caller parsing stderr needs the shape of every line that can
    appear there. `parley-emit`'s default error list changes to match the Python writer's.
    Rejected: describing it once under `--schema` only, which makes a caller read two discovery
    outputs to learn what one call can write.
  - **§5.3: scrub widely, resolve narrowly.** The values of every command's declared flags and
    variables are scrubbed, whichever command runs, and `redacted.env` names every command's
    declared variables that are present; only the running command's credential sources are
    resolved and listed in `redacted.sources`, and a source only another command declares **MUST
    NOT** be resolved. Both writers already did this. Rejected: the running command's declarations
    only, because a secret in the environment can leak through a command that did not declare it;
    every command's sources, because resolving another command's source runs side effects the call
    never asked for.

  **The spec version does not move.** These are normative sentences added to `0.2.0` while it is
  still the unreleased proposal under this entry, which is how AGENTS.md and the §5.1 precedent
  above (flyingrobots/parley#75, also after `parley-emit` 0.1.0 shipped) treat a change before
  release: recorded here, not versioned. No implementation that conformed stops conforming: both
  writers already scrubbed widely and resolved narrowly, and `parley-emit` 0.1.0's `--help`, which
  omitted `parley.startup.failed`, already fell short of §4.2's own words, so the fix is to the
  writer and not to the spec. A tool must now document where it checks its arguments; that is new
  work for a tool's README, not a change to any line it emits. No schema moved.

### Added

- **The first release, and what keeps it immutable** (flyingrobots/parley#85): every schema's
  snapshot under `schemas/released/`; the loader now accepts a top-level file carrying a released
  pair only with the snapshot's exact bytes, and refuses two files that claim one pair with
  different bytes; a test refuses a top-level version that is neither snapshotted nor named under
  `Unreleased`. `RELEASE.md` declares the after-merge steps in the form footprint reads.
  `.github/workflows/release-parley-read.yml` releases the reader by tag, as parley-emit's does,
  and both workflows now fail before releasing anything if `npm publish --dry-run` reports it
  would rewrite or remove part of the manifest, if the packed manifest differs from the
  repository's, or if a dependency uses a `workspace:` range. `docs/topics/release` says what a
  release is, with its test plan (REL-1 to REL-4).

- **The doctor checks that discovery names the startup failure** (flyingrobots/parley#92):
  `R10.help_startup_failed`, §4.2. A run whose stdout carries a `command` line and ends with status
  0 must carry a `schema` line for `parley.startup.failed`. A discovery run that failed part-way
  owes no complete list and is not checked. `parley.tooling.doctor` stays 1.1.0, because `rule` is
  an open string and no line shape changed.

- **A read that cannot meet its budget declines, and names the budget that would**
  (flyingrobots/parley#71): `queryReceipts` and `openRecords` in `packages/parley-read` apply
  `budget.ms` as a deadline checked between phases on an injectable `clock` (monotonic by default,
  so tests script it rather than sleep), and decline a read past it — or one whose `budget.bytes`
  cannot hold an empty digest — with a recorded run that ends in one `query.over_budget` error and
  status 2. See the decision above and
  [the reader page](docs/topics/parley-read/README.md#when-a-read-declines).

- **A second conforming writer, in Python** (flyingrobots/parley#84): `packages/parley-emit-py`,
  one standard-library file a tool vendors by copying and pins by the digest `--vendor-info`
  prints. It is checked the way the spec asks a writer to be: the repository doctor passes on real
  captured runs of its example (success, a usage error as a startup failure, a runtime failure,
  `--help`, `--schema`, `--human`), `parley-read` loads its receipts with every `parley.*` record validated and no
  defect, and its `inv` equals the TypeScript writer's for the same question. No schema and no
  spec section moves. Writing it found three places the spec left a second implementation to
  guess, now decided: flyingrobots/parley#91 (the bootstrap line is the boundary for a usage error;
  the example checks its arguments before it, exit 3), flyingrobots/parley#92 (`--help` lists
  `parley.startup.failed`, as this writer does) and flyingrobots/parley#93 (scrub every command's
  declared secrets, resolve only the running command's sources, as both writers do).
- **The doctor checks a receipt alone** (flyingrobots/parley#84): `bun run doctor --receipt FILE`
  with no `--stdout` or `--stderr` runs the rules that need no stream, for the record of a
  `--human` run, whose streams are prose by request. `parley.tooling.doctor` stays 1.1.0: no line
  shape changed.

- **A built-in history transform that refuses a suspected secret** (flyingrobots/parley#60), in
  `parley-emit`: `refuseSuspectedSecrets()` withholds a line whose body matches one of ten
  documented token shapes and warns under `history.suspected_secret`, naming the withheld `seq`.
  It refuses rather than rewrites, so a false positive costs one stream line and never a changed
  receipt. No schema moves and the spec does not move: §8 is informative, the warning is a
  `parley.warning` 1.0.0 like any other, and nothing a conforming program must do changes. A
  transform may now also return `refuse(code, problem, remedy?)` to withhold a line under a code
  of its own; the writer still refuses a code that is not spec §6's shape or that carries a
  declared secret value.

- **A user-defined transform on the history sink, enforced** (flyingrobots/parley#57). A copy of a
  run on the shared stream of §8 can now be a **projection** of the receipt copy rather than the
  whole of it, because a path, a hostname or a repository name that is fine in a local receipt can
  be wrong on a timeline other people and tools read. The transform is configured in code,
  `main(tool, argv, handler, { history: { transform } })`, is handed the parsed record the receipt
  already holds — redacted, as §5.3 left it — and returns a record to put on the stream or nothing
  to withhold the line.

  The writer enforces the contract around it, so nothing the transform does can put an invalid
  line or a changed envelope on the shared timeline: `event`, `t`, `seq`, `run` and `_schema` are
  taken off whatever it returns and the receipt line's are put back; the returned body is
  re-validated against the schema for its **exact** advertised pair (§4.5); and a throw, a body
  that no longer validates, a body carrying a declared secret value the writer had already
  replaced, or a pair this writer holds no schema document for each withholds the line and raises
  one warning naming the withheld `seq` (`history.transform_failed`,
  `history.transform_invalid`, `history.transform_unredacted`,
  `history.transform_uncheckable`). A warning is never an error and never changes the exit status
  (§6.1). An environment variable naming a module to execute is out of scope and a separate
  decision.

  **New draft schema: `parley.history.transform` 1.0.0.** The stream copy of a projected run opens
  with it, naming the transform and the SHA-256 of its source text as the runtime renders it, so a
  reader can tell a projected copy from a whole one and by what. It carries the standard envelope
  like every `parley.*` message and reaches the stream alone, which is why it takes a `seq` the
  receipt has no line at; the receipt accounts for that gap as a `receipt.step`. A run with no
  transform configured has no opening line, no step and no difference in any byte. The schema is a
  draft under this entry and may change in place (§4.5).

  **§8 (informative) gains the sentence** that a copy on the shared stream may be a projection of
  the receipt copy, that such a copy says so by naming the projection that wrote it, and that a
  reader finding the same record in more than one copy should prefer the least-projected one. The
  spec version does not move: §8 is informative, nothing in it is a conformance requirement in
  v0.2, and no normative section, message shape or exit status changed. The reader's copy
  preference is flyingrobots/parley#58, implemented below.

  **Tooling.** `scripts/doctor.ts` grows `--history SEGMENT.jsonl`, which reads a segment of the
  shared stream rather than one run's three streams and reports each run's projection by name and
  digest, every `seq` a copy does not carry, and the lines that could not be parsed. Its output
  schema `parley.tooling.doctor` moves to **1.1.0** for the three new line types
  (`doctor.projection`, `doctor.gap`, `doctor.segment`) and the widened `stream` enum.

- **A reader prefers the least-projected copy** (flyingrobots/parley#58). §8 says a reader that
  finds the same record in more than one copy should prefer the least-projected one, because the
  receipt copy is the record and a projection is a view of it. `parley-read`'s loader now does:
  the copies from the sources that carry no `parley.history.transform` line for a run are folded
  first and alone, so a projected copy never contributes a field to the record — a view of a
  record cannot add to the record — and one whose body differs is recorded as a `Projection` note
  naming the transform and the digest of its source text rather than reported as the writer's
  `copies.disagree`. A `seq` the receipt carries and a projected copy does not is listed as
  **withheld** by that transform rather than left as a gap of unknown cause, and a record whose
  only copy is a projection's is returned and marked `projected`, naming the transforms it came
  from.

  **What makes a copy a projection is the source's own content, per run.** One segment can hold a
  projected copy of one run beside a whole copy of another, and the preference therefore never
  depends on which file was read first — the failure mode the issue names, held by a case that
  puts the projected copy in the location read first and then the other way round.

  **A projection narrows the body, never the envelope.** A projected copy that disagrees with the
  record on `event`, `t` or `_schema` is still §1.3's `copies.disagree` defect, reported whichever
  copy the preference returned: §8 permits a narrower body, not a different event.

  **The edge §8 leaves open: two projected copies of one event, by different transforms.** Neither
  is the less projected one, so the reader does not guess. They are folded as §1.3 copies in an
  order stated by the transform's name, its digest and the file, and a disagreement between them
  is `copies.projected_disagree` — its own code, because two views of one record were never
  required to agree.

  **A projection is a note, not a defect.** Narrowing what reaches a shared timeline is what a
  transform is for, so `defects` stays what could not be read or could not be validated, and the
  projection is reported beside it on the bundle. A segment reaches the loader by name —
  `loadReceipts({ history: [path] })`, or `readHistorySegment(path)` for one file — because the
  stream is opt-in and a reader that went looking for it would make the format depend on it.

  No schema moved and **the spec version does not move**: §8's opening paragraph is corrected to
  say the reader side now has an implementation, which is a documentation correction and not a
  promotion to normative, and no normative sentence changed.

- **A built-in history transform, `declaredProjection(values)`** (flyingrobots/parley#59): the
  common case for the transform above is a declared list the caller already knows is wrong on a
  shared timeline — a username in a path, a hostname, a private repository name — so this ships
  the writer's own §5.3 scrubber for it rather than leaving every caller to get longest-first
  replacement or key renaming subtly wrong a second time. An empty declared set configures no
  transform at all (`declaredProjection([])` is `undefined`), and the transform's name and digest
  on the stream's opening line never disclose what was declared. Self-review found a latent
  defect of its own: the scrub ran over a writer-built record's identity scalars too, so a
  declared value that coincided with the tool's own name would have silently renamed `tool` on
  the stream's head, with no schema pattern to catch it; `DIGEST_KEYS` (now exported from
  `src/run.ts`) exempts the same keys here that the receipt's own redaction already exempts for a
  writer-built record. No schema moves. PE-24a to PE-24f, with the doctor as the oracle.

- **The purpose orders a read's answer** (flyingrobots/parley#49). Spec §9 asks the purpose to
  shape the result and says it is the ranking function, not a filter applied afterwards.
  `parley-read` now ranks the records of a read by its `view`, under one total order stated as a
  key: the **failure surface** first when the view is an answer about a change, then the **view's
  own surface**, then **`(t, run, seq)` ascending**, which is the order a read answered in before
  there was a ranking. Under a view that implies a change, a failed run's records rank above a run
  whose outcome the window does not establish, and those above a run known to have succeeded —
  within a tier, never across one. The ranking is a pure function (`rankRecords`) so that the
  digest's truncation and excluded count (flyingrobots/parley#50) have something to truncate.

  **Ranking reorders and never filters.** Over-filtering is the failure mode §9 names, so every
  record in the window is in the answer whatever the view, held by a case over all five views and
  by a golden case on receipts the writer's own example tool really wrote — three runs in one
  directory, one of which really failed.

  **Which purposes imply a change is derived from the decided vocabulary, not from a new field.**
  `parley.query` 1.0.0 carries nothing saying so, and of the five view tokens exactly one is an
  answer about a change: `what-changed`, "subject-matter writes, and the inputs they consumed",
  which is the view §9's own example asks for. `what-failed` is left out deliberately, because
  failure is already that view's whole surface. Each token's surface is read off the same
  vocabulary. **No schema moved** and the spec is untouched; adding a view token would move
  `parley.query` and `parley.lens` and would have to decide the new token's surface and whether it
  implies a change.

  Living docs: `docs/topics/parley-read/README.md` states the key, each view's surface, the
  outcome rules and what the ranking is not; `docs/topics/reader/README.md` carries the derivation
  beside the vocabulary.

- The query entry point in the reader library (flyingrobots/parley#48): `queryReceipts` in
  `packages/parley-read` takes the asker, view, budget and window decided in
  flyingrobots/parley#46, refuses a read that states no asker, no view or no window with a
  structured refusal per field rather than guessing one, and records every accepted read as a
  `parley.query` 1.0.0 event through the writer — so a read is a run with a receipt of its own and
  the loader reads the question back as validated against the exact pair. The answer is the
  window's records in time order, the window echoed verbatim, the read excluded from its own
  answer. Nothing projects a record to fewer fields (flyingrobots/parley#59): the view is
  recorded, the limit is stated on the reader's and the library's reference pages, and a test pins
  two views over one window answering with the same records so a filter cannot creep in
  unnoticed. The order the view now imposes is flyingrobots/parley#49's and the bound the budget
  now applies is flyingrobots/parley#50's, both below. No schema moved.
- The digest the first response of a read is (flyingrobots/parley#50): `queryReceipts` in
  `packages/parley-read` now **bounds** its answer to the budget it records and emits a
  `parley.lens` 1.0.0 record through the writer saying what the bound left out — the query it
  answers by `(run, seq)`, the asker, the view, the window, the budget actually applied, the
  records it holds by `(run, seq)`, and `loss` with its `bound` and its `excluded` count. §9 asks
  a result to carry its own lens so a later reader "cannot mistake a digest for the whole"; the
  digest is evidence rather than a return value, written into the read's own receipt and read back
  `validated` against the exact pair. `budget.records` bounds the count of records named,
  `budget.bytes` bounds the lens line in UTF-8 bytes with its newline, and `budget.ms` bounded
  nothing until flyingrobots/parley#71 made it a deadline (above). `loss.excluded` is always present, zero included, and `loss.bound` is `none` only
  beside a count of 0 — the schema refuses the other pairing, so a digest that left something out
  says so structurally. **This replaces the limit flyingrobots/parley#48 landed**, where the
  budget was recorded and bounded nothing. **No schema version moved**; see the in-place draft
  change below. Fetching what a digest excluded is flyingrobots/parley#51.
- The shared history stream of spec §8, inside the writer: `packages/parley-emit` appends every
  line of the receipt to a dated daily segment when one is configured, by `PARLEY_HISTORY` or by
  `$XDG_STATE_HOME/parley/history` existing, so one timeline spans tools, repositories, agents
  and people. The sink receives the receipt's bytes, which is why a credential cannot reach it
  that did not reach the receipt; scope is one stream per user per machine and expiry unlinks
  whole segments, keeping `PARLEY_HISTORY_DAYS` of them (default 14). A run with no stream
  configured is unchanged in every byte, and a stream that cannot be written is a warning rather
  than an error, a sink failure or a different exit status: the dependency runs one way. §8 and
  §9 stay informative in v0.2 — §8's rules now have an implementation and tests behind them, and
  promoting them to normative is a spec version's decision, taken on its own. No schema version
  moves and no message type is added: `parley.run.bootstrap`'s `paths` is already open and
  already says a program may add paths it documents, so `paths.history` needs no version, and
  segment retention is recorded with `parley.receipt.step`. Fifteen cases, PE-22a to PE-22o,
  with the doctor as the oracle. Review of the same change found a latent redaction defect in the
  writer: the `code` of a diagnostic the writer itself raises was being scrubbed, which could put
  a line on the stream that no longer validated against its own schema, so a writer-raised code
  now joins the public identity a writer-built record carries. A tool's own diagnostic code is
  scrubbed exactly as before. (flyingrobots/parley#3)

- `packages/parley-read`: the reader library `@flyingrobots/parley-read`, a Bun workspace package,
  unreleased and private in its manifest. Its loader lists both receipt locations for a working
  directory and returns every run's records: newline-buffered over bytes, stray lines and
  unterminated tails quarantined and reported, copies deduplicated by `(run, seq)`, every
  `parley.*` line validated against the schema for its exact pair and every tool-owned line passed
  through as unvalidated, sidecars resolved against their declared digest, and a bundle ruled out
  for replay when a sidecar is broken, no `end` closes it, its status is non-zero or it is
  redacted. A library with no command; the doctor's rebuild on it is separate. Its own changelog
  lives beside it, the living reference is `docs/topics/parley-read/` with its test plan, and the
  repository's `bun test` and `bun run typecheck` cover it. (flyingrobots/parley#47)

- `.github/workflows/release-parley-emit.yml`: a tag `parley-emit-vX.Y.Z` runs the checks,
  creates the GitHub release with the tarball and publishes to npm through OIDC trusted
  publishing. Documented in `docs/workflows/release-parley-emit/`.

- `packages/parley-emit`: the writer library `@flyingrobots/parley-emit` 0.1.0, a Bun workspace
  package, published to npm on 2026-11-22 (tag `parley-emit-v0.1.0`); the package version moves
  on its own and this release publishes no schema version. A tool conforms by constructing a writer and emitting through it. Its own changelog
  lives beside it; the repository's `bun test` runs its suite, every case using the doctor as the
  oracle, and `bun run typecheck` checks it strictly. (flyingrobots/parley#1)
- `scripts/doctor.ts` (`bun run doctor`): a conformance checker that takes a captured run's
  stdout, stderr and receipt and reports every violated rule with its spec section, stream and
  line, as JSON Lines. Nine rules cover line discipline, the envelope, exact-pair validation, the
  bootstrap and startup failure, the receipt head, the one-counter rule, the terminal event and
  exit status, the redaction aggregate and receipt retention. Fixtures and a mutation test per
  rule. (flyingrobots/parley#23)

- `scripts/check-examples.ts`: validates every fenced JSON example in `README.md`, `spec/` and
  `docs/` against the schema its `_schema` names, with `abridged` and `illustrative` fence labels
  for examples that are deliberately not complete messages. Runs under `bun test` and in CI.
  (flyingrobots/parley#4)

- `docs/topics/related-work/README.md`: the neighbouring specifications and formats, what parley
  borrows from each, and what is its own; routed from the README and the docs index.
  (flyingrobots/parley#19)

- Schema constraints, each stated in the spec text (flyingrobots/parley#9,
  flyingrobots/parley#26): `t` is never negative (§1.3); `tool`, `v`, `run`, `inv` and `session`
  are non-empty (§2.1); `code` is two or more dot-separated segments of lowercase letters, digits
  and underscores and `problem` is non-empty (§6); `_schema.version` is exact (§4.5), which
  rejects leading-zero components with everything else. These narrow `parley.run.bootstrap` `1.1.1`
in place under the draft rule;
  the earlier `1.1.1` entry below described its first, description-only change. A shared envelope
schema file was
  considered and not adopted: `scripts/schemas.test.ts` enforces the envelope uniformly across
  every schema, and a cross-file `$ref` would force every consumer to preload schemas.
- `parley.receipt.head` requires `tool` and `v` (§5 MUST list), so a receipt read on its own says
  what wrote it and `inv` can be recomputed. (flyingrobots/parley#14)
- `schemas/README.md` lists each schema and its current version. (flyingrobots/parley#9)
- §5.3 redaction rule: secrets are declared in the command description's `secrets` list (§4.3);
  their values are replaced with `[redacted]` before the head is written; the head's new
  `redacted` field records argv indexes, resolved JSON Pointers, input indexes and env names and is
  present whenever a declared secret was supplied. §2.2: `inv` never incorporates a declared
  secret,
so a receipt
  is not an oracle for it; §2.3 and §5.3: a redacted receipt is never replayed from or served
  from cache. (flyingrobots/parley#13)
- §4.5: a schema version still under `Unreleased` is a draft and may change in place. The
  constraint additions above therefore stay at `parley.error` `2.0.0`, `parley.receipt.head`
  `2.0.0` and `parley.run.bootstrap` `1.1.1`.
- §3: the bootstrap line is written to stdout only. §4.6: a reader with no schema for an id must
  not validate the line against another schema. Checker docs explain exact-version resolution and
  that the checker is not a parley program. (flyingrobots/parley#26)

### Changed

- Follow-ups from the review of the lifecycle stack (flyingrobots/parley#40): §5's head carries a
  descriptor per input with a digest where already read, matching §2.2; nothing follows `end` on
  any stream and a post-`end` sink failure is carried by exit status alone, with `4` taking
  precedence over `2`; `end.redacted` has one definition (head `redacted` or any `redaction`
  event) and every extra redaction, including one in the head, is recorded by a `redaction`
  event; redaction is decided as a record is written and never rewrites a written line; credential
  sources are declared by logical name and recorded in `redacted.sources`, and a `--token-file`
  path stays visible; `startup.` is the stated code namespace; a `.parley/.gitignore` without `*`
  sends the run to the fallback, with a warning as a SHOULD; sidecars cover any record; the spec's examples form
  one failed run with monotone timestamps and the startup example has its own run; §1.2's stdout
  row names `end`; §4.5 names the three original `1.0.0` drafts; the §4.3 bookkeeping example
  includes the fallback scope and the §5 head example carries `bookkeeping`. Schemas (drafts): absolute `paths.receipt` and
  `end.receipt`; `end.status` never 3; sidecar paths relative and non-escaping; `redacted`
  non-empty with a `sources` list; an input never carries both `sha256` and `error`. Tests: a
  negative case per new-schema constraint, `parley.receipt.inputs` included. Docs: the output-contract and related-work pages no
  longer contradict §2.3 and §3. Second round: §2.3 treats a credential source declared by logical
  name as a declared secret and the program resolves declared sources before the head; §6's
  top-level handler converts throws before `end` only; `.parley/.gitignore` must contain a line
  consisting of `*`; sidecar paths must not leave the receipt directory; paths are POSIX; the
  examples drop `inv` for the run that never had one, list every declared input on the head, and
  give the cache-hit, README and doctor runs their own run ids; the sidecar example holds the
  page at `seq: 7`, whose receipt copy is the fuller one; a cache-serving reader falls back to the
  declaration only when it names no credential source.

- §4.1, §4.2: discovery is a run. `--schema` and `--help` bootstrap, write a receipt, carry the
  envelope and close with `end`; they emit `command` lines (name, intent, effects, secrets, the
  message types the command can emit) and `schema` lines (one message schema each). §4.3's
  effects example is now a complete `command` line. (flyingrobots/parley#10)
- Six draft schemas complete the set: `parley.command`, `parley.schema`, `parley.page` (cursor
  required when `has_more`), `parley.cache.hit`, `parley.receipt.step` (a decision and its
  reason), `parley.receipt.inputs`. Every message type the spec mandates now has a schema and a
  validated example; the §2.2, §2.3, §5 and §7.2 examples are complete rather than illustrative.
  (flyingrobots/parley#10)

- §1.2 and §6.1: stderr carries errors and warnings, both structured; a warning is a recovered
  condition with the error's shape and the event `warning`, retained in the receipt and never
  changing the exit status; progress goes to the receipt only. New draft schema `parley.warning`
  1.0.0 with a validated example. (flyingrobots/parley#16)
- §1.4 reader rules: buffer to the newline (a read chunk or flush is not a boundary); quarantine
  and report a non-JSON complete line on stderr and any unterminated EOF fragment; a non-JSON
  line on stdout is the writer's contract failure; quarantined lines prove nothing beyond their
  own existence. (flyingrobots/parley#16)

- §8 and §9 are informative in v0.2: their conformance obligations are removed and each says it
  describes a layer that is designed (flyingrobots/parley#2, #3) and not built. §9a's lineage
  prose moves to an unnumbered preface. The README marks the history layer as planned. The
  normative core is §1 to §7. (flyingrobots/parley#17)
- Name: the specification and repository keep Parley; libraries get distinct names
  (`parley-emit`, `parley-read`, `@flyingrobots/*`); "the Parley output protocol" where ambiguity
  matters. Recorded on the related-work page. (flyingrobots/parley#20)

- §2.1, §2.2: `inv` is SHOULD and tool-defined in v0.2; a program that supplies it documents its
  derivation and scope, omits it when unavailable (never a placeholder), and keeps declared
  secrets out of it. A shared derivation is targeted for v0.3 from a real implementation. The
  bootstrap line never waits on a directory scan or stdin EOF; late input digests and `inv` are
  carried by a `receipt.inputs` finalisation record (schema in flyingrobots/parley#10); an
  unreadable input is recorded with an error code and no digest. `inv` and `inputs[].sha256` are
  optional in the draft bootstrap and receipt-head schemas; `inputs[]` gains `role` and `error`.
  (flyingrobots/parley#11)
- §2.2, §5.3: a credential file is a secret source, never a declared input; its contents never
  contribute to any input digest or to `inv`, directly or through a directory digest, archive,
  manifest or derived value; a program that cannot establish that omits `inv`.
  (flyingrobots/parley#31)
- §2.3: "same `inv`, different result" is divergence under the recorded boundary, not proof of a
  determinism defect; replay is a MAY subject to eligibility. (flyingrobots/parley#11)

- §4.3: `effects.writes` means subject-matter writes only; evidence writes (receipt, sidecars,
  ignore file, retention) are declared in `effects.bookkeeping` with an operation and scope;
  `secrets` also names credential files; `--dry-run` emits bootstrap and receipt, performs no
  subject-matter writes, remote mutations or retention deletion, and is marked `dry_run: true` on
  the bootstrap line and receipt head. (flyingrobots/parley#12)
- §5: the receipt location is resolved against the initial working directory and announced as an
  absolute path; fallback to `$XDG_STATE_HOME/parley/<repo-hash>/receipts/` per the XDG rules,
  with `<repo-hash>` keying storage and never entering `inv`; if nothing is writable the run fails
  at startup with exit 3. (flyingrobots/parley#12)
- §5.2: the `.gitignore` mandate is replaced by create-if-absent `.parley/.gitignore` containing
  `*`, never overwriting an existing file and never editing a tracked one, with the honest
  statement that the file ignores itself and does not travel through a clone.
  (flyingrobots/parley#12)
- `parley.run.bootstrap` and `parley.receipt.head` gain optional `dry_run` (drafts, in place).

- Spec §3 is now the run lifecycle: §3.1 bootstrap (the receipt file is created or reserved before
  it is announced); §3.2 startup failure (one `startup.failed` line on stderr, exit 3, no
  fabricated bootstrap); §3.3 the terminal `end` event, written to stdout and the receipt as one
  event, immutable once emission begins, carrying `status`, `receipt` and an aggregate `redacted`
  flag; §3.4 the exit-status contract (0, 2, 3, 4, signal-derived, tool-owned). Completion,
  success, validation and replay eligibility are named as separate facts.
  (flyingrobots/parley#15)
- §5: the receipt retains every result, error and warning line and closes with `end`. A result
  over 65,536 serialised bytes may be stored as a sidecar, referenced by a `sidecar` event with
  the stored bytes' length and SHA-256; receipt and sidecars are one bundle; a missing or
  mismatched sidecar makes the bundle unavailable for replay. §5.4 defines persistence as
  ordinary-path: written and closed, no fsync promise, write errors are exit 4, an unterminated
  final line is ignored. (flyingrobots/parley#21)
- §5.3: a redaction decided after the head is written is recorded by a `redaction` event naming
  the affected record and pointer, and `end.redacted` aggregates all redaction state, so replay
  decisions read the receipt rather than the writer's memory. (flyingrobots/parley#13)
- New draft schemas: `parley.end` 1.0.0, `parley.sidecar` 1.0.0, `parley.redaction` 1.0.0,
  `parley.startup.failed` 1.0.0, each with a validated example in the spec.

- §4.5 and §4.6 amended: the same-major promise did not hold for open schemas (a minor that adds
  an optional typed field rejects an older line carrying another type under that name). Full
  validation is now against the schema for the exact advertised `(id, version)`; `_schema.version`
  is pinned by `const`; a reader without the exact schema may check the version-independent core
  and must report partial, never validation; released versions are snapshotted immutably under
  `schemas/released/`; fixtures pin a commit or digest for drafts. (flyingrobots/parley#8)
- §2.3: cache eligibility is checked on both sides for declared secrets; a secret supplied to the
  current invocation or a cached receipt carrying `redacted` disqualifies replay; a program using
  undeclared credentials declares them or never short-circuits; matching `inv` alone never
  authorises skipping an effect or reusing an answer. This is amendment (1) on
  flyingrobots/parley#13; amendment (2), discoverable late redaction, lands with the lifecycle
  (flyingrobots/parley#15, #21).

- Spec `0.1.0` → `0.2.0`. `run` joins the envelope every line carries (§1.3), so a line read out
  of a shared stream or an interleaved terminal can be attributed without state.
  (flyingrobots/parley#6)
- `seq` is one counter per run across stdout, stderr and the receipt. A line mirrored to more
  than one stream is one event: copies MUST carry the same `seq`, `t` and `event`, MAY omit
  fields another copy carries, and MUST agree on every field they share, so `(run, seq)`
  identifies an event. The receipt head is no longer pinned to `0`. (flyingrobots/parley#7)
- §4.5 and §4.6 (as first merged in #25, since amended by the entry above): schema versions carry
  a compatibility promise; schemas are open everywhere except `_schema`; `_schema` and `$id` are
  identifiers, not URLs to fetch; the `1.0.0` schemas predate the rule. (flyingrobots/parley#8)
- §2.1: `session` is optional; a program MUST carry it when supplied and MUST NOT invent one.
- §3: the bootstrap line is the first line a run emits, on whichever stream, not only the first
  line of stdout. It is not itself mirrored into the receipt, whose first line is the head.
- `parley.error` `1.0.0` → `2.0.0`: `run` required, `seq` at least `1`, `_schema` pinned (now by
  `const` to the exact version; see the §4.5 entry above).
- `parley.receipt.head` `1.0.0` → `2.0.0`: `seq` at least `1`, `_schema` pinned (now by `const`
  to the exact version; see the §4.5 entry above).
- `parley.run.bootstrap` `1.0.0` → `1.1.0`: opened (top level and `paths`), `_schema` pinned
  (now by `const` to the exact version; see the §4.5 entry above).
- §5 gains a complete receipt-head example and §6's error example is now complete, so the
  example checker validates all three schemas.
- `parley.run.bootstrap` `1.1.0` → `1.1.1`: `paths.log` and `paths.error` are no longer
  described, since the protocol defines no such streams; `receipt` is the only defined path.
  Descriptions only; nothing previously valid is rejected. (flyingrobots/parley#18)
- §1.2a states what each kind of evidence establishes: a validated line has the declared shape, a
  digest identifies bytes, a receipt is what the producer reports, an independent check covers
  its stated procedure. The receipt is a record, not a proof; remedies are advice, effects are
  claims, observer and purpose are query context, and none grants or enforces permission. §9a and
  the README no longer call the shape "causal" or "replayable"; they say what §1.3 defines.
  (flyingrobots/parley#22)
- Normative keywords cite RFC 2119 and RFC 8174; §1.1's no-colour rule carries its keyword; §3
  says how `v` differs from `_schema.version`; example timestamps are in 2026.
  (flyingrobots/parley#18)

### Fixed

- **Retention is per tool** (flyingrobots/parley#75). `parley-emit` counted every `.jsonl` in a
  receipt directory, so a reader's receipts (one per read) took slots of a tool's count and the
  tool's next run deleted that many of its own, the history the reader came to read. `retain` now
  counts and expires only completed bundles whose head names this tool; another tool's receipts
  are never counted and never deleted, and a file whose first line is not a readable head is not
  this tool's and is left alone. The head is read first line only. The decision line now says "of
  this tool's receipts". The decision, the owner's on the issue: per tool, rather than a separate
  place for reads, so one loader call still finds everything. **Spec §5.1** gained a sentence
  saying so: a program's policy bounds the receipts it wrote and **MUST NOT** count or delete
  another program's. It reads as a clarification of what "a retention policy" meant, made inside
  the unreleased `0.2.0` entry, so **the spec version does not move** (AGENTS.md: a normative
  sentence changed before release is recorded in that entry, not versioned). Cost: one bounded
  read of each receipt's first line per run, up to a 1 MiB head, past which a file is read as
  unreadable and left alone.
- `parley-read`: under `what-changed`, a warning from a run that went on no longer outranks every
  result. The change-view promotion now holds the failure surface **of the runs that failed**, so a
  `warning` is promoted only with its run's failure and is otherwise placed by the view's own
  surface rule (§6.1). Before, a history of runs that warned filled a `what-changed` digest with
  warnings and named no result. `what-failed` keeps every warning on its surface.
  (flyingrobots/parley#76)
- The README bootstrap example emitted a top-level `receipt`; the schema requires
  `paths.receipt`. (flyingrobots/parley#5)
- The spec's introduction, §8's opening paragraph and §9's opening paragraph still said the
  history layer did not exist and the §9 reader was designed but not built. Both claims had gone
  stale: §8's writer side — the shared stream, its segments and retention, and the transform that
  projects a copy of it — has an implementation and tests in `packages/parley-emit`
  (flyingrobots/parley#3, flyingrobots/parley#57), and §9's query entry point and the ranking that
  orders a result by purpose have an implementation and tests in `packages/parley-read`
  (flyingrobots/parley#48, flyingrobots/parley#49). The three paragraphs are corrected to say so.
  Nothing else in either section changed: each still says it is informative and becomes normative
  only when an implementation and tests support its rules in full, which neither does yet —
  bounding an answer and its detail (flyingrobots/parley#50, flyingrobots/parley#51) remain
  design, and the reader optic as a whole (flyingrobots/parley#2) is still open. The root README's matching sentence is corrected the same
  way. **Decided: no, nothing moves to normative.** This is a documentation correction, not a
  promotion — the gap between "has an implementation and tests" and "normative" is deliberate
  (§4.5), and moving either section is a separate decision for a separate issue, should one ever
  be opened. **The spec version does not move**: no normative sentence changed, so `0.2.0` still
  names exactly the rules it always did. (flyingrobots/parley#65)

## [0.1.0] — 2026-11-22

### Added

- The parley v0.1 specification: JSON Lines by default, versioned per-message schemas,
  content-addressed invocation identity, the bootstrap line, durable receipts, structured errors,
  the optional shared history stream, and task-oriented reads.
- JSON Schemas for `parley.run.bootstrap`, `parley.error` and `parley.receipt.head`.

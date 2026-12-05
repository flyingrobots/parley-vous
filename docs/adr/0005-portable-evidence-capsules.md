# ADR 0005: Should Parley-vous export a chosen set of receipts as a portable evidence capsule?

Status: **accepted** by the owner on 2026-12-05: build later, high priority. Implementation: flyingrobots/parley-vous#438. This record is research; merging it does not build the capability.

## Contents

- [Recommendation](#recommendation)
- [The idea](#the-idea)
- [What exists today](#what-exists-today)
- [The sketch](#the-sketch)
- [Privacy: a capsule leaves the machine](#privacy-a-capsule-leaves-the-machine)
- [Protocol impact](#protocol-impact)
- [Options and cost](#options-and-cost)
- [Limits of this record](#limits-of-this-record)
- [The decision asked of the owner](#the-decision-asked-of-the-owner)
- [The owner's decision](#the-owners-decision)

## Recommendation

**Build it later, as a reader-side command, verbatim and whole runs only, with no protocol change.** A capsule is a directory laid out as a receipts location, holding whole run bundles copied byte for byte, the reader's own run that recorded the lens, the schema documents those records name, and a manifest of every file's SHA-256 whose own digest is the capsule's identity. The core reader can already load such a directory, so the receiver needs nothing new. Build it after the CLI (#138), and gate every export on an inventory the person confirms, because a receipt may hold file contents, absolute paths and prompts. Do not build after-the-fact narrowing (option B) unless a real request needs it: it is the only form that changes the protocol, and it is where the privacy risk concentrates.

The rest of this record gives the evidence for that recommendation, the sketch, the privacy rules, and the options with their estimated cost.

## The idea

The problem is that evidence stays on the machine that produced it. A receipt is written to `.parley-vous/receipts/<run>.jsonl` under the run's working directory, or to a state directory under the user's home (spec §5), and §5.2 keeps it out of git. A reviewer, an incident responder or a maintainer who receives a bug report cannot open a record by `(run, seq)` unless they have the files, and today the only way to hand them over is to copy files by hand and hope the sidecars came too. The issue asks for one content-addressed bundle that carries a chosen set of receipts, sidecars, schema snapshots and query lenses, to attach to a pull request, an incident report or a bug report (the owner's roadmap review, 2026-12-04, recorded in flyingrobots/parley-vous#380). ADR 0004's draft (flyingrobots/parley-vous#381, PR #411, not on `main`) leaves "how receipts reach a reviewer who is not on the machine" to this idea.

Table 1 names the people who would use a capsule and what each needs from it.

| User | What they receive a capsule for | What they need from it |
| --- | --- | --- |
| A pull request reviewer | The evidence behind a generated description (ADR 0004's draft) | To open each cited `(run, seq)` and see the run's outcome and replay ruling |
| An incident responder | What a set of tools did during an incident, across agents and sessions | Whole runs, in order, with nothing silently missing |
| A tool's maintainer, from a user's bug report | The failing run of their tool on someone else's machine | The run, its sidecars and the schema its records name, and confidence the user did not send more than they meant to |
| A later agent on another machine | Context that a previous session recorded | A lens that says what the selection left out |

_Table 1. The users of a capsule. The maintainer's row is the one that makes privacy the design's first constraint: the sender is not the person who reads it._

A capsule is worth building only if each of these readers can open it with the reader they already have, and if the sender can see exactly what leaves.

## What exists today

Most of what a capsule needs already exists on `main`: the bundle rule, the sidecar digests, the lens and the drill-down. What is missing is a command that runs outside the core's tests, and any rule for a copy of a run made after the fact. Table 2 gives the evidence, each row from a file opened for this record.

| Fact | Source |
| --- | --- |
| A receipt and its sidecars are one bundle: copied, retained and deleted together; a sidecar's `path` is relative to the receipt's directory and must not leave it, "the bundle moves as one" | spec §5, Sidecars (`spec/parley-vous-v0.3.md`); `schemas/parley-vous.sidecar.schema.json` (`source`, `path`, `bytes`, `sha256`) |
| A reader that finds a sidecar missing or its digest wrong treats the bundle as unavailable for replay; the core checks the digest, refuses a path that escapes the directory, and never reads a sidecar a second time | spec §5; `docs/topics/parley-read/core-bundles.md`, Sidecars; `docs/topics/parley-read/core-replay.md`, Table 1 (`sidecar.*` reasons) |
| A digest establishes the identity of the bytes digested, and a receipt establishes only what the producer reports it did | spec §1.2a |
| Every read records a `parley-vous.lens` in the reader's own receipt, naming the records by `(run, seq)`, one section per run, the asker (`cwd`, `task`, `tool`) and what it left out (`loss`) | `schemas/parley-vous.lens.schema.json`; `docs/topics/parley-read/core-digest.md`, "The read" step 8 |
| The drill-down opens records by `(run, seq)` in full, with each bundle's replay ruling, and is itself a recorded run | `docs/topics/parley-read/core-drilldown.md`; `crates/parley-vous-core/src/read/open.rs`; flyingrobots/parley-vous#292 (closed) |
| The core reader looks in `<cwd>/.parley-vous/receipts` and the state location for that `cwd`, plus any history segments the caller names, and takes `cwd` from the request when it states one | `docs/topics/parley-read/core-locate.md`, Table 1 |
| Only a history file can be a projection; the core does not treat a `history.transform` line in a receipt-location file as one | `docs/topics/parley-read/core-bundles.md`, Table 3 |
| A `history.transform` line is written by the run's own writer, takes a `seq` of the run's single counter, and is "stream only" | `schemas/parley-vous.history.transform.schema.json` (`description`, `seq`); spec §8 (informative) |
| Declared secrets are replaced with `[redacted]` before any copy is written; the head's `redacted`, `redaction` events and `end.redacted` say a receipt is partial; a redacted receipt is never replayed | spec §5.3; `schemas/parley-vous.receipt.head.schema.json` (`redacted`); `schemas/parley-vous.end.schema.json` (`redacted`); `docs/topics/parley-read/core-replay.md` (`receipt.redacted`) |
| A receipt may hold file contents, resolved paths and prompts; `paths.receipt` and `end.receipt` are absolute | spec §5.3, first paragraph; spec §5; `schemas/parley-vous.run.bootstrap.schema.json` (`paths.receipt`); `schemas/parley-vous.end.schema.json` (`receipt`) |
| A record that redaction would make invalid is withheld: no `seq`, written nowhere, an error naming the field in its place | spec §5.3, "Redaction and the declared schema" |
| The core has two history transforms that narrow the stream copy: `DeclaredProjection`, which needs the secret values, and `SuspectedSecrets`, which withholds a whole record when a body string matches a shape | `crates/parley-vous-core/src/write/history/declared.rs`; `crates/parley-vous-core/src/write/history/suspected.rs`; `crates/parley-vous-core/src/write/history/project.rs`, `WithholdCause` |
| Discovery is a run with a receipt, so a tool's `schema` lines are in a receipt when `--schema` or `--help` ran | spec §4.1, §4.2 |
| The protocol's schemas are drafts at `1.0.0`; nothing is released and `schemas/released/` does not exist | `README.md`, status note; `schemas/` on `main` |
| The native Rust adapter calls the core's read and drill-down; no other package does, and there is no CLI | `crates/parley-vous/src/adapter.rs` (`query`, `open`); `README.md`, Table 10 and status note; flyingrobots/parley-vous#138 (open) |

_Table 2. What a capsule would be built from. The pieces that make a verbatim capsule readable all exist; the missing piece is a command to make one._

So a capsule needs no new reading machinery, only a way to write one and a rule for what may go in it.

## The sketch

A capsule is a directory that the core can read as a working directory, plus a manifest that names every file by digest. Copying whole bundles byte for byte keeps every sidecar digest valid and every record's identity unchanged, so the receiver's reader reaches the same rulings the sender's did. Table 3 is the layout.

| Path in the capsule | Holds |
| --- | --- |
| `.parley-vous/receipts/<run>.jsonl` | Each selected run's receipt, byte for byte, and the reader's own run that recorded the lens or drill-down |
| `.parley-vous/receipts/<run>/<seq>.json` | Each sidecar those receipts name, byte for byte, at the path the `sidecar` event gives (spec §5) |
| `.parley-vous/.gitignore` | `*`, as spec §5.2 asks, so an unpacked capsule inside a repository is not committed by accident |
| `schemas/<id>/<version>.schema.json` | The schema document for each `(id, version)` the included records name, where the exporter has one |
| `capsule.json` | The manifest (Listing 1) |

_Table 3. The capsule's layout. Everything under `.parley-vous/` is what a receipts location already holds, so nothing in it is new to a reader._

The manifest is a tool's file, like the repository's `parley-vous.tooling.*` output, not a protocol message. Listing 1 shows its shape; no program writes it.

```json illustrative
{"capsule":"1","created":"2026-12-05T10:00:00Z","selection":{"lens":{"run":"01JD3KX0READ00000000000000","seq":5},"runs":["01JD3KQ8Z6V9X2M4N7P1R3T5W8"]},"runs":[{"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8","tool":"theme-book","named":[4,7],"redacted":true,"replay":{"unavailable":true,"reasons":["receipt.redacted"]}}],"files":[{"path":".parley-vous/receipts/01JD3KQ8Z6V9X2M4N7P1R3T5W8.jsonl","bytes":5120,"sha256":"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"},{"path":".parley-vous/receipts/01JD3KQ8Z6V9X2M4N7P1R3T5W8/7.json","bytes":2097152,"sha256":"3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855b"}],"schemas":{"missing":[{"id":"theme-book.count","version":"1.0.0"}]}}
```

_Listing 1. A capsule manifest (illustrative). The member names are proposals; the digests are placeholders. The capsule's identity is the SHA-256 of this file's bytes, so changing any listed file changes the identity._

Making a capsule takes five steps:

1. **Select.** The person names a lens (a `(run, seq)` of a read's `lens` record) or a list of runs. The exporter takes every run the lens's `runs` sections name, whole, plus the reader's own run that holds the lens. Selection is by run, never by record: §5 makes the bundle the unit, and a part of a run could lose its head or its `end`, so the receiver's replay ruling (`receipt.no_end`, `core-replay.md`) would differ from the sender's. The records the lens names are listed as `named`, so the receiver knows where to look first.
2. **Load and rule.** The exporter loads the selection through the core, as the drill-down does, and copies each bundle's replay ruling into the manifest. A sidecar that is not intact is not repaired or dropped: its `sidecar` event is copied as it is, and the ruling says why replay is unavailable.
3. **Collect schemas.** For each `(id, version)` the included records name, it copies the document from a discovery receipt (§4.1) it already holds, or from the protocol's `schemas/` for `parley-vous.*` pairs. It never runs a tool to discover one, because discovery is a run with effects of its own. A pair it has no document for is listed under `schemas.missing`. A draft protocol schema is marked draft, since a draft may change in place under Unreleased (spec §4.5, `AGENTS.md`).
4. **Show and confirm.** It prints the inventory (Table 4's rows) and writes nothing until the person confirms.
5. **Write and record.** It writes the files, the manifest last, and records the export as a run of its own on the sending machine: which runs, which files and the capsule's digest. Exporting is an act, as reading is (spec §9), and the local receipt is the sender's record of what left.

The receiver unpacks the capsule and reads it with `cwd` set to the capsule's directory. The core then finds the receipts in the repository location (`core-locate.md`, Table 1) and opens the named records with their rulings, unchanged. It also looks in the state location keyed by that directory, which is almost certainly empty; a reader option to skip it would be a library option, not protocol.

The sketch adds a file format and a command, and nothing the core reader does not already read.

## Privacy: a capsule leaves the machine

A capsule's risk is that it carries more than its sender meant to send, to someone the sender does not control. Declared secrets are already `[redacted]` in every copy (spec §5.3), so a verbatim capsule never holds more than the receipt does; but the declaration "is the floor, not the ceiling" (§5.3), and a receipt may hold file contents, resolved paths and prompts. The rules in Table 4 follow from not editing the evidence: the exporter may refuse, exclude or warn, and must say so, but it never changes a byte of a record.

| Risk | Rule for the exporter |
| --- | --- |
| Declared secrets | Already replaced before the receipt was written (§5.3). The capsule carries `[redacted]`, the head's `redacted`, every `redaction` event and `end.redacted` as they are, and the manifest repeats each run's redaction state. The exporter never tries to recover a value |
| Undeclared credentials | Run the shapes `SuspectedSecrets` already ships over every record and sidecar, as a check, not a transform. A match excludes the whole run and names it, with the location and never the value, as the writer's warnings do. Exporting a matching run anyway takes an explicit per-run override |
| Absolute paths, user names, host names | `paths.receipt`, `end.receipt`, `resolved.cwd` and the lens's `asker.cwd` are absolute (Table 2). The inventory lists each distinct path prefix, so the person sees their home directory before it leaves. A verbatim capsule cannot strip them; that needs option B |
| File contents, prompts, a read's free-text `note` | The inventory lists each run's tool, command, record count and byte size, and the largest records; the person confirms |
| Records the writer withheld | A record §5.3 withheld has no line and no `seq`; its error is in the receipt. The capsule carries that error as it is and adds nothing |
| A run known only from a projected history copy | Copy the projected segment, its `history.transform` line included, as a history segment the receiver names, never into the receipts location, so the core still reads it as a projection with its withheld `seq`s (`core-bundles.md`, History copies) |
| A sidecar path that leaves the bundle | Never read: the core already refuses it as `escapes_bundle` (`core-bundles.md`, Sidecars) |
| The capsule's own metadata | The manifest holds relative paths, digests and the replay rulings; no host name, user name or absolute path of the sender's beyond what the copied records already hold |

_Table 4. Privacy rules for a verbatim capsule. Each rule excludes or reports; none edits a record, because an edited record would no longer be the receipt the digest names._

The residual risk is that a verbatim capsule carries every path and every byte of content the selected runs recorded, and only the person's confirmation stands between that and the recipient.

## Protocol impact

**None for the recommended option.** A verbatim capsule is packaging, in the sense the repository already uses for the schema bundle (`AGENTS.md`, "Generated schemas"): it copies records and adds no record, and its manifest is a tool's file, not a message. The receiver's reader needs no new rule, because the capsule is a receipts location (Table 3).

**Option B would need a protocol change.** A narrowed copy made after the run cannot use `parley-vous.history.transform`: that line is written by the run's own writer at a `seq` of the run's single counter, and it is stream only (Table 2). An exporter that added one would write a line into someone else's run. The smallest change found is a new draft message, for example `parley-vous.capsule` at `1.0.0`, written by the exporter's own run, plus a paragraph in §8 saying that a copy of a run held in a capsule and named by such a record is a projection, read as §8's projected copies are. Listing 2 shows its shape; the name and every member are proposals, not checked against the SDL generator's naming rules.

```jsonl illustrative
{"event":"capsule","t":1795326412500,"seq":4,"run":"01JD3KX9EXPORT000000000000","capsule":"5d41402abc4b2a76b9719d911017c592d41402abc4b2a76b9719d911017c592","runs":[{"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8","copy":"projected","transform":{"name":"stripPaths","sha256":"2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae"},"withheld":[3]}],"_schema":{"id":"parley-vous.capsule","version":"1.0.0"}}
```

_Listing 2. A record option B would add (illustrative; no schema exists, so the example checker parses it and does not validate it). It names the transform that narrowed each run and the `seq`s it withheld, so a reader cannot mistake the copy for the receipt._

Because nothing is released, option B would be a draft addition under Unreleased today (spec §4.5); after the first release (#224) it would be a new message and a new minor of the specification.

## Options and cost

Three options are open, and they differ mainly in whether the capsule may change what it carries. Costs are estimates from the size of comparable tasks, not measurements.

| Option | What | For | Against | Cost (estimate) |
| --- | --- | --- | --- | --- |
| A: verbatim capsule, later (**recommended**) | A `capsule` command in the CLI (#138): select by lens or runs, load through the core, run the suspected-secret check, show the inventory, write Table 3's layout and record the export | No protocol change; the receiver's reader works unchanged; every digest still holds | Ships every path and byte the runs recorded; the only filter is exclusion | One task of six to ten hours after #138, most of it the inventory and the privacy gate; a pack format (`tar`) adds a little |
| B: narrowed capsule | As A, plus after-the-fact transforms that strip paths or fields, recorded by a new `parley-vous.capsule` message | Can remove a home directory or a prompt and still send the run | A new message, a §8 rule and reader support; a narrowed copy is no longer the receipt, so its sidecar and record digests no longer match the sender's | Three or four tasks: the spec and SDL change, the core reader's projection rule for capsules, the exporter's transforms, and the tests for each refusal |
| C: don't build | People copy a receipt and its sidecar directory by hand | Nothing to maintain | No manifest, so a missing sidecar is found only on reading; no inventory, so nothing stops a path or prompt leaving; no record of what left | Nothing |

_Table 5. The options. A is the smallest thing that makes evidence portable without growing the protocol; B is the only one that changes it._

Option A can also be built on the native Rust adapter, which already calls the core's read and drill-down (Table 2), if the owner wants it before the CLI; the CLI is the natural home because a capsule is made by a person at a terminal.

## Limits of this record

This record is a design, not a prototype, and several things it relies on were not checked.

- No capsule was built, and no capsule was read back through the core; that the core reads Table 3's layout with `cwd` set to the capsule rests on `core-locate.md`, not on a run.
- The size limits of GitHub attachments and of issue trackers were not checked; a run with large sidecars may not fit, and the sketch does not split a capsule.
- Whether `SuspectedSecrets`' shipped shapes catch the credentials real tools leak was not measured; the check is only as good as its shapes (`suspected.rs`).
- Authenticity is out of scope: a capsule's digest says the files are the ones listed, not who made them or that the runs happened (spec §1.2a). Independent receipt attestation (#385, research PR #417) is that question, and was not read for this record.
- The manifest's member names, the `parley-vous.capsule` message and its members are proposals.
- ADR 0004 is cited from its draft (PR #411), which is not on `main`.

These gaps are small for a decision between A and C, and larger for B, which would need its own design pass.

## The decision asked of the owner

Choose one:

- **Build A later:** file a task for a verbatim `capsule` command, blocked by the CLI (#138), with Table 4 as its privacy contract.
- **Build A now, on the Rust adapter:** file the same task unblocked, and move it to the CLI when that lands.
- **Build B:** file a spec task for the `parley-vous.capsule` message and the §8 rule first, then the exporter (not recommended: see Table 5).
- **Don't build:** close #380.

## The owner's decision

Ruled 2026-12-05: **build later, high priority**. The capability is built in flyingrobots/parley-vous#438, under these constraints:

- Preserve the exact bytes of the evidence, schema identities, sidecars and query lenses.
- The manifest identifies the contents; it does not certify that their claims are true.
- Exporting is a disclosure boundary: an explicit inventory, no unrelated history, and no treating historical redaction as proof that a bundle holds nothing sensitive.
- No automatic upload. A possible Keep integration later, never a mandatory dependency.

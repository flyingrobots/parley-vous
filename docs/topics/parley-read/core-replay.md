# The core's reader: the replay ruling

The Rust core says, for each bundle, whether anything about it rules replay out, and with each opened record says what its bundle says. This page is the reference for slice 5 of flyingrobots/parley-vous#223. The rules are spec §2.3, §5.3 and §5.4: replay needs the records it needs, intact sidecars, a successful outcome, a receipt that does not carry `redacted`, and eligibility for the invocation at hand; termination alone is none of those.

## What a bundle says

`Bundle::terminated`, `Bundle::status`, `Bundle::redacted` and `Bundle::replay` are put on every bundle by `load_receipts`, and `Bundle::ruling()` copies them as one `Ruling`. `replay.unavailable` is true when something rules replay out, and `replay.reasons` names each thing once, in the order found: the sidecars in the order of their events, then the end, the status, the redaction, then the lines and files missing.

| Reason (`ReplayReason::as_str`) | When | Rule |
| --- | --- | --- |
| `sidecar.missing`, `sidecar.digest_mismatch`, `sidecar.bytes_mismatch`, `sidecar.escapes_bundle`, `sidecar.unparseable`, `sidecar.unreadable`, `sidecar.wrong_record` | A `sidecar` event whose file is not an intact one | §5: a missing sidecar or a digest mismatch makes the bundle unavailable for replay; the others leave the record it holds not restored |
| `sidecar.unchecked` | The load ran with sidecar resolution off, or a `sidecar` event that is a record of the bundle has no integrity result (a projection can carry one the whole copies do not) | §5.4: replay requires intact sidecars, and nothing established that they are |
| `receipt.no_end` | No newline-terminated `end` | §5.4: nothing establishes termination |
| `end.multiple` | More than one `end` record | §3.3, §5.4: the termination is not one event |
| `end.status_nonzero` | An `end` whose `status` is not exactly the number zero | §5.4: replay requires a successful outcome |
| `receipt.redacted` | The head carries `redacted`, a `redaction` event exists, or `end.redacted` is true | §5.3, §3.3: a reader must not replay from a receipt that carries `redacted` |
| `end.unverified` | The `end` was not validated against its schema: no schema reference, an unknown version, an undecided keyword, or validation off | Nothing positive was shown about the outcome |
| `end.not_last` | A record has a higher `seq` than the `end`; a record every copy of which is the opening `history.transform` line of its own projected file (the first one, at its line: a second identical line in the same file is an ordinary copy) (`LoadedRecord::opener_only`, carried by the loader) is not one; one ordinary copy anywhere, a transform line in a receipt, or a second one in a history file makes it one | §3.3: nothing follows `end` |
| `end.redaction_unstated` | The `end` does not state `redacted: false`: absent, `null` or not a boolean | §2.3: replay is cleared by what the receipt states, not by what it leaves out |
| `record.invalid` | The `end` does not hold its schema | The end is the evidence of the outcome; one that is malformed is not positive evidence |
| `copies.disagree`, `copies.projected_disagree` | Two copies of one event differ | §1.3: the reader does not know what the record says |
| `line.quarantined`, `line.no_envelope`, `line.unterminated` | A line of the run was quarantined, had no envelope, or was an unterminated fragment | §5.4: a line is missing from the run's sequence (the fold refusals) |
| `line.beyond_reader_limit` | A line of the run was held back (too deep, a lone surrogate, a reserved key) | §5.4: the records replay needs are not all here |
| `receipt.unreadable` | A receipt file named for the run could not be read, whatever other copy of the run is whole | §5.4: the same |

_Table 1. The reasons. The one principle: replay is cleared only by positive, unambiguous evidence (exactly one `end`, the last record, validated against its schema, that states the number zero and `redacted: false`; every sidecar intact; no copy in conflict; no line missing from the run), and anything missing, malformed, conflicting or unattributable blocks it with a named reason. `replay.unavailable: false` means only that nothing in the bundle rules replay out: eligibility under §2.3 and §5.3 for the invocation at hand (a declared secret supplied, a different `inv`) is the caller's to decide._

The status is decided by its exact value: every spelling of zero is success; a status beyond 2^53-1 is a status other than zero, and `Bundle::status`, which holds only a plain integer in range, is `None` for it.

Only a protocol `end` terminates a run or states its status and redaction (the same predicate as the fold's, `identity.rs`); a claim of redaction on a head, an `end` or a `redaction` event blocks by event token, whoever's the record.

## A run known only by a held-back line

A run whose only line in a file is held back has no bundle: there is no record to hold. `Load::replay_of(run)` answers for it all the same, `unavailable` with `line.beyond_reader_limit`, so a load never lets such a run look replayable, and `None` for a run the load knows nothing of. `Load::lookup` finds its line by `(run, seq)` (`SeqNotFound` with the defect, or with none for a `seq` the line does not name: never `RunNotFound` for a run it holds back).

## Opening a record

`Load::lookup(run, seq)` gives one record with its bundle's ruling, whatever the ruling says: the `error` of a failed run is often the record a reader most needs, and refusing to show it because the run cannot be replayed would confuse two questions.

| Answer | When |
| --- | --- |
| `Opened { record, ruling }` | The bundle holds the record, including one restored from an intact sidecar |
| `SidecarUnavailable { sidecar, ruling }` | The record is the one a sidecar that is not intact was to hold: the answer carries what was found of the file |
| `SeqNotFound { held_back }` | The run has no such record; `held_back` is the line this reader held back at that `seq`, when there is one |
| `RunNotFound` | No bundle of that run, and no held-back line names it |

_Table 2. The answers. The drill-down's budget, its recording and its ordering of several ids are in `core-drilldown.md`._

## Where the core is not the TypeScript reader

| Case | TypeScript reader | Core | Why |
| --- | --- | --- | --- |
| An `end` whose `status` is a string, `null` or absent | No reason: `status` is `null` and only an integer other than zero rules replay out | `end.status_nonzero` | §5.4 asks for a successful outcome, and only the number zero is one. The core never claims more than the receipt says |
| A receipt file that could not be read, with the run whole in another copy | No reason | `receipt.unreadable` | Lines of the run are missing from what was read |
| The held-back line's code | `line.number_unrepresentable` | `line.beyond_reader_limit` | The core holds every number; it holds a line back for its own limits (core-lines.md) |
| `sidecar.number_unrepresentable`, RD-122 | The sidecar is not restored | None: the core holds the number, so the sidecar is intact | core-validate.md |
| A run known only by a held-back line | A bundle with no records | No bundle, `Load::replay_of` and `Load::lookup` answer | A bundle holds records; one with none says nothing |

_Table 3. Differences from the TypeScript reader._

## Rows

| Row | Test (`crates/parley-vous-core/tests/read_replay.rs`) |
| --- | --- |
| RD-8b | `rd_8b_…`: sidecars off, `Unchecked`, no record restored, no defect, `sidecar.unchecked` |
| RD-9a, RD-9b, RD-9c | `rd_9a_…`, `rd_9b_…`, `rd_9c_…` |
| RD-9d, RD-9e, RD-9f | `rd_9d_…`, `rd_9e_…` (each of the three ways), `rd_9f_…` (every non-zero spelling and a status beyond 2^53-1) |
| RD-9g | `rd_9g_…` |
| RD-32b | `rd_32b_…`: a no-end bundle and a status 2 one both open, each carrying its reason |
| RD-122c (the half that is not a number) | `rd_122c_…`: a broken sidecar answers `SidecarUnavailable` with the ruling; the other half is not applicable |
| RD-126a to RD-126c, #197 | `rd_126a_…`, `rd_126c_…` (three runs in a segment, one with no bundle), `flyingrobots_parley_vous_197_…` (a nameless held-back line rules out every run of its file) |

_Table 4. Evidence, row by row._

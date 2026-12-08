# The core's reader: retention of its own receipts

Every read and every drill-down the Rust core makes is a recorded run with a receipt of its own. By default, each one keeps only the newest 100 receipts of its reader's reads, deleting the oldest through the core's retention. It never touches a tool's receipt, and it never deletes while another read is in flight. This page is the reference for flyingrobots/parley-vous#435, under the owner's ruling of 2026-12-05: reads stay recorded acts, but observing the history no longer grows it without bound. The code is `crates/parley-vous-core/src/read/retention.rs`, and the engine is the writer's (`crates/parley-vous-core/src/write/retain.rs`, rules 1 to 15). The tests are `crates/parley-vous-core/tests/read_retention.rs`.

## The policy: `ReaderRetention`

A caller sets the policy on `QueryOptions::retention`, and both `query_receipts` and `open_records` apply it. There are two policies, listed in Table 1.

| Policy | What a read does | What its head declares |
| --- | --- | --- |
| `ReaderRetention::KeepLast(n)`, by default `n` = `DEFAULT_READ_RECEIPTS_KEPT` (100) | Keeps the newest `n` receipts of this reader's reads in the receipt directory it writes to, its own included, and deletes the oldest of the rest | `{"op": "delete", "scope": "<receipt directory>/"}` among its bookkeeping, beside `create` and `append` (spec §4.3) |
| `ReaderRetention::KeepAll` | Deletes nothing, and makes no pass | No `delete` |

_Table 1. The two policies. A read declares a deletion before it can perform one, and a read that keeps everything declares none._

The policy belongs to the reader, so it bounds only that reader's evidence. Spec §5.1 already counts a reader's record of a read as a receipt of the reading program.

## What counts: only this reader's recorded reads

A pass counts and deletes a receipt only when its head is this reader's and is a recorded read. "This reader's" means `tool` is `QueryOptions::reader`'s name. "A recorded read" (`read::is_recorded_read`) means `argv` is exactly the program and the command, and `resolved.command` is that same command, `read` or `open`. Table 2 shows what that leaves out.

| Receipt in the directory | Counted or deleted? |
| --- | --- |
| A read or drill-down of this reader | Yes, oldest first by the core's order (modification time, then name) |
| A tool's receipt, of any age | Never |
| A read of another reader (another `tool`) | Never |
| A run of the reader's own program that is not a read (`--help`, discovery) | Never |
| A head too long for retention to keep whole (only its leading members are read) | Never: it cannot be shown to be a read |

_Table 2. Which receipts a reader's pass counts. Known failure mode guarded: deleting a tool's receipt._

Everything else is the core retention's own rules: only beneath the directory held open since placement, under the retention lock, each bundle moved to a quarantine name, checked, and only then deleted, and nothing on a host that cannot hold the directory open. On such a host, the read records `retention: not performed` instead.

## When it runs, and the consistency boundary

A pass must never delete records beneath a read that is still evaluating them. Two orderings guarantee that, and between them they cover every way a read and a pass can overlap.

1. **A read's own pass runs after its answer.** In `query_receipts`, the pass runs once the digest and the step that says what it named are written, just before `end`. In `open_records`, it runs once the outcomes and their step are written. The read's own load is complete by then, so its own pass cannot affect it. A read that declines on its budget, or fails, makes no pass.
2. **A pass defers to every other read in flight.** A read lists the receipt directory and then reads what it listed, so a pass that deleted in between would take records from under it. A pass therefore looks for a read in flight in the directory: a receipt whose head is a recorded read of any reader, other than the pass's own, that is not complete and was modified within the last 24 hours by the filesystem's clock. It looks at the decision and again under the quarantine name just before each deletion. When it finds one, it deletes nothing more, gives back anything it set aside under its own name, and records `retention: deferred`, naming the reads in `detail.active`. The next read's pass tries again.
3. **A read finds what a pass set aside.** A pass can set a receipt aside after a read listed it and before the read opened it. The read then finds the name gone (`NotFound`) and reads it under its quarantine name (`.retention-<token>-<stem>.held`, beside it). If the pass has given it back meanwhile, the read reads it once more under its own name (`read::read_receipt_file`). Only a receipt the pass actually deleted stays missing, and a pass deletes nothing while that read is in flight.

A read that crashed and has gone unmodified for more than 24 hours is not in flight. This is the same grace period the writer gives an incomplete receipt, so a crashed read cannot disable retention forever. A tool's run in flight is not a read and lists nothing, so it never defers a pass. The core retention's threat model applies unchanged: it defends against cooperating programs, not against a same-user actor that swaps files between system calls.

## Never silently: the step, and expired evidence

Every deletion is recorded by the read that made it, so an expired read leaves evidence that it expired. A pass that deletes writes the core retention's step, `retention: deleted N receipt bundle(s)`, with `detail.scope` set to `reads`, `detail.count` the policy, `detail.counted` this reader's read receipts, and `detail.receipts` naming each receipt deleted. The other outcomes (`deferred`, `not performed`, `stopped`) carry `detail.scope` too.

A drill-down whose id names a run no receipt holds reads those steps from its load before it answers `run_not_found`. Table 3 shows the three answers.

| What the load's reader-retention steps say | The `run_not_found` problem |
| --- | --- |
| A step names `<run>.jsonl` among the receipts it deleted | The run expired: reader retention deleted it, as the receipt of read `<deleting run>` records; its evidence is unavailable, not missing |
| No step names it, but some step deleted a read up to a later run (run ids order by time, §2.1) | No receipt holds the run, and it may have expired: the read that deleted it may have expired in its turn |
| Neither | The plain answer: no receipt, nor any segment read, holds the run |

_Table 3. How a drill-down reports a run it cannot find. An expired read is unavailable evidence, never silently missing._

The outcome stays `run_not_found` in every case, and only the problem and the remedy change. No message schema changes: a `receipt.step`'s `detail` is the writer's own, and no schema constrains it.

## Differences from the TypeScript reader

The TypeScript reader (`packages/parley-vous/src/read`) still states `NO_RETENTION` and deletes nothing ([README](README.md), "A read never expires the history it reads"). Bringing it into line is separate work. Its rationale, that a read must not expire the history it was asked about, still holds here: a reader's pass deletes only receipts of its own reads, never the history a read is about.

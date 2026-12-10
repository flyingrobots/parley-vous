# OG-06, the unreadable-receipt fixture: the record of its run

The fixture (`fixture.json`) was written by hand from contracts Table 3 and Tables 3a-i to 3a-iii and committed before either reader was run against it (commit `5bbb448b`). This record is what the two readers did with it. No result was required in advance (ruled 2026-12-09, row 2 of Table T1-1 in `docs/rfc/0001-t1-live-issue-reconciliation.md`).

## The run

- **Reader code:** `origin/main` at `e540b3217ae5bfba3bd0b7ad5826879e1b471ee4`, later than flyingrobots/parley-vous#534 (merged at `6a0a5acb`). The run was made on the branch of flyingrobots/parley-vous#558, whose diff against that commit touches no file under `packages/` or `crates/` and neither lock file, so the readers run are that commit's.
- **Command:** `bun run conformance`, with `PARLEY_VOUS_CLI` naming `target/debug/parley-vous` built by `cargo build -p parley-vous --bin parley-vous`. Bun 1.4.3, rustc 1.100.1, macOS, as a user whose file modes are enforced.
- **TypeScript reader:** `queryReceipts` of `packages/parley-vous/src/read/query.ts`, in process.
- **Rust reader:** the `parley-vous query` command, a thin front over the core's read.
- **Raw output:** `observed-e540b321.jsonl` beside this file holds every line the runner printed for OG-06, the lens each reader wrote included. The store's temporary path is written `<store>`.

Both readers saw the store as the fixture intends: the readable receipt's two records are named in the lens, and the other receipt was refused at open, as the warning on each read's own run reports (`read.source_unreadable`).

## Member by member

| Member | Expected (by hand, from the tables) | TypeScript reader | Rust reader |
| --- | --- | --- | --- |
| `coverage.scope` | `window` | absent | absent |
| `coverage.basis` | `listing` | absent | absent |
| `coverage.inventory` | `established` | absent | absent |
| `loss.by` | one entry: `unavailable`, unit `receipt`, `exact`, count `1` | absent | absent |
| `coverage.examined` | `partial` | absent | absent |
| `loss.bound` | `count_only` | `count-only`: differs | `count-only`: differs |

The fixture fails in both readers. Its state in the index is `failing`, computed by the runner.

## What #534 already corrected

These hold at `e540b321` in both readers, and are what flyingrobots/parley-vous#534 changed:

- The lens no longer says `loss.bound: none` over an unreadable receipt: both write `count-only`, with `excluded: 0` and `folded: 0`.
- The read warns on its own run: one `warning` with code `read.source_unreadable` in each reader.

#534's regression tests stay as they are, and this change touches neither: `crates/parley-vous-core/tests/read_unreadable_loss.rs` and the test "an unreadable receipt in scope makes the digest count-only and the read warns" in `packages/parley-vous/test/read/parley-read.test.ts`.

## What F1, F2 and F12 still require

None of these is met by either reader at `e540b321`, and none is #534's:

- **The typed `loss.by` entry (F12, F1).** The unreadable receipt must reach the ledger as `unavailable`, unit `receipt`, exact count 1 (contracts Table 3, row 1). Neither lens has `loss.by`.
- **`coverage` as the tables give (F1, F2).** `inventory: established` and `examined: partial` (Tables 3a-i and 3a-ii), stated with `scope: window` and `basis: listing`. Neither lens has `coverage`.
- **`loss.bound` in the new closed set (F1).** `count_only` (Table 3a-iii). Both readers emitted `count-only` at `e540b321`, the spelling of the draft `parley-vous.lens` 1.0.0, whose set is `none` and `count-only`. That schema is a draft under Unreleased and has never been released, so the contracts change it in place (contracts Table 2: "Draft edit in place: no `parley-vous.lens` is released") to `none_in_scope`, `count_only` and `unknown`; the change freezes nothing and breaks no released schema. `count-only` names the same posture under the draft's old name, and the fixture compares the contract's value exactly, so it is recorded as differing.

T4a (flyingrobots/parley-vous#564) gives the lens these members in the schema, and T8a1 (flyingrobots/parley-vous#582), the owner of OG-06, makes this fixture pass in both readers.

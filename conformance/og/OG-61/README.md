# OG-61: Coverage claim coordinates and rendering

Conformance fixtures for RFC 0001 ruling U4 ("`whole` is listing-relative"), gate row F2, owned by task T8c4 (`flyingrobots/parley-vous#589`).

## Fixtures

| Directory | Scenario | Expected `coverage` / `evidence` / `loss` / `validation` |
| --- | --- | --- |
| `clean-unvalidated-zero/` | Clean readable receipt within budget; all protocol records validated | `scope=window`, `basis=listing`, `inventory=established`, `examined=whole`, `stable=unknown`, `loss.bound=none_in_scope`, `validation.unvalidated=0` |
| `clean-unvalidated-nonzero/` | Clean readable receipt within budget; one `parley-vous.warning` 99.0.0 record left partial | `scope=window`, `basis=listing`, `inventory=established`, `examined=whole`, `stable=unknown`, `loss.bound=none_in_scope`, `validation.unvalidated=1` |

## Inventory of carrying components and renderers

Every shipped component that carries `coverage.examined` or `loss.bound` onward, or renders a `parley-vous.lens` record in human prose:

| Component | Path | Role | U4 coordinates carried or rendered |
| --- | --- | --- | --- |
| `parley-vous.lens` record (`build_lens` / `Digested`) | `crates/parley-vous-core/src/read/lens.rs` | Authoritative lens result | Full `coverage`, `evidence`, `window`, `authority`, `validation`, `loss` |
| Read tally step (`record_tally`) | `crates/parley-vous-core/src/read/reply.rs` | Receipt `receipt.step` summarizing `loss_bound` | `coverage` (`scope`, `basis`, `inventory`, `examined`), `evidence` (`stable`, `sources`), `window` (`axis`, `from`, `to`), `authority`, `validation.unvalidated` (when `!= 0`) |
| `ConsumerReading` (`consumer_reading`) | `crates/parley-vous-core/src/read/accounting.rs` | Public consumer-reading API result | `scope`, `basis`, `inventory`, `examined`, `bound`, `stable`, `sources`, `window`, `authority`, `unvalidated` (`Some(n)` when `!= 0`) |
| CLI `--human` lens renderer (`render_lens`) | `crates/parley-vous/src/bin/parley-vous/human.rs` | Human prose for `parley-vous query --human` | `window.axis` + bounds, `coverage` with `scope`/`basis`/`inventory`/`examined`/`stable`/`sources` and listing-relative + snapshot-limitation prose, `validation.unvalidated` when `!= 0`, `authority`, `loss` with `scope` and `basis` |
| Core `OutputMode::prose()` lens renderer (`default_prose`) | `crates/parley-vous-core/src/write/human.rs` | Core built-in prose fallback for `lens` records | Same U4 coordinates and wording as CLI `render_lens` |

## U4 rendering obligations

- A rendering of `whole` under `listing` with `stable: unknown` states that every enumerated record was examined and that a stable snapshot was not established.
- Where `validation.unvalidated` is not `0`, the rendering states how many records were not validated.
- No rendering states that the complete history was examined.
- No rendering presents `none_in_scope` as "nothing lost" without its `scope` and `basis`.

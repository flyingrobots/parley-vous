# Delta note after head advance

Historical full examination: `bd6e8e480a8ac4806fbe2afe1b9a5d8d5478dbd8`.
Current head at issue: `338debe6c6eacec03debf0c58184502c01cd5136`.
Method: ancestor delta. `git diff bd6e8e48..338debe6` changed CHANGELOG.md, command CLI files, `cli_human.rs`, and `core-cli.md`. It did not change `crates/parley-vous/src/host_context/`, `tests/host_context.rs`, `conformance/og/OG-51/`, `docs/topics/parley-read/host-context.md`, or `scripts/og-51-host-context.test.ts`.

Re-executed at `338debe6`: `cargo test -p parley-vous --test host_context --all-features --locked` — 5 passed.
Re-read: command `main.rs` still does not import `host_context`. `core-cli.md` still says wiring is #581.

F-1 and F-2 remain. Verdict remains CHANGES_REQUIRED.

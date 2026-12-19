# Evidence manifest

Repository: `flyingrobots/parley-vous`. Pull request 673. Examined head `23fa942b4d4c46e5934dce72ea43b0e3509ecd9d`. Base and merge-base `0507d440ae680ef42aba9169544f0288f15a2a97`. Current `main` at seal: `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb`. Worktree `$TMPDIR/…` was clean. `.bakerstreetrc` was absent. Review basis: FULL, round 1.

Retrieval of pull-request and issue snapshots: 2026-12-19T09:26:18Z.

| ID | Locator | Saved path | Digest | Bytes |
| --- | --- | --- | --- | --- |
| E-1 | PR diff | `evidence/pr.diff` | `3a9d8349229e21d5d6bb001b001fbdda42a267dfc5483da9c931ba8862665390` | 8317 |
| E-2 | `locate.rs` at head | `evidence/tree/crates/parley-vous-core/src/read/locate.rs` | `2e370af4ee2a610db287fddcdb56e206a466eac58caac79dbb4cdbbf36a30b02` | 15375 |
| E-3 | `read_locate.rs` at head | `evidence/tree/crates/parley-vous-core/tests/read_locate.rs` | `fc4aa08668197ddf407517b9834fa80997900572418304d8295cb0f74273e8e9` | 33570 |
| E-4 | `core-locate.md` at head | `evidence/tree/docs/topics/parley-read/core-locate.md` | `19546f4aba06730c7db08a211fee1b54def55a43ffba0788b8b68078bdf3d5fc` | 10879 |
| E-5 | `identity.json` at head | `evidence/tree/packages/parley-vous/core/identity.json` | `6c78107e8e51bcf35eda3abf41c185d812c8b0d09e08a9632ca28848b5639028` | 284 |
| E-6 | CI Wasm SHA-256 | `evidence/holmes/wasm-sha256.txt` | `216a2273dcf0751343795cc414b1fc84dd9cc884e43d822622d59930f94f4057` | 130 |
| E-7 | diagnostic test, head | `evidence/moriarty/head-diagnostic.stdout` | `837dd22c9e48705b68b0cbe32384ed990e5bb66e09c678ca573c727881803061` | 197 |
| E-8 | diagnostic test, red commit | `evidence/moriarty/red-diagnostic.stderr` | `a85d55632a80087992ef5a22f96cf3fb60616af2e57f8ac7be2f080d5309b1c8` | 1545 |
| E-9 | mutant patch | `evidence/moriarty/restore-old-diagnostic.diff` | `f951e23dadce6ca514c06c8e817ef2bb4ff2cbf7386021067d6d038c3011602a` | 719 |
| E-10 | independent diagnostic probe | `evidence/moriarty/probe-diag.stderr` | `99dc1c98e1bda20578c1f379fe30addf730589bfd6a9bdae8b71cf29ea312199` | 2807 |

Runtime observed: `cargo 1.100.1`, `rustc 1.100.1`, matching `rust-toolchain.toml`. Local Python used for Baker Street scripts: 3.13. Default `python3` on this host is 3.9.6 and cannot run `prepare_header`.

The Wasm module itself was hashed and not archived. Scratch source copies and Cargo target directories stay out of the evidence branch.

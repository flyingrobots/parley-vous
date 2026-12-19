# Identity conformance corpus (`receipt-bytes/1`, `artifact-bytes/1`, `evidence-set/1`)

This directory holds the hand-written normative test vectors and three independent test oracles for the evidence identity encodings specified in [spec §2.4 and §2.5](../../spec/parley-vous-v0.3.md#24-evidence-identities-receipt-artifact-and-evidence-set) (RFC 0001 task `T15a`, `flyingrobots/parley-vous#561`, gate rows `F2`, `F5`, and `F6` under [ADR 0010](../../docs/adr/0010-observer-geometry-compatibility.md)). Every vector file and expected value was written by hand from the specification and contracts before any oracle was written, and never generated from any implementation.

## Layout

| Path | What it holds |
| --- | --- |
| `files/` | 39 raw byte receipt and artifact fixtures, including exact binary sequences (`0xFF`, UTF-8 BOM `EF BB BF`, CRLF, literal `\u0041` and `\ud800`, 200-level nesting, `1e400`, an 8,976-byte valid `end`, and repeated grammar-read members on raw lines) |
| `receipt-vectors.jsonl` | 39 hand-written vectors covering contracts Table 7, every row of Table 7a (rows 1–11), Table 10 (V1a–V1c, V2a–V2b), repeated grammar-read members, byte-level JSON inputs, M2 schema-catalog independence, OG-14 tampered receipts, OG-24 copies, and preserved receipt identities for unusable sidecar records |
| `manifest-vectors.jsonl` | 26 hand-written vectors covering round-2 rebuilt V3–V5, rule 4 string escaping (control chars, quotes/backslashes, unpaired surrogate), rule 5 astral UTF-8 sorting, rule 6 duplicates and conflicts, source-keyed membership, non-UTF-8 units, unopened inventory units, failed sidecars with `receipt_unit`, and unusable sidecar `path` rules (Table 3 and Table 3d row 3) |
| `oracles/oracle.sh` | Hand-built Bash oracle (Bash 3.2+ compatible) using only `printf`, `shasum`, `cat`, and Bash builtins; stays in the corpus permanently |
| `oracles/oracle.ts` | Independent TypeScript test oracle (iterative byte-level RFC 8259 scanner and manifest encoder); test construction only, not production code |
| `oracles/oracle.py` | Independent Python 3.9+ test oracle (iterative byte-level RFC 8259 scanner and manifest encoder); test construction only, not production code |

_Table 1. Contents of `conformance/identity/`. The vectors are the single source of truth; the three oracles verify them independently from the specification._

## Round 1 versus Round 2 for V3–V5

In `docs/rfc/0001-contracts.md` Table 10, `V1a`, `V1b`, `V1c`, `V2a`, and `V2b` are unchanged and match `files/r1.jsonl` (682 bytes) and `files/r1-cut.jsonl` (681 bytes) byte for byte. `V3`, `V4`, and `V5` in that table recorded round-1 manifests whose entries lacked `source` and `unit`. Round-2 membership added `source` and `unit` (and `sources[].key`) to every entry, so `manifest-vectors.jsonl` rebuilds `V3`, `V4`, and `V5` (`v3-m1-round2`, `v4-m2-round2`, `v5-m3-astral-order-round2`) for the round-2 manifest shape.

## Oracle CLI contract

Each oracle supports the same read-only CLI and prints JSON Lines on stdout (one object per vector in file order):

```sh
conformance/identity/oracles/oracle.sh receipts [--catalog default|with-9.9.9]
conformance/identity/oracles/oracle.sh manifests

bun run conformance/identity/oracles/oracle.ts receipts [--catalog default|with-9.9.9] [--max-depth N] [--no-unbounded-numbers] [--no-lone-surrogates]
bun run conformance/identity/oracles/oracle.ts manifests

python3 conformance/identity/oracles/oracle.py receipts [--catalog default|with-9.9.9] [--max-depth N] [--no-unbounded-numbers] [--no-lone-surrogates]
python3 conformance/identity/oracles/oracle.py manifests
```

_Listing 1. Oracle invocations checked by `scripts/identity-vectors.test.ts`._

- `receipts` reports `oracle`, `name`, `bytes`, `raw_sha256`, `artifact_bytes_1`, `framing` (`framed`, `not_framed`, or `undecided`), `failed_step` (`1`–`5` or `null`), `receipt_bytes_1`, `structural_validity` (`valid`, `invalid`, `partial`, or `undecided`), and `reuse_eligible`.
- `manifests` reports `oracle`, `name`, `built`, `reason`, `manifest_bytes`, `evidence_set_1_hex`, `lens_identity_disclosing`, `lens_identity_withholding`, and `receipt_bytes_1` when a receipt file is referenced.
- Passing `--catalog with-9.9.9` demonstrates `M2` schema-catalog independence on `og45-unknown-version-m2`: framing and `receipt-bytes/1` stay identical across catalogs while structural validity and reuse eligibility diverge.
- Passing `--max-depth 127`, `--no-unbounded-numbers`, or `--no-lone-surrogates` on `oracle.ts` and `oracle.py` demonstrates that a limit-bound reader reports `undecided` and never `not_framed` on `bytes-nested-200`, `bytes-1e400`, and `bytes-unpaired-surrogate-run`.

## Oracle authors and independence note

All three test oracles in this initial `T15a` commit were written by one agent session (Cursor Auto agent, 2026-12-18) from `spec/parley-vous-v0.3.md` §2.4–§2.5 as independent language constructions (Bash 3.2, TypeScript, Python 3.9). As noted in `flyingrobots/parley-vous#561` ("Risks"), three oracles written by one author can share a misreading of the spec; `T15c` (`flyingrobots/parley-vous#563`) provides the fourth construction in Rust (`parley-vous-core`) and requires another person to rebuild the Bash oracle independently.

Every vector and all three oracles are verified on every test run by `bun test scripts/identity-vectors.test.ts`.

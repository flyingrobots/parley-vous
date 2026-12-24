# Identity conformance corpus (`receipt-bytes/1`, `artifact-bytes/1`, `evidence-set/1`)

This directory holds the hand-written normative test vectors and three independent test oracles for the evidence identity encodings specified in [spec §2.4 and §2.5](../../spec/parley-vous-v0.3.md#24-evidence-identities-receipt-artifact-and-evidence-set) (RFC 0001 task `T15a`, `flyingrobots/parley-vous#561`, gate rows `F2`, `F5`, and `F6` under [ADR 0010](../../docs/adr/0010-observer-geometry-compatibility.md)). Every vector file and expected value was written by hand from the specification and contracts before any oracle was written, and never generated from any implementation.

## Layout

| Path | What it holds |
| --- | --- |
| `files/` | 40 raw byte receipt and artifact fixtures (plus the 16-byte tampered sidecar `files/01M81NYC9E28S33150VJB8ZP7E/2.json` for `OG-14`), including exact binary sequences (`0xFF`, raw `0x00` NUL, UTF-8 BOM `EF BB BF`, CRLF, literal `\u0041` and `\ud800`, 200-level nesting, `1e400`, an 8,976-byte valid `end`, and repeated grammar-read members on raw lines) |
| `receipt-vectors.jsonl` | 40 hand-written vectors covering contracts Table 7, every row of Table 7a (rows 1–11), Table 10 (V1a–V1c, V2a–V2b), repeated grammar-read members, byte-level JSON inputs (including raw `0x00` NUL and `0xFF`), M2 schema-catalog independence, OG-14 tampered receipts and tampered required sidecar, OG-24 copies, and preserved receipt identities for unusable sidecar records |
| `manifest-vectors.jsonl` | 26 hand-written vectors covering round-2 rebuilt V3–V5, rule 4 string escaping (control chars, quotes/backslashes, unpaired surrogate), rule 5 astral UTF-8 sorting, rule 6 duplicates and conflicts, source-keyed membership, non-UTF-8 units, unopened inventory units, failed sidecars with `receipt_unit`, and unusable sidecar `path` rules (Table 3 and Table 3d row 3) |
| `oracles/oracle.sh` | Hand-built Bash oracle (Bash 3.2+ compatible) using only `printf`, `shasum`, and Bash builtins; parses `receipt-vectors.jsonl` and `manifest-vectors.jsonl` dynamically under `--corpus`, supports `assess-file FILE`, and stays in the corpus permanently |
| `oracles/oracle.ts` | Independent TypeScript test oracle (iterative byte-level RFC 8259 scanner and manifest encoder); parses `receipt-vectors.jsonl` and `manifest-vectors.jsonl` dynamically under `--corpus`; test construction only, not production code |
| `oracles/oracle.py` | Clean-room Python 3.9+ test oracle written from `spec/parley-vous-v0.3.md` and `docs/rfc/0001-contracts.md` in an isolated session that never read `oracle.sh` or `oracle.ts`; parses `receipt-vectors.jsonl` and `manifest-vectors.jsonl` dynamically under `--corpus`; test construction only, not production code |

_Table 1. Contents of `conformance/identity/`. The vectors are the single source of truth; the three oracles verify them independently from the specification._

## Round 1 versus Round 2 for V3–V5

In `docs/rfc/0001-contracts.md` Table 10, `V1a`, `V1b`, `V1c`, `V2a`, and `V2b` are unchanged and match `files/r1.jsonl` (682 bytes) and `files/r1-cut.jsonl` (681 bytes) byte for byte. `V3`, `V4`, and `V5` in that table recorded round-1 manifests whose entries lacked `source` and `unit`. Round-2 membership added `source` and `unit` (and `sources[].key`) to every entry, so `manifest-vectors.jsonl` rebuilds `V3`, `V4`, and `V5` (`v3-m1-round2`, `v4-m2-round2`, `v5-m3-astral-order-round2`) for the round-2 manifest shape.

## Oracle CLI contract

Each oracle supports the same read-only CLI and prints JSON Lines on stdout (one object per vector in file order):

```sh
conformance/identity/oracles/oracle.sh receipts [--corpus DIR] [--catalog default|with-9.9.9]
conformance/identity/oracles/oracle.sh manifests [--corpus DIR]
conformance/identity/oracles/oracle.sh assess-file FILE [--catalog default|with-9.9.9]

bun run conformance/identity/oracles/oracle.ts receipts [--corpus DIR] [--catalog default|with-9.9.9] [--max-depth N] [--no-unbounded-numbers] [--no-lone-surrogates]
bun run conformance/identity/oracles/oracle.ts manifests [--corpus DIR]
bun run conformance/identity/oracles/oracle.ts assess-file FILE [--catalog default|with-9.9.9] [--max-depth N] [--no-unbounded-numbers] [--no-lone-surrogates]

python3 conformance/identity/oracles/oracle.py receipts [--corpus DIR] [--catalog default|with-9.9.9] [--max-depth N] [--no-unbounded-numbers] [--no-lone-surrogates]
python3 conformance/identity/oracles/oracle.py manifests [--corpus DIR]
python3 conformance/identity/oracles/oracle.py assess-file FILE [--catalog default|with-9.9.9] [--max-depth N] [--no-unbounded-numbers] [--no-lone-surrogates]
```

_Listing 1. Oracle invocations checked by `scripts/identity-vectors.test.ts`._

- `receipts` (and `assess-file FILE`, which emits one JSON line with `"name":"file"`) reports:
  - `oracle`: `"bash"`, `"typescript"`, or `"python"`
  - `name`: vector name (or `"file"` for `assess-file`)
  - `bytes`: exact file byte length
  - `raw_sha256`: lowercase hex SHA-256 of raw file bytes
  - `artifact_bytes_1`: lowercase hex `artifact-bytes/1` digest
  - `framing`: `"framed"`, `"not_framed"`, or `"undecided"`
  - `failed_step`: integer `1`–`5` when `framing` is `"not_framed"`, else `null`
  - `receipt_bytes_1`: lowercase hex `receipt-bytes/1` digest when `framing` is `"framed"`, else `null`
  - `structural_validity`: `"valid"`, `"invalid"`, `"partial"`, or `"undecided"` (spec §1.5: reader limits such as nesting > 127 or unpaired surrogates report `"undecided"`, never `"invalid"`; free-value numbers such as `1e400` validate under exact/lexical readers and report `"undecided"` under `--no-unbounded-numbers`, never `"invalid"`; empty `run` is `"invalid"` per §2.1; `parley-vous-relative-path` follows §4.7 where `\` is allowed)
  - `reuse_eligible`: boolean (`true` iff `framing == "framed"`, `structural_validity == "valid"`, `end.status == 0`, `end.redacted == false`, every declared sidecar file exists beside the receipt with matching `bytes` and `sha256`, each restored record names the receipt run and the sidecar source sequence, and any `expected_commitment` on the vector row matches `receipt_bytes_1`)
- `manifests` reports:
  - `oracle`, `name`, `built` (boolean), `reason` (`null` when built; otherwise one of `"unpaired_surrogate"`, `"duplicate_entry_bytes"`, `"unit_not_utf8"`, `"inventory_unit_unopened"`, `"inventory_entry_forbids_receipt_unit"`, `"sidecar_path_escapes"`, `"sidecar_path_missing"`, `"sidecar_path_empty"`, `"sidecar_path_not_string"`, or defensive validation errors such as `"empty_sources"`, `"duplicate_source_key"`, `"invalid_inventory"`, `"invalid_stable"`, `"invalid_artifact"`, `"invalid_defect"`, `"invalid_sidecar_defect"`), `manifest_bytes` (UTF-8 canonical JSON string or `null`), `evidence_set_1_hex` (lowercase hex or `null`), `lens_identity_disclosing` (`"identified"` when built, `"unidentified"` when refused), `lens_identity_withholding` (`"withheld"`), and `receipt_bytes_1` when an input entry carries a `"file"` field pointing to a receipt file under `--corpus`.
- Passing `--catalog with-9.9.9` adds `parley-vous.end@9.9.9` to the reader's schema catalog and demonstrates `M2` schema-catalog independence on `og45-unknown-version-m2`: framing and `receipt-bytes/1` stay identical across catalogs while structural validity and reuse eligibility diverge.
- Passing `--max-depth 127`, `--no-unbounded-numbers`, or `--no-lone-surrogates` on `oracle.ts` and `oracle.py` demonstrates that a limit-bound reader reports `undecided` and never `not_framed` or `invalid` on `bytes-nested-200`, `bytes-1e400`, and `bytes-unpaired-surrogate-run`.

## Oracle authors and independence note

Per `flyingrobots/parley-vous#561` ("Risks"), at least one non-Bash oracle must be written independently from the specification by an author who did not write the Bash oracle:

- **`oracle.sh` (Bash 3.2+) and `oracle.ts` (TypeScript):** written by the primary implementation agent session (2026-12-18) from `spec/parley-vous-v0.3.md` §2.4–§2.5 and `docs/rfc/0001-contracts.md`.
- **`oracle.py` (Python 3.9+):** written clean-room in a separate, fresh-context subagent session (2026-12-18) given only `spec/parley-vous-v0.3.md`, `docs/rfc/0001-contracts.md`, and this CLI contract — with zero access to `oracle.sh`, `oracle.ts`, or any prior `oracle.py`.
- **`T15c` (`flyingrobots/parley-vous#563`):** provides the fourth independent construction in Rust (`parley-vous-core`) and requires a human rebuild of the Bash oracle independently.

Every vector and all three oracles are verified on every test run by `bun test scripts/identity-vectors.test.ts`.

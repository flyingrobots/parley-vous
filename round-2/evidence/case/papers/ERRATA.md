<!-- case-input-sha256: fb0e0b3751132d93179e80fad624f562fa322651869136fe65a0e69940fe7824 -->

# Errata

## Recorded corrections

```json
[
  {
    "id": "E-1",
    "text": "Holmes listed paths under cargo-home-moriarty while searching for a Wasm digest. No sibling testimony was opened. Isolation slip disclosed; testimony retained."
  },
  {
    "id": "E-2",
    "text": "Watson first deposition is preserved unchanged, including original HIGH/INVESTIGATE wording. Current adjudication is in this record and Watson recall."
  },
  {
    "id": "E-3",
    "text": "Holmes H-C-20 left full bun test unresolved after failed setup. Front office later executed bun test with the pinned module and native addon."
  },
  {
    "id": "E-4",
    "text": "E-3 and the first RUL-3 asserted that a front-office bun retry used pinned Wasm and therefore superseded Holmes H-C-20 as a full bun gate. Correction: evidence/front-office/bun-retry/bun-test.txt shows 2103 pass, 11 skip, 0 fail, exit 0, and the skipped tests report PARLEY_VOUS_WASM_MODULE is not set / PARLEY_VOUS_WIT_JSON is not set. bun-gates.txt is a separate failed run: 2019 pass, 84 fail, exit 1. Current RUL-3 uses the later bun-full run and the saved CI rollup."
  },
  {
    "id": "E-5",
    "text": "Sealed PR body SHA-256 64b188217d668c8e5ce6e626ef624b9006809b5dd76b044bbe4ec94b2ca6bdcd is the GitHub API body and the case copy. Live gh --jq .body added a trailing newline and hashed to b4cacf76c406d9425f1f7354d7c26d9463b6c9d7b99033b32aa299d79be28740. Test-plan boxes remained checked."
  },
  {
    "id": "E-6",
    "text": "P-10 and the repository-conventions coverage row treated the first local bun retry as a passed full gate. That claim is withdrawn. Current P-10 cites bun-full, which set PARLEY_VOUS_WASM_MODULE, PARLEY_VOUS_WIT_JSON and PARLEY_VOUS_REQUIRE_WASM=1, and the saved CI rollup at e4a8d05f."
  },
  {
    "id": "E-7",
    "text": "The revised coverage note asserted that local wasm-tools component new of the pinned module failed on this host. Correction: that sentence was unsupported. A later preserved run in evidence/front-office/wasm-tools/ shows component new exit 0, component targets --world core exit 0, and an empty declared/embedded WIT diff. The earlier error 'expected a version header for a component' came from running component targets on the core module. CI cargo SUCCESS remains the repository wasm-tools gate evidence. The Darwin wasm-tools tarball digest was observed and not matched to a published checksum."
  }
]
```

<!-- case-input-sha256: 9a5db51c4b113a622bb6ad2a16e07f669ea65c42dabe2c81f95d013e563a24a3 -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "READY is not withheld for the first local bun test failure.",
    "correction": "That run lacked packages/parley-vous/native/darwin-arm64.node. digest_tree requires held directories. After building the gitignored native addon, bun test passed 2110, skipped 11, failed 0.",
    "evidence": "evidence/holmes/bun-test.txt; evidence/holmes/native-build.txt; evidence/holmes/bun-test-with-native.txt; evidence/holmes/digest-after-native.txt",
    "id": "E-1",
    "original_assertion": "Local bun test at the sealed worktree failed 84 tests.",
    "reason": "Environment setup, not a product failure of head 19734a5c.",
    "timestamp": "2026-12-19T07:13:18Z"
  },
  {
    "affected_decisions": "F-1 stands on parsed schema and reader probes, not on the faulty heuristic.",
    "correction": "The heuristic matched description substrings. Parsed schema keywords contain no allOf, not, if, or dependentRequired.",
    "evidence": "evidence/moriarty/probe-validate.out; schema parse in this case",
    "id": "E-2",
    "original_assertion": "Probe heuristic exclusive_keywords_present reported exclusivity keywords in the generated schema.",
    "reason": "Faulty probe.",
    "timestamp": "2026-12-19T07:05:00Z"
  }
]
```

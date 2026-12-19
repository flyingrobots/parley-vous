<!-- case-input-sha256: fb0e0b3751132d93179e80fad624f562fa322651869136fe65a0e69940fe7824 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "Round 1: zero-argument establish_local_user_context() was not demonstrated without a supplied path, including a positive and a launch-only negative.",
    "notes": "Repaired at e4a8d05f. Three independent Linux demonstrations established a real passwd-home context and refused launch-only ConfigAbsent. Origin INTRODUCED in Round 1; withdrawn after repair check.",
    "severity": "HIGH",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:scripts/check-host-context-production.sh@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/front-office/linux-production.txt",
      "evidence/holmes/05-linux-production-demo.stdout.txt",
      "evidence/moriarty/M-A-3/prod-stdout.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-2",
    "mechanism": "Round 1: HC04 caller-supplied path channels were not exercised on establish_local_user_context().",
    "notes": "Repaired. Production HC04 presents HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, cwd, and a request-path environment name, then calls the zero-argument function. Darwin and Linux ephemeral negative runs passed.",
    "severity": "HIGH",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L64-L131@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/holmes/03-darwin-host-context-test.txt",
      "evidence/holmes/05-linux-production-demo.stdout.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "Round 1: evaluate_host_identity and HostIdentity were public, allowing a fabricated home path.",
    "notes": "Repaired. External crates cannot import HostIdentity or evaluate_host_identity, and cannot mint LocalUserContext.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/src/lib.rs#L27-L31@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/holmes/10-public-api-probe.txt",
      "evidence/moriarty/M-A-2/removed/stderr.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-4",
    "mechanism": "Round 1: host-config JSON accepted duplicate keys by last-wins decoding.",
    "notes": "Repaired. Unique-key precheck; unit test; production-path duplicate and Unicode-escaped duplicate returned config_malformed.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/src/host_context/config.rs@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/moriarty/M-A-4/retry/results.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "Round 1: PR body test-plan checkboxes were unchecked.",
    "notes": "Repaired. Live PR body test-plan items are checked.",
    "severity": "LOW",
    "sources": [
      "PR body SHA-256 64b188217d668c8e5ce6e626ef624b9006809b5dd76b044bbe4ec94b2ca6bdcd"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "Round 1: host-context.md heading claimed the command already checks.",
    "notes": "Repaired. Heading is 'What the host authority-context check verifies'; T8b2 wiring is named.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/host-context.md#L9-L11@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-7",
    "mechanism": "Round 1: serde_json::Value round-trip could accept a $serde_json::private::Number uid object.",
    "notes": "Repaired. Typed deserialize from original text; unit test and production-path probe rejected the private Number uid object.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/src/host_context/config.rs#L234-L237@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/moriarty/M-A-4/retry/results.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "Fixture README, cases.json HC04/HC18/HC19/HC21, and a green conformance summary can be read as the shipped command's production demonstration, while the isolated corpus injects a home into private unix::evaluate.",
    "notes": "Watson first rated HIGH INVESTIGATE. Recalled after the production demonstration entered the case evidence. Remaining harm is later over-reading, not a missing #580 demonstration. record.md now splits production from evaluator.",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-51/host-context/README.md#L7-L10@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:crates/parley-vous/src/host_context/tests.rs#L235-L241@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "watson-first.md W-F-1",
      "holmes.md H-F-3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "mechanism": "Default cargo test and CI cargo job skip the ignored production positive and do not run scripts/check-host-context-production.sh.",
    "notes": "#580 requires the task to demonstrate the context. This case executed that demonstration. CI omission is regression coverage, not a present missing demonstration. Watson first HIGH INVESTIGATE is reassessed to MODERATE FOLLOW_UP.",
    "severity": "MODERATE",
    "sources": [
      "repo:.github/workflows/checks.yml#L272@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:crates/parley-vous/tests/host_context.rs#L133-L160@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "holmes.md H-F-1",
      "moriarty.md M-F-1"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "mechanism": "Default launch-only and HC04 tests skip or weaken when passwd-home host.json exists, while record.md reports unconditional Darwin ConfigAbsent.",
    "notes": "This examination's Darwin host had no host.json, so the strict ConfigAbsent assertions ran. Test comments disclose the branch; record.md does not.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L50-L91@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:conformance/og/OG-51/host-context/record.md#L26-L28@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "Living host-context.md omits the unique-key rule that the parser, tests, record.md, and PR body now state.",
    "notes": "Format is decided here. Current reads do not consult the check. After T8b2 a later operator following only the living page could miss why a duplicate-key file fails closed.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/topics/parley-read/host-context.md@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:crates/parley-vous/src/host_context/config.rs@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-12",
    "mechanism": "record.md names RED baseline origin/main 5fb06102, while the sealed PR base and merge-base are b750163d.",
    "notes": "Identity mismatch for a rerun. Does not by itself fail #580. Historical RED was not re-executed.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/OG-51/host-context/record.md#L10-L12@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "header.json sealed_basis.base"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-13",
    "mechanism": "Production HC04 treats PARLEY_VOUS_HC04_REQUEST_PATH as a request-path channel, but the zero-argument check never reads that variable or any argv path.",
    "notes": "HOME/XDG/cwd decoys were executed against the public function. CLI argument syntax is T8b2.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L68-L75@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "moriarty.md M-F-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-14",
    "mechanism": "Isolated HC04 harness writes a decoy tree and evaluates a different empty injected home, without presenting HOME/XDG/cwd/request channels.",
    "notes": "Production HC04, not this harness, demonstrated the named channels. Distinct from F-8's README overstatement; related mechanism retained for the harness itself.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/src/host_context/tests.rs#L235-L241@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "holmes.md H-C-9"
    ],
    "status": "CONFIRMED"
  }
]
```

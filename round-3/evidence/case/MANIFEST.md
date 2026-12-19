# Evidence manifest

Repository: flyingrobots/parley-vous
Head: 9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6
Base requested: b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb
GitHub PR base and merge-base: 9f345ceea1267f71fc5918ce0f306a2a01fb4bb4
Worktree: sealed, porcelain empty after probes
Runtimes: bun 1.4.5, /bin/bash 3.2.57, python3 3.9.6, python3.13 for header preparation

| ID | Locator | Digest |
| --- | --- | --- |
| oracle.ts | blob 572c79975c19abb75d981020449ed5b4a055ab5e | sha256 1d4a4a857d39e335c293c2cae827b449dca3679ccb3bb566a775b003e1f8b8ee |
| oracle.py | blob 8477be7f7db2bc771dfabf61ab21e90a89d2c117 | sha256 314327357e678500bde2cfb123664fb7071322301b6811bbe391333fa00ac575 |
| oracle.sh | blob a8aedf52f39cd3842db52fc2641ac2d6c5c572ac | sha256 80bc95c79cac82a078a6278c84a15303e18bc466bd500372c59e3364d28aeca1 |
| identity suite transcript | evidence/identity-vectors-test.err | sha256 c7e1dc278da621a73fd0b18476cf26227c79e3a5149e2d0d3bd723d77cd5e208 |
| fallback summary | probes/sidecar-fallback/summary.json | sha256 5b252223d74a6443972d8f6a9537dddcf849d55fe787ecb4204d3fc5eb08474b |
| PR body | GitHub snapshot | sha256 2d1d6e6c5dc49ff51867f6f2c047c3ab9c09064a6ff692e8961943bed120ded1 |

Identity suite command: `bun test scripts/identity-vectors.test.ts` in the sealed worktree. Exit 0. 23 pass, 0 fail.

Fallback probe: scratch corpus under `probes/sidecar-fallback/corpus`, oracles invoked from the sealed worktree with `--corpus` pointing at that scratch copy.

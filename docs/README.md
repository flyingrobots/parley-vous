# parley documentation

| Page | Job |
| --- | --- |
| [The specification](../spec/parley-vous-v0.3.md) | Normative. What a conforming program must do. |
| [Architecture](ARCHITECTURE.md) | The design: one core holding every protocol rule, ports it declares and an adapter per language; which parts are built on `main` and which are not |
| [Roadmap](ROADMAP.md) | The seven milestones from the foundation to ecosystem expansion: each one's outcome, its state and the issues that own it |
| [Glossary](../GLOSSARY.md) | The project's terms, one canonical word per concept, including core, port and adapter |
| [Schemas](../schemas/README.md) | JSON Schema per message type, versioned independently; the table lists each schema and its current version |
| [Runner tool-record schemas](topics/runner-schemas/README.md) | The three draft runner-owned tool schemas (`parley_runner.started`, `parley_runner.artifact`, `parley_runner.completed`) under `runner/schemas/`, kept separate from the protocol catalog |
| [Wrapper-to-recorder boundary](topics/runner-boundary/README.md) | What the core writer does when a simulated outer wrapper keeps the child's console apart from dedicated protocol sinks, and that the native adapter cannot yet bind those sinks; its [test plan](topics/runner-boundary/test-plan.md) is the contract ledger |
| [Message SDL](topics/message-sdl/README.md) | The Wesley SDL that is the source of the 20 messages (spec §4.4), and that generates the schemas: its interim directives and the Wesley issue that retires each, how `bun run generate` and its freshness checks hold the schemas to it; its [test plan](topics/message-sdl/test-plan.md) is the contract ledger |
| [Output contract](topics/output-contract/README.md) | Why the rules are what they are |
| [Related work](topics/related-work/README.md) | The neighbouring specifications and formats, what parley borrows from each, and what is its own |
| [Observer geometry and spec §9](topics/related-work/observer-geometry.md) | What §9 takes from the observer-geometry treatment it cites, where it departs, and a proposed revision of its bullet list |
| [The reader: asker, view and budget](topics/reader/README.md) | How a read states what it wants and what a result says about itself: the `parley-vous.query` and `parley-vous.lens` messages |
| [Pre-freeze review of `parley.query` and `parley.lens` 1.1.0](topics/reader/freeze-review-1.1.0.md) | A dated review record, from before the rename to Parley-vous: every difference between the two draft schemas and their released 1.0.0, classified, with the recommendation on freezing them and the compatibility statement for the release |
| [A cold resume on real history](topics/reader/cold-resume.md) | What an agent with no other context reconstructed from footprint's real receipts using the digest and the drill-down, checked against `git log`, and what it missed |
| [A reproducible cold-resume walkthrough](topics/reader/cold-resume-walkthrough.md) | Two small example tools producing a clean success, a warning, a failure, an interrupted run and a divergent pair, replayed by a fresh reader with captured output |
| [parley-emit](topics/parley-emit/README.md) | The writer, `parley-vous/write`: what it does for a tool, lifecycle by lifecycle; its [test plan](topics/parley-emit/test-plan.md) is the contract ledger |
| [parley-vous (Python)](topics/parley-emit-py/README.md) | The Python adapter (`parley_vous`, PyPI `parley-vous`), a thin writer and reader over the Rust/WebAssembly core: its lifecycle, reader surface, exit statuses, discovery, retention, and wheel packaging; its [test plan](topics/parley-emit-py/test-plan.md) is the contract ledger |
| [parley-read](topics/parley-read/README.md) | The reader, `parley-vous/read`: how a repository's receipt bundles are located, parsed, deduplicated, validated and ruled in or out for reuse, and how a read over them is refused, recorded, ranked by its purpose and answered; its [test plan](topics/parley-read/test-plan.md) is the contract ledger |
| [Conformance checking](topics/conformance/README.md) | The doctor: what it checks in a captured run, rule by rule, and what a pass does and does not establish |
| [The numeric corpus](../conformance/numbers/README.md) | Reference data for tests: JSON texts that do not fit a double, the exact value each states and the text an exact writer emits, and the rules they pin |
| [Releases](topics/release/README.md) | What a release is: the spec and schemas, each package and the Python file on their own tracks, and why a released schema is immutable; its [test plan](topics/release/test-plan.md) is the contract ledger |
| [Releasing parley-vous](workflows/release-parley-vous/README.md) | The order of a package release: the gate before the tag, what the tag-triggered workflow checks and stages, what the owner compares before approving, what the workflow cannot verify, and the manual first publish with its trusted-publisher values |
| [Releasing parley-vous-py](workflows/release-parley-vous-py/README.md) | Releasing the Python `parley-vous` wheel in lockstep: wheel staging, the release gate before the tag, the lockstep workflow, and what the workflow cannot verify |
| [Releasing the spec and its schemas](workflows/release-spec/README.md) | The rule a stable release is held to, the release-eligibility checker and its three phases, the release gate and its report, and the two commits and merge commit that release schema versions; its [test plan](workflows/release-spec/test-plan.md) is the contract ledger |
| [Review findings and release exceptions](workflows/release-review/README.md) | The rule that a confirmed finding against evidence fidelity, privacy, identity or a published contract blocks a release by default, what an exception must record, and the exceptions on record |
| [Changing a message](workflows/change-a-message/README.md) | Moving the version, then making one change in both the JSON Schema and the SDL, and checking they agree |
| [Checking the examples](workflows/check-examples/README.md) | How every JSON example is validated against its schema, and how to label one that is not complete |

Living references describe what is true on `main`. Nothing is archived; git history is the archive.

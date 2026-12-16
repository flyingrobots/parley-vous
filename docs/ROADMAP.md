# Roadmap

Parley-vous is moving from two packages that each run their own protocol engine to one Rust core that every language package calls. The work falls into seven milestones: the foundation is built, the engines are being completed in the core, and five milestones follow. This page gives each milestone's outcome, its state and the issues that own it, checked against `main` and the issue tracker on 2026-12-04. The [README](../README.md#what-exists-today) lists each capability's state, and the [architecture page](ARCHITECTURE.md#what-is-built) gives the detail of what is built.

## The milestones

Table 1 is the order of the work. A milestone is done when its outcome holds on `main`, not when its issues are closed.

| Milestone | Outcome | State |
| --- | --- | --- |
| 1. Foundation | The protocol, its schemas and identities, generation from the SDL, the core's ports, validation, and the receipt lifecycle with retention exist and are tested | Built; the schemas are drafts, not yet released |
| 2. Complete the engines | Every rule of the writer and reader is in the core: the history stream and its transforms, the `--human` decision, the bounded digest and drill-down | In progress |
| 3. One core, many languages | The core's operations cross the WebAssembly boundary to any host without losing a value, and a distributable says which core and schema set it carries | In progress: the first bridge slice is in review |
| 4. Developer-ready SDKs | Rust, TypeScript and Python packages, and a standalone CLI, each a thin API over the core | Planned |
| 5. Proven public release | The installed artifacts are tested, one conformance suite passes in every package, the registries publish in lockstep, and the spec and schemas are served at their ids | Planned |
| 6. Context recovery at scale | A reproducible cold-resume demonstration, and reader performance work driven by measurement | Planned |
| 7. Ecosystem expansion | C# and Go packages over the core, and richer self-description of tools | Planned |

_Table 1. The seven milestones in order. Milestones 2 and 3 run side by side. The TypeScript and Python packages of milestone 4 reach the core through the WebAssembly bridge of milestone 3; the Rust crate links the core directly and does not wait for it._

The sections below give each milestone's issues and their states.

## 1. Foundation

The foundation is the protocol and the core's first rules. The core's ports ([#241](https://github.com/flyingrobots/parley-vous/issues/241)), its WebAssembly interface ([#249](https://github.com/flyingrobots/parley-vous/issues/249)), the writer slices for sinks and the end of a run ([#279](https://github.com/flyingrobots/parley-vous/issues/279)), `receiptExtra` ([#280](https://github.com/flyingrobots/parley-vous/issues/280)), inputs and `inv` ([#281](https://github.com/flyingrobots/parley-vous/issues/281)) and retention ([#282](https://github.com/flyingrobots/parley-vous/issues/282)), the reader's query and ranking ([#289](https://github.com/flyingrobots/parley-vous/issues/289)), and the `inv` key order ([#339](https://github.com/flyingrobots/parley-vous/issues/339)) are closed. The spec is at `0.3.0` and the seventeen schemas are drafts at `1.0.0`, both unreleased; releasing them follows the [two-commit procedure](workflows/release-spec/README.md).

The foundation holds; what remains of it is a release, not code.

## 2. Complete the engines

This milestone moves the rest of the writer's and reader's rules into the core, after which the TypeScript package's engine holds nothing the core lacks. Table 2 lists its issues.

| Issue | What it adds to the core | State |
| --- | --- | --- |
| [#283](https://github.com/flyingrobots/parley-vous/issues/283) | The shared history stream: daily segments, appends, retention by segment | Closed (merged in [PR #368](https://github.com/flyingrobots/parley-vous/pull/368)) |
| [#284](https://github.com/flyingrobots/parley-vous/issues/284) | Transforms of the history stream copy, with provenance and revalidation | Implemented in the core and the legacy TypeScript package |
| [#285](https://github.com/flyingrobots/parley-vous/issues/285) | `declaredProjection` and refusing a line that looks like it carries a credential | Implemented in the core and the legacy TypeScript package |
| [#287](https://github.com/flyingrobots/parley-vous/issues/287) | The `--human` rendering decision | Implemented in the core ([PR #393](https://github.com/flyingrobots/parley-vous/pull/393)); the packages still use their local engines |
| [#290](https://github.com/flyingrobots/parley-vous/issues/290) | The bounded digest, its budget and decline | Closed (merged in [PR #367](https://github.com/flyingrobots/parley-vous/pull/367)) |
| [#292](https://github.com/flyingrobots/parley-vous/issues/292) | Drill-down: opening the records a digest names | Open; in review ([PR #390](https://github.com/flyingrobots/parley-vous/pull/390)) |

_Table 2. Milestone 2. The core implements the history stream, the digest and human rendering, including the built-in transforms for the history stream. The drill-down is in review._

Three open writer issues sit beside this milestone: refusing a run id existing evidence reserves ([#362](https://github.com/flyingrobots/parley-vous/issues/362)), warning on a declared input not read through the writer ([#333](https://github.com/flyingrobots/parley-vous/issues/333)), and validating a tool's unchanged records ([#328](https://github.com/flyingrobots/parley-vous/issues/328)). When this milestone is done, the core decides every rule the TypeScript package decides today.

## 3. One core, many languages

This milestone makes the core callable from any language without changing a value on the way. Table 3 lists its issues.

| Issue | Outcome | State |
| --- | --- | --- |
| [#311](https://github.com/flyingrobots/parley-vous/issues/311) | The shared bridge API: start, emit, end and read exported from the core module | Open; first slice in review ([PR #366](https://github.com/flyingrobots/parley-vous/pull/366)) |
| [#312](https://github.com/flyingrobots/parley-vous/issues/312) | Boundary value fidelity: exact numbers, omitted versus `null`, bytes, identities | Open |
| [#315](https://github.com/flyingrobots/parley-vous/issues/315) | A distributable records the core build and schema set it was built with | Open |
| [#358](https://github.com/flyingrobots/parley-vous/issues/358) | Every host carries the WIT's `read_at_in` and `remove_dir_all_in` | Open |

_Table 3. Milestone 3. The bridge is the path to the core for every package that calls it through WebAssembly, so the TypeScript and Python packages of milestone 4 depend on it; the Rust crate does not._

The umbrella for this alignment is [#318](https://github.com/flyingrobots/parley-vous/issues/318). When it is done, a package that calls through WebAssembly can reach every core operation and get back exactly what the core decided.

## 4. Developer-ready SDKs

This milestone replaces each language's own engine with a thin, idiomatic API over the core, and adds a command-line tool. Table 4 lists its issues.

| Issue | Package | State |
| --- | --- | --- |
| [#242](https://github.com/flyingrobots/parley-vous/issues/242) | Rust: the crate `parley-vous`, over the core directly | Implemented for Unix in the workspace |
| [#243](https://github.com/flyingrobots/parley-vous/issues/243) | TypeScript: `parley-vous` on npm, its public API unchanged, running on the core | Open |
| [#218](https://github.com/flyingrobots/parley-vous/issues/218) | Python writer: `parley-vous` on PyPI | Open |
| [#220](https://github.com/flyingrobots/parley-vous/issues/220) | Python reader | Open |
| [#138](https://github.com/flyingrobots/parley-vous/issues/138) | The `parley-vous` CLI: query history, open records, check a captured run | Open |

_Table 4. Milestone 4. The npm package is published only once it runs on the core (owner's decision of 2026-11-29)._

When this milestone is done, each language has one package and every package decides nothing on its own.

## 5. Proven public release

This milestone shows that what users install behaves as the core does, and publishes it. Table 5 lists its issues.

| Issue | Outcome | State |
| --- | --- | --- |
| [#313](https://github.com/flyingrobots/parley-vous/issues/313) | Integration tests through the installed Rust, TypeScript and Python packages | Open |
| [#314](https://github.com/flyingrobots/parley-vous/issues/314) | A check that a migrated package holds no protocol engine and no fallback | Open |
| [#226](https://github.com/flyingrobots/parley-vous/issues/226) | One conformance suite run against every package | Open |
| [#224](https://github.com/flyingrobots/parley-vous/issues/224) | One release publishes npm, PyPI and crates.io in lockstep | Open |
| [#215](https://github.com/flyingrobots/parley-vous/issues/215) | The spec and every schema served at its `$id` | Open |

_Table 5. Milestone 5. Each item is a check or a publication that a stable release depends on._

When this milestone is done, a stable release of every package can pass the [release gate](workflows/release-spec/README.md) and be installed from its registry.

## 6. Context recovery at scale

This milestone shows the reader doing its job on real history and measures where it needs to be faster. Table 6 lists its issues.

| Issue | Outcome | State |
| --- | --- | --- |
| [#139](https://github.com/flyingrobots/parley-vous/issues/139) | A reproducible cold-resume walkthrough: two tools, a failure, an interrupted run and a divergent pair | Open |
| [#140](https://github.com/flyingrobots/parley-vous/issues/140) | Measure the reader on large histories, and decide from the numbers whether it needs an index | Open |

_Table 6. Milestone 6. An index is added only if the measurement calls for one._

The [cold resume on real history](topics/reader/cold-resume.md) is the first evidence for this milestone; #139 makes it reproducible.

## 7. Ecosystem expansion

This milestone widens who can speak the protocol and how much a tool can say about itself. Table 7 lists its issues.

| Issue | Outcome | State |
| --- | --- | --- |
| [#316](https://github.com/flyingrobots/parley-vous/issues/316) | A C# package over the core | Open; no code, no claim of support |
| [#317](https://github.com/flyingrobots/parley-vous/issues/317) | A Go package over the core | Open; no code, no claim of support |
| [#238](https://github.com/flyingrobots/parley-vous/issues/238) | `--schema` lists the file formats a tool reads and writes | Open |

_Table 7. Milestone 7. The new packages follow the same package rule as the first three._

The [open issues](https://github.com/flyingrobots/parley-vous/issues) hold everything not listed here, and this page changes when a milestone's state does.

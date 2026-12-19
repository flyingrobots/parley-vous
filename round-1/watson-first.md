# Watson first deposition

Phase: first deposition. Plain voice. Role: Watson.

## Basis and exposure

I read the pull request body, issue flyingrobots/parley-vous#629, R0-4 as issue flyingrobots/parley-vous#631, the living pages `docs/topics/runner-boundary/README.md` and `test-plan.md`, the changelog entry, the runner-schema note, and the two fixture source files. I did not run tests in this phase.

This is not a blind first reading. Before this deposition I had already opened `crates/parley-vous/src/adapter.rs` and `crates/parley-vous/src/ports.rs` while sealing the case, and I had already seen the fixture sources. Nested fresh contexts were not available. I record that exposure here. I did not read Holmes or Moriarty testimony, because those passes had not been written.

Audience: a maintainer deciding whether to merge; the R0-4 ruler who must decide whether Phase 1 can use the current adapter; a later wrapper author who will look for how to keep recorder lines off the child console.

Available material: issue, pull request description, four author comments on the pull request (RED, GREEN, docs, footprint), CI status as reported by GitHub, the living docs, and the fixture sources.

## Maintainer: do I need to change anything?

The pull request says the suite passes, CI passed, and the native adapter cannot bind dedicated sinks. A maintainer can tell that the author wants this merged as evidence for R0-4, without adding an adapter constructor.

I cannot tell from the pull request alone whether the twelve tests actually observe a wrapper, or whether they encode the expected wrapper numbers in the harness. The GREEN comment says the harness drives the core bridge. The issue asked for a simulated outer wrapper, so simulation is allowed. The living page then says the fixture observed that the outer wrapper returns 3 and that child stdout and stderr hold only their markers. Those sentences read as observations of a wrapper. From the test names alone I cannot tell whether a child or a wrapper ran.

The definition of done asks for fixture test run output and a short confirmed-clean versus gap list posted on the pull request. The GREEN comment posts `ok. 12 passed; 0 failed`. The docs comment posts a confirmed list and the adapter gap. That is enough for a maintainer to find the list without opening the branch, if those comments are taken as the posted record.

I would not merge from the pull request text alone. I would want the tests run, and I would want to know whether the isolation and exit claims are observations or harness constants.

## R0-4 ruler: can I rule from this?

Issue #631 asks whether Phase 1 can build on current v0.3 and the `parley-vous` adapter entry points. The pull request and living page state a gap: `Adapter::new` and `Adapter::with_callbacks` always construct `NativeStreams`, which write to process stdout and stderr.

If that source claim is true, R0-4 has a named adapter question and should not treat this suite as proof that the native adapter can keep recorder lines off the child console. The living page says that plainly.

The risk is the other direction. If the suite's confirmed-clean list is read as "the writer already separates exits and consoles for a wrapper", R0-4 could under-rule. The page does say the proof is the core bridge over memory ports, not the native adapter. It does not say, in the confirmed table, that outer-exit 3 and child markers are supplied by the harness.

I can tell that the author left the adapter unfixed on purpose. I cannot tell, from the posted list alone, which confirmed rows are writer observations and which are the simulated wrapper's own assignments.

## Wrapper author: can I keep recorder lines off the child console?

The living page says the native adapter cannot, and that the suite lives under the core crate because only the core host accepts another `Streams` implementation. A wrapper author who needs dedicated sinks would look for a later adapter change. That instruction is clear.

The same page says child stdout and stderr hold only their markers across the lifecycle. A wrapper author might take that as a property of the writer when given dedicated sinks. The test file's isolation helper checks that child buffers contain no protocol-looking bytes. Without running the harness, I cannot see whether those child buffers were ever connected to the writer.

## Observations

W-C-1. The pull request, changelog, and living page agree that the native adapter gap is recorded and not fixed. Assessment of the reading: a reader can tell that no constructor was added. Basis: SOURCE of those documents.

W-C-2. The confirmed table presents outer-wrapper return 3 and child-console markers as fixture observations. A reader cannot tell from that table that those values are assigned by the harness. Basis: SOURCE of `docs/topics/runner-boundary/README.md` Table 1 and `crates/parley-vous-core/tests/wrapper_recorder/harness.rs` as later inspected; at first reading of the page, the assignment is not stated.

W-F-1. HYPOTHESIS at this phase: the living page and changelog can lead R0-4 to treat harness-assigned outer exit and child markers as writer-observed wrapper behaviour. Consequence if true: the Phase 0 ruling could over-read the evidence. Severity UNKNOWN until the harness is checked against the tests. Disposition: INVESTIGATE.

W-C-3. The definition of done's posted list appears on the pull request in the docs comment. Basis: SOURCE of the GitHub comments.

## Limits

I did not run the suite. I did not inspect `Adapter` again in this phase beyond the earlier seal-time reading, which I disclose. I did not assess RFC 0002 section 5 artifact filtering, which the living page places outside this suite.

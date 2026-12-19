# Watson first deposition

Case: bs-2026-12-19-parley-vous-pr663-r2
Head: e4a8d05f0db17a4d8232dd8b7e128dc398366fd5
Phase: first deposition
Voice: plain
Prior exposure: the front office had already read Round 1 and the repair commit message. This is a labeled sequential first-read, not a blind first read.

## Audience and material

Readers: the code owner, T8b2 implementers, and operators. Material: `docs/topics/parley-read/host-context.md`, `conformance/og/OG-51/host-context/README.md`, `record.md`, `cases.json`, `CHANGELOG.md`, the crate public API, the production tests, and the pull request body.

## Code owner

I can tell that T8b1 adds a zero-argument host check and that T8b2 will wire read refusal. I can tell launching and supplying a path are not supposed to establish the context. I cannot tell, from the fixture README alone, that the 21 corpus cases still inject a temporary home into a private evaluator. `record.md` does split the Linux production demonstration from that evaluator.

Do I need to change anything before merge for #580? From the living page and changelog, the command still does not consult the check, which matches the stated intermediate state. Merge itself is not this reader's job here.

## T8b2 implementer

`host-context.md` names `establish_local_user_context()` as the sole public entry and says T8b2 wires the command. That is usable. The fixture README still says the fixtures "specify and test the check that the shipped `parley-vous` command, as its own host, makes". The command does not call the check. A later implementer who stops at the corpus README could treat the isolated HC01–HC21 runner as the command demonstration.

HC04's `because` text names request, cwd, `$HOME`, and `$XDG_CONFIG_HOME`. The isolated corpus still writes a decoy and evaluates an empty injected home. The production test in `tests/host_context.rs` is the place that presents those channels to the zero-argument function.

## Operator

The living page states the path, permission checks, and that `local-user` is not multi-tenant authorization. It does not state that duplicate JSON keys fail closed. `record.md`, the parser, and the pull request body do. An operator who later installs `host.json` from only the living page could miss why a duplicate-key file is refused.

`record.md` reports Darwin `ConfigAbsent` without saying the default tests skip or weaken that assertion when the login user's passwd home already has `host.json`.

## Cited observations

- W-C-1: `host-context.md` heading is "What the host authority-context check verifies" and names T8b2.
- W-C-2: fixture README lines 7–10 still attribute the check to the shipped command.
- W-C-3: living page omits unique-key rejection.
- W-C-4: default production tests are ignored except launch-only and HC04, which themselves branch if passwd-home `host.json` exists.
- W-F-1: corpus README can still be read as the command demonstration. Later over-reading, not a missing production function.

## Limits

No probes in this deposition. Command wiring remains T8b2.
